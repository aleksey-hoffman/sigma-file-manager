// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::TrashedItem;
use std::collections::HashMap;
use std::ffi::{CStr, CString, OsString};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};

const ORIGINAL_PATH_ATTRIBUTE: &CStr = c"com.sigma-file-manager.original-path";

/// Finder can take an item out of the trash and trash it, or another one with the same name, again.
/// It doesn't clear this record, so the record is valid only for the item and the time it was made
/// for.
struct TrashRecord {
    original_path: PathBuf,
    file_id: u64,
    added_time_ns: i64,
}

/// Records by the path in the trash. Undo needs them because reading the trash folder requires Full
/// Disk Access, and because some files can't hold the attribute.
static TRASHED_THIS_SESSION: LazyLock<Mutex<HashMap<PathBuf, TrashRecord>>> =
    LazyLock::new(Mutex::default);

/// macOS doesn't tell other apps where a trashed item came from, so it is stored with the item.
pub fn record_trashed_item(original_path: &Path, stored_path: PathBuf) {
    let added_time_ns = added_time_ns(&stored_path);
    write_original_path_attribute(&stored_path, original_path, added_time_ns);

    if let Ok(metadata) = std::fs::symlink_metadata(&stored_path) {
        TRASHED_THIS_SESSION
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                stored_path,
                TrashRecord {
                    original_path: original_path.to_path_buf(),
                    file_id: metadata.ino(),
                    added_time_ns,
                },
            );
    }
}

pub fn forget_trashed_item(stored_path: &Path, restored_path: &Path) {
    if let Some(path) = path_to_cstring(restored_path) {
        unsafe {
            libc::removexattr(
                path.as_ptr(),
                ORIGINAL_PATH_ATTRIBUTE.as_ptr(),
                libc::XATTR_NOFOLLOW,
            )
        };
    }

    TRASHED_THIS_SESSION
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(stored_path);
}

pub fn list() -> Result<Vec<TrashedItem>, String> {
    let mut items = Vec::new();

    if let Some(home_trash) = home_trash().filter(|folder| folder.exists()) {
        items.extend(
            list_folder(&home_trash)
                .map_err(|error| format!("{}: {error}", home_trash.display()))?,
        );
    }

    for folder in volume_trash_folders() {
        items.extend(list_folder(&folder).unwrap_or_default());
    }

    Ok(items)
}

pub fn list_for_undo() -> Result<Vec<TrashedItem>, String> {
    let stored_paths: Vec<PathBuf> = TRASHED_THIS_SESSION
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .keys()
        .cloned()
        .collect();

    Ok(stored_paths.into_iter().filter_map(read_item).collect())
}

pub fn folders() -> Vec<PathBuf> {
    home_trash()
        .filter(|folder| folder.exists())
        .into_iter()
        .chain(volume_trash_folders())
        .collect()
}

pub fn can_keep_open(_folder: &Path) -> bool {
    true
}

pub fn notify_changed() {}

fn home_trash() -> Option<PathBuf> {
    dirs::home_dir().map(|home| home.join(".Trash"))
}

fn volume_trash_folders() -> Vec<PathBuf> {
    let user_id = unsafe { libc::getuid() }.to_string();

    std::fs::read_dir("/Volumes")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|volume| volume.file_type().is_ok_and(|file_type| file_type.is_dir()))
        .map(|volume| volume.path().join(".Trashes").join(&user_id))
        .filter(|folder| folder.is_dir())
        .collect()
}

fn list_folder(folder: &Path) -> std::io::Result<Vec<TrashedItem>> {
    Ok(std::fs::read_dir(folder)?
        .flatten()
        .filter(|entry| entry.file_name() != ".DS_Store" && entry.file_name() != ".localized")
        .filter_map(|entry| read_item(entry.path()))
        .collect())
}

pub fn is_stored_path(path: &Path) -> bool {
    let Some(folder) = path.parent() else {
        return false;
    };

    home_trash().as_deref() == Some(folder)
        || folder
            .parent()
            .is_some_and(|parent| parent.ends_with(".Trashes"))
}

/// macOS keeps no record next to the item.
pub fn info_path_of(_stored_path: &Path) -> Option<PathBuf> {
    None
}

pub fn read_item(stored_path: PathBuf) -> Option<TrashedItem> {
    let metadata = std::fs::symlink_metadata(&stored_path).ok()?;
    let changed_at_ms = metadata.ctime() * 1000 + metadata.ctime_nsec() / 1_000_000;
    let added_time_ns = added_time_ns(&stored_path);
    let recorded_path = TRASHED_THIS_SESSION
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&stored_path)
        .filter(|record| record.file_id == metadata.ino() && record.added_time_ns == added_time_ns)
        .map(|record| record.original_path.clone());

    Some(TrashedItem {
        original_path: recorded_path
            .or_else(|| read_original_path_attribute(&stored_path, added_time_ns)),
        info_path: None,
        size: (!metadata.is_dir()).then(|| metadata.len()),
        deleted_at_ms: u64::try_from(changed_at_ms).unwrap_or(0),
        stored_path,
    })
}

fn path_to_cstring(path: &Path) -> Option<CString> {
    CString::new(path.as_os_str().as_bytes()).ok()
}

/// When the item was moved into the folder it is in, or 0 on volumes that don't store it.
fn added_time_ns(path: &Path) -> i64 {
    #[repr(C, packed(4))]
    struct AddedTime {
        length: u32,
        time: libc::timespec,
    }

    let Some(path) = path_to_cstring(path) else {
        return 0;
    };
    let mut requested = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_ADDEDTIME,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };
    let mut added = AddedTime {
        length: 0,
        time: libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        },
    };
    let status = unsafe {
        libc::getattrlist(
            path.as_ptr(),
            (&raw mut requested).cast(),
            (&raw mut added).cast(),
            size_of::<AddedTime>(),
            libc::FSOPT_NOFOLLOW,
        )
    };

    if status != 0 || (added.length as usize) < size_of::<AddedTime>() {
        return 0;
    }

    let time = added.time;
    time.tv_sec
        .saturating_mul(1_000_000_000)
        .saturating_add(time.tv_nsec)
}

/// The value is the time the item was trashed and its original path: `<nanoseconds>:<path>`.
fn write_original_path_attribute(stored_path: &Path, original_path: &Path, added_time_ns: i64) {
    let Some(path) = path_to_cstring(stored_path) else {
        return;
    };
    let mut value = format!("{added_time_ns}:").into_bytes();
    value.extend(original_path.as_os_str().as_bytes());
    let result = unsafe {
        libc::setxattr(
            path.as_ptr(),
            ORIGINAL_PATH_ATTRIBUTE.as_ptr(),
            value.as_ptr().cast(),
            value.len(),
            0,
            libc::XATTR_NOFOLLOW,
        )
    };

    if result != 0 {
        log::debug!(
            "Could not store the original path of {}: {}",
            stored_path.display(),
            std::io::Error::last_os_error()
        );
    }
}

fn read_original_path_attribute(stored_path: &Path, added_time_ns: i64) -> Option<PathBuf> {
    let path = path_to_cstring(stored_path)?;
    let mut value = vec![0u8; libc::PATH_MAX as usize * 4];
    let length = unsafe {
        libc::getxattr(
            path.as_ptr(),
            ORIGINAL_PATH_ATTRIBUTE.as_ptr(),
            value.as_mut_ptr().cast(),
            value.len(),
            0,
            libc::XATTR_NOFOLLOW,
        )
    };
    value.truncate(usize::try_from(length).ok()?);
    let recorded_path = value.strip_prefix(format!("{added_time_ns}:").as_bytes())?;
    let original_path = PathBuf::from(OsString::from_vec(recorded_path.to_vec()));

    (original_path.is_absolute() && original_path.file_name().is_some()).then_some(original_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recycle_bin::restore_original_paths;
    use std::fs;
    use std::sync::atomic::AtomicBool;

    fn trash(path: &Path) {
        assert_eq!(
            crate::recycle_bin::move_to_trash(&[path], &AtomicBool::new(false)),
            vec![Ok(true)]
        );
    }

    fn restore(path: &Path) -> Result<(), String> {
        let outcome = restore_original_paths(&[path.to_string_lossy().into_owned()], 0..=u64::MAX)?;
        if let Some(path) = outcome.missing_paths.into_iter().next() {
            return Err(format!("Not found in the trash: {path}"));
        }
        let failure = outcome.failures.into_iter().next();
        failure.map_or(Ok(()), |(_, error)| Err(error))
    }

    fn stored_path_of(original_path: &Path) -> PathBuf {
        TRASHED_THIS_SESSION
            .lock()
            .unwrap()
            .iter()
            .find(|(_, record)| record.original_path == original_path)
            .map(|(stored_path, _)| stored_path.clone())
            .unwrap()
    }

    #[test]
    fn the_original_path_survives_a_restart_and_is_removed_on_restore() {
        let temp = tempfile::tempdir().unwrap();
        let file_path = temp.path().join("sfm-restore-attribute.txt");
        fs::write(&file_path, b"data").unwrap();
        trash(&file_path);

        let stored_path = stored_path_of(&file_path);
        assert_eq!(
            read_original_path_attribute(&stored_path, added_time_ns(&stored_path)),
            Some(file_path.clone())
        );

        restore(&file_path).unwrap();
        assert_eq!(fs::read(&file_path).unwrap(), b"data");
        assert!(!has_original_path_attribute(&file_path));
    }

    fn has_original_path_attribute(path: &Path) -> bool {
        let path = path_to_cstring(path).unwrap();
        let length = unsafe {
            libc::getxattr(
                path.as_ptr(),
                ORIGINAL_PATH_ATTRIBUTE.as_ptr(),
                std::ptr::null_mut(),
                0,
                0,
                libc::XATTR_NOFOLLOW,
            )
        };
        length >= 0
    }

    #[test]
    fn a_record_is_ignored_after_finder_put_the_item_back() {
        let temp = tempfile::tempdir().unwrap();
        let file_path = temp.path().join("sfm-put-back.txt");
        fs::write(&file_path, b"data").unwrap();
        trash(&file_path);
        let stored_path = stored_path_of(&file_path);

        fs::rename(&stored_path, &file_path).unwrap();
        fs::rename(&file_path, &stored_path).unwrap();
        assert_eq!(read_item(stored_path.clone()).unwrap().original_path, None);

        fs::remove_file(&stored_path).unwrap();
        fs::write(&stored_path, b"another file").unwrap();
        assert_eq!(read_item(stored_path.clone()).unwrap().original_path, None);
        fs::remove_file(&stored_path).unwrap();
    }

    #[test]
    fn restore_keeps_similar_names_apart() {
        let temp = tempfile::tempdir().unwrap();
        let report = temp.path().join("sfm-restore-report.txt");
        let report_final = temp.path().join("sfm-restore-report final.txt");
        fs::write(&report, b"report").unwrap();
        fs::write(&report_final, b"report-final").unwrap();
        trash(&report);
        trash(&report_final);

        restore(&report).unwrap();
        assert_eq!(fs::read(&report).unwrap(), b"report");
        assert!(!report_final.exists());
        restore(&report_final).unwrap();
        assert_eq!(fs::read(&report_final).unwrap(), b"report-final");
    }

    #[test]
    fn restore_uses_the_original_folder() {
        let temp = tempfile::tempdir().unwrap();
        let first_dir = temp.path().join("one");
        let second_dir = temp.path().join("two");
        fs::create_dir_all(&first_dir).unwrap();
        fs::create_dir_all(&second_dir).unwrap();
        let first = first_dir.join("sfm-restore-same.txt");
        let second = second_dir.join("sfm-restore-same.txt");
        fs::write(&first, b"one").unwrap();
        fs::write(&second, b"two").unwrap();
        trash(&first);
        trash(&second);

        restore(&first).unwrap();
        assert_eq!(fs::read(&first).unwrap(), b"one");
        assert!(!second.exists());
        restore(&second).unwrap();
        assert_eq!(fs::read(&second).unwrap(), b"two");
    }

    #[test]
    fn restore_refuses_when_the_original_path_exists() {
        let temp = tempfile::tempdir().unwrap();
        let file_path = temp.path().join("sfm-restore-collision.txt");
        fs::write(&file_path, b"original").unwrap();
        trash(&file_path);
        fs::write(&file_path, b"replacement").unwrap();

        assert!(restore(&file_path).unwrap_err().contains("already exists"));
        assert_eq!(fs::read(&file_path).unwrap(), b"replacement");
    }

    #[test]
    fn restore_fails_when_the_trashed_item_is_gone() {
        let temp = tempfile::tempdir().unwrap();
        let file_path = temp.path().join("sfm-restore-gone.txt");
        fs::write(&file_path, b"gone").unwrap();
        trash(&file_path);
        fs::remove_file(stored_path_of(&file_path)).unwrap();

        assert!(restore(&file_path)
            .unwrap_err()
            .contains("Not found in the trash"));
        assert!(!file_path.exists());
    }
}
