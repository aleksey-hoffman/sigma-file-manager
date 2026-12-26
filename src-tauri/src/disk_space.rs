// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! What the volume of a folder can tell about a transfer. Every answer can be missing: network
//! folders and mounted services often report nothing useful.

use std::path::Path;

#[cfg(windows)]
struct VolumeInfo {
    /// Zero when the volume has none, like WSL and some network folders.
    serial: u32,
    can_clone_files: bool,
    has_named_streams: bool,
}

#[cfg(windows)]
fn volume_info(folder: &Path) -> Option<VolumeInfo> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{
        GetVolumeInformationByHandleW, FILE_FLAG_BACKUP_SEMANTICS,
    };

    const FILE_NAMED_STREAMS: u32 = 0x0004_0000;
    const FILE_SUPPORTS_BLOCK_REFCOUNTING: u32 = 0x0800_0000;

    let opened = std::fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
        .open(folder)
        .ok()?;
    let mut serial = 0u32;
    let mut flags = 0u32;
    unsafe {
        GetVolumeInformationByHandleW(
            HANDLE(opened.as_raw_handle()),
            None,
            Some(&mut serial),
            None,
            Some(&mut flags),
            None,
        )
    }
    .ok()?;

    Some(VolumeInfo {
        serial,
        can_clone_files: flags & FILE_SUPPORTS_BLOCK_REFCOUNTING != 0,
        has_named_streams: flags & FILE_NAMED_STREAMS != 0,
    })
}

#[cfg(windows)]
pub fn is_same_volume(folder: &Path, other_folder: &Path) -> bool {
    match (volume_info(folder), volume_info(other_folder)) {
        (Some(info), Some(other_info)) => info.serial != 0 && info.serial == other_info.serial,
        _ => false,
    }
}

#[cfg(unix)]
pub fn is_same_volume(folder: &Path, other_folder: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;

    match (std::fs::metadata(folder), std::fs::metadata(other_folder)) {
        (Ok(metadata), Ok(other_metadata)) => metadata.dev() == other_metadata.dev(),
        _ => false,
    }
}

/// Whether a copy inside the volume of the folder may share its blocks with the original.
#[cfg(windows)]
pub fn can_clone_files(folder: &Path) -> bool {
    volume_info(folder).is_some_and(|info| info.can_clone_files)
}

/// A WSL folder says no here, but turns a stream into a separate file with a colon in its name.
#[cfg(windows)]
pub fn is_without_named_streams(folder: &Path) -> bool {
    volume_info(folder).is_some_and(|info| !info.has_named_streams)
}

/// Btrfs, XFS and APFS can. The others are not worth telling apart: a full disk still stops the
/// copy.
#[cfg(unix)]
pub fn can_clone_files(_folder: &Path) -> bool {
    true
}

#[cfg(windows)]
pub fn available_bytes(folder: &Path) -> Option<u64> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    // A network share is only accepted with a separator at the end.
    let folder_wide = crate::utils::windows_api_path(&folder.join(""));
    let mut available = 0u64;
    let mut total = 0u64;
    unsafe {
        GetDiskFreeSpaceExW(
            PCWSTR(folder_wide.as_ptr()),
            Some(&mut available),
            Some(&mut total),
            None,
        )
    }
    .ok()?;

    (total > 0).then_some(available)
}

#[cfg(unix)]
#[allow(clippy::unnecessary_cast)]
pub fn available_bytes(folder: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;

    let folder = std::ffi::CString::new(folder.as_os_str().as_bytes()).ok()?;
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };

    if unsafe { libc::statvfs(folder.as_ptr(), &mut stats) } != 0 || stats.f_blocks == 0 {
        return None;
    }

    Some(stats.f_bavail as u64 * stats.f_frsize as u64)
}
