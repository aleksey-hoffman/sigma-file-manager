// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use chrono::{DateTime, Datelike, Local, TimeZone, Timelike};

/// Seconds between 1601, where Windows starts to count, and 1970.
const WINDOWS_EPOCH_OFFSET_SECONDS: u64 = 11_644_473_600;

pub struct LocalTime {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

/// Old formats store the time on the clock of the computer that made the archive.
pub fn local_time_ms(time: LocalTime) -> Option<u64> {
    Local
        .with_ymd_and_hms(
            time.year,
            time.month,
            time.day,
            time.hour,
            time.minute,
            time.second.min(59),
        )
        .earliest()
        .and_then(|date| u64::try_from(date.timestamp_millis()).ok())
}

pub fn local_date_time(time: std::time::SystemTime) -> LocalTime {
    let time: DateTime<Local> = time.into();
    LocalTime {
        year: time.year(),
        month: time.month(),
        day: time.day(),
        hour: time.hour(),
        minute: time.minute(),
        second: time.second(),
    }
}

pub fn file_time_ms(file_time: u64) -> Option<u64> {
    (file_time / 10_000).checked_sub(WINDOWS_EPOCH_OFFSET_SECONDS * 1000)
}

pub fn to_file_time(time: std::time::SystemTime) -> Option<u64> {
    let since_epoch = time.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some((since_epoch.as_nanos() / 100) as u64 + WINDOWS_EPOCH_OFFSET_SECONDS * 10_000_000)
}
