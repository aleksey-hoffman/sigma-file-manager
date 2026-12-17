// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind, Users};

use super::paths::path_key;
use super::platform;
use super::types::{
    ActionStatus, LockKind, LockScanResult, LockedItem, LockingProcess, ProcessActionOutcome,
    ProcessRef, RawMatch, RawScan,
};

const MAX_ITEMS_PER_PROCESS: usize = 500;
const MAX_PARENT_DEPTH: usize = 8;

#[cfg(windows)]
const PROTECTED_PROCESS_NAMES: &[&str] = &[
    "system",
    "secure system",
    "registry",
    "memory compression",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "lsaiso.exe",
];

#[cfg(target_os = "macos")]
const PROTECTED_PROCESS_NAMES: &[&str] = &["kernel_task", "launchd", "windowserver", "loginwindow"];

#[cfg(not(any(windows, target_os = "macos")))]
const PROTECTED_PROCESS_NAMES: &[&str] = &["systemd", "init", "kthreadd"];

struct ProcessDetails {
    name: String,
    executable_path: Option<String>,
    user_name: Option<String>,
    start_time: u64,
    is_current_app: bool,
}

fn is_protected(pid: u32, name: &str) -> bool {
    if pid <= 1 || (cfg!(windows) && pid == 4) {
        return true;
    }

    let lowercase_name = name.to_lowercase();
    PROTECTED_PROCESS_NAMES.contains(&lowercase_name.as_str())
}

fn is_descendant_of_current_app(system: &System, pid: Pid) -> bool {
    let current = Pid::from_u32(std::process::id());
    let mut cursor = Some(pid);

    for _ in 0..MAX_PARENT_DEPTH {
        let Some(cursor_pid) = cursor else {
            return false;
        };

        if cursor_pid == current {
            return true;
        }

        cursor = system.process(cursor_pid).and_then(|process| process.parent());
    }

    false
}

fn load_process_details(pids: &[u32]) -> HashMap<u32, ProcessDetails> {
    let mut system = System::new();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let requested: Vec<Pid> = pids.iter().map(|pid| Pid::from_u32(*pid)).collect();
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&requested),
        false,
        ProcessRefreshKind::nothing()
            .with_exe(UpdateKind::OnlyIfNotSet)
            .with_user(UpdateKind::OnlyIfNotSet),
    );
    let users = Users::new_with_refreshed_list();

    requested
        .into_iter()
        .filter_map(|pid| {
            let process = system.process(pid)?;
            let details = ProcessDetails {
                name: process.name().to_string_lossy().into_owned(),
                executable_path: process
                    .exe()
                    .map(|path| crate::utils::normalize_path(&path.to_string_lossy())),
                user_name: process
                    .user_id()
                    .and_then(|user_id| users.get_user_by_id(user_id))
                    .map(|user| user.name().to_string()),
                start_time: process.start_time(),
                is_current_app: is_descendant_of_current_app(&system, pid),
            };

            Some((pid.as_u32(), details))
        })
        .collect()
}

fn group_matches(matches: Vec<RawMatch>) -> BTreeMap<u32, Vec<LockedItem>> {
    let mut by_process: BTreeMap<u32, BTreeMap<String, (String, BTreeSet<LockKind>)>> =
        BTreeMap::new();

    for found in matches {
        let display = crate::utils::normalize_path(&found.path);
        let entry = by_process
            .entry(found.pid)
            .or_default()
            .entry(path_key(&display))
            .or_insert_with(|| (display, BTreeSet::new()));
        entry.1.insert(found.kind);
    }

    by_process
        .into_iter()
        .map(|(pid, paths)| {
            let items = paths
                .into_values()
                .flat_map(|(path, mut kinds)| {
                    if kinds.len() > 1 {
                        kinds.remove(&LockKind::InUse);
                    }

                    kinds.into_iter().map(move |kind| LockedItem {
                        path: path.clone(),
                        kind,
                    })
                })
                .collect();
            (pid, items)
        })
        .collect()
}

pub fn build_scan_result(scan: RawScan) -> LockScanResult {
    let grouped = group_matches(scan.matches);
    let pids: Vec<u32> = grouped.keys().copied().collect();
    let mut details = load_process_details(&pids);
    let mut processes: Vec<LockingProcess> = grouped
        .into_iter()
        .filter_map(|(pid, mut items)| {
            let details = details.remove(&pid)?;
            let is_protected = is_protected(pid, &details.name);
            let can_act = !is_protected && !details.is_current_app;
            let has_handles = items.iter().any(|item| item.kind == LockKind::Handle);
            let item_count = items.len();
            items.truncate(MAX_ITEMS_PER_PROCESS);

            Some(LockingProcess {
                pid,
                start_time: details.start_time,
                can_end: can_act && platform::can_terminate(pid),
                can_close_handles: can_act && has_handles && platform::handles_can_be_closed(pid),
                name: details.name,
                executable_path: details.executable_path,
                user_name: details.user_name,
                is_current_app: details.is_current_app,
                is_protected,
                items,
                item_count,
            })
        })
        .collect();

    processes.sort_by(|left, right| {
        (left.is_current_app, left.is_protected, left.name.to_lowercase(), left.pid).cmp(&(
            right.is_current_app,
            right.is_protected,
            right.name.to_lowercase(),
            right.pid,
        ))
    });

    LockScanResult {
        processes,
        is_complete: scan.is_complete,
        is_elevated: platform::is_elevated(),
        can_elevate: super::elevation::is_available(),
        can_close_handles: cfg!(windows),
    }
}

pub enum VerifiedProcess {
    Running { name: String },
    Exited,
    Protected,
}

pub fn verify_process(process_ref: ProcessRef) -> VerifiedProcess {
    let mut system = System::new();
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::nothing());
    let pid = Pid::from_u32(process_ref.pid);

    let Some(process) = system.process(pid) else {
        return VerifiedProcess::Exited;
    };

    if process.start_time() != process_ref.start_time
        || matches!(process.status(), sysinfo::ProcessStatus::Zombie)
    {
        return VerifiedProcess::Exited;
    }

    let name = process.name().to_string_lossy().into_owned();

    if is_protected(process_ref.pid, &name) || is_descendant_of_current_app(&system, pid) {
        return VerifiedProcess::Protected;
    }

    VerifiedProcess::Running { name }
}

pub fn end_process(process_ref: ProcessRef) -> ProcessActionOutcome {
    let name = match verify_process(process_ref) {
        VerifiedProcess::Running { name } => name,
        VerifiedProcess::Exited => {
            return ProcessActionOutcome::new(process_ref.pid, ActionStatus::Exited)
        }
        VerifiedProcess::Protected => {
            return ProcessActionOutcome::new(process_ref.pid, ActionStatus::Protected)
        }
    };

    match platform::terminate(process_ref.pid) {
        Ok(()) => {
            platform::after_process_ended(&name);
            ProcessActionOutcome::new(process_ref.pid, ActionStatus::Done)
        }
        Err(platform::TerminateError::AccessDenied) if !platform::is_elevated() => {
            ProcessActionOutcome::new(process_ref.pid, ActionStatus::NeedsElevation)
        }
        Err(platform::TerminateError::AccessDenied) => {
            ProcessActionOutcome::failed(process_ref.pid, "Access denied")
        }
        Err(platform::TerminateError::Failed(message)) => {
            ProcessActionOutcome::failed(process_ref.pid, message)
        }
    }
}

pub fn outcome_after_elevated_end(process_ref: ProcessRef) -> ProcessActionOutcome {
    match verify_process(process_ref) {
        VerifiedProcess::Exited => ProcessActionOutcome::new(process_ref.pid, ActionStatus::Done),
        VerifiedProcess::Protected => {
            ProcessActionOutcome::new(process_ref.pid, ActionStatus::Protected)
        }
        VerifiedProcess::Running { .. } => {
            ProcessActionOutcome::failed(process_ref.pid, "The process is still running")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(pid: u32, path: &str, kind: LockKind) -> RawMatch {
        RawMatch {
            pid,
            path: path.to_string(),
            kind,
        }
    }

    #[test]
    fn grouping_drops_the_generic_kind_when_a_specific_one_is_known() {
        let grouped = group_matches(vec![
            raw(10, "/data/report.docx", LockKind::InUse),
            raw(10, "/data/report.docx", LockKind::Handle),
            raw(10, "/data/lib.so", LockKind::InUse),
            raw(11, "/data/report.docx", LockKind::InUse),
        ]);

        assert_eq!(
            grouped[&10],
            vec![
                LockedItem {
                    path: "/data/lib.so".to_string(),
                    kind: LockKind::InUse,
                },
                LockedItem {
                    path: "/data/report.docx".to_string(),
                    kind: LockKind::Handle,
                },
            ]
        );
        assert_eq!(grouped[&11].len(), 1);
    }

    #[test]
    fn grouping_keeps_two_specific_kinds_for_one_path() {
        let grouped = group_matches(vec![
            raw(10, "/opt/app/app.bin", LockKind::Mapped),
            raw(10, "/opt/app/app.bin", LockKind::Handle),
        ]);

        assert_eq!(grouped[&10].len(), 2);
    }

    #[cfg(windows)]
    #[test]
    fn grouping_merges_windows_paths_that_differ_only_in_separators_and_case() {
        let grouped = group_matches(vec![
            raw(10, r"C:/Users/Ann\Documents\Report.docx", LockKind::Handle),
            raw(10, "c:/users/ann/documents/report.docx", LockKind::InUse),
        ]);

        assert_eq!(
            grouped[&10],
            vec![LockedItem {
                path: "C:/Users/Ann/Documents/Report.docx".to_string(),
                kind: LockKind::Handle,
            }]
        );
    }
}
