// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug)]
#[allow(dead_code)]
pub enum ProcessRunError {
    SpawnFailed(std::io::Error),
    WaitFailed(std::io::Error),
    TimedOut(Duration),
}

#[cfg(unix)]
impl ProcessRunError {
    pub fn is_missing_program(&self) -> bool {
        matches!(self, Self::SpawnFailed(spawn_error) if spawn_error.kind() == std::io::ErrorKind::NotFound)
    }

    pub fn describe(&self, program: &str) -> String {
        match self {
            _ if self.is_missing_program() => format!("{} is not installed", program),
            Self::TimedOut(timeout) => {
                format!(
                    "{} did not finish in {} seconds",
                    program,
                    timeout.as_secs()
                )
            }
            Self::SpawnFailed(run_error) | Self::WaitFailed(run_error) => {
                format!("Failed to run {}: {}", program, run_error)
            }
        }
    }
}

pub struct ProcessRunOutput {
    #[cfg(windows)]
    pub stdout: Vec<u8>,
    pub status: ExitStatus,
}

impl ProcessRunOutput {
    pub fn is_success(&self) -> bool {
        self.status.success()
    }
}

const POLL_INTERVAL: Duration = Duration::from_millis(20);

fn wait_with_timeout(child: &mut Child, timeout: Duration) -> Result<ExitStatus, ProcessRunError> {
    let deadline = Instant::now() + timeout;

    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status),
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(ProcessRunError::TimedOut(timeout));
                }
                std::thread::sleep(POLL_INTERVAL);
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(ProcessRunError::WaitFailed(error));
            }
        }
    }
}

/// Runs a child process to completion (or kills it on timeout) and returns its
/// captured stdout.
///
/// IMPORTANT: stdout is captured via a pipe but is only drained AFTER the child
/// reports exit via `try_wait`. This means callers must only use this helper
/// for commands whose stdout fits in the OS pipe buffer (~64 KB on both
/// Windows and Linux). A child that produces more output will block on its
/// stdout write and be killed by the timeout even when it would otherwise
/// have completed quickly. stderr is discarded to avoid the same risk.
pub fn run_command_blocking(
    program: &str,
    args: &[&str],
    timeout: Duration,
) -> Result<ProcessRunOutput, ProcessRunError> {
    let mut command = Command::new(program);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command.spawn().map_err(ProcessRunError::SpawnFailed)?;
    wait_with_timeout(&mut child, timeout)?;

    let output = child
        .wait_with_output()
        .map_err(ProcessRunError::WaitFailed)?;
    Ok(ProcessRunOutput {
        #[cfg(windows)]
        stdout: output.stdout,
        status: output.status,
    })
}

pub fn command_succeeds(program: &str, args: &[&str], timeout: Duration) -> bool {
    matches!(run_command_blocking(program, args, timeout), Ok(output) if output.is_success())
}

#[cfg(unix)]
pub struct CapturedOutput {
    pub status: ExitStatus,
    pub stdout: String,
    pub stderr: String,
}

#[cfg(unix)]
impl CapturedOutput {
    pub fn is_success(&self) -> bool {
        self.status.success()
    }

    pub fn error_text(&self) -> String {
        let stderr = self.stderr.trim();

        if stderr.is_empty() {
            self.stdout.trim().to_string()
        } else {
            stderr.to_string()
        }
    }
}

#[cfg(unix)]
struct CaptureFile {
    path: std::path::PathBuf,
    file: std::fs::File,
}

#[cfg(unix)]
impl CaptureFile {
    fn create() -> std::io::Result<Self> {
        use std::os::unix::fs::OpenOptionsExt;
        use std::sync::atomic::{AtomicU64, Ordering};
        static CAPTURE_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

        let started_nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.subsec_nanos())
            .unwrap_or(0);

        loop {
            let file_number = CAPTURE_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "sigma-file-manager-command-{}-{}-{}.log",
                std::process::id(),
                started_nanos,
                file_number
            ));
            let open_result = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path);

            match open_result {
                Ok(file) => return Ok(Self { path, file }),
                Err(open_error) if open_error.kind() == std::io::ErrorKind::AlreadyExists => {
                    continue
                }
                Err(open_error) => return Err(open_error),
            }
        }
    }

    fn read_to_string(&self) -> String {
        std::fs::read(&self.path)
            .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
            .unwrap_or_default()
    }
}

#[cfg(unix)]
impl Drop for CaptureFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// Runs a prepared command with optional stdin input and returns its stdout
/// and stderr.
///
/// Output goes to temporary files instead of pipes: mount helpers such as
/// sshfs leave a background process running that inherits the output handles,
/// so reading a pipe until it closes would block for as long as the mount
/// lives. The command also runs in a new session without a controlling
/// terminal, so helpers like udisksctl and ssh cannot wait on a password
/// prompt in the terminal the app was started from.
#[cfg(unix)]
pub fn run_command_captured(
    mut command: Command,
    stdin_input: Option<&str>,
    timeout: Duration,
) -> Result<CapturedOutput, ProcessRunError> {
    use std::io::Write;
    use std::os::unix::process::CommandExt;

    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }

    let stdout_file = CaptureFile::create().map_err(ProcessRunError::SpawnFailed)?;
    let stderr_file = CaptureFile::create().map_err(ProcessRunError::SpawnFailed)?;

    command
        .stdin(if stdin_input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::from(
            stdout_file
                .file
                .try_clone()
                .map_err(ProcessRunError::SpawnFailed)?,
        ))
        .stderr(Stdio::from(
            stderr_file
                .file
                .try_clone()
                .map_err(ProcessRunError::SpawnFailed)?,
        ));

    let mut child = command.spawn().map_err(ProcessRunError::SpawnFailed)?;

    if let (Some(input), Some(mut stdin)) = (stdin_input, child.stdin.take()) {
        let _ = stdin.write_all(input.as_bytes());
    }

    let status = wait_with_timeout(&mut child, timeout)?;

    Ok(CapturedOutput {
        status,
        stdout: stdout_file.read_to_string(),
        stderr: stderr_file.read_to_string(),
    })
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn captured_run_returns_when_a_background_child_keeps_the_output_open() {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 5 & echo started; echo warning >&2"]);
        let started_at = Instant::now();

        let output = run_command_captured(command, None, Duration::from_secs(10))
            .expect("command should run");

        assert!(started_at.elapsed() < Duration::from_secs(3));
        assert!(output.is_success());
        assert_eq!(output.stdout.trim(), "started");
        assert_eq!(output.stderr.trim(), "warning");
    }

    #[test]
    fn captured_run_passes_stdin_input() {
        let mut command = Command::new("sh");
        command.args(["-c", "read first_line; echo \"got $first_line\""]);

        let output = run_command_captured(command, Some("secret\n"), Duration::from_secs(5))
            .expect("command should run");

        assert_eq!(output.stdout.trim(), "got secret");
    }

    #[test]
    fn captured_run_kills_a_command_that_runs_past_the_timeout() {
        let mut command = Command::new("sh");
        command.args(["-c", "sleep 10"]);

        let result = run_command_captured(command, None, Duration::from_millis(200));

        assert!(matches!(result, Err(ProcessRunError::TimedOut(_))));
    }

    #[test]
    fn captured_run_has_no_controlling_terminal() {
        let mut command = Command::new("sh");
        command.args([
            "-c",
            "if (: < /dev/tty) 2>/dev/null; then echo has-terminal; else echo no-terminal; fi",
        ]);

        let output = run_command_captured(command, None, Duration::from_secs(5))
            .expect("command should run");

        assert_eq!(output.stdout.trim(), "no-terminal");
    }
}
