// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! "Retry as administrator" for a copy or a move. The app itself never gets more rights: it
//! starts a copy of itself through the User Account Control prompt, which does the listed items,
//! reports back and exits.
//!
//! The list goes through a pipe that only this user, administrators and the system can open. Its
//! SHA-256 is on the command line, which nobody can change once the prompt is accepted, so a
//! program that gets hold of the pipe can't make the helper do something else. The app talks
//! only to the process that it started. See `guarded_path` for what happens to the paths.

#[cfg(windows)]
mod app;
#[cfg(windows)]
mod helper;
mod protocol;

#[cfg(windows)]
pub use helper::run_helper_if_requested;

use crate::copy_move_job::{failed_job, CopyMoveJobFinishedPayload};
use crate::file_operations::{items_to_retry, RetryItem, TransferProgress, TransferTracker};
use std::collections::VecDeque;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

const MAX_LISTS: usize = 50;

#[derive(Default)]
struct RetryLists {
    last_id: u32,
    lists: VecDeque<(u32, Vec<RetryItem>)>,
}

static LISTS: LazyLock<Mutex<RetryLists>> = LazyLock::new(Mutex::default);

fn lists() -> MutexGuard<'static, RetryLists> {
    LISTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Keeps what administrator rights could help with, and returns the id that the window passes to
/// `retry_as_administrator`. The window never sends paths.
pub fn offer(tracker: &TransferTracker, is_move: bool) -> Option<u32> {
    if !cfg!(windows) || !crate::file_unlock::can_elevate() {
        return None;
    }

    let items = items_to_retry(tracker, is_move);

    if items.is_empty() {
        return None;
    }

    let mut lists = lists();
    lists.last_id += 1;
    let id = lists.last_id;
    lists.lists.push_back((id, items));
    if lists.lists.len() > MAX_LISTS {
        lists.lists.pop_front();
    }
    Some(id)
}

pub async fn retry(
    retry_id: u32,
    job_id: String,
    cancel: Arc<AtomicBool>,
    on_progress: impl Fn(TransferProgress) + Send,
) -> CopyMoveJobFinishedPayload {
    let failed = |error: String| CopyMoveJobFinishedPayload {
        error: Some(error),
        ..failed_job(job_id.clone())
    };
    let items = lists()
        .lists
        .iter()
        .find(|(id, _)| *id == retry_id)
        .map(|(_, items)| items.clone());
    let Some(items) = items else {
        return failed("These items can no longer be retried".to_string());
    };

    #[cfg(windows)]
    let report = app::run(&items, cancel, on_progress).await;
    #[cfg(not(windows))]
    let report: Result<Option<crate::file_operations::RetryReport>, String> = {
        let _ = (cancel, on_progress);
        Err("Only Windows can retry as administrator".to_string())
    };

    if !matches!(report, Ok(None)) {
        let changed_paths: Vec<String> = items.iter().flat_map(RetryItem::path_texts).collect();
        crate::global_search::queue_parent_folder_sync(&changed_paths);
        crate::global_search::queue_subtree_sync(&changed_paths);
    }

    match report {
        // The prompt was declined, so the offer stands.
        Ok(None) => CopyMoveJobFinishedPayload {
            cancelled: true,
            ..failed_job(job_id)
        },
        Ok(Some(report)) => {
            lists().lists.retain(|(id, _)| *id != retry_id);
            CopyMoveJobFinishedPayload {
                cancelled: report.cancelled,
                success: !report.cancelled && report.failed_count == 0,
                error: crate::file_operations::summarize_failures(
                    report.failed_count,
                    report.failures.last().map(|failure| failure.message()),
                ),
                copied_count: Some(report.done_count),
                failed_count: Some(report.failed_count),
                moved_paths: report.moved_paths,
                failures: report.failures,
                ..failed_job(job_id)
            }
        }
        Err(error) => failed(error),
    }
}
