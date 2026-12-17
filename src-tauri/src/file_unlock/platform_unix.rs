// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System};

use super::types::RawScan;

const GRACEFUL_EXIT_TIMEOUT: Duration = Duration::from_secs(3);
const FORCED_EXIT_TIMEOUT: Duration = Duration::from_secs(2);
const EXIT_POLL_INTERVAL: Duration = Duration::from_millis(100);

pub struct UnixTarget {
    pub path: PathBuf,
    pub is_directory: bool,
}

pub fn resolve_targets(paths: &[String]) -> Vec<UnixTarget> {
    paths
        .iter()
        .map(|path| {
            let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
            let is_directory = resolved.is_dir();
            UnixTarget {
                path: resolved,
                is_directory,
            }
        })
        .collect()
}

pub fn scan(paths: &[String]) -> RawScan {
    let targets = resolve_targets(paths);

    #[cfg(target_os = "linux")]
    {
        super::proc_scan::scan(&targets)
    }

    #[cfg(target_os = "macos")]
    {
        super::lsof_scan::scan(&targets)
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = targets;
        RawScan::default()
    }
}

pub enum TerminateError {
    AccessDenied,
    Failed(String),
}

fn send_signal(pid: u32, signal: libc::c_int) -> Result<(), TerminateError> {
    let result = unsafe { libc::kill(pid as libc::pid_t, signal) };

    if result == 0 {
        return Ok(());
    }

    let error = std::io::Error::last_os_error();

    match error.raw_os_error() {
        Some(libc::ESRCH) => Ok(()),
        Some(libc::EPERM) => Err(TerminateError::AccessDenied),
        _ => Err(TerminateError::Failed(error.to_string())),
    }
}

fn is_running(pid: u32) -> bool {
    let mut system = System::new();
    let sys_pid = Pid::from_u32(pid);
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[sys_pid]),
        true,
        ProcessRefreshKind::nothing(),
    );

    system
        .process(sys_pid)
        .map(|process| !matches!(process.status(), ProcessStatus::Zombie | ProcessStatus::Dead))
        .unwrap_or(false)
}

fn wait_for_exit(pid: u32, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;

    while Instant::now() < deadline {
        if !is_running(pid) {
            return true;
        }

        std::thread::sleep(EXIT_POLL_INTERVAL);
    }

    !is_running(pid)
}

pub fn terminate(pid: u32) -> Result<(), TerminateError> {
    send_signal(pid, libc::SIGTERM)?;

    if wait_for_exit(pid, GRACEFUL_EXIT_TIMEOUT) {
        return Ok(());
    }

    send_signal(pid, libc::SIGKILL)?;

    if wait_for_exit(pid, FORCED_EXIT_TIMEOUT) {
        Ok(())
    } else {
        Err(TerminateError::Failed(
            "The process did not exit".to_string(),
        ))
    }
}

pub fn can_terminate(pid: u32) -> bool {
    pid > 1 && unsafe { libc::kill(pid as libc::pid_t, 0) } == 0
}

pub fn handles_can_be_closed(_pid: u32) -> bool {
    false
}

pub fn is_elevated() -> bool {
    unsafe { libc::geteuid() == 0 }
}

pub fn after_process_ended(_name: &str) {}
