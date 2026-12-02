// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The client end of the file dialog pipe. All I/O is overlapped and waits pump the app's
//! messages. An operation that is given up on is cancelled and waited for before its buffer
//! and OVERLAPPED go away: the kernel would otherwise write into the app's freed memory.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use sfm_file_dialog_common::{
    current_pipe_name, decode_message_body, e2e_pipe_name, encode_message, message_length,
    DialogRequest, DialogResponse,
};
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_FILE_NOT_FOUND, ERROR_IO_PENDING, ERROR_PIPE_BUSY, GENERIC_READ,
    GENERIC_WRITE, HANDLE,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, ReadFile, WriteFile, FILE_FLAG_OVERLAPPED, FILE_SHARE_NONE, OPEN_EXISTING,
    SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT,
};
use windows::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows::Win32::System::Threading::{
    CreateEventW, OpenProcess, QueryFullProcessImageNameW, ResetEvent, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};

use crate::pump::{self, Wake};
use crate::{host, launch};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_RETRY_INTERVAL: Duration = Duration::from_millis(50);
/// Sigma File Manager reads the request at once and writes the answer in one go, so these
/// only run out when it doesn't respond at all.
const TRANSFER_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug)]
pub enum Failure {
    /// WM_QUIT arrived while waiting. It was posted again; the dialog counts as cancelled.
    Quit,
    /// Sigma File Manager can't be used for this dialog; Windows' dialog is shown instead.
    Unavailable(String),
}

impl Failure {
    fn unavailable(context: &str, error: impl std::fmt::Display) -> Self {
        Self::Unavailable(format!("{context}: {error}"))
    }
}

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

enum Transfer<'buffer> {
    Read(&'buffer mut [u8]),
    Write(&'buffer [u8]),
}

pub struct Connection {
    pipe: OwnedHandle,
    completion: OwnedHandle,
    server_process_id: u32,
}

impl Connection {
    /// Connects to the pipe of Sigma File Manager, starting it once if it isn't running.
    pub fn open() -> Result<Self, Failure> {
        let pipe_name =
            current_pipe_name().map_err(|error| Failure::unavailable("no pipe name", error))?;
        let pipe_name = HSTRING::from(pipe_name);
        let launch_target = if e2e_pipe_name().is_some() {
            None
        } else {
            Some(host::launch_target().ok_or_else(|| {
                Failure::Unavailable("launch-target.txt can't be read".to_string())
            })?)
        };
        let completion = unsafe { CreateEventW(None, true, false, None) }
            .map(OwnedHandle)
            .map_err(|error| Failure::unavailable("no event for the pipe", error))?;

        let deadline = Instant::now() + CONNECT_TIMEOUT;
        let mut started_app = false;
        let pipe = loop {
            let opened = unsafe {
                CreateFileW(
                    &pipe_name,
                    (GENERIC_READ | GENERIC_WRITE).0,
                    FILE_SHARE_NONE,
                    None,
                    OPEN_EXISTING,
                    FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                    None,
                )
            };
            match opened {
                Ok(handle) => break OwnedHandle(handle),
                Err(error) if error.code() == ERROR_FILE_NOT_FOUND.to_hresult() => {
                    if let (false, Some(executable)) = (started_app, &launch_target) {
                        launch::start(executable).map_err(Failure::Unavailable)?;
                        started_app = true;
                    }
                }
                Err(error) if error.code() == ERROR_PIPE_BUSY.to_hresult() => {}
                Err(error) => return Err(Failure::unavailable("the pipe can't be opened", error)),
            }
            let now = Instant::now();
            if now >= deadline {
                return Err(Failure::Unavailable(format!(
                    "no pipe within {} s",
                    CONNECT_TIMEOUT.as_secs()
                )));
            }
            match pump::wait(None, Some((now + CONNECT_RETRY_INTERVAL).min(deadline))) {
                Wake::Quit => return Err(Failure::Quit),
                Wake::Signaled | Wake::TimedOut | Wake::Failed => {}
            }
        };

        let mut server_process_id = 0u32;
        unsafe { GetNamedPipeServerProcessId(pipe.0, &mut server_process_id) }
            .map_err(|error| Failure::unavailable("unknown pipe server", error))?;
        if let Some(executable) = &launch_target {
            verify_server(server_process_id, executable)?;
        }
        Ok(Self {
            pipe,
            completion,
            server_process_id,
        })
    }

    pub fn server_process_id(&self) -> u32 {
        self.server_process_id
    }

    fn transfer(
        &self,
        transfer: Transfer<'_>,
        deadline: Option<Instant>,
    ) -> Result<usize, Failure> {
        let mut overlapped = OVERLAPPED {
            hEvent: self.completion.0,
            ..Default::default()
        };
        unsafe {
            ResetEvent(self.completion.0)
                .map_err(|error| Failure::unavailable("the pipe event can't be reset", error))?;
            let started = match transfer {
                Transfer::Read(buffer) => {
                    ReadFile(self.pipe.0, Some(buffer), None, Some(&mut overlapped))
                }
                Transfer::Write(buffer) => {
                    WriteFile(self.pipe.0, Some(buffer), None, Some(&mut overlapped))
                }
            };
            if let Err(error) = started {
                if error.code() != ERROR_IO_PENDING.to_hresult() {
                    return Err(Failure::unavailable("the pipe broke", error));
                }
            }

            let woken = pump::wait(Some(self.completion.0), deadline);
            let mut transferred = 0u32;
            if woken != Wake::Signaled {
                let _ = CancelIoEx(self.pipe.0, Some(&overlapped));
                let _ = GetOverlappedResult(self.pipe.0, &overlapped, &mut transferred, true);
                return Err(match woken {
                    Wake::Quit => Failure::Quit,
                    Wake::TimedOut => {
                        Failure::Unavailable("Sigma File Manager stopped responding".to_string())
                    }
                    Wake::Signaled | Wake::Failed => {
                        Failure::Unavailable("waiting on the pipe failed".to_string())
                    }
                });
            }
            GetOverlappedResult(self.pipe.0, &overlapped, &mut transferred, false)
                .map_err(|error| Failure::unavailable("the pipe broke", error))?;
            Ok(transferred as usize)
        }
    }

    fn read_exact(&self, buffer: &mut [u8], deadline: Option<Instant>) -> Result<(), Failure> {
        let mut filled = 0;
        while filled < buffer.len() {
            let read = self.transfer(Transfer::Read(&mut buffer[filled..]), deadline)?;
            if read == 0 {
                return Err(Failure::Unavailable("the pipe closed".to_string()));
            }
            filled += read;
        }
        Ok(())
    }

    fn write_all(&self, bytes: &[u8], deadline: Option<Instant>) -> Result<(), Failure> {
        let mut written = 0;
        while written < bytes.len() {
            let sent = self.transfer(Transfer::Write(&bytes[written..]), deadline)?;
            if sent == 0 {
                return Err(Failure::Unavailable("the pipe closed".to_string()));
            }
            written += sent;
        }
        Ok(())
    }

    pub fn send(&self, request: &DialogRequest) -> Result<(), Failure> {
        let bytes = encode_message(request)
            .map_err(|error| Failure::unavailable("the request can't be encoded", error))?;
        self.write_all(&bytes, Some(Instant::now() + TRANSFER_TIMEOUT))
    }

    /// Waits as long as the user takes for the start of the answer; the rest must follow.
    pub fn receive(&self) -> Result<DialogResponse, Failure> {
        let mut length_bytes = [0u8; 4];
        self.read_exact(&mut length_bytes, None)?;
        let length = message_length(length_bytes)
            .map_err(|error| Failure::unavailable("broken answer", error))?;
        let mut body = vec![0u8; length];
        self.read_exact(&mut body, Some(Instant::now() + TRANSFER_TIMEOUT))?;
        decode_message_body(&body).map_err(|error| Failure::unavailable("broken answer", error))
    }
}

fn process_image_path(process_id: u32) -> Option<PathBuf> {
    unsafe {
        let process =
            OwnedHandle(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id).ok()?);
        let mut buffer = vec![0u16; 32 * 1024];
        let mut length = buffer.len() as u32;
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
        .ok()?;
        Some(PathBuf::from(String::from_utf16_lossy(
            &buffer[..length as usize],
        )))
    }
}

/// Only the Sigma File Manager we would start may answer: another program that took the
/// pipe name first must not learn what the app opens or hand it paths.
fn verify_server(process_id: u32, launch_target: &Path) -> Result<(), Failure> {
    let image = process_image_path(process_id).ok_or_else(|| {
        Failure::Unavailable(format!(
            "the pipe server (process {process_id}) can't be checked"
        ))
    })?;
    if host::same_path(&image, launch_target) {
        return Ok(());
    }
    Err(Failure::Unavailable(format!(
        "the pipe belongs to {}, not to {}",
        image.display(),
        launch_target.display()
    )))
}
