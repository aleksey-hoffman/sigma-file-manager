// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use crate::file_operations::{
    copy_items_impl, move_items_impl, read_targets, run_rename, run_transfer, run_undo,
    FileOperationResult, ItemFailure, MoveReport, MovedPathPair, PathResolution, RenameOutcome,
    RenameRequest, RenameTargets, TransferProgress, TransferScan, TransferTracker,
    TransferredPaths, UndoHandle, UndoOutcome, UndoRecord,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use tauri::{AppHandle, Emitter};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyMoveJobRequest {
    pub kind: String,
    pub source_paths: Vec<String>,
    pub destination_path: String,
    pub conflict_resolution: Option<String>,
    pub per_path_resolutions: Option<Vec<PathResolution>>,
    pub job_id: String,
    /// Set after the user chose to copy although the files don't seem to fit.
    #[serde(default)]
    pub ignore_free_space: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyMoveJobProgressPayload {
    pub job_id: String,
    #[serde(flatten)]
    pub progress: TransferProgress,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MissingSpace {
    pub required_bytes: u64,
    pub available_bytes: u64,
    /// Nothing was written yet, so the same transfer can run again without the check.
    pub can_ignore: bool,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyMoveJobFinishedPayload {
    pub job_id: String,
    pub cancelled: bool,
    pub success: bool,
    pub error: Option<String>,
    pub copied_count: Option<u32>,
    pub failed_count: Option<u32>,
    pub skipped_count: Option<u32>,
    pub moved_paths: Vec<MovedPathPair>,
    pub retained_copies: u32,
    pub failures: Vec<ItemFailure>,
    pub missing_space: Option<MissingSpace>,
    pub undo: Option<UndoHandle>,
    /// Set when administrator rights could help with some of the failures.
    pub administrator_retry_id: Option<u32>,
}

static COPY_MOVE_JOBS: LazyLock<Mutex<HashMap<String, Arc<AtomicBool>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) fn failed_job(job_id: String) -> CopyMoveJobFinishedPayload {
    CopyMoveJobFinishedPayload {
        job_id,
        cancelled: false,
        success: false,
        error: None,
        copied_count: None,
        failed_count: None,
        skipped_count: None,
        moved_paths: Vec::new(),
        retained_copies: 0,
        failures: Vec::new(),
        missing_space: None,
        undo: None,
        administrator_retry_id: None,
    }
}

fn run_job(
    request: CopyMoveJobRequest,
    cancel: Arc<AtomicBool>,
    on_progress: impl Fn(TransferProgress) + Send,
) -> CopyMoveJobFinishedPayload {
    let is_move = match request.kind.as_str() {
        "copy" => false,
        "move" => true,
        _ => {
            return CopyMoveJobFinishedPayload {
                error: Some("Invalid operation kind".to_string()),
                ..failed_job(request.job_id)
            }
        }
    };
    let tracker = TransferTracker::new(cancel);
    let scan = TransferScan::new(
        &request.source_paths,
        &request.destination_path,
        is_move,
        request.conflict_resolution.as_deref(),
        request.per_path_resolutions.as_deref(),
        !request.ignore_free_space,
    );
    let mut report = MoveReport::default();
    let (result, cancelled): (FileOperationResult, bool) =
        run_transfer(&tracker, Some(&scan), on_progress, || {
            if is_move {
                move_items_impl(
                    request.source_paths,
                    request.destination_path,
                    request.conflict_resolution,
                    request.per_path_resolutions,
                    &mut report,
                    &tracker,
                )
            } else {
                copy_items_impl(
                    request.source_paths,
                    request.destination_path,
                    request.conflict_resolution,
                    request.per_path_resolutions,
                    &tracker,
                )
            }
        });
    let created_items = tracker.take_created_items();
    let has_written_nothing =
        tracker.finished_items() == 0 && result.moved_paths.is_empty() && created_items.is_empty();
    let retained_copies = report.retained_copies;
    let undo = if is_move {
        UndoRecord::of_move(report)
    } else {
        Some(UndoRecord::Remove(created_items))
    }
    .and_then(|record| record.keep_for(&tracker));

    CopyMoveJobFinishedPayload {
        job_id: request.job_id,
        cancelled,
        success: result.success,
        error: result.error,
        copied_count: result.copied_count,
        failed_count: result.failed_count,
        skipped_count: result.skipped_count,
        moved_paths: result.moved_paths,
        retained_copies,
        failures: tracker
            .failed_entries()
            .iter()
            .map(ItemFailure::from)
            .collect(),
        missing_space: tracker.not_enough_space().map(|missing| MissingSpace {
            required_bytes: missing.required_bytes,
            available_bytes: missing.available_bytes,
            can_ignore: has_written_nothing,
        }),
        undo,
        administrator_retry_id: crate::elevated_transfer::offer(&tracker, is_move),
    }
}

fn register_job(job_id: &str) -> Result<Arc<AtomicBool>, String> {
    let cancel = Arc::new(AtomicBool::new(false));
    COPY_MOVE_JOBS
        .lock()
        .map_err(|_| "Copy/move job registry lock failed".to_string())?
        .insert(job_id.to_owned(), cancel.clone());
    Ok(cancel)
}

fn unregister_job(job_id: &str) {
    if let Ok(mut guard) = COPY_MOVE_JOBS.lock() {
        guard.remove(job_id);
    }
}

fn progress_emitter(app: AppHandle, job_id: String) -> impl Fn(TransferProgress) + Send {
    move |progress| {
        let payload = CopyMoveJobProgressPayload {
            job_id: job_id.clone(),
            progress,
        };
        let _ = app.emit("copy-move-job-progress", &payload);
    }
}

/// Returns the name of the first item, which can differ from the end of its path.
#[tauri::command]
pub async fn start_copy_move_job(
    app: AppHandle,
    request: CopyMoveJobRequest,
) -> Result<Option<String>, String> {
    let Some(first_source_path) = request.source_paths.first() else {
        return Err("No source paths".to_string());
    };
    let first_name = crate::recycle_bin::transfer_name(Path::new(first_source_path));

    let cancel = register_job(&request.job_id)?;
    let app_done = app.clone();
    let job_id_done = request.job_id.clone();
    let search_index_update = TransferredPaths::new(
        &request.source_paths,
        &request.destination_path,
        request.kind == "move",
    );

    tokio::spawn(async move {
        let work_result = tokio::task::spawn_blocking(move || {
            let job_id = request.job_id.clone();
            run_job(request, cancel, progress_emitter(app, job_id))
        })
        .await;

        search_index_update.queue_search_index_update();

        let finished = work_result.unwrap_or_else(|join_error| CopyMoveJobFinishedPayload {
            error: Some(format!("Copy/move task failed: {join_error}")),
            ..failed_job(job_id_done.clone())
        });

        let _ = app_done.emit("copy-move-job-finished", &finished);

        unregister_job(&job_id_done);
    });

    Ok(first_name)
}

/// Reports progress and can be cancelled the same way as a copy or a move with this job id.
async fn run_tracked<T: Send + 'static>(
    app: AppHandle,
    job_id: String,
    work: impl FnOnce(&TransferTracker) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let cancel = register_job(&job_id)?;
    let on_progress = progress_emitter(app, job_id.clone());
    let result = tokio::task::spawn_blocking(move || {
        let tracker = TransferTracker::new(cancel);
        run_transfer(&tracker, None, on_progress, || work(&tracker))
    })
    .await;
    unregister_job(&job_id);
    result.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn undo_file_operation(
    app: AppHandle,
    record_id: u32,
    job_id: String,
) -> Result<UndoOutcome, String> {
    run_tracked(app, job_id, move |tracker| run_undo(record_id, tracker)).await
}

#[tauri::command]
pub async fn read_rename_targets(paths: Vec<String>) -> Result<RenameTargets, String> {
    tokio::task::spawn_blocking(move || read_targets(&paths))
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn rename_items(
    app: AppHandle,
    items: Vec<RenameRequest>,
    job_id: String,
) -> Result<RenameOutcome, String> {
    run_tracked(app, job_id, move |tracker| run_rename(items, tracker)).await
}

/// Reports progress and can be cancelled the same way as a copy or a move with this job id.
#[tauri::command]
pub async fn retry_as_administrator(
    app: AppHandle,
    retry_id: u32,
    job_id: String,
) -> Result<CopyMoveJobFinishedPayload, String> {
    let cancel = register_job(&job_id)?;
    let on_progress = progress_emitter(app, job_id.clone());
    let finished =
        crate::elevated_transfer::retry(retry_id, job_id.clone(), cancel, on_progress).await;
    unregister_job(&job_id);
    Ok(finished)
}

#[tauri::command]
pub fn cancel_copy_move_job(job_id: String) -> bool {
    let Ok(guard) = COPY_MOVE_JOBS.lock() else {
        return false;
    };
    if let Some(flag) = guard.get(&job_id) {
        flag.store(true, Ordering::Relaxed);
        true
    } else {
        false
    }
}
