// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::protocol::{
    decode_request, encode, message_length, HelperArguments, HelperUpdate, CANCEL, PIPE_PREFIX,
};
use crate::file_operations::{retry_items, run_transfer, RetryItem, RetryReport, TransferTracker};
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::ERROR_PIPE_BUSY;
use windows::Win32::Storage::FileSystem::SECURITY_IDENTIFICATION;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const UPDATE_INTERVAL: Duration = Duration::from_millis(200);

pub fn run_helper_if_requested() -> Option<i32> {
    let arguments = HelperArguments::parse(std::env::args().skip(1))?;
    crate::guarded_path::activate();
    Some(match arguments.and_then(|arguments| serve(&arguments)) {
        Ok(()) => 0,
        Err(_) => 1,
    })
}

/// The other side only learns who connected. It can't act with the rights of the helper.
fn connect(pipe_id: &str) -> io::Result<File> {
    let started = Instant::now();

    loop {
        let opened = OpenOptions::new()
            .read(true)
            .write(true)
            .security_qos_flags(SECURITY_IDENTIFICATION.0)
            .open(format!("{PIPE_PREFIX}{pipe_id}"));

        match opened {
            Err(error)
                if error.raw_os_error() == Some(ERROR_PIPE_BUSY.0 as i32)
                    && started.elapsed() < CONNECT_TIMEOUT =>
            {
                std::thread::sleep(Duration::from_millis(50));
            }
            result => return result,
        }
    }
}

fn read_message(pipe: &mut File) -> io::Result<Vec<u8>> {
    let mut length = [0u8; 4];
    pipe.read_exact(&mut length)?;
    let mut body = vec![0u8; message_length(length)?];
    pipe.read_exact(&mut body)?;
    Ok(body)
}

pub(super) fn serve(arguments: &HelperArguments) -> io::Result<()> {
    let mut pipe = connect(&arguments.pipe_id)?;
    let request = read_message(&mut pipe)?;
    let items = decode_request(&request, &arguments.request_hash)?;
    let report = run(&mut pipe, &items);
    pipe.write_all(&encode(&HelperUpdate::Finished(report))?)?;
    // The app reads the report and answers it. Leaving earlier would throw it away.
    pipe.read_exact(&mut [0u8])
}

/// Tells the app what is going on. Returns whether to go on.
fn send_update(pipe: &mut File, update: &HelperUpdate) -> io::Result<bool> {
    pipe.write_all(&encode(update)?)?;
    let mut answer = [0u8];
    pipe.read_exact(&mut answer)?;
    Ok(answer[0] != CANCEL)
}

fn run(pipe: &mut File, items: &[RetryItem]) -> RetryReport {
    let cancel = Arc::new(AtomicBool::new(false));
    let tracker = TransferTracker::new(cancel.clone());
    let latest = Mutex::new(None);

    std::thread::scope(|scope| {
        let (_done_guard, done) = channel::<()>();
        let latest = &latest;

        scope.spawn(move || {
            while done.recv_timeout(UPDATE_INTERVAL) == Err(RecvTimeoutError::Timeout) {
                let progress = latest.lock().ok().and_then(|mut latest| latest.take());
                let update = progress.map_or(HelperUpdate::Working, HelperUpdate::Progress);

                match send_update(pipe, &update) {
                    Ok(true) => {}
                    Ok(false) => cancel.store(true, Ordering::Relaxed),
                    // Without the app nobody can stop the helper, so it stops by itself.
                    Err(_) => {
                        cancel.store(true, Ordering::Relaxed);
                        return;
                    }
                }
            }
        });

        run_transfer(
            &tracker,
            None,
            |progress| {
                if let Ok(mut latest) = latest.lock() {
                    *latest = Some(progress);
                }
            },
            || retry_items(&tracker, items),
        )
    })
}
