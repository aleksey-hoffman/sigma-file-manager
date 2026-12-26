// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::collections::HashMap;
use std::fs::{self, DirEntry, Metadata};
use std::hash::{BuildHasher, RandomState};
use std::ops::Bound;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, RwLock};
use std::time::{Duration, Instant};

use tantivy::collector::{Count, DocSetCollector};
use tantivy::query::{RangeQuery, TermQuery};
use tantivy::schema::{IndexRecordOption, Value};
use tantivy::{doc, IndexReader, IndexWriter, Searcher, TantivyDocument, Term};

use crate::utils::{metadata_modified_time_unix_ms, normalize_path};

use super::ignore::{normalize_case, IgnoredPathMatcher};
use super::state::GlobalSearchIndexFields;

const COMMIT_INTERVAL: Duration = Duration::from_secs(10);
const COMMIT_CHECK_EVERY_ENTRIES: u64 = 1000;
const STORE_READER_CACHE_BLOCKS: usize = 64;

pub(super) static INDEX_WRITE_LOCK: Mutex<()> = Mutex::new(());

#[cfg(windows)]
fn is_reparse_point(metadata: &Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

/// Windows lists each entry together with its metadata, so this check costs no extra
/// file system call there.
fn is_link_entry(entry: &DirEntry) -> bool {
    if entry
        .file_type()
        .map_or(true, |file_type| file_type.is_symlink())
    {
        return true;
    }

    #[cfg(windows)]
    {
        entry
            .metadata()
            .map_or(true, |metadata| is_reparse_point(&metadata))
    }

    #[cfg(not(windows))]
    {
        false
    }
}

/// A walk may start at a symlink or junction, but not at other reparse points, such as
/// cloud storage folders.
fn can_start_walk(start: &Path) -> bool {
    #[cfg(windows)]
    {
        fs::symlink_metadata(start)
            .is_ok_and(|metadata| metadata.file_type().is_symlink() || !is_reparse_point(&metadata))
    }

    #[cfg(not(windows))]
    {
        start.is_dir()
    }
}

pub(super) struct WalkScope<'a> {
    pub(super) scan_root: &'a str,
    pub(super) min_depth: usize,
    pub(super) max_depth: usize,
    pub(super) ignored_matcher: &'a IgnoredPathMatcher,
    pub(super) cancel_flag: &'a AtomicBool,
}

/// Visits every indexable entry below `start`, with its normalized path.
///
/// Ignored folders are never opened. `walkdir` opens a folder before it can be skipped, and
/// security software reports programs that open the Windows credential folders.
pub(super) fn walk_indexable_entries(
    start: &Path,
    scope: &WalkScope<'_>,
    mut visit: impl FnMut(&DirEntry, String),
) {
    let is_ignored = |path: &str| scope.ignored_matcher.is_ignored(scope.scan_root, path);
    let starts_ignored = start
        .to_str()
        .is_none_or(|path_text| is_ignored(&normalize_path(path_text)));

    if starts_ignored || !can_start_walk(start) {
        return;
    }

    let max_depth = scope.max_depth.max(1);
    let min_depth = scope.min_depth.max(1);
    let mut pending_folders = vec![(start.to_path_buf(), 1)];

    while let Some((folder, entry_depth)) = pending_folders.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            continue;
        };

        for entry in entries.flatten() {
            if scope.cancel_flag.load(Ordering::Relaxed)
                || crate::device_removal::is_being_removed(start)
            {
                return;
            }

            let entry_path = entry.path();
            let Some(path_string) = entry_path.to_str().map(normalize_path) else {
                continue;
            };

            if is_ignored(&path_string) || is_link_entry(&entry) {
                continue;
            }

            if entry_depth >= min_depth {
                visit(&entry, path_string);
            }

            if entry_depth < max_depth && entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                pending_folders.push((entry_path, entry_depth + 1));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct EntryState {
    pub(super) modified_time: u64,
    pub(super) size: u64,
    pub(super) is_dir: bool,
}

impl EntryState {
    fn from_metadata(metadata: &Metadata) -> Self {
        let is_file = metadata.is_file();
        Self {
            modified_time: metadata_modified_time_unix_ms(metadata),
            size: if is_file { metadata.len() } else { 0 },
            is_dir: metadata.is_dir(),
        }
    }

    fn from_document(document: &TantivyDocument, fields: &GlobalSearchIndexFields) -> Self {
        let read_u64 = |field| {
            document
                .get_first(field)
                .and_then(|value| value.as_u64())
                .unwrap_or(0)
        };
        Self {
            modified_time: read_u64(fields.modified_time),
            size: read_u64(fields.size),
            is_dir: read_u64(fields.is_dir) == 1,
        }
    }
}

fn document_path(document: &TantivyDocument, fields: &GlobalSearchIndexFields) -> Option<String> {
    document
        .get_first(fields.path)
        .and_then(|value| value.as_str())
        .map(str::to_string)
}

/// Docs store their parent as the folder path without a trailing slash, so a drive root
/// such as `C:/` is `C:` and the Unix root is an empty string.
fn parent_key(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(parent, _)| parent)
}

fn folder_key(path: &str) -> &str {
    path.trim_end_matches('/')
}

fn path_term(fields: &GlobalSearchIndexFields, path: &str) -> Term {
    Term::from_field_text(fields.path, path)
}

/// Every path below `folder`: `/` sorts right before `0`, so these are exactly the paths
/// that start with `folder/`.
fn descendants_query(fields: &GlobalSearchIndexFields, folder: &str) -> RangeQuery {
    let folder = folder_key(folder);
    RangeQuery::new(
        Bound::Included(path_term(fields, &format!("{folder}/"))),
        Bound::Excluded(path_term(fields, &format!("{folder}0"))),
    )
}

fn add_entry_document(
    writer: &IndexWriter,
    fields: &GlobalSearchIndexFields,
    path_string: &str,
    state: EntryState,
) -> bool {
    let Some(name) = path_string
        .rsplit('/')
        .next()
        .filter(|name| !name.is_empty())
    else {
        return false;
    };

    writer
        .add_document(doc!(
            fields.path => path_string,
            fields.parent => parent_key(path_string),
            fields.name => name,
            fields.name_lower => normalize_case(name),
            fields.is_file => u64::from(!state.is_dir),
            fields.is_dir => u64::from(state.is_dir),
            fields.modified_time => state.modified_time,
            fields.size => state.size,
        ))
        .is_ok()
}

struct IndexedEntry {
    state: EntryState,
    seen: AtomicBool,
}

/// Writes scan results into the live index: unchanged entries are left alone, so a rescan
/// only touches what changed on disk, and searches keep working while it runs.
pub(super) struct IndexUpdater {
    writer: RwLock<IndexWriter>,
    reader: IndexReader,
    fields: GlobalSearchIndexFields,
    indexed_entries: HashMap<u64, IndexedEntry>,
    path_hasher: RandomState,
    last_commit: Mutex<Instant>,
    visited_count: AtomicU64,
    on_commit: Box<dyn Fn(&IndexReader) + Send + Sync>,
}

impl IndexUpdater {
    pub(super) fn new(
        writer: IndexWriter,
        reader: IndexReader,
        fields: GlobalSearchIndexFields,
        on_commit: Box<dyn Fn(&IndexReader) + Send + Sync>,
    ) -> Self {
        Self {
            writer: RwLock::new(writer),
            reader,
            fields,
            indexed_entries: HashMap::new(),
            path_hasher: RandomState::new(),
            last_commit: Mutex::new(Instant::now()),
            visited_count: AtomicU64::new(0),
            on_commit,
        }
    }

    /// Paths are kept as hashes to keep this small for large indexes.
    pub(super) fn load_indexed_entries(&mut self, searcher: &Searcher) -> Result<(), String> {
        for segment_reader in searcher.segment_readers() {
            let store_reader = segment_reader
                .get_store_reader(STORE_READER_CACHE_BLOCKS)
                .map_err(|error| error.to_string())?;

            for document_result in
                store_reader.iter::<TantivyDocument>(segment_reader.alive_bitset())
            {
                let document = document_result.map_err(|error| error.to_string())?;
                let Some(path) = document_path(&document, &self.fields) else {
                    continue;
                };
                self.indexed_entries.insert(
                    self.path_hasher.hash_one(&path),
                    IndexedEntry {
                        state: EntryState::from_document(&document, &self.fields),
                        seen: AtomicBool::new(false),
                    },
                );
            }
        }

        Ok(())
    }

    pub(super) fn visited_count(&self) -> u64 {
        self.visited_count.load(Ordering::Relaxed)
    }

    pub(super) fn record_entry(&self, entry: &DirEntry, path_string: &str) {
        let Ok(metadata) = entry.metadata() else {
            return;
        };
        let state = EntryState::from_metadata(&metadata);
        let indexed_entry = self
            .indexed_entries
            .get(&self.path_hasher.hash_one(path_string));

        if let Some(indexed_entry) = indexed_entry {
            indexed_entry.seen.store(true, Ordering::Relaxed);
        }

        let needs_write = indexed_entry.is_none_or(|indexed_entry| indexed_entry.state != state);

        if needs_write {
            let writer = self
                .writer
                .read()
                .unwrap_or_else(|poison| poison.into_inner());
            if indexed_entry.is_some() {
                writer.delete_term(path_term(&self.fields, path_string));
            }
            add_entry_document(&writer, &self.fields, path_string, state);
        }

        let visited_count = self.visited_count.fetch_add(1, Ordering::Relaxed) + 1;
        if visited_count.is_multiple_of(COMMIT_CHECK_EVERY_ENTRIES) {
            self.commit_if_due();
        }
    }

    fn commit_if_due(&self) {
        let is_due = self
            .last_commit
            .lock()
            .map(|last_commit| last_commit.elapsed() >= COMMIT_INTERVAL)
            .unwrap_or(false);

        if is_due {
            if let Err(error) = self.commit() {
                log::warn!("Failed to commit search index progress: {error}");
            }
        }
    }

    pub(super) fn commit(&self) -> Result<(), String> {
        {
            let mut writer = self
                .writer
                .write()
                .unwrap_or_else(|poison| poison.into_inner());
            writer.commit().map_err(|error| error.to_string())?;
        }
        if let Ok(mut last_commit) = self.last_commit.lock() {
            *last_commit = Instant::now();
        }
        self.reader.reload().map_err(|error| error.to_string())?;
        (self.on_commit)(&self.reader);
        Ok(())
    }

    /// Deletes indexed entries the scan did not see, except under roots that could not be
    /// read: those are kept until a scan reaches them again.
    pub(super) fn remove_unseen_entries(
        &self,
        searcher: &Searcher,
        keep_entry: impl Fn(&str) -> bool,
    ) -> Result<(), String> {
        let writer = self
            .writer
            .read()
            .unwrap_or_else(|poison| poison.into_inner());

        for segment_reader in searcher.segment_readers() {
            let store_reader = segment_reader
                .get_store_reader(STORE_READER_CACHE_BLOCKS)
                .map_err(|error| error.to_string())?;

            for document_result in
                store_reader.iter::<TantivyDocument>(segment_reader.alive_bitset())
            {
                let document = document_result.map_err(|error| error.to_string())?;
                let Some(path) = document_path(&document, &self.fields) else {
                    continue;
                };
                let was_seen = self
                    .indexed_entries
                    .get(&self.path_hasher.hash_one(&path))
                    .is_some_and(|indexed_entry| indexed_entry.seen.load(Ordering::Relaxed));

                if !was_seen && !keep_entry(&path) {
                    writer.delete_term(path_term(&self.fields, &path));
                }
            }
        }

        Ok(())
    }

    pub(super) fn finish(self) -> Result<(), String> {
        self.commit()?;
        let writer = self
            .writer
            .into_inner()
            .unwrap_or_else(|poison| poison.into_inner());
        writer
            .wait_merging_threads()
            .map_err(|error| error.to_string())
    }
}

/// A folder's modified time changes only when its own entries change, so `ChangedFolders`
/// misses edits deeper in a subfolder that kept its time, such as files merged into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum SyncReach {
    ChangedFolders,
    WholeTree,
}

pub(super) struct FolderSyncScope<'a> {
    pub(super) scan_root: &'a str,
    pub(super) remaining_depth: usize,
    pub(super) ignored_matcher: &'a IgnoredPathMatcher,
    pub(super) reach: SyncReach,
}

pub(super) fn is_path_indexed(
    searcher: &Searcher,
    fields: &GlobalSearchIndexFields,
    path: &str,
) -> Result<bool, String> {
    let query = TermQuery::new(path_term(fields, path), IndexRecordOption::Basic);
    searcher
        .search(&query, &Count)
        .map(|count| count > 0)
        .map_err(|error| error.to_string())
}

pub(super) fn sync_folder(
    writer: &IndexWriter,
    searcher: &Searcher,
    fields: &GlobalSearchIndexFields,
    folder: &str,
    scope: &FolderSyncScope<'_>,
) -> Result<u64, String> {
    if scope.remaining_depth == 0 {
        return Ok(0);
    }

    let mut indexed_children: HashMap<String, EntryState> = HashMap::new();
    let children_query = TermQuery::new(
        Term::from_field_text(fields.parent, folder_key(folder)),
        IndexRecordOption::Basic,
    );
    for address in searcher
        .search(&children_query, &DocSetCollector)
        .map_err(|error| error.to_string())?
    {
        let document: TantivyDocument = searcher.doc(address).map_err(|error| error.to_string())?;
        if let Some(path) = document_path(&document, fields) {
            indexed_children.insert(path, EntryState::from_document(&document, fields));
        }
    }

    let never_cancelled = AtomicBool::new(false);
    let mut listed_children: Vec<(String, EntryState)> = Vec::new();
    walk_indexable_entries(
        Path::new(folder),
        &WalkScope {
            scan_root: scope.scan_root,
            min_depth: 1,
            max_depth: 1,
            ignored_matcher: scope.ignored_matcher,
            cancel_flag: &never_cancelled,
        },
        |entry, path_string| {
            if let Ok(metadata) = entry.metadata() {
                listed_children.push((path_string, EntryState::from_metadata(&metadata)));
            }
        },
    );

    // The list is cut short, and the missing entries would be removed from the index.
    if crate::device_removal::is_being_removed(Path::new(folder)) {
        return Ok(0);
    }

    let mut written_count = 0;

    for (child_path, child_state) in &listed_children {
        let indexed_state = indexed_children.remove(child_path);
        let is_unchanged = indexed_state == Some(*child_state);

        if !is_unchanged {
            writer.delete_term(path_term(fields, child_path));
            add_entry_document(writer, fields, child_path, *child_state);
            written_count += 1;
        }

        if !child_state.is_dir
            || scope.remaining_depth <= 1
            || (is_unchanged && scope.reach == SyncReach::ChangedFolders)
        {
            continue;
        }

        let child_scope = FolderSyncScope {
            remaining_depth: scope.remaining_depth - 1,
            ..*scope
        };

        match indexed_state {
            Some(indexed_state) if indexed_state.is_dir => {
                written_count += sync_folder(writer, searcher, fields, child_path, &child_scope)?;
            }
            _ => {
                writer
                    .delete_query(Box::new(descendants_query(fields, child_path)))
                    .map_err(|error| error.to_string())?;
                written_count += index_new_folder(writer, fields, child_path, &child_scope);
            }
        }
    }

    for removed_path in indexed_children.keys() {
        writer.delete_term(path_term(fields, removed_path));
        writer
            .delete_query(Box::new(descendants_query(fields, removed_path)))
            .map_err(|error| error.to_string())?;
        written_count += 1;
    }

    Ok(written_count)
}

fn index_new_folder(
    writer: &IndexWriter,
    fields: &GlobalSearchIndexFields,
    folder: &str,
    scope: &FolderSyncScope<'_>,
) -> u64 {
    let never_cancelled = AtomicBool::new(false);
    let mut written_count = 0;

    walk_indexable_entries(
        Path::new(folder),
        &WalkScope {
            scan_root: scope.scan_root,
            min_depth: 1,
            max_depth: scope.remaining_depth,
            ignored_matcher: scope.ignored_matcher,
            cancel_flag: &never_cancelled,
        },
        |entry, path_string| {
            if let Ok(metadata) = entry.metadata() {
                if add_entry_document(
                    writer,
                    fields,
                    &path_string,
                    EntryState::from_metadata(&metadata),
                ) {
                    written_count += 1;
                }
            }
        },
    );

    written_count
}

pub(super) fn depth_below_root(scan_root: &str, path: &str) -> usize {
    path.get(folder_key(scan_root).len()..)
        .unwrap_or("")
        .split('/')
        .filter(|segment| !segment.is_empty())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parent_key_has_no_trailing_slash() {
        assert_eq!(parent_key("C:/Users"), "C:");
        assert_eq!(parent_key("C:/Users/me"), "C:/Users");
        assert_eq!(parent_key("/home"), "");
        assert_eq!(parent_key("/home/me"), "/home");
        assert_eq!(folder_key("C:/"), "C:");
        assert_eq!(folder_key("/"), "");
    }

    #[test]
    fn depth_is_counted_from_the_scan_root() {
        assert_eq!(depth_below_root("C:/", "C:/"), 0);
        assert_eq!(depth_below_root("C:/", "C:/Users"), 1);
        assert_eq!(depth_below_root("C:/", "C:/Users/me/Downloads"), 3);
        assert_eq!(depth_below_root("/", "/home/me"), 2);
        assert_eq!(
            depth_below_root("//wsl.localhost/Ubuntu/", "//wsl.localhost/Ubuntu/home"),
            1
        );
    }
}
