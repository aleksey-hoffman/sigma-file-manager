// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::state::GlobalSearchIndexFields;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tantivy::directory::error::LockError;
use tantivy::indexer::IndexWriter;
use tantivy::schema::{
    IndexRecordOption, Schema, TextFieldIndexing, TextOptions, FAST, STORED, STRING,
};
use tantivy::{Index, IndexReader, ReloadPolicy, TantivyError};

pub(super) fn build_schema() -> (Schema, GlobalSearchIndexFields) {
    let mut schema_builder = Schema::builder();

    // Search reads the stored `name` and the terms of `name_lower`. The tokens of `name` are
    // unused, but leaving them out would change the schema and make everyone rebuild the index.
    let name_indexing = TextFieldIndexing::default()
        .set_tokenizer("default")
        .set_index_option(IndexRecordOption::WithFreqsAndPositions);
    let name_options = TextOptions::default()
        .set_indexing_options(name_indexing)
        .set_stored();

    let path = schema_builder.add_text_field("path", STRING | STORED);
    let parent = schema_builder.add_text_field("parent", STRING);
    let name = schema_builder.add_text_field("name", name_options);
    let name_lower = schema_builder.add_text_field("name_lower", STRING | STORED);

    let is_file = schema_builder.add_u64_field("is_file", FAST | STORED);
    let is_dir = schema_builder.add_u64_field("is_dir", FAST | STORED);
    let modified_time = schema_builder.add_u64_field("modified_time", FAST | STORED);
    let size = schema_builder.add_u64_field("size", FAST | STORED);

    let schema = schema_builder.build();
    (
        schema,
        GlobalSearchIndexFields {
            path,
            parent,
            name,
            name_lower,
            is_file,
            is_dir,
            modified_time,
            size,
        },
    )
}

pub(super) fn index_dir(base_dir: &Path) -> PathBuf {
    global_search_dir(base_dir).join("index")
}

pub(super) fn global_search_dir(base_dir: &Path) -> PathBuf {
    base_dir.join("global-search")
}

pub(super) fn calculate_dir_size(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }

    let mut total_size: u64 = 0;

    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let entry_path = entry.path();
            if entry_path.is_file() {
                if let Ok(metadata) = entry.metadata() {
                    total_size += metadata.len();
                }
            } else if entry_path.is_dir() {
                total_size += calculate_dir_size(&entry_path);
            }
        }
    }

    total_size
}

fn meta_file(base_dir: &Path) -> PathBuf {
    global_search_dir(base_dir).join("status.json")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct GlobalSearchMeta {
    pub(super) last_scan_time: Option<u64>,
    pub(super) indexed_item_count: u64,
    pub(super) schema_version: u32,
    pub(super) last_scan_outcome: Option<super::types::GlobalSearchScanOutcome>,
    pub(super) last_scan_reason: Option<super::types::GlobalSearchScanReason>,
    pub(super) last_scan_started_time: Option<u64>,
    pub(super) last_scan_finished_time: Option<u64>,
    pub(super) last_scan_duration_ms: Option<u64>,
    pub(super) last_scan_indexed_item_count: Option<u64>,
    pub(super) last_scan_error: Option<String>,
    #[serde(default)]
    pub(super) indexed_drive_roots: Vec<String>,
    #[serde(default)]
    pub(super) indexed_scan_depth: Option<usize>,
    #[serde(default)]
    pub(super) indexed_ignored_paths: Option<Vec<String>>,
}

pub(super) const SCHEMA_VERSION: u32 = 2;
const INDEX_WRITER_MEMORY_BUDGET_BYTES: usize = 50_000_000;
const INDEX_WRITER_LOCK_ATTEMPTS: u32 = 20;
const INDEX_WRITER_LOCK_RETRY_DELAY: Duration = Duration::from_millis(50);

pub(super) fn read_meta(base_dir: &Path) -> Option<GlobalSearchMeta> {
    let path = meta_file(base_dir);
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub(super) fn write_meta(base_dir: &Path, meta: &GlobalSearchMeta) -> Result<(), String> {
    let path = meta_file(base_dir);
    if let Some(parent) = path.parent() {
        ensure_dir(parent)?;
    }
    let json = serde_json::to_string(meta).map_err(|error| error.to_string())?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json).map_err(|error| error.to_string())?;
    fs::rename(&tmp_path, &path).or_else(|rename_error| {
        let _ = fs::remove_file(&path);
        fs::rename(&tmp_path, &path).map_err(|replace_error| {
            format!(
                "Failed to replace search status metadata: {}; {}",
                rename_error, replace_error
            )
        })
    })
}

fn ensure_dir(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|error| error.to_string())
}

pub(super) fn cleanup_orphan_index_dirs(base_dir: &Path) {
    let dir = global_search_dir(base_dir);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();

        if path.is_dir()
            && (name.starts_with(".index.staging.")
                || name.starts_with(".index.backup.")
                || name.starts_with(".index.trash."))
        {
            let _ = remove_dir_force(&path);
        }
    }
}

pub(super) fn remove_dir_force(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }

    if fs::remove_dir_all(path).is_ok() {
        return Ok(());
    }

    let trash_path = unique_trash_dir(path)?;
    match fs::rename(path, &trash_path) {
        Ok(_) => {
            std::thread::spawn(move || {
                let retry_delay = std::time::Duration::from_secs(2);
                for _attempt in 1..=30 {
                    std::thread::sleep(retry_delay);
                    if !trash_path.exists() || fs::remove_dir_all(&trash_path).is_ok() {
                        return;
                    }
                }
            });
            Ok(())
        }
        Err(rename_error) => Err(format!(
            "Failed to remove directory {}: {}",
            path.display(),
            rename_error
        )),
    }
}

fn unique_trash_dir(path: &Path) -> Result<PathBuf, String> {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let dir_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "index".to_string());
    let parent = path
        .parent()
        .ok_or_else(|| "Cannot determine directory parent".to_string())?;
    Ok(parent.join(format!(
        ".index.trash.{}.{}.{}",
        dir_name,
        timestamp,
        std::process::id()
    )))
}

pub(super) fn validate_index(index_path: &Path, base_dir: &Path) -> bool {
    let meta = match read_meta(base_dir) {
        Some(meta) => meta,
        None => return false,
    };

    if meta.schema_version != SCHEMA_VERSION {
        return false;
    }

    if !index_path.exists() {
        return false;
    }

    match Index::open_in_dir(index_path) {
        Ok(index) => match index
            .reader_builder()
            .reload_policy(ReloadPolicy::Manual)
            .try_into()
        {
            Ok(reader) => {
                let searcher = reader.searcher();
                searcher.num_docs() > 0
            }
            Err(_) => false,
        },
        Err(_) => false,
    }
}

pub(super) fn clear_index(index_path: &Path) -> Result<(), String> {
    remove_dir_force(index_path)
}

/// Every writer is created under `INDEX_WRITE_LOCK`, so a busy lock file is only a stale
/// moment: on Linux and macOS a process another thread is starting holds a copy of the
/// dropped writer's lock file until it execs, and tantivy does not retry the writer lock.
pub(super) fn create_index_writer(index: &Index) -> Result<IndexWriter, String> {
    let mut attempt = 1;
    loop {
        match index.writer_with_num_threads(1, INDEX_WRITER_MEMORY_BUDGET_BYTES) {
            Err(TantivyError::LockFailure(LockError::LockBusy, _))
                if attempt < INDEX_WRITER_LOCK_ATTEMPTS =>
            {
                attempt += 1;
                std::thread::sleep(INDEX_WRITER_LOCK_RETRY_DELAY);
            }
            result => return result.map_err(|error| error.to_string()),
        }
    }
}

pub(super) fn open_or_create_index(
    index_path: &Path,
) -> Result<(Index, IndexReader, GlobalSearchIndexFields), String> {
    ensure_dir(index_path)?;
    let (schema, fields) = build_schema();

    let index = match Index::open_in_dir(index_path) {
        Ok(existing) => {
            let existing_schema = existing.schema();
            if existing_schema != schema {
                drop(existing);
                clear_index(index_path)?;
                ensure_dir(index_path)?;
                Index::create_in_dir(index_path, schema).map_err(|error| error.to_string())?
            } else {
                existing
            }
        }
        Err(_) => Index::create_in_dir(index_path, schema).map_err(|error| error.to_string())?,
    };

    let reader = index
        .reader_builder()
        .reload_policy(ReloadPolicy::Manual)
        .try_into()
        .map_err(|error| error.to_string())?;

    Ok((index, reader, fields))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn a_writer_opens_once_a_briefly_held_lock_file_is_released() {
        let temp = TempDir::new().unwrap();
        let (index, _reader, _fields) = open_or_create_index(&index_dir(temp.path())).unwrap();
        drop(create_index_writer(&index).unwrap());
        let lock_file = fs::OpenOptions::new()
            .write(true)
            .open(index_dir(temp.path()).join(".tantivy-writer.lock"))
            .unwrap();
        lock_file.try_lock().unwrap();
        let release = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            drop(lock_file);
        });

        assert!(create_index_writer(&index).is_ok());
        release.join().unwrap();
    }

    #[test]
    fn cleanup_orphan_index_dirs_removes_leftover_staging_and_backup_dirs() {
        let temp = TempDir::new().unwrap();
        let staging_path = global_search_dir(temp.path()).join(".index.staging.1.2");
        let backup_path = global_search_dir(temp.path()).join(".index.backup.1.2");
        let live_path = index_dir(temp.path());

        fs::create_dir_all(&staging_path).unwrap();
        fs::create_dir_all(&backup_path).unwrap();
        fs::create_dir_all(&live_path).unwrap();

        cleanup_orphan_index_dirs(temp.path());

        assert!(!staging_path.exists());
        assert!(!backup_path.exists());
        assert!(live_path.exists());
    }
}
