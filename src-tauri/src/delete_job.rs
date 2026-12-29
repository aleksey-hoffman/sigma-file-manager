// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use crate::file_operations::{summarize_failures, ItemFailure, UndoRecord};
use crate::keep_awake::KeepAwake;
use crate::permanent_delete::delete_permanently;
use crate::recycle_bin::{move_to_trash, BinLookup};
use crate::utils::{minimize_delete_paths, path_entry_exists};
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc::UnboundedSender;

const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);
const FIRST_TRASH_BATCH_SIZE: usize = 4;
// Only Windows is slow to start a trash operation. Elsewhere a batch would just delay a cancel.
const MAX_TRASH_BATCH_SIZE: usize = if cfg!(windows) { 50 } else { 1 };

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteJobProgressPayload {
    pub job_id: String,
    pub percent: u32,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processed_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<u64>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteJobFinishedPayload {
    pub job_id: String,
    pub success: bool,
    pub cancelled: bool,
    pub use_trash: bool,
    pub error: Option<String>,
    pub deleted_paths: Vec<String>,
    pub failed_count: u32,
    pub failures: Vec<ItemFailure>,
    pub undo_id: Option<u32>,
}

static DELETE_JOBS: LazyLock<Mutex<HashMap<String, Arc<AtomicBool>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) fn has_running_jobs() -> bool {
    DELETE_JOBS
        .lock()
        .is_ok_and(|running_jobs| !running_jobs.is_empty())
}

struct DeleteProgress {
    percent: u32,
    detail: String,
    processed_count: u64,
    total_count: u64,
}

/// Each update redraws the status center, so a job that deletes thousands of files a second
/// reports only some of them. The last update always goes through.
struct ProgressReporter {
    sender: UnboundedSender<DeleteProgress>,
    last_sent: Mutex<Option<Instant>>,
}

impl ProgressReporter {
    fn new(sender: UnboundedSender<DeleteProgress>) -> Self {
        Self {
            sender,
            last_sent: Mutex::new(None),
        }
    }

    fn report(&self, processed_count: u64, total_count: u64, path: &Path) {
        let is_last = processed_count >= total_count;

        {
            let Ok(mut last_sent) = self.last_sent.lock() else {
                return;
            };

            if !is_last && last_sent.is_some_and(|sent| sent.elapsed() < PROGRESS_INTERVAL) {
                return;
            }

            *last_sent = Some(Instant::now());
        }

        let detail = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());

        let _ = self.sender.send(DeleteProgress {
            percent: (processed_count * 100 / total_count.max(1)) as u32,
            detail,
            processed_count,
            total_count,
        });
    }
}

#[derive(Default)]
pub struct DeleteOutcome {
    pub deleted_paths: Vec<String>,
    pub cancelled: bool,
    pub failures: Vec<ItemFailure>,
    partly_deleted_paths: Vec<String>,
}

impl DeleteOutcome {
    fn sync_search_index(&self) {
        crate::global_search::queue_parent_folder_sync(&self.deleted_paths);
        crate::global_search::queue_subtree_sync(&self.partly_deleted_paths);
    }

    pub fn record_failure(&mut self, path: &Path, error: String) {
        self.failures.push(ItemFailure::new(path, &error));
    }

    pub fn error(&self) -> Option<String> {
        summarize_failures(
            self.failures.len() as u32,
            self.failures.last().map(ItemFailure::message),
        )
    }
}

pub fn delete_paths(
    paths: Vec<String>,
    use_trash: bool,
    cancel: &AtomicBool,
    on_progress: &(dyn Fn(u64, u64, &Path) + Sync),
) -> DeleteOutcome {
    let mut outcome = DeleteOutcome::default();

    if cancel.load(Ordering::Relaxed) {
        outcome.cancelled = true;
        return outcome;
    }

    let mut bins = BinLookup::default();
    let mut existing_paths = Vec::new();

    for path in minimize_delete_paths(paths) {
        if !path_entry_exists(Path::new(&path)) {
            outcome.record_failure(Path::new(&path), "Path does not exist".to_string());
        } else if use_trash && !bins.is_available(&path) {
            outcome.record_failure(
                Path::new(&path),
                "Recycle Bin is not available for this location".to_string(),
            );
        } else {
            existing_paths.push(path);
        }
    }

    if use_trash {
        trash_paths(&existing_paths, cancel, on_progress, &mut outcome);
        return outcome;
    }

    let targets: Vec<&Path> = existing_paths.iter().map(Path::new).collect();
    let results = delete_permanently(&targets, cancel, on_progress);

    for (path, result) in existing_paths.iter().zip(results) {
        match result {
            Ok(true) => outcome.deleted_paths.push(path.clone()),
            Ok(false) => {
                outcome.cancelled = true;
                outcome.partly_deleted_paths.push(path.clone());
            }
            Err(failures) => {
                outcome.failures.extend(failures);
                outcome.partly_deleted_paths.push(path.clone());
            }
        }
    }

    outcome
}

/// Cancel takes effect between batches, so a batch should not take longer than a moment.
fn next_trash_batch_size(size: usize, elapsed: Duration) -> usize {
    if elapsed > Duration::from_secs(1) {
        (size / 2).max(1)
    } else if elapsed < Duration::from_millis(500) {
        (size * 2).min(MAX_TRASH_BATCH_SIZE)
    } else {
        size
    }
}

fn trash_paths(
    paths: &[String],
    cancel: &AtomicBool,
    on_progress: &(dyn Fn(u64, u64, &Path) + Sync),
    outcome: &mut DeleteOutcome,
) {
    let mut processed_count = 0;
    let mut batch_size = FIRST_TRASH_BATCH_SIZE.min(MAX_TRASH_BATCH_SIZE);

    while processed_count < paths.len() {
        if cancel.load(Ordering::Relaxed) {
            outcome.cancelled = true;
            return;
        }

        let batch_end = (processed_count + batch_size).min(paths.len());
        let batch = &paths[processed_count..batch_end];
        let targets: Vec<&Path> = batch.iter().map(Path::new).collect();
        on_progress(processed_count as u64, paths.len() as u64, targets[0]);
        let started = Instant::now();

        for (path, result) in batch.iter().zip(move_to_trash(&targets, cancel)) {
            match result {
                Ok(true) => outcome.deleted_paths.push(path.clone()),
                Ok(false) => outcome.cancelled = true,
                Err(error) => outcome.record_failure(Path::new(path), error),
            }
        }

        batch_size = next_trash_batch_size(batch_size, started.elapsed());
        processed_count = batch_end;
        on_progress(
            processed_count as u64,
            paths.len() as u64,
            targets[targets.len() - 1],
        );
    }
}

#[tauri::command]
pub async fn recycle_bin_unavailable_paths(paths: Vec<String>) -> Result<Vec<String>, String> {
    tokio::task::spawn_blocking(move || crate::recycle_bin::unavailable_paths(paths))
        .await
        .map_err(|error| format!("Recycle Bin check failed: {}", error))
}

#[tauri::command]
pub async fn start_delete_job(
    app: AppHandle,
    paths: Vec<String>,
    use_trash: bool,
    job_id: String,
) -> Result<(), String> {
    if paths.iter().all(|path| path.trim().is_empty()) {
        return Err("No paths to delete".to_string());
    }

    spawn_delete_job(app, job_id, use_trash, move |cancel, on_progress| {
        delete_paths(paths, use_trash, cancel, on_progress)
    })
}

pub(crate) fn spawn_delete_job(
    app: AppHandle,
    job_id: String,
    use_trash: bool,
    run: impl FnOnce(&AtomicBool, &(dyn Fn(u64, u64, &Path) + Sync)) -> DeleteOutcome + Send + 'static,
) -> Result<(), String> {
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut guard = DELETE_JOBS
            .lock()
            .map_err(|_| "Delete job registry lock failed".to_string())?;
        if guard.contains_key(&job_id) {
            return Err("Delete job already running".into());
        }
        guard.insert(job_id.clone(), cancel.clone());
    }

    let (progress_tx, mut progress_rx) = tokio::sync::mpsc::unbounded_channel::<DeleteProgress>();

    let app_progress = app.clone();
    let job_id_progress = job_id.clone();
    let emit_progress = tokio::spawn(async move {
        while let Some(progress) = progress_rx.recv().await {
            let payload = DeleteJobProgressPayload {
                job_id: job_id_progress.clone(),
                percent: progress.percent,
                detail: progress.detail,
                processed_count: Some(progress.processed_count),
                total_count: Some(progress.total_count),
            };
            let _ = app_progress.emit("delete-job-progress", &payload);
        }
    });

    let app_done = app.clone();
    let job_id_done = job_id.clone();
    tokio::spawn(async move {
        let started = SystemTime::now();
        let work_result = tokio::task::spawn_blocking(move || {
            let _keep_awake = KeepAwake::hold();
            let reporter = ProgressReporter::new(progress_tx);
            run(&cancel, &|processed, total, path| {
                reporter.report(processed, total, path);
            })
        })
        .await;

        let _ = emit_progress.await;

        if let Ok(outcome) = &work_result {
            outcome.sync_search_index();
        }

        let finished = match work_result {
            Ok(outcome) => DeleteJobFinishedPayload {
                job_id: job_id_done.clone(),
                success: !outcome.cancelled && outcome.failures.is_empty(),
                cancelled: outcome.cancelled,
                use_trash,
                error: if outcome.cancelled {
                    None
                } else {
                    outcome.error()
                },
                undo_id: use_trash
                    .then(|| UndoRecord::of_trashed(outcome.deleted_paths.clone(), started))
                    .and_then(UndoRecord::keep),
                deleted_paths: outcome.deleted_paths,
                failed_count: outcome.failures.len() as u32,
                failures: outcome.failures,
            },
            Err(join_error) => DeleteJobFinishedPayload {
                job_id: job_id_done.clone(),
                success: false,
                cancelled: false,
                use_trash,
                error: Some(format!("Delete task failed: {}", join_error)),
                deleted_paths: Vec::new(),
                failed_count: 0,
                failures: Vec::new(),
                undo_id: None,
            },
        };

        let _ = app_done.emit("delete-job-finished", &finished);

        if let Ok(mut guard) = DELETE_JOBS.lock() {
            guard.remove(&job_id_done);
        }
    });

    Ok(())
}

#[tauri::command]
pub fn cancel_delete_job(job_id: String) -> bool {
    let Ok(guard) = DELETE_JOBS.lock() else {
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
    use super::{delete_paths, ProgressReporter};
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::AtomicBool;
    use tokio::sync::mpsc::unbounded_channel;

    #[test]
    fn cancelled_before_preparation_preserves_the_whole_selection() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("notes");
        fs::write(&file, b"keep").unwrap();
        let result = delete_paths(
            vec![
                file.to_string_lossy().into_owned(),
                temp.path().to_string_lossy().into_owned(),
            ],
            false,
            &AtomicBool::new(true),
            &|_, _, _| {},
        );
        assert!(result.cancelled);
        assert!(result.deleted_paths.is_empty());
        assert_eq!(fs::read(file).unwrap(), b"keep");
    }

    #[test]
    fn permanent_delete_removes_a_local_file() {
        let temp = tempfile::tempdir().unwrap();
        let file_path = temp.path().join("notes.txt");
        fs::write(&file_path, b"data").unwrap();

        let outcome = delete_paths(
            vec![file_path.to_string_lossy().to_string()],
            false,
            &AtomicBool::new(false),
            &|_, _, _| {},
        );

        assert!(!outcome.cancelled);
        assert_eq!(outcome.failures, []);
        assert!(!file_path.exists());
    }

    fn delete_file_permanently(path: &Path) -> super::DeleteOutcome {
        delete_paths(
            vec![path.to_string_lossy().to_string()],
            false,
            &AtomicBool::new(false),
            &|_, _, _| {},
        )
    }

    #[test]
    fn permanent_delete_removes_a_broken_link() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("target");
        let link = temp.path().join("link");
        fs::create_dir(&target).unwrap();
        crate::permanent_delete::tests::link_folder(&target, &link);
        fs::remove_dir(&target).unwrap();

        let outcome = delete_file_permanently(&link);

        assert_eq!(outcome.error(), None);
        assert!(!crate::utils::path_entry_exists(&link));
    }

    #[cfg(unix)]
    #[test]
    fn permanent_delete_keeps_backslash_in_unix_file_name() {
        let temp = tempfile::tempdir().unwrap();
        let backslash_file = temp.path().join("back\\slash.txt");
        let nested_folder = temp.path().join("back");
        let nested_file = nested_folder.join("slash.txt");
        fs::write(&backslash_file, b"target").unwrap();
        fs::create_dir_all(&nested_folder).unwrap();
        fs::write(&nested_file, b"keep").unwrap();

        let outcome = delete_file_permanently(&backslash_file);

        assert_eq!(outcome.error(), None);
        assert!(!backslash_file.exists());
        assert_eq!(fs::read(&nested_file).unwrap(), b"keep");
    }

    #[test]
    fn trash_batches_shrink_when_they_are_slow() {
        use super::{next_trash_batch_size, MAX_TRASH_BATCH_SIZE};
        use std::time::Duration;

        assert_eq!(next_trash_batch_size(4, Duration::from_secs(5)), 2);
        assert_eq!(next_trash_batch_size(1, Duration::from_secs(5)), 1);
        assert_eq!(
            next_trash_batch_size(MAX_TRASH_BATCH_SIZE, Duration::ZERO),
            MAX_TRASH_BATCH_SIZE
        );
    }

    #[test]
    fn trash_of_a_missing_unc_path_leaves_nothing_deleted() {
        let unc_path = r"\\server\share\file.txt".to_string();

        let outcome = delete_paths(vec![unc_path], true, &AtomicBool::new(false), &|_, _, _| {});

        assert!(!outcome.cancelled);
        assert!(outcome.deleted_paths.is_empty());
        assert_eq!(outcome.failures.len(), 1);
        assert!(outcome.failures[0].reason.contains("does not exist"));
    }

    #[test]
    fn progress_is_limited_but_the_last_update_is_sent() {
        let (sender, mut receiver) = unbounded_channel();
        let reporter = ProgressReporter::new(sender);

        for processed_count in 1..=1000 {
            reporter.report(processed_count, 1000, Path::new("folder/file.txt"));
        }

        let mut updates = Vec::new();
        while let Ok(progress) = receiver.try_recv() {
            updates.push((progress.processed_count, progress.percent));
        }

        assert!(updates.len() < 100, "{} updates", updates.len());
        assert_eq!(updates.last(), Some(&(1000, 100)));
    }
}
