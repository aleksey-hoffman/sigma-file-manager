// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

/// Stops the computer from going to sleep on its own while it is held. The user can still put it
/// to sleep, and the display can still turn off.
pub struct KeepAwake {
    #[cfg(windows)]
    request: Option<windows::Win32::Foundation::HANDLE>,
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    _release: std::sync::mpsc::Sender<()>,
}

#[cfg(windows)]
impl KeepAwake {
    pub fn hold() -> Self {
        use windows::core::{w, PWSTR};
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Power::{
            PowerCreateRequest, PowerRequestSystemRequired, PowerSetRequest,
        };
        use windows::Win32::System::SystemServices::POWER_REQUEST_CONTEXT_VERSION;
        use windows::Win32::System::Threading::{
            POWER_REQUEST_CONTEXT_SIMPLE_STRING, REASON_CONTEXT, REASON_CONTEXT_0,
        };

        let context = REASON_CONTEXT {
            Version: POWER_REQUEST_CONTEXT_VERSION,
            Flags: POWER_REQUEST_CONTEXT_SIMPLE_STRING,
            Reason: REASON_CONTEXT_0 {
                SimpleReasonString: PWSTR(w!("File operation in progress").0.cast_mut()),
            },
        };
        let request = unsafe { PowerCreateRequest(&context) }.ok();

        if let Some(handle) = request {
            if let Err(error) = unsafe { PowerSetRequest(handle, PowerRequestSystemRequired) } {
                log::warn!("Could not keep the computer awake: {error}");
                let _ = unsafe { CloseHandle(handle) };
                return Self { request: None };
            }
        }

        Self { request }
    }
}

#[cfg(windows)]
impl Drop for KeepAwake {
    fn drop(&mut self) {
        // The system drops the request together with its handle.
        if let Some(request) = self.request.take() {
            let _ = unsafe { windows::Win32::Foundation::CloseHandle(request) };
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
impl KeepAwake {
    /// A system tool does this, and it is started only for work that takes more than a moment.
    pub fn hold() -> Self {
        use std::sync::mpsc::{channel, RecvTimeoutError};
        use std::time::Duration;

        const START_DELAY: Duration = Duration::from_secs(5);

        let (release, released) = channel::<()>();
        std::thread::spawn(move || {
            if released.recv_timeout(START_DELAY) != Err(RecvTimeoutError::Timeout) {
                return;
            }

            if let Ok(mut tool) = inhibitor_command().spawn() {
                let _ = released.recv();
                drop(tool.stdin.take());
                let _ = tool.kill();
                let _ = tool.wait();
            }
        });

        Self { _release: release }
    }
}

/// `cat` ends when the app closes its end of the pipe, so a crash releases the lock as well.
#[cfg(target_os = "linux")]
fn inhibitor_command() -> std::process::Command {
    let mut command = std::process::Command::new("systemd-inhibit");
    command
        .args([
            "--what=idle:sleep",
            "--who=Sigma File Manager",
            "--why=File operation in progress",
            "cat",
        ])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    command
}

#[cfg(target_os = "macos")]
fn inhibitor_command() -> std::process::Command {
    let mut command = std::process::Command::new("caffeinate");
    command
        .args(["-i", "-w", &std::process::id().to_string()])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    command
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
impl KeepAwake {
    pub fn hold() -> Self {
        Self {}
    }
}

#[cfg(all(test, windows))]
mod tests {
    #[test]
    fn windows_accepts_the_request() {
        assert!(super::KeepAwake::hold().request.is_some());
    }
}
