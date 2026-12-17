// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! `dialog.log` next to the DLL: one line per decision, shared by every app that loads us.

use std::fmt::Display;
use std::fs::OpenOptions;
use std::io::Write;

use sfm_file_dialog_common::LOG_FILE_NAME;
use windows::Win32::System::SystemInformation::GetLocalTime;

use crate::host;

const MAX_LOG_SIZE: u64 = 1024 * 1024;

pub fn log(message: impl Display) {
    let Some(directory) = host::dll_directory() else {
        return;
    };
    let path = directory.join(LOG_FILE_NAME);
    let starts_over = std::fs::metadata(&path)
        .map(|metadata| metadata.len() > MAX_LOG_SIZE)
        .unwrap_or(false);
    let mut options = OpenOptions::new();
    if starts_over {
        options.write(true).truncate(true).create(true);
    } else {
        options.append(true).create(true);
    }
    let Ok(mut file) = options.open(&path) else {
        return;
    };
    let time = unsafe { GetLocalTime() };
    let line = format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}.{:03} {}[{}] {message}\r\n",
        time.wYear,
        time.wMonth,
        time.wDay,
        time.wHour,
        time.wMinute,
        time.wSecond,
        time.wMilliseconds,
        host::executable_name(),
        host::process_id(),
    );
    let _ = file.write_all(line.as_bytes());
}
