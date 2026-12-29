// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc::UnboundedSender;

use crate::file_operations::{path_resolution_from_entries, ConflictItem, PathResolution};
use crate::keep_awake::KeepAwake;
use crate::utils::normalize_path;

use super::compress::{create_archive_from_sources, unique_archive_destination};
use super::errors::ARCHIVE_JOB_CANCELLED;
use super::extract::{
    extract_archive, list_extract_conflicts, ExtractOptions, RootFolder, Selection,
};
use super::format::split_archive_name;
use super::session::{self, group_by_archive};

#[derive(Debug, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ArchiveJobRequest {
    ExtractHere {
        archive_path: String,
        destination_dir: String,
        password: Option<String>,
        encoding: Option<String>,
        per_path_resolutions: Option<Vec<PathResolution>>,
    },
    ExtractToNamedFolder {
        archive_path: String,
        password: Option<String>,
        encoding: Option<String>,
        per_path_resolutions: Option<Vec<PathResolution>>,
    },
    Compress {
        source_paths: Vec<String>,
        /// The format comes from its name.
        destination_path: String,
    },
    /// Files and folders picked inside of an archive that is shown as a folder.
    ExtractEntries {
        entry_paths: Vec<String>,
        destination_dir: String,
        per_path_resolutions: Option<Vec<PathResolution>>,
    },
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveJobProgressPayload {
    pub job_id: String,
    pub percent: u32,
    pub detail: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveJobFinishedPayload {
    pub job_id: String,
    pub success: bool,
    pub cancelled: bool,
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_path: Option<String>,
}

pub struct ProgressSink {
    cancel: Arc<AtomicBool>,
    tx: UnboundedSender<(u32, String)>,
}

impl ProgressSink {
    #[cfg(test)]
    pub fn for_test(
        cancel: Arc<AtomicBool>,
    ) -> (Self, tokio::sync::mpsc::UnboundedReceiver<(u32, String)>) {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        (Self { cancel, tx }, rx)
    }

    pub fn check_cancelled(&self) -> Result<(), String> {
        if self.cancel.load(Ordering::Relaxed) {
            Err(ARCHIVE_JOB_CANCELLED.to_string())
        } else {
            Ok(())
        }
    }

    pub fn report(&self, percent: u32, detail: String) {
        let _ = self.tx.send((percent, detail));
    }
}

static ARCHIVE_JOBS: LazyLock<Mutex<HashMap<String, Arc<AtomicBool>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) fn has_running_jobs() -> bool {
    ARCHIVE_JOBS
        .lock()
        .is_ok_and(|running_jobs| !running_jobs.is_empty())
}

static ARCHIVE_JOB_COUNTER: AtomicU64 = AtomicU64::new(0);

fn new_archive_job_id() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    let sequence = ARCHIVE_JOB_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("archive-{}-{}", millis, sequence)
}

fn named_folder_destination(archive: &Path) -> Result<PathBuf, String> {
    let parent = archive.parent().ok_or("Invalid archive path")?;
    let name = archive
        .file_name()
        .ok_or("Invalid archive name")?
        .to_string_lossy();
    Ok(parent.join(split_archive_name(&name).0))
}

fn password_or_remembered(archive: &Path, password: Option<String>) -> Option<Vec<u8>> {
    password
        .map(String::into_bytes)
        .or_else(|| session::password_for(archive))
}

/// Without `destination_dir` the archive goes to the folder named after it.
#[tauri::command]
pub async fn check_extract_conflicts(
    archive_path: String,
    destination_dir: Option<String>,
    password: Option<String>,
    encoding: Option<String>,
) -> Result<Vec<ConflictItem>, String> {
    tokio::task::spawn_blocking(move || {
        let archive = PathBuf::from(normalize_path(&archive_path));
        let (destination, root_folder) = match destination_dir {
            Some(path) => (PathBuf::from(normalize_path(&path)), RootFolder::Keep),
            None => (named_folder_destination(&archive)?, RootFolder::Strip),
        };
        let password = password_or_remembered(&archive, password);
        list_extract_conflicts(
            &archive,
            &destination,
            &ExtractOptions {
                password: password.as_deref(),
                encoding: encoding.as_deref(),
                root_folder,
                keeps_times: true,
                selection: None,
                conflict_resolutions: None,
                sink: None,
            },
        )
    })
    .await
    .map_err(|error| format!("Conflict check failed: {}", error))?
}

#[tauri::command]
pub async fn check_extract_entries_conflicts(
    entry_paths: Vec<String>,
    destination_dir: String,
) -> Result<Vec<ConflictItem>, String> {
    tokio::task::spawn_blocking(move || {
        let destination = PathBuf::from(normalize_path(&destination_dir));
        let mut conflicts = Vec::new();

        for (archive, selection) in group_by_archive(&entry_paths)? {
            let password = session::password_for(&archive);
            let encoding = session::browsing_encoding(&archive, password.as_deref())?;
            conflicts.extend(list_extract_conflicts(
                &archive,
                &destination,
                &selection_options(password.as_deref(), encoding.as_deref(), &selection),
            )?);
        }
        Ok(conflicts)
    })
    .await
    .map_err(|error| format!("Conflict check failed: {}", error))?
}

pub fn selection_options<'a>(
    password: Option<&'a [u8]>,
    encoding: Option<&'a str>,
    selection: &'a Selection,
) -> ExtractOptions<'a> {
    ExtractOptions {
        password,
        encoding,
        root_folder: RootFolder::Keep,
        keeps_times: true,
        selection: Some(selection),
        conflict_resolutions: None,
        sink: None,
    }
}

struct WholeArchive {
    archive: PathBuf,
    destination: PathBuf,
    root_folder: RootFolder,
    password: Option<String>,
    encoding: Option<String>,
    resolutions: Option<Vec<PathResolution>>,
}

fn extract_whole_archive(request: WholeArchive, sink: &ProgressSink) -> Result<(), String> {
    let conflict_resolutions = request.resolutions.map(path_resolution_from_entries);
    let password = password_or_remembered(&request.archive, request.password);

    extract_archive(
        &request.archive,
        &request.destination,
        ExtractOptions {
            password: password.as_deref(),
            encoding: request.encoding.as_deref(),
            root_folder: request.root_folder,
            keeps_times: true,
            selection: None,
            conflict_resolutions: conflict_resolutions.as_ref(),
            sink: Some(sink),
        },
    )?;
    if let Some(password) = password {
        session::remember_password(&request.archive, password);
    }
    Ok(())
}

fn run_archive_job_blocking(
    request: ArchiveJobRequest,
    sink: &ProgressSink,
) -> Result<Option<String>, String> {
    match request {
        ArchiveJobRequest::ExtractHere {
            archive_path,
            destination_dir,
            password,
            encoding,
            per_path_resolutions,
        } => {
            let destination = PathBuf::from(normalize_path(&destination_dir));
            let result = extract_whole_archive(
                WholeArchive {
                    archive: PathBuf::from(normalize_path(&archive_path)),
                    destination: destination.clone(),
                    root_folder: RootFolder::Keep,
                    password,
                    encoding,
                    resolutions: per_path_resolutions,
                },
                sink,
            );
            crate::global_search::queue_subtree_sync([&destination]);
            result.map(|()| Some(normalize_path(&destination.to_string_lossy())))
        }
        ArchiveJobRequest::ExtractToNamedFolder {
            archive_path,
            password,
            encoding,
            per_path_resolutions,
        } => {
            let archive = PathBuf::from(normalize_path(&archive_path));
            let destination = named_folder_destination(&archive)?;
            if destination.exists() && !destination.is_dir() {
                return Err(format!(
                    "Cannot create folder: {} already exists as a file",
                    destination.display()
                ));
            }
            let result = extract_whole_archive(
                WholeArchive {
                    archive,
                    destination: destination.clone(),
                    root_folder: RootFolder::Strip,
                    password,
                    encoding,
                    resolutions: per_path_resolutions,
                },
                sink,
            );
            crate::global_search::queue_parent_folder_sync([&destination]);
            crate::global_search::queue_subtree_sync([&destination]);
            result.map(|()| Some(normalize_path(&destination.to_string_lossy())))
        }
        ArchiveJobRequest::Compress {
            source_paths,
            destination_path,
        } => {
            let sources: Vec<PathBuf> = source_paths
                .into_iter()
                .map(|path| PathBuf::from(normalize_path(&path)))
                .collect();
            let destination = PathBuf::from(normalize_path(&destination_path));
            let destination = unique_archive_destination(&destination);
            let result = create_archive_from_sources(&sources, &destination, Some(sink));
            crate::global_search::queue_parent_folder_sync([&destination]);
            result?;
            Ok(Some(normalize_path(&destination.to_string_lossy())))
        }
        ArchiveJobRequest::ExtractEntries {
            entry_paths,
            destination_dir,
            per_path_resolutions,
        } => {
            let destination = PathBuf::from(normalize_path(&destination_dir));
            let conflict_resolutions = per_path_resolutions.map(path_resolution_from_entries);
            let result =
                group_by_archive(&entry_paths)?
                    .into_iter()
                    .try_for_each(|(archive, selection)| {
                        let password = session::password_for(&archive);
                        let encoding = session::browsing_encoding(&archive, password.as_deref())?;
                        extract_archive(
                            &archive,
                            &destination,
                            ExtractOptions {
                                conflict_resolutions: conflict_resolutions.as_ref(),
                                sink: Some(sink),
                                ..selection_options(
                                    password.as_deref(),
                                    encoding.as_deref(),
                                    &selection,
                                )
                            },
                        )
                    });
            crate::global_search::queue_subtree_sync([&destination]);
            result.map(|()| None)
        }
    }
}

/// Runs the work off the main thread, with progress events and a way to cancel it by its id.
pub async fn run_with_progress<T: Send + 'static>(
    app: &AppHandle,
    job_id: &str,
    work: impl FnOnce(&ProgressSink) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let cancel = Arc::new(AtomicBool::new(false));
    ARCHIVE_JOBS
        .lock()
        .map_err(|_| "Archive job registry lock failed".to_string())?
        .insert(job_id.to_string(), cancel.clone());

    let (progress_tx, mut progress_rx) = tokio::sync::mpsc::unbounded_channel::<(u32, String)>();
    let app_progress = app.clone();
    let job_id_progress = job_id.to_string();
    let emit_progress = tokio::spawn(async move {
        while let Some((percent, detail)) = progress_rx.recv().await {
            let payload = ArchiveJobProgressPayload {
                job_id: job_id_progress.clone(),
                percent,
                detail,
            };
            let _ = app_progress.emit("archive-job-progress", &payload);
        }
    });

    let result = tokio::task::spawn_blocking(move || {
        let _keep_awake = KeepAwake::hold();
        work(&ProgressSink {
            cancel,
            tx: progress_tx,
        })
    })
    .await
    .unwrap_or_else(|error| Err(format!("Archive task failed: {}", error)));

    let _ = emit_progress.await;
    if let Ok(mut guard) = ARCHIVE_JOBS.lock() {
        guard.remove(job_id);
    }
    result
}

#[tauri::command]
pub async fn start_archive_job(
    app: AppHandle,
    request: ArchiveJobRequest,
    job_id: Option<String>,
) -> Result<String, String> {
    let job_id = job_id.unwrap_or_else(new_archive_job_id);
    let started_job_id = job_id.clone();

    tokio::spawn(async move {
        let result = run_with_progress(&app, &job_id, move |sink| {
            run_archive_job_blocking(request, sink)
        })
        .await;
        let is_cancelled = matches!(&result, Err(message) if message == ARCHIVE_JOB_CANCELLED);
        let success = result.is_ok();
        let (result_path, error) = match result {
            Ok(result_path) => (result_path, None),
            Err(message) => (None, (!is_cancelled).then_some(message)),
        };

        let _ = app.emit(
            "archive-job-finished",
            &ArchiveJobFinishedPayload {
                job_id,
                success,
                cancelled: is_cancelled,
                error,
                result_path,
            },
        );
    });

    Ok(started_job_id)
}

#[tauri::command]
pub fn cancel_archive_job(job_id: String) -> bool {
    let Ok(guard) = ARCHIVE_JOBS.lock() else {
        return false;
    };
    if let Some(flag) = guard.get(&job_id) {
        flag.store(true, Ordering::Relaxed);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_folder_leaves_out_both_extensions() {
        for (archive, folder) in [
            ("/home/me/photos.tar.gz", "/home/me/photos"),
            ("/home/me/photos.v2.7z", "/home/me/photos.v2"),
            ("/home/me/notes.txt.xz", "/home/me/notes.txt"),
        ] {
            assert_eq!(
                named_folder_destination(Path::new(archive)).unwrap(),
                Path::new(folder)
            );
        }
    }
}
