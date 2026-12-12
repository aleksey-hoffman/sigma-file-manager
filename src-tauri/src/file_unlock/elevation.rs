// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::platform;
use super::processes::{outcome_after_elevated_end, verify_process, VerifiedProcess};
use super::types::{ActionStatus, ProcessActionOutcome, ProcessRef};

#[cfg(windows)]
const HELPER_FLAG: &str = "--sigma-file-unlock-end-processes";

enum ElevationFailure {
    Cancelled,
    Failed(String),
}

#[cfg(target_os = "linux")]
fn pkexec_path() -> Option<std::path::PathBuf> {
    let search_path = std::env::var_os("PATH")?;

    std::env::split_paths(&search_path)
        .map(|directory| directory.join("pkexec"))
        .find(|candidate| candidate.is_file())
}

pub fn is_available() -> bool {
    if platform::is_elevated() {
        return false;
    }

    #[cfg(target_os = "linux")]
    {
        pkexec_path().is_some()
    }

    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

#[cfg(any(test, windows))]
fn format_process_ref(process_ref: &ProcessRef) -> String {
    format!("{}:{}", process_ref.pid, process_ref.start_time)
}

#[cfg(any(test, windows))]
fn parse_process_ref(value: &str) -> Option<ProcessRef> {
    let (pid, start_time) = value.split_once(':')?;

    Some(ProcessRef {
        pid: pid.parse().ok()?,
        start_time: start_time.parse().ok()?,
    })
}

#[cfg(windows)]
fn run_elevated(process_refs: &[ProcessRef]) -> Result<(), ElevationFailure> {
    use crate::elevated_process::{run_elevated_and_wait, ElevatedRunError};

    let executable =
        std::env::current_exe().map_err(|error| ElevationFailure::Failed(error.to_string()))?;
    let parameters = std::iter::once(HELPER_FLAG.to_string())
        .chain(process_refs.iter().map(format_process_ref))
        .collect::<Vec<_>>()
        .join(" ");

    run_elevated_and_wait(executable.as_os_str(), &parameters, false)
        .map(|_| ())
        .map_err(|error| match error {
            ElevatedRunError::Cancelled => ElevationFailure::Cancelled,
            ElevatedRunError::Failed(message) => ElevationFailure::Failed(message),
        })
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
const START_STAMP_COMMAND: &str = "LC_ALL=C TZ=UTC ps -o lstart= -p";

#[cfg(any(target_os = "linux", target_os = "macos"))]
struct StampedProcess {
    pid: u32,
    start_stamp: String,
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn start_stamp(pid: u32) -> Option<String> {
    use std::process::Command;
    use std::time::Duration;

    let mut command = Command::new("/bin/sh");
    command
        .arg("-c")
        .arg(format!("{START_STAMP_COMMAND} {pid} | tr -d ' '"));

    let output =
        crate::process_runner::run_command_captured(command, None, Duration::from_secs(5)).ok()?;
    let stamp = output.stdout.trim();

    let is_safe_to_embed = !stamp.is_empty()
        && stamp
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == ':');

    is_safe_to_embed.then(|| stamp.to_string())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn stamp_processes(process_refs: &[ProcessRef]) -> Vec<StampedProcess> {
    process_refs
        .iter()
        .filter_map(|process_ref| {
            let start_stamp = start_stamp(process_ref.pid)?;

            matches!(verify_process(*process_ref), VerifiedProcess::Running { .. }).then_some(
                StampedProcess {
                    pid: process_ref.pid,
                    start_stamp,
                },
            )
        })
        .collect()
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn kill_script(processes: &[StampedProcess]) -> String {
    let signal_all = |signal: &str| {
        processes
            .iter()
            .map(|process| {
                format!(
                    "same {pid} {stamp} && kill -{signal} {pid} 2>/dev/null; ",
                    pid = process.pid,
                    stamp = process.start_stamp
                )
            })
            .collect::<String>()
    };

    format!(
        "same() {{ [ x$({START_STAMP_COMMAND} $1 2>/dev/null | tr -d ' ') = x$2 ]; }}; {}sleep 2; {}exit 0",
        signal_all("TERM"),
        signal_all("KILL")
    )
}

#[cfg(target_os = "macos")]
fn run_elevated(process_refs: &[ProcessRef]) -> Result<(), ElevationFailure> {
    use std::process::Command;
    use std::time::Duration;

    let processes = stamp_processes(process_refs);

    if processes.is_empty() {
        return Ok(());
    }

    let mut command = Command::new("osascript");
    command.arg("-e").arg(format!(
        "do shell script \"{}\" with administrator privileges",
        kill_script(&processes)
    ));

    let output =
        crate::process_runner::run_command_captured(command, None, Duration::from_secs(180))
            .map_err(|error| ElevationFailure::Failed(error.describe("osascript")))?;

    if output.is_success() {
        return Ok(());
    }

    if crate::elevated_process::osascript_was_cancelled(
        output.stderr.as_bytes(),
        output.stdout.as_bytes(),
    ) {
        return Err(ElevationFailure::Cancelled);
    }

    Err(ElevationFailure::Failed(output.error_text()))
}

#[cfg(target_os = "linux")]
fn run_elevated(process_refs: &[ProcessRef]) -> Result<(), ElevationFailure> {
    use std::process::Command;
    use std::time::Duration;

    const PKEXEC_DISMISSED_EXIT_CODE: i32 = 126;

    let Some(pkexec) = pkexec_path() else {
        return Err(ElevationFailure::Failed("pkexec is not installed".to_string()));
    };

    let processes = stamp_processes(process_refs);

    if processes.is_empty() {
        return Ok(());
    }

    let mut command = Command::new(pkexec);
    command
        .arg("/bin/sh")
        .arg("-c")
        .arg(kill_script(&processes));

    let output =
        crate::process_runner::run_command_captured(command, None, Duration::from_secs(180))
            .map_err(|error| ElevationFailure::Failed(error.describe("pkexec")))?;

    if output.is_success() {
        return Ok(());
    }

    if output.status.code() == Some(PKEXEC_DISMISSED_EXIT_CODE) {
        return Err(ElevationFailure::Cancelled);
    }

    Err(ElevationFailure::Failed(output.error_text()))
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn run_elevated(_process_refs: &[ProcessRef]) -> Result<(), ElevationFailure> {
    Err(ElevationFailure::Failed(
        "Ending processes as administrator is not supported on this system".to_string(),
    ))
}

pub fn end_processes_elevated(process_refs: &[ProcessRef]) -> Vec<ProcessActionOutcome> {
    let mut outcomes = Vec::new();
    let mut to_end = Vec::new();

    for process_ref in process_refs {
        match verify_process(*process_ref) {
            VerifiedProcess::Running { .. } => to_end.push(*process_ref),
            VerifiedProcess::Exited => {
                outcomes.push(ProcessActionOutcome::new(
                    process_ref.pid,
                    ActionStatus::Exited,
                ));
            }
            VerifiedProcess::Protected => {
                outcomes.push(ProcessActionOutcome::new(
                    process_ref.pid,
                    ActionStatus::Protected,
                ));
            }
        }
    }

    if to_end.is_empty() {
        return outcomes;
    }

    match run_elevated(&to_end) {
        Ok(()) => outcomes.extend(to_end.into_iter().map(outcome_after_elevated_end)),
        Err(ElevationFailure::Cancelled) => outcomes.extend(
            to_end
                .iter()
                .map(|process_ref| ProcessActionOutcome::new(process_ref.pid, ActionStatus::Cancelled)),
        ),
        Err(ElevationFailure::Failed(message)) => outcomes.extend(
            to_end
                .iter()
                .map(|process_ref| ProcessActionOutcome::failed(process_ref.pid, message.clone())),
        ),
    }

    outcomes
}

#[cfg(windows)]
pub fn run_helper_if_requested() -> Option<i32> {
    let mut args = std::env::args().skip(1);

    if args.next().as_deref() != Some(HELPER_FLAG) {
        return None;
    }

    let outcomes = args
        .filter_map(|arg| parse_process_ref(&arg))
        .map(super::processes::end_process)
        .collect::<Vec<_>>();
    let all_ended = !outcomes.is_empty()
        && outcomes
            .iter()
            .all(|outcome| matches!(outcome.status, ActionStatus::Done | ActionStatus::Exited));

    Some(if all_ended { 0 } else { 1 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helper_arguments_round_trip_process_identity() {
        let process_ref = ProcessRef {
            pid: 4120,
            start_time: 1_764_950_400,
        };

        assert_eq!(
            parse_process_ref(&format_process_ref(&process_ref)),
            Some(process_ref)
        );
    }

    #[test]
    fn malformed_helper_arguments_are_rejected() {
        assert_eq!(parse_process_ref("4120"), None);
        assert_eq!(parse_process_ref("abc:1"), None);
        assert_eq!(parse_process_ref("12:-5"), None);
        assert_eq!(parse_process_ref("12:5; calc.exe"), None);
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn kill_script_skips_a_process_whose_start_time_changed() {
        use std::process::Command;

        let mut matching = Command::new("sleep").arg("30").spawn().unwrap();
        let mut reused = Command::new("sleep").arg("30").spawn().unwrap();
        let processes = [
            StampedProcess {
                pid: matching.id(),
                start_stamp: start_stamp(matching.id()).unwrap(),
            },
            StampedProcess {
                pid: reused.id(),
                start_stamp: "MonJan100:00:001990".to_string(),
            },
        ];

        let status = Command::new("/bin/sh")
            .arg("-c")
            .arg(kill_script(&processes))
            .status()
            .unwrap();

        assert!(status.success());
        assert!(matching.try_wait().unwrap().is_some());
        assert!(reused.try_wait().unwrap().is_none());

        reused.kill().unwrap();
        reused.wait().unwrap();
    }
}
