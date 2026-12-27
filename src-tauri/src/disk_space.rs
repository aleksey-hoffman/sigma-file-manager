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

#[cfg(windows)]
fn open_volume_of(folder: &Path) -> Option<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        GetVolumeNameForVolumeMountPointW, GetVolumePathNameW,
    };

    let folder_wide = crate::utils::windows_api_path(folder);
    let mut root = vec![0u16; folder_wide.len() + 2];
    let mut volume_name = [0u16; 64];
    unsafe {
        GetVolumePathNameW(PCWSTR(folder_wide.as_ptr()), &mut root).and_then(|()| {
            GetVolumeNameForVolumeMountPointW(PCWSTR(root.as_ptr()), &mut volume_name)
        })
    }
    .ok()?;

    let name_length = volume_name
        .iter()
        .position(|character| *character == 0)
        .unwrap_or(0);
    let volume_name = String::from_utf16_lossy(&volume_name[..name_length]);
    // With a separator at the end this would open the root folder.
    std::fs::OpenOptions::new()
        .access_mode(0)
        .open(volume_name.trim_end_matches('\\'))
        .ok()
}

/// Whether the folder is on a drive that slows down when it works on several files at once. An
/// unknown drive counts as one that doesn't.
#[cfg(windows)]
pub fn is_spinning_disk(folder: &Path) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Ioctl::{
        PropertyStandardQuery, StorageDeviceSeekPenaltyProperty, DEVICE_SEEK_PENALTY_DESCRIPTOR,
        IOCTL_STORAGE_QUERY_PROPERTY, STORAGE_PROPERTY_QUERY,
    };
    use windows::Win32::System::IO::DeviceIoControl;

    let Some(volume) = open_volume_of(folder) else {
        return false;
    };
    let query = STORAGE_PROPERTY_QUERY {
        PropertyId: StorageDeviceSeekPenaltyProperty,
        QueryType: PropertyStandardQuery,
        ..Default::default()
    };
    let mut answer = DEVICE_SEEK_PENALTY_DESCRIPTOR::default();
    let mut answer_bytes = 0u32;
    unsafe {
        DeviceIoControl(
            HANDLE(volume.as_raw_handle()),
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some(std::ptr::from_ref(&query).cast()),
            std::mem::size_of_val(&query) as u32,
            Some(std::ptr::from_mut(&mut answer).cast()),
            std::mem::size_of_val(&answer) as u32,
            Some(&mut answer_bytes),
            None,
        )
    }
    .is_ok()
        && answer.IncursSeekPenalty.as_bool()
}

#[cfg(target_os = "linux")]
pub fn is_spinning_disk(folder: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;

    let Ok(metadata) = std::fs::metadata(folder) else {
        return false;
    };
    let (major, minor) = (libc::major(metadata.dev()), libc::minor(metadata.dev()));
    let device = format!("/sys/dev/block/{major}:{minor}");

    // The queue of a partition belongs to its drive.
    ["queue/rotational", "../queue/rotational"]
        .iter()
        .find_map(|name| std::fs::read_to_string(Path::new(&device).join(name)).ok())
        .is_some_and(|rotational| rotational.trim() == "1")
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn is_spinning_disk(_folder: &Path) -> bool {
    false
}

/// The physical drives behind a folder, or the server of a network folder. Folders with a name in
/// common share a drive. The names mean nothing else.
#[cfg(windows)]
pub fn physical_drives(folder: &Path) -> Vec<String> {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS;
    use windows::Win32::System::Ioctl::{DISK_EXTENT, VOLUME_DISK_EXTENTS};
    use windows::Win32::System::IO::DeviceIoControl;

    const MOST_EXTENTS: usize = 32;

    #[repr(C)]
    struct Answer {
        extents: VOLUME_DISK_EXTENTS,
        more: [DISK_EXTENT; MOST_EXTENTS - 1],
    }

    // Also follows links, mapped network drives and substituted ones.
    let folder = folder
        .canonicalize()
        .unwrap_or_else(|_| folder.to_path_buf());
    if let Some(std::path::Component::Prefix(prefix)) = folder.components().next() {
        use std::path::Prefix;
        if let Prefix::UNC(server, _) | Prefix::VerbatimUNC(server, _) = prefix.kind() {
            return vec![format!("net:{}", server.to_string_lossy().to_lowercase())];
        }
    }

    let Some(volume) = open_volume_of(&folder) else {
        return Vec::new();
    };
    let mut answer: Answer = unsafe { std::mem::zeroed() };
    let mut answer_bytes = 0u32;
    let is_answered = unsafe {
        DeviceIoControl(
            HANDLE(volume.as_raw_handle()),
            IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
            None,
            0,
            Some(std::ptr::from_mut(&mut answer).cast()),
            std::mem::size_of_val(&answer) as u32,
            Some(&mut answer_bytes),
            None,
        )
    }
    .is_ok();

    if !is_answered {
        return volume_info(&folder)
            .map(|info| format!("volume:{:x}", info.serial))
            .into_iter()
            .collect();
    }

    let count = (answer.extents.NumberOfDiskExtents as usize).min(MOST_EXTENTS);
    answer
        .extents
        .Extents
        .iter()
        .chain(&answer.more)
        .take(count)
        .map(|extent| format!("disk:{}", extent.DiskNumber))
        .collect()
}

#[cfg(target_os = "linux")]
pub fn physical_drives(folder: &Path) -> Vec<String> {
    use std::os::unix::fs::MetadataExt;

    let Ok(metadata) = std::fs::metadata(folder) else {
        return Vec::new();
    };
    let (major, minor) = (libc::major(metadata.dev()), libc::minor(metadata.dev()));
    let mut drives = Vec::new();

    if major != 0 {
        add_block_drives(
            Path::new(&format!("/sys/dev/block/{major}:{minor}")),
            &mut drives,
        );
    } else if let Some(mounted) = mounted_device(folder) {
        // Btrfs and network file systems have no device number of their own.
        if let Some(host) = network_host(&mounted) {
            drives.push(format!("net:{host}"));
        } else if let Some(name) = Path::new(&mounted)
            .canonicalize()
            .ok()
            .filter(|device| device.starts_with("/dev"))
            .as_deref()
            .and_then(Path::file_name)
        {
            add_block_drives(&Path::new("/sys/class/block").join(name), &mut drives);
        }
    }

    if drives.is_empty() {
        drives.push(format!("volume:{major}:{minor}"));
    }
    drives
}

/// An encrypted or combined volume leads to the drives below it, and a partition to its drive.
#[cfg(target_os = "linux")]
fn add_block_drives(device: &Path, drives: &mut Vec<String>) {
    let Ok(device) = device.canonicalize() else {
        return;
    };
    let below: Vec<_> = std::fs::read_dir(device.join("slaves"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();

    if !below.is_empty() {
        for lower_device in below {
            add_block_drives(&lower_device, drives);
        }
        return;
    }

    let drive = if device.join("partition").exists() {
        device.parent()
    } else {
        Some(device.as_path())
    };
    let name = drive.and_then(Path::file_name);
    drives.extend(name.map(|name| format!("disk:{}", name.to_string_lossy())));
}

#[cfg(target_os = "linux")]
fn mounted_device(folder: &Path) -> Option<String> {
    let folder = folder.canonicalize().ok()?;
    let mounts = std::fs::read_to_string("/proc/self/mountinfo").ok()?;
    find_mounted_device(&mounts, &folder)
}

#[cfg(target_os = "linux")]
fn find_mounted_device(mounts: &str, folder: &Path) -> Option<String> {
    let unescape = |text: &str| {
        [("\\040", " "), ("\\011", "\t"), ("\\012", "\n")]
            .iter()
            .fold(text.to_string(), |text, (code, character)| {
                text.replace(code, character)
            })
            .replace("\\134", "\\")
    };

    mounts
        .lines()
        .filter_map(|line| {
            let (mount, file_system) = line.split_once(" - ")?;
            let mount_point = unescape(mount.split(' ').nth(4)?);
            let device = unescape(file_system.split(' ').nth(1)?);
            folder
                .starts_with(&mount_point)
                .then_some((mount_point.len(), device))
        })
        // A later mount hides an earlier one at the same place.
        .max_by_key(|(length, _)| *length)
        .map(|(_, device)| device)
}

#[cfg(target_os = "macos")]
pub fn physical_drives(folder: &Path) -> Vec<String> {
    use std::os::unix::ffi::OsStrExt;

    let Ok(folder) = std::ffi::CString::new(folder.as_os_str().as_bytes()) else {
        return Vec::new();
    };
    let mut stats: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(folder.as_ptr(), &mut stats) } != 0 {
        return Vec::new();
    }
    let device = unsafe { std::ffi::CStr::from_ptr(stats.f_mntfromname.as_ptr()) };
    let device = device.to_string_lossy();

    if let Some(host) = network_host(&device) {
        return vec![format!("net:{host}")];
    }

    // "disk3s1" is a volume of "disk3".
    let name = device.trim_start_matches("/dev/");
    let number = name.trim_start_matches("disk");
    let digits = number
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(number.len());
    vec![if number.len() < name.len() && digits > 0 {
        format!("disk:{}", &number[..digits])
    } else {
        format!("volume:{name}")
    }]
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
pub fn physical_drives(_folder: &Path) -> Vec<String> {
    Vec::new()
}

/// Reads `//user@server/share` and `user@server:/folder`.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn network_host(device: &str) -> Option<String> {
    let address = match device.strip_prefix("//") {
        Some(share) => share.split('/').next()?,
        None if device.starts_with('/') => return None,
        None => device.split_once(":/")?.0,
    };
    let host = address.rsplit('@').next()?;
    (!host.is_empty()).then(|| host.to_lowercase())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn network_folders_are_known_by_their_server() {
        assert_eq!(network_host("//me@NAS/photos").as_deref(), Some("nas"));
        assert_eq!(network_host("me@nas:/photos").as_deref(), Some("nas"));
        assert_eq!(network_host("/dev/sda1"), None);
        assert_eq!(network_host("tmpfs"), None);
    }

    #[test]
    fn the_innermost_mount_wins() {
        let mounts = "22 1 0:20 / / rw shared:1 - btrfs /dev/sda2 rw\n\
                      30 22 0:45 / /mnt/my\\040disk rw - btrfs /dev/mapper/data rw\n\
                      31 22 0:46 / /mnt/my\\040disks rw - nfs4 nas:/x rw\n";
        let device = |folder: &str| find_mounted_device(mounts, Path::new(folder)).unwrap();
        assert_eq!(device("/home/me"), "/dev/sda2");
        assert_eq!(device("/mnt/my disk/photos"), "/dev/mapper/data");
    }

    #[test]
    fn folders_of_one_drive_share_its_name() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("folder");
        std::fs::create_dir(&folder).unwrap();
        let drives = physical_drives(temp.path());
        assert!(!drives.is_empty());
        assert_eq!(physical_drives(&folder), drives);
    }
}
