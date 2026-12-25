// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::TrashedItem;
use rayon::prelude::*;
use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use windows::core::PCWSTR;
use windows::Win32::Foundation::MAX_PATH;
use windows::Win32::Storage::FileSystem::{
    FindFirstVolumeW, FindNextVolumeW, FindVolumeClose, GetDriveTypeW, GetLogicalDrives,
    GetVolumePathNamesForVolumeNameW,
};

const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;
const DRIVE_RAMDISK: u32 = 6;

const FILETIME_UNIX_EPOCH_MS: u64 = 11_644_473_600_000;
const FILETIME_TICKS_PER_MS: u64 = 10_000;

/// Every deleted item is a pair in `<drive>\$Recycle.Bin\<user SID>`: `$R<id>` is the item itself
/// and `$I<id>` describes it. The shell can list the bin too, but it is far slower for a bin with
/// many items.
pub fn list() -> Result<Vec<TrashedItem>, String> {
    Ok(folders()
        .iter()
        .flat_map(|folder| list_folder(folder))
        .collect())
}

/// Stops at the first item, so it stays cheap for a bin with many items.
pub fn is_empty() -> bool {
    !folders()
        .iter()
        .flat_map(|folder| item_pairs(folder))
        .any(|(stored_path, info_path)| read_pair(stored_path, info_path).is_some())
}

pub fn list_for_undo() -> Result<Vec<TrashedItem>, String> {
    list()
}

pub fn folders() -> Vec<PathBuf> {
    let Ok(user_sid) = sfm_file_dialog_common::current_user_sid() else {
        return Vec::new();
    };

    without_duplicates(
        volume_roots()
            .into_iter()
            .map(|root| root.join("$Recycle.Bin").join(&user_sid))
            .filter(|folder| folder.is_dir()),
    )
}

/// A volume can have several drive letters and mount folders, and all of them lead to one bin.
fn without_duplicates(folders: impl Iterator<Item = PathBuf>) -> Vec<PathBuf> {
    let mut known_folders = HashSet::new();

    folders
        .filter(|folder| {
            known_folders.insert(folder.canonicalize().unwrap_or_else(|_| folder.clone()))
        })
        .collect()
}

/// Windows can't eject a drive while one of its folders is open. Only the system drive is never
/// ejected. Its folders can be mount points of other drives, so their bins don't count.
pub fn can_keep_open(folder: &Path) -> bool {
    let system_drive = crate::dir_reader::windows_system_drive_root();
    folder.ancestors().nth(2) == Some(Path::new(&system_drive))
}

/// Makes the desktop icon show whether the bin is empty.
pub fn notify_changed() {
    #[link(name = "shell32", kind = "raw-dylib")]
    extern "system" {
        fn SHUpdateRecycleBinIcon();
    }

    unsafe { SHUpdateRecycleBinIcon() };
}

fn list_folder(folder: &Path) -> Vec<TrashedItem> {
    item_pairs(folder)
        .into_par_iter()
        .filter_map(|(stored_path, info_path)| read_pair(stored_path, info_path))
        .collect()
}

/// The paths of the item and of its description, for every item that has both.
fn item_pairs(folder: &Path) -> Vec<(PathBuf, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut info_names = Vec::new();
    let mut stored_names = HashSet::new();

    for entry in entries.flatten() {
        let name = entry.file_name();

        match name.to_string_lossy().get(..2) {
            Some("$I") => info_names.push(name),
            Some("$R") => {
                stored_names.insert(name);
            }
            _ => {}
        }
    }

    info_names
        .into_iter()
        .filter_map(|info_name| {
            let stored_name = paired_name(&info_name, 'R');
            stored_names
                .contains(&stored_name)
                .then(|| (folder.join(&stored_name), folder.join(&info_name)))
        })
        .collect()
}

pub fn is_stored_path(path: &Path) -> bool {
    let is_item = path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with("$R"));

    is_item
        && path
            .parent()
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .is_some_and(|name| name.eq_ignore_ascii_case("$Recycle.Bin"))
}

pub fn info_path_of(stored_path: &Path) -> Option<PathBuf> {
    let info_name = paired_name(stored_path.file_name()?, 'I');
    Some(stored_path.with_file_name(info_name))
}

pub fn read_item(stored_path: PathBuf) -> Option<TrashedItem> {
    let info_path = info_path_of(&stored_path)?;
    read_pair(stored_path, info_path)
}

fn read_pair(stored_path: PathBuf, info_path: PathBuf) -> Option<TrashedItem> {
    let info = parse_info(&std::fs::read(&info_path).ok()?)?;

    Some(TrashedItem {
        stored_path,
        info_path: Some(info_path),
        original_path: Some(info.original_path),
        size: Some(info.size),
        deleted_at_ms: info.deleted_at_ms,
    })
}

/// Turns the name of one file of a pair into the name of the other: `$I<id>` or `$R<id>`.
fn paired_name(name: &OsStr, kind: char) -> OsString {
    let id = name.encode_wide().skip(2);
    let units: Vec<u16> = "$".encode_utf16().chain([kind as u16]).chain(id).collect();
    OsString::from_wide(&units)
}

struct ItemInfo {
    original_path: PathBuf,
    size: u64,
    deleted_at_ms: u64,
}

/// The layout is: version, size and deletion time (8 bytes each), then the original path in
/// UTF-16. Version 1 (before Windows 10) pads the path to 260 characters, version 2 puts its
/// length (4 bytes) in front of it.
fn parse_info(bytes: &[u8]) -> Option<ItemInfo> {
    let read_u64 = |offset: usize| {
        let field = bytes.get(offset..offset + 8)?;
        Some(u64::from_le_bytes(field.try_into().ok()?))
    };
    let path_bytes = match read_u64(0)? {
        1 => bytes.get(24..)?,
        2 => {
            let length = u32::from_le_bytes(bytes.get(24..28)?.try_into().ok()?) as usize;
            bytes.get(28..)?.get(..length.checked_mul(2)?)?
        }
        _ => return None,
    };
    let path_units: Vec<u16> = path_bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|unit| u16::from_le_bytes(*unit))
        .take_while(|unit| *unit != 0)
        .collect();
    let original_path = PathBuf::from(OsString::from_wide(&path_units));

    // The path comes from a file that any program can write.
    if !original_path.is_absolute() || original_path.file_name().is_none() {
        return None;
    }

    Some(ItemInfo {
        original_path,
        size: read_u64(8)?,
        deleted_at_ms: (read_u64(16)? / FILETIME_TICKS_PER_MS)
            .saturating_sub(FILETIME_UNIX_EPOCH_MS),
    })
}

fn volume_roots() -> Vec<PathBuf> {
    let drive_mask = unsafe { GetLogicalDrives() };
    let mut roots: Vec<String> = (b'A'..=b'Z')
        .enumerate()
        .filter(|(index, _)| drive_mask & (1 << index) != 0)
        .map(|(_, letter)| format!("{}:\\", letter as char))
        .collect();
    roots.extend(mounted_folder_roots());

    roots
        .into_iter()
        .filter(|root| can_hold_recycle_bin(root))
        .map(PathBuf::from)
        .collect()
}

fn can_hold_recycle_bin(root: &str) -> bool {
    let root_wide = to_wide(root);
    let drive_type = unsafe { GetDriveTypeW(PCWSTR(root_wide.as_ptr())) };
    let is_floppy_drive = drive_type == DRIVE_REMOVABLE && matches!(root, "A:\\" | "B:\\");

    !is_floppy_drive && matches!(drive_type, DRIVE_FIXED | DRIVE_REMOVABLE | DRIVE_RAMDISK)
}

/// Volumes can be mounted in a folder, with or without a drive letter.
fn mounted_folder_roots() -> Vec<String> {
    let mut volume_name = [0u16; MAX_PATH as usize];
    let Ok(search) = (unsafe { FindFirstVolumeW(&mut volume_name) }) else {
        return Vec::new();
    };
    let mut roots = Vec::new();

    loop {
        roots.extend(
            volume_mount_paths(&volume_name)
                .into_iter()
                .filter(|path| path.len() > "C:\\".len()),
        );

        if unsafe { FindNextVolumeW(search, &mut volume_name) }.is_err() {
            break;
        }
    }

    let _ = unsafe { FindVolumeClose(search) };
    roots
}

fn volume_mount_paths(volume_name: &[u16]) -> Vec<String> {
    let volume_name = PCWSTR(volume_name.as_ptr());
    let mut length = 0u32;
    let _ = unsafe { GetVolumePathNamesForVolumeNameW(volume_name, None, &mut length) };
    let mut buffer = vec![0u16; length as usize];

    if unsafe { GetVolumePathNamesForVolumeNameW(volume_name, Some(&mut buffer), &mut length) }
        .is_err()
    {
        return Vec::new();
    }

    buffer
        .split(|unit| *unit == 0)
        .filter(|path| !path.is_empty())
        .map(String::from_utf16_lossy)
        .collect()
}

fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    const DELETED_AT_MS: u64 = 1_766_000_000_123;

    fn info_bytes(version: u64, path: &str) -> Vec<u8> {
        let ticks = (DELETED_AT_MS + FILETIME_UNIX_EPOCH_MS) * FILETIME_TICKS_PER_MS;
        let mut path_units = to_wide(path);
        let mut bytes = Vec::new();
        bytes.extend(version.to_le_bytes());
        bytes.extend(5_000_000_000u64.to_le_bytes());
        bytes.extend(ticks.to_le_bytes());

        if version == 2 {
            bytes.extend((path_units.len() as u32).to_le_bytes());
        } else {
            path_units.resize(260, 0);
        }

        bytes.extend(path_units.iter().flat_map(|unit| unit.to_le_bytes()));
        bytes
    }

    #[test]
    fn both_info_versions_are_read() {
        for version in [1, 2] {
            let info = parse_info(&info_bytes(version, r"D:\Фото\cat.jpg")).unwrap();

            assert_eq!(info.original_path, PathBuf::from(r"D:\Фото\cat.jpg"));
            assert_eq!(info.size, 5_000_000_000);
            assert_eq!(info.deleted_at_ms, DELETED_AT_MS);
        }
    }

    #[test]
    fn damaged_info_is_ignored() {
        let valid = info_bytes(2, r"D:\cat.jpg");
        let mut oversized_length = valid.clone();
        oversized_length[24..28].copy_from_slice(&u32::MAX.to_le_bytes());

        assert!(parse_info(&[]).is_none());
        assert!(parse_info(&valid[..26]).is_none());
        assert!(parse_info(&valid[..valid.len() - 6]).is_none());
        assert!(parse_info(&oversized_length).is_none());
        assert!(parse_info(&info_bytes(3, r"D:\cat.jpg")).is_none());
        assert!(parse_info(&info_bytes(2, r"cat.jpg")).is_none());
        assert!(parse_info(&info_bytes(2, r"D:\")).is_none());
    }

    #[test]
    fn a_bin_that_is_reachable_by_two_paths_is_listed_once() {
        let temp = tempfile::tempdir().unwrap();
        let bin = temp.path().join("bin");
        let other_bin = temp.path().join("other-bin");
        let mount = temp.path().join("mount");
        fs::create_dir(&bin).unwrap();
        fs::create_dir(&other_bin).unwrap();
        crate::permanent_delete::tests::link_folder(&bin, &mount);

        let folders = without_duplicates([bin.clone(), mount, other_bin.clone()].into_iter());

        assert_eq!(folders, [bin, other_bin]);
    }

    #[test]
    fn only_the_bin_of_the_system_drive_is_kept_open() {
        let system_drive = std::env::var("SystemDrive").unwrap();
        let bin_of = |root: &str| PathBuf::from(format!("{root}\\$Recycle.Bin\\S-1-5-21"));

        assert!(can_keep_open(&bin_of(&system_drive)));
        assert!(!can_keep_open(&bin_of(&format!(
            "{system_drive}\\mounts\\usb"
        ))));
        assert!(!can_keep_open(&bin_of("1:")));
    }

    #[test]
    fn only_complete_pairs_are_listed() {
        let folder = tempfile::tempdir().unwrap();
        let path = |name: &str| folder.path().join(name);
        fs::write(path("$IAAAAAA.txt"), info_bytes(2, r"D:\kept.txt")).unwrap();
        fs::write(path("$RAAAAAA.txt"), b"kept").unwrap();
        fs::write(path("$IBBBBBB"), info_bytes(2, r"D:\folder")).unwrap();
        fs::create_dir(path("$RBBBBBB")).unwrap();
        fs::write(path("$ICCCCCC.txt"), info_bytes(2, r"D:\item is gone.txt")).unwrap();
        fs::write(path("$RDDDDDD.txt"), b"info is gone").unwrap();
        fs::write(path("desktop.ini"), b"").unwrap();

        let mut items = list_folder(folder.path());
        items.sort_by_key(TrashedItem::name);

        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name(), "folder");
        assert_eq!(items[1].name(), "kept.txt");
        assert_eq!(items[1].stored_path, path("$RAAAAAA.txt"));
    }
}
