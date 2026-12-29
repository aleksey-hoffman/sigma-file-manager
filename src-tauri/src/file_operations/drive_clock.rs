// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Tells when a file was changed, in the time of this computer.
//!
//! FAT drives keep no change time and round the others to two seconds. Some network drives only
//! repeat the modified time, or have a clock that is wrong. A file that is made for a moment shows
//! what the drive does.

use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// FAT drives keep only every second second.
const TIME_STEP_MS: i64 = 2000;
/// Between the creation of the test file and its last change.
const PROBE_TOLERANCE_MS: i64 = 60 * 1000;
const PROBE_AGE: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, Clone, Copy)]
pub(super) struct DriveClock {
    /// How much the clock of the drive is ahead.
    pub offset_ms: i64,
    /// The drive keeps a time that a program that copies a file can't set.
    pub keeps_change_time: bool,
}

fn to_ms(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_millis() as i64,
        Err(error) => -(error.duration().as_millis() as i64),
    }
}

/// Whether two modified times of `Stamp::version` are the same on a drive that rounds them.
pub(super) fn is_same_time(left: i64, right: i64) -> bool {
    #[cfg(windows)]
    const UNITS_PER_MS: u64 = 10_000;
    #[cfg(not(windows))]
    const UNITS_PER_MS: u64 = 1_000_000;
    left.abs_diff(right) <= TIME_STEP_MS as u64 * UNITS_PER_MS
}

impl DriveClock {
    /// `None` when nothing can be written to the folder.
    pub(super) fn read(folder: &Path) -> Option<Self> {
        let started = to_ms(SystemTime::now());
        let probe = tempfile::Builder::new()
            .prefix(".sfm-")
            .tempfile_in(folder)
            .ok()?;
        let created = to_ms(fs::symlink_metadata(probe.path()).ok()?.modified().ok()?);
        probe
            .as_file()
            .set_modified(SystemTime::now() - PROBE_AGE)
            .ok()?;
        let keeps_change_time = last_change_ms(probe.path())
            .is_some_and(|changed| changed.abs_diff(created) < PROBE_TOLERANCE_MS as u64);
        Some(Self {
            offset_ms: created - started,
            keeps_change_time,
        })
    }

    fn on_drive(&self, time_ms: u64) -> i64 {
        time_ms as i64 + self.offset_ms
    }

    pub(super) fn was_changed_before(&self, path: &Path, time_ms: u64) -> bool {
        last_change_ms(path).is_some_and(|changed| changed <= self.on_drive(time_ms))
    }

    /// True as well when the drive doesn't keep the time.
    pub(super) fn was_created_before(&self, path: &Path, time_ms: u64) -> bool {
        fs::symlink_metadata(path).is_ok_and(|metadata| {
            metadata.created().map_or(true, |created| {
                to_ms(created) <= self.on_drive(time_ms) + TIME_STEP_MS
            })
        })
    }

    pub(super) fn was_modified_between(&self, path: &Path, from_ms: u64, until_ms: u64) -> bool {
        fs::symlink_metadata(path)
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|modified| {
                let modified = to_ms(modified);
                self.on_drive(from_ms) - TIME_STEP_MS <= modified
                    && modified <= self.on_drive(until_ms) + TIME_STEP_MS
            })
    }
}

/// Unlike the modified time, this one can't be set by a program that copies a file.
fn last_change_ms(path: &Path) -> Option<i64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let metadata = fs::symlink_metadata(path).ok()?;
        Some(metadata.ctime() * 1000 + metadata.ctime_nsec() / 1_000_000)
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::Storage::FileSystem::{
            FileBasicInfo, GetFileInformationByHandleEx, FILE_BASIC_INFO,
        };

        /// From 1601 to 1970.
        const EPOCH_OFFSET_MS: i64 = 11_644_473_600_000;

        let file = fs::File::open(path).ok()?;
        let mut info = FILE_BASIC_INFO::default();
        unsafe {
            GetFileInformationByHandleEx(
                HANDLE(file.as_raw_handle()),
                FileBasicInfo,
                std::ptr::from_mut(&mut info).cast(),
                std::mem::size_of_val(&info) as u32,
            )
            .ok()?
        };
        // Zero on a FAT drive, which does not keep it.
        (info.ChangeTime > 0).then(|| info.ChangeTime / 10_000 - EPOCH_OFFSET_MS)
    }
}
