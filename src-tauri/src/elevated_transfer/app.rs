// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::protocol::{
    encode, hash_of, message_length, HelperArguments, HelperUpdate, CANCEL, CONTINUE, PIPE_PREFIX,
};
use crate::elevated_process::{start_elevated, ElevatedRunError};
use crate::file_dialog::{create_pipe, PipeSecurity};
use crate::file_operations::{RetryItem, RetryReport, TransferProgress};
use crate::guarded_path::random_name;
use std::os::windows::io::AsRawHandle;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::NamedPipeServer;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::Pipes::GetNamedPipeClientProcessId;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const EXIT_CHECK_INTERVAL: Duration = Duration::from_millis(200);
/// The helper sends an update several times a second, also when a file takes long.
const UPDATE_TIMEOUT: Duration = Duration::from_secs(60);
const STOPPED: &str = "The administrator helper stopped before it was done";

/// Returns `None` when the user declined the prompt.
pub async fn run(
    items: &[RetryItem],
    cancel: Arc<AtomicBool>,
    on_progress: impl Fn(TransferProgress) + Send,
) -> Result<Option<RetryReport>, String> {
    let (channel, arguments) = Channel::open(items)
        .map_err(|error| format!("Failed to prepare the administrator helper: {error}"))?;
    let started = tokio::task::spawn_blocking(move || {
        let executable =
            std::env::current_exe().map_err(|error| ElevatedRunError::Failed(error.to_string()))?;
        start_elevated(executable.as_os_str(), &arguments.to_parameters(), false)
    })
    .await
    .map_err(|error| error.to_string())?;

    match started {
        Ok(helper) => channel
            .talk(
                helper.process_id(),
                || helper.has_exited(),
                &cancel,
                on_progress,
            )
            .await
            .map(Some),
        Err(ElevatedRunError::Cancelled) => Ok(None),
        Err(ElevatedRunError::Failed(error)) => Err(error),
    }
}

struct Channel {
    pipe: NamedPipeServer,
    request: Vec<u8>,
}

impl Channel {
    fn open(items: &[RetryItem]) -> Result<(Self, HelperArguments), String> {
        let request = encode(&items).map_err(|error| error.to_string())?;
        let arguments = HelperArguments {
            pipe_id: random_name(),
            request_hash: hash_of(&request[4..]),
        };
        let name = format!("{PIPE_PREFIX}{}", arguments.pipe_id);
        let security = PipeSecurity::for_current_user_and_administrators()?;
        let pipe = create_pipe(&name, &security, true).map_err(|error| error.to_string())?;
        Ok((Self { pipe, request }, arguments))
    }

    async fn talk(
        mut self,
        helper_id: u32,
        has_exited: impl Fn() -> bool,
        cancel: &AtomicBool,
        on_progress: impl Fn(TransferProgress),
    ) -> Result<RetryReport, String> {
        let stopped = || STOPPED.to_string();
        tokio::time::timeout(CONNECT_TIMEOUT, self.wait_for(helper_id, has_exited))
            .await
            .map_err(|_| "The administrator helper did not respond".to_string())??;
        self.pipe
            .write_all(&self.request)
            .await
            .map_err(|_| stopped())?;

        loop {
            let update = tokio::time::timeout(UPDATE_TIMEOUT, read_update(&mut self.pipe))
                .await
                .map_err(|_| stopped())?
                .map_err(|_| stopped())?;
            let answer = if cancel.load(Ordering::Relaxed) {
                CANCEL
            } else {
                CONTINUE
            };
            let answered = self.pipe.write_all(&[answer]).await;

            match update {
                HelperUpdate::Finished(report) => return Ok(report),
                HelperUpdate::Progress(progress) => on_progress(progress),
                HelperUpdate::Working => {}
            }
            answered.map_err(|_| stopped())?;
        }
    }

    /// Talks to nobody but the process that was started.
    async fn wait_for(
        &mut self,
        helper_id: u32,
        has_exited: impl Fn() -> bool,
    ) -> Result<(), String> {
        loop {
            match tokio::time::timeout(EXIT_CHECK_INTERVAL, self.pipe.connect()).await {
                Ok(connected) => {
                    connected.map_err(|error| error.to_string())?;

                    if client_process_id(&self.pipe) == Some(helper_id) {
                        return Ok(());
                    }
                    self.pipe.disconnect().map_err(|error| error.to_string())?;
                }
                Err(_) if has_exited() => return Err(STOPPED.to_string()),
                Err(_) => {}
            }
        }
    }
}

fn client_process_id(pipe: &NamedPipeServer) -> Option<u32> {
    let mut process_id = 0u32;
    unsafe { GetNamedPipeClientProcessId(HANDLE(pipe.as_raw_handle()), &mut process_id) }
        .ok()
        .map(|()| process_id)
        .filter(|process_id| *process_id != 0)
}

async fn read_update(pipe: &mut NamedPipeServer) -> std::io::Result<HelperUpdate> {
    let mut length = [0u8; 4];
    pipe.read_exact(&mut length).await?;
    let mut body = vec![0u8; message_length(length)?];
    pipe.read_exact(&mut body).await?;
    Ok(serde_json::from_slice(&body)?)
}

#[cfg(test)]
mod tests {
    use super::super::helper::serve;
    use super::*;
    use std::fs;

    #[tokio::test]
    async fn the_helper_does_the_items_and_reports_back() {
        let temp = tempfile::tempdir().unwrap();
        let (source, target) = (temp.path().join("source"), temp.path().join("target"));
        fs::write(&source, b"data").unwrap();
        let items = [RetryItem::Transfer {
            source: source.clone(),
            target: target.clone(),
            replaced_version: None,
            is_move: true,
        }];
        let (channel, arguments) = Channel::open(&items).unwrap();
        let helper = tokio::task::spawn_blocking(move || serve(&arguments));

        let report = channel
            .talk(
                std::process::id(),
                || false,
                &AtomicBool::new(false),
                |_| {},
            )
            .await
            .unwrap();

        helper.await.unwrap().unwrap();
        assert_eq!((report.done_count, report.failed_count), (1, 0));
        assert_eq!(report.moved_paths.len(), 1);
        assert_eq!(fs::read(target).unwrap(), b"data");
        assert!(!source.exists());
    }

    #[tokio::test]
    async fn another_process_gets_no_request() {
        let (channel, arguments) = Channel::open(&[]).unwrap();
        let stranger = tokio::task::spawn_blocking(move || serve(&arguments));

        let result = channel
            .talk(0, || true, &AtomicBool::new(false), |_| {})
            .await;

        assert_eq!(result.unwrap_err(), STOPPED);
        assert!(stranger.await.unwrap().is_err());
    }
}
