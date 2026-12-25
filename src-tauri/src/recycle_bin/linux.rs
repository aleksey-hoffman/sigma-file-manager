// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::TrashedItem;
use crate::utils::{format_trash_error, metadata_modified_time_unix_ms};
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

pub fn list() -> Result<Vec<TrashedItem>, String> {
    let trashed_items = trash::os_limited::list().map_err(format_trash_error)?;

    Ok(trashed_items
        .into_iter()
        .filter_map(|trashed_item| {
            let original_path = trashed_item.original_path();
            let info_path = PathBuf::from(&trashed_item.id);
            let deleted_at_ms = deletion_time_ms(&info_path, trashed_item.time_deleted);

            describe_item(
                stored_path_of(&info_path)?,
                info_path,
                original_path,
                deleted_at_ms,
            )
        })
        .collect())
}

fn describe_item(
    stored_path: PathBuf,
    info_path: PathBuf,
    original_path: PathBuf,
    deleted_at_ms: u64,
) -> Option<TrashedItem> {
    let metadata = std::fs::symlink_metadata(&stored_path).ok()?;

    Some(TrashedItem {
        stored_path,
        info_path: Some(info_path),
        original_path: Some(original_path),
        size: (!metadata.is_dir()).then(|| metadata.len()),
        deleted_at_ms,
    })
}

pub fn is_stored_path(path: &Path) -> bool {
    path.parent()
        .is_some_and(|folder| folder.ends_with("files"))
        && info_path_of(path).is_some_and(|info_path| info_path.is_file())
}

pub fn info_path_of(stored_path: &Path) -> Option<PathBuf> {
    let mut info_name = stored_path.file_name()?.to_os_string();
    info_name.push(".trashinfo");
    Some(stored_path.parent()?.parent()?.join("info").join(info_name))
}

pub fn read_item(stored_path: PathBuf) -> Option<TrashedItem> {
    let info_path = info_path_of(&stored_path)?;
    let info = std::fs::read(&info_path).ok()?;
    let recorded_path = parse_original_path(&info)?;
    let original_path =
        folder_of_relative_paths(info_path.parent()?.parent()?)?.join(recorded_path);
    let deleted_at_ms = deletion_time_ms(&info_path, -1);

    describe_item(stored_path, info_path, original_path, deleted_at_ms)
}

/// Reads the percent-encoded `Path=` line of a `.trashinfo` file.
fn parse_original_path(info: &[u8]) -> Option<PathBuf> {
    let encoded_path = info
        .split(|byte| *byte == b'\n')
        .find_map(|line| line.trim_ascii().strip_prefix(b"Path="))?;
    let path = PathBuf::from(OsString::from_vec(
        urlencoding::decode_binary(encoded_path.trim_ascii()).into_owned(),
    ));
    path.file_name().is_some().then_some(path)
}

/// Paths in a trash folder of a mounted volume are relative to the volume. Its trash is in
/// `<volume>/.Trash-<user>` or `<volume>/.Trash/<user>`.
fn folder_of_relative_paths(trash_folder: &Path) -> Option<&Path> {
    let parent = trash_folder.parent()?;

    if parent.ends_with(".Trash") {
        parent.parent()
    } else {
        Some(parent)
    }
}

pub fn list_for_undo() -> Result<Vec<TrashedItem>, String> {
    list()
}

/// Runs in the background all the time, so it must not touch every mount point like the trash crate
/// does: that would hang on a dead network share and keep automounted ones mounted.
pub fn folders() -> Vec<PathBuf> {
    let mounts = std::fs::read_to_string("/proc/self/mounts").unwrap_or_default();
    let user_id = unsafe { libc::getuid() };
    let home_trash = dirs::data_dir().map(|folder| folder.join("Trash"));

    home_trash
        .into_iter()
        .chain(volume_trash_folders(&mounts, user_id))
        .map(|folder| folder.join("info"))
        .filter(|folder| folder.is_dir())
        .collect()
}

fn volume_trash_folders(mounts: &str, user_id: u32) -> Vec<PathBuf> {
    mounts
        .lines()
        .filter(|line| line.starts_with("/dev/"))
        .filter_map(|line| line.split_whitespace().nth(1))
        .map(|mount_point| PathBuf::from(crate::dir_reader::unescape_mount_field(mount_point)))
        .flat_map(|mount_point| {
            [
                mount_point.join(format!(".Trash-{user_id}")),
                mount_point.join(".Trash").join(user_id.to_string()),
            ]
        })
        .collect()
}

pub fn can_keep_open(_folder: &Path) -> bool {
    true
}

pub fn notify_changed() {}

/// `<trash>/info/<name>.trashinfo` describes `<trash>/files/<name>`.
fn stored_path_of(info_path: &Path) -> Option<PathBuf> {
    let trash_folder = info_path.parent()?.parent()?;
    Some(trash_folder.join("files").join(info_path.file_stem()?))
}

/// The recorded time has whole seconds only. The time of the record itself is more precise, but it
/// is wrong if the trash was copied from elsewhere.
fn deletion_time_ms(info_path: &Path, recorded_seconds: i64) -> u64 {
    let info_modified_ms = std::fs::metadata(info_path)
        .map(|metadata| metadata_modified_time_unix_ms(&metadata))
        .unwrap_or(0);

    match u64::try_from(recorded_seconds) {
        Ok(seconds) if info_modified_ms.abs_diff(seconds * 1000) > 2000 => seconds * 1000,
        _ => info_modified_ms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_trash_folders_of_local_drives_are_watched() {
        let mounts = "/dev/sdb1 /media/user/My\\040Stick vfat rw 0 0\n\
                      systemd-1 /mnt/auto autofs rw 0 0\n\
                      //nas/docs /mnt/docs cifs rw 0 0\n";

        assert_eq!(
            volume_trash_folders(mounts, 1000),
            [
                PathBuf::from("/media/user/My Stick/.Trash-1000"),
                PathBuf::from("/media/user/My Stick/.Trash/1000"),
            ]
        );
    }

    #[test]
    fn the_original_path_of_one_item_is_read_from_its_record() {
        let folder = tempfile::tempdir().unwrap();
        let cases = [
            (".Trash-1000", "docs/a%20b.txt"),
            (".Trash/1000", "docs/a%20b.txt"),
            (
                "Trash",
                &*format!("{}/docs/a%20b.txt", folder.path().display()),
            ),
        ];

        for (trash_folder, recorded_path) in cases {
            let trash_folder = folder.path().join(trash_folder);
            let stored_path = trash_folder.join("files").join("a b.2.txt");
            let info_path = trash_folder.join("info").join("a b.2.txt.trashinfo");
            std::fs::create_dir_all(stored_path.parent().unwrap()).unwrap();
            std::fs::create_dir_all(info_path.parent().unwrap()).unwrap();
            std::fs::write(&stored_path, b"data").unwrap();
            assert!(!is_stored_path(&stored_path));
            std::fs::write(
                &info_path,
                format!("[Trash Info]\nPath={recorded_path}\nDeletionDate=2026-01-02T03:04:05\n"),
            )
            .unwrap();
            assert!(is_stored_path(&stored_path));

            let item = read_item(stored_path).unwrap();
            assert_eq!(
                item.original_path,
                Some(folder.path().join("docs").join("a b.txt"))
            );
        }
    }
}
