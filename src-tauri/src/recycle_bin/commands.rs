// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::{RestoreOutcome, RestoreReport};
use crate::delete_job::{spawn_delete_job, DeleteOutcome};
use crate::dir_reader::DirContents;
use tauri::AppHandle;

async fn run_blocking<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|error| format!("Recycle bin task failed: {error}"))?
}

#[tauri::command]
pub async fn read_recycle_bin() -> Result<DirContents, String> {
    run_blocking(super::contents).await
}

#[tauri::command]
pub async fn is_recycle_bin_empty() -> Result<bool, String> {
    run_blocking(super::is_empty).await
}

#[tauri::command]
pub async fn restore_recycle_bin_items(item_ids: Vec<String>) -> Result<RestoreReport, String> {
    run_blocking(move || {
        let report = super::restore(&item_ids)?;
        crate::global_search::queue_parent_folder_sync(
            report.restored.iter().map(|item| &item.restored_path),
        );
        Ok(report)
    })
    .await
}

#[tauri::command]
pub async fn restore_trashed_items(paths: Vec<String>) -> Result<RestoreOutcome, String> {
    run_blocking(move || {
        let result = super::restore_original_paths(&paths);
        crate::global_search::queue_parent_folder_sync(&paths);
        result
    })
    .await
}

/// Deletes the given items for good, or empties the bin when `item_ids` is missing.
#[tauri::command]
pub async fn start_recycle_bin_delete_job(
    app: AppHandle,
    item_ids: Option<Vec<String>>,
    job_id: String,
) -> Result<(), String> {
    spawn_delete_job(app, job_id, false, move |cancel, on_progress| {
        let mut outcome = DeleteOutcome::default();

        match super::delete(item_ids.as_deref(), cancel, on_progress) {
            Ok(report) => {
                outcome.deleted_paths = report.deleted_paths;
                outcome.cancelled = report.cancelled;
                outcome.failed_count = report.failed_count;
                outcome.last_error = report.last_error;
            }
            Err(error) => outcome.record_failure(error),
        }

        outcome
    })
}
