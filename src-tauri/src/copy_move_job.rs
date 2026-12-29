// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use crate::file_operations::{
    copy_items_impl, find_new_conflicts, has_lost_drive, move_items_impl, read_targets, run_rename,
    run_transfer, run_undo, ConflictItem, FileOperationResult, ItemFailure, Journal, MoveReport,
    MovedPathPair, PathResolution, RenameOutcome, RenameRequest, RenameTargets, Resume,
    SavedTransfer, TransferControl, TransferProgress, TransferScan, TransferTracker,
    TransferredPaths, UndoHandle, UndoOutcome, UndoRecord,
};
use crate::transfer_queue::{self, JobInfo, NewJob, ADMINISTRATOR_RETRY, RENAME, UNDO};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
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
    /// Set when the job asked something and starts again with the answer.
    #[serde(default)]
    pub is_answered: bool,
    /// Goes on with the interrupted transfer that has this id.
    #[serde(default)]
    pub resume_id: Option<String>,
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
    /// What came up while the job waited for its turn. Nothing was written yet.
    pub new_conflicts: Vec<ConflictItem>,
    /// A drive is gone. The transfer can go on when it is back.
    pub is_interrupted: bool,
    pub undo: Option<UndoHandle>,
    /// Set when administrator rights could help with some of the failures.
    pub administrator_retry_id: Option<u32>,
}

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
        new_conflicts: Vec::new(),
        is_interrupted: false,
        undo: None,
        administrator_retry_id: None,
    }
}

/// The journal of a job, with what it says when an earlier run was interrupted.
struct JobJournal {
    journal: Journal,
    saved: Option<SavedTransfer>,
}

impl JobJournal {
    /// A job without a journal still runs, it only can't go on after a crash.
    fn create(app: &AppHandle, request: &CopyMoveJobRequest) -> Option<Self> {
        let journal = crate::interrupted_transfers::folder(app)
            .and_then(|folder| Journal::create(&folder, request).map_err(|error| error.to_string()))
            .inspect_err(|error| log::warn!("Transfers can't be resumed: {error}"))
            .ok()?;
        Some(Self {
            journal,
            saved: None,
        })
    }

    fn take(app: &AppHandle, id: &str) -> Result<Self, String> {
        let folder = crate::interrupted_transfers::folder(app)?;
        let (journal, saved) = Journal::take(&folder, id).map_err(|error| match error.kind() {
            std::io::ErrorKind::WouldBlock => "in-use".to_string(),
            std::io::ErrorKind::NotFound => "gone".to_string(),
            _ => error.to_string(),
        })?;
        Ok(Self {
            journal,
            saved: Some(saved),
        })
    }
}

fn run_job(
    mut request: CopyMoveJobRequest,
    control: TransferControl,
    journal: Option<JobJournal>,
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
    let (journal, saved) = journal.map_or((None, None), |job| (Some(job.journal), job.saved));
    let resume = saved.filter(SavedTransfer::has_started).map(Resume::new);
    let is_resumed = resume.is_some();
    // Nobody was asked about names that were taken after the transfer began.
    if is_resumed && request.per_path_resolutions.is_none() {
        request
            .conflict_resolution
            .get_or_insert_with(|| "auto-rename".to_string());
    }
    let is_saved = request.resume_id.is_some();
    let request_paths = request.clone();
    let tracker = TransferTracker::new(control).with_journal(journal, resume);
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
    let missing_space = tracker.not_enough_space().map(|missing| MissingSpace {
        required_bytes: missing.required_bytes,
        available_bytes: missing.available_bytes,
        can_ignore: has_written_nothing || is_saved,
    });
    let is_interrupted = !result.success
        && !cancelled
        && missing_space.is_none()
        && (tracker.has_lost_drive() || has_lost_drive(&request_paths));
    let failures = tracker
        .failed_entries()
        .iter()
        .map(ItemFailure::from)
        .collect();
    // An interrupted transfer tries its failed items again when it goes on.
    let administrator_retry_id = (!is_interrupted)
        .then(|| crate::elevated_transfer::offer(&tracker, is_move))
        .flatten();
    tracker.close_journal(is_interrupted || is_saved && missing_space.is_some());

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
        failures,
        missing_space,
        new_conflicts: Vec::new(),
        is_interrupted,
        undo,
        administrator_retry_id,
    }
}

/// Waits until the drives are free. Returns the job when it is over before it began.
async fn wait_for_turn(
    app: &AppHandle,
    request: &CopyMoveJobRequest,
    control: &TransferControl,
    has_started_before: bool,
) -> Option<CopyMoveJobFinishedPayload> {
    let sources = request.source_paths.clone();
    let destination = request.destination_path.clone();
    let is_move = request.kind == "move";
    let (drives, is_quick) = tokio::task::spawn_blocking(move || {
        let drives = transfer_queue::drives_of(&sources, &destination);
        // Looking through a folder takes time, and most jobs don't have to wait anyway.
        let is_quick = transfer_queue::is_busy(&drives)
            && transfer_queue::is_quick(&sources, &destination, is_move);
        (drives, is_quick)
    })
    .await
    .unwrap_or_default();

    let turn = transfer_queue::line_up(app, &request.job_id, drives, is_quick)?;
    let _ = turn.await;

    if control.is_cancelled() {
        return Some(CopyMoveJobFinishedPayload {
            cancelled: true,
            ..failed_job(request.job_id.clone())
        });
    }
    // Both names are kept then, so there is nothing to ask.
    if has_started_before || request.conflict_resolution.as_deref() == Some("auto-rename") {
        return None;
    }

    let sources = request.source_paths.clone();
    let destination = request.destination_path.clone();
    let answers = request.per_path_resolutions.clone();
    let new_conflicts = tokio::task::spawn_blocking(move || {
        find_new_conflicts(&sources, &destination, answers.as_deref())
    })
    .await
    .unwrap_or_default();

    (!new_conflicts.is_empty()).then(|| CopyMoveJobFinishedPayload {
        new_conflicts,
        ..failed_job(request.job_id.clone())
    })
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

    let app_done = app.clone();
    let job_id_done = request.job_id.clone();
    let search_index_update = TransferredPaths::new(
        &request.source_paths,
        &request.destination_path,
        request.kind == "move",
    );

    let mut journal = match request.resume_id.clone() {
        Some(id) => {
            let app = app.clone();
            tokio::task::spawn_blocking(move || JobJournal::take(&app, &id))
                .await
                .map_err(|error| error.to_string())?
                .map(Some)?
        }
        None => JobJournal::create(&app, &request),
    };
    let has_started_before = journal
        .as_ref()
        .and_then(|job| job.saved.as_ref())
        .is_some_and(SavedTransfer::has_started);

    let control = TransferControl::default();
    transfer_queue::add_job(NewJob {
        id: request.job_id.clone(),
        control: control.clone(),
        info: JobInfo {
            kind: request.kind.clone(),
            source_paths: request.source_paths.clone(),
            destination_path: request.destination_path.clone(),
        },
        goes_first: request.is_answered,
    });

    tokio::spawn(async move {
        let finished = match wait_for_turn(&app, &request, &control, has_started_before).await {
            Some(finished) => {
                // A transfer that was interrupted waits for the answer on the disk.
                let is_kept = request.resume_id.is_some() && !finished.cancelled;
                if let Some(job) = journal.take().filter(|_| !is_kept) {
                    if let Some(saved) = job.saved.filter(SavedTransfer::has_started) {
                        let _ = tokio::task::spawn_blocking(|| Resume::new(saved).discard()).await;
                    }
                    job.journal.delete();
                }
                finished
            }
            None => {
                let work_result = tokio::task::spawn_blocking(move || {
                    let job_id = request.job_id.clone();
                    run_job(request, control, journal, progress_emitter(app, job_id))
                })
                .await;

                search_index_update.queue_search_index_update();

                work_result.unwrap_or_else(|join_error| CopyMoveJobFinishedPayload {
                    error: Some(format!("Copy/move task failed: {join_error}")),
                    ..failed_job(job_id_done.clone())
                })
            }
        };

        transfer_queue::remove_job(&app_done, &job_id_done);
        let _ = app_done.emit("copy-move-job-finished", &finished);
    });

    Ok(first_name)
}

/// The user waits for these jobs, so they don't wait for a drive.
fn add_immediate_job(app: &AppHandle, job_id: &str, kind: &str) -> TransferControl {
    let control = TransferControl::default();
    transfer_queue::add_job(NewJob {
        id: job_id.to_owned(),
        control: control.clone(),
        info: JobInfo {
            kind: kind.to_string(),
            source_paths: Vec::new(),
            destination_path: String::new(),
        },
        goes_first: false,
    });
    transfer_queue::line_up(app, job_id, BTreeSet::new(), true);
    control
}

/// Reports progress and can be cancelled the same way as a copy or a move with this job id.
async fn run_tracked<T: Send + 'static>(
    app: AppHandle,
    job_id: String,
    kind: &str,
    work: impl FnOnce(&TransferTracker) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let control = add_immediate_job(&app, &job_id, kind);
    let on_progress = progress_emitter(app.clone(), job_id.clone());
    let result = tokio::task::spawn_blocking(move || {
        let tracker = TransferTracker::new(control);
        run_transfer(&tracker, None, on_progress, || work(&tracker))
    })
    .await;
    transfer_queue::remove_job(&app, &job_id);
    result.map_err(|error| error.to_string())?
}

#[tauri::command]
pub async fn undo_file_operation(
    app: AppHandle,
    record_id: u32,
    job_id: String,
) -> Result<UndoOutcome, String> {
    run_tracked(app, job_id, UNDO, move |tracker| {
        run_undo(record_id, tracker)
    })
    .await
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
    run_tracked(app, job_id, RENAME, move |tracker| {
        run_rename(items, tracker)
    })
    .await
}

/// Reports progress and can be cancelled the same way as a copy or a move with this job id.
#[tauri::command]
pub async fn retry_as_administrator(
    app: AppHandle,
    retry_id: u32,
    job_id: String,
) -> Result<CopyMoveJobFinishedPayload, String> {
    let cancel = add_immediate_job(&app, &job_id, ADMINISTRATOR_RETRY).cancel;
    let on_progress = progress_emitter(app.clone(), job_id.clone());
    let finished =
        crate::elevated_transfer::retry(retry_id, job_id.clone(), cancel, on_progress).await;
    transfer_queue::remove_job(&app, &job_id);
    Ok(finished)
}

#[tauri::command]
pub fn cancel_copy_move_job(app: AppHandle, job_id: String) -> bool {
    transfer_queue::cancel_job(&app, &job_id)
}
