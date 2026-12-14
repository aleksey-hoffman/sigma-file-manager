// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::elevation;
use super::platform;
use super::processes;
use super::types::{LockScanResult, ProcessActionOutcome, ProcessRef};

#[tauri::command]
pub async fn find_locking_processes(paths: Vec<String>) -> Result<LockScanResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let scan = platform::scan(&paths);
        processes::build_scan_result(scan)
    })
    .await
    .map_err(|error| format!("Failed to look for processes: {error}"))
}

#[tauri::command]
pub async fn end_locking_processes(
    processes: Vec<ProcessRef>,
    elevated: bool,
) -> Result<Vec<ProcessActionOutcome>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if elevated {
            elevation::end_processes_elevated(&processes)
        } else {
            processes
                .into_iter()
                .map(processes::end_process)
                .collect()
        }
    })
    .await
    .map_err(|error| format!("Failed to end processes: {error}"))
}

#[cfg(windows)]
fn close_handles(process: ProcessRef, paths: &[String]) -> ProcessActionOutcome {
    use super::processes::{verify_process, VerifiedProcess};
    use super::types::ActionStatus;

    match verify_process(process) {
        VerifiedProcess::Exited => return ProcessActionOutcome::new(process.pid, ActionStatus::Exited),
        VerifiedProcess::Protected => {
            return ProcessActionOutcome::new(process.pid, ActionStatus::Protected)
        }
        VerifiedProcess::Running { .. } => {}
    }

    match platform::close_matching_handles(process.pid, paths) {
        Ok(0) => ProcessActionOutcome::new(process.pid, ActionStatus::NothingToClose),
        Ok(_) => ProcessActionOutcome::new(process.pid, ActionStatus::Done),
        Err(platform::CloseHandlesError::AccessDenied) => {
            ProcessActionOutcome::new(process.pid, ActionStatus::NeedsElevation)
        }
        Err(platform::CloseHandlesError::Failed(message)) => {
            ProcessActionOutcome::failed(process.pid, message)
        }
    }
}

#[cfg(not(windows))]
fn close_handles(process: ProcessRef, _paths: &[String]) -> ProcessActionOutcome {
    ProcessActionOutcome::failed(
        process.pid,
        "Closing file handles is not supported on this system",
    )
}

#[tauri::command]
pub async fn close_locking_handles(
    process: ProcessRef,
    paths: Vec<String>,
) -> Result<ProcessActionOutcome, String> {
    tauri::async_runtime::spawn_blocking(move || close_handles(process, &paths))
        .await
        .map_err(|error| format!("Failed to close file handles: {error}"))
}
