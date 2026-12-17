// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum LockKind {
    Handle,
    Mapped,
    #[cfg(any(test, unix))]
    WorkingDirectory,
    InUse,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LockedItem {
    pub path: String,
    pub kind: LockKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawMatch {
    pub pid: u32,
    pub path: String,
    pub kind: LockKind,
}

#[derive(Debug, Default)]
pub struct RawScan {
    pub matches: Vec<RawMatch>,
    pub is_complete: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LockingProcess {
    pub pid: u32,
    pub start_time: u64,
    pub name: String,
    pub executable_path: Option<String>,
    pub user_name: Option<String>,
    pub is_current_app: bool,
    pub is_protected: bool,
    pub can_end: bool,
    pub can_close_handles: bool,
    pub items: Vec<LockedItem>,
    pub item_count: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LockScanResult {
    pub processes: Vec<LockingProcess>,
    pub is_complete: bool,
    pub is_elevated: bool,
    pub can_elevate: bool,
    pub can_close_handles: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessRef {
    pub pid: u32,
    pub start_time: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ActionStatus {
    Done,
    Exited,
    NeedsElevation,
    Protected,
    NothingToClose,
    Cancelled,
    Failed,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessActionOutcome {
    pub pid: u32,
    pub status: ActionStatus,
    pub message: Option<String>,
}

impl ProcessActionOutcome {
    pub fn new(pid: u32, status: ActionStatus) -> Self {
        Self {
            pid,
            status,
            message: None,
        }
    }

    pub fn failed(pid: u32, message: impl Into<String>) -> Self {
        Self {
            pid,
            status: ActionStatus::Failed,
            message: Some(message.into()),
        }
    }
}
