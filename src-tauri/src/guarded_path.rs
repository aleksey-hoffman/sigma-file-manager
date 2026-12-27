// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Keeps the administrator helper on the paths it was asked to change.
//!
//! Any program of the user can turn a folder into a link while the helper works, and a path would
//! then lead to a different place, like a system folder. The checks are only on in the helper:
//! an item is opened first, the system tells where the opened item really is, and the item and
//! the folders above it are held open, so none of them can be renamed or deleted meanwhile. A
//! folder that has something in it can't be turned into a link either.

use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::{GENERIC_WRITE, HANDLE};
use windows::Win32::Storage::FileSystem::{
    FileAttributeTagInfo, GetFileInformationByHandleEx, GetFinalPathNameByHandleW, DELETE,
    FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_TAG_INFO, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_DELETE_ON_CLOSE, FILE_FLAG_OPEN_REPARSE_POINT, FILE_GENERIC_READ,
    FILE_LIST_DIRECTORY, FILE_NAME_NORMALIZED, FILE_SHARE_READ, FILE_SHARE_WRITE,
};

const NAME_SURROGATE_TAG: u32 = 0x2000_0000;

static IS_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Holds an item open, so the path to it can't change.
pub struct Pin {
    item: File,
    _folders: Vec<File>,
}

pub fn activate() {
    IS_ACTIVE.store(true, Ordering::Relaxed);
}

pub fn is_active() -> bool {
    IS_ACTIVE.load(Ordering::Relaxed)
}

/// A name that nobody can guess and prepare a link for.
pub fn random_name() -> String {
    let random = || RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", random(), random())
}

pub fn random_sibling(path: &Path) -> PathBuf {
    path.with_file_name(format!(".sfm-{}", random_name()))
}

fn comparable(path: &str) -> String {
    let path = path.replace('/', "\\");
    let path = match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => path.strip_prefix(r"\\?\").unwrap_or(&path).to_owned(),
    };
    path.trim_end_matches('\\').to_lowercase()
}

fn real_path(file: &File) -> io::Result<String> {
    let handle = HANDLE(file.as_raw_handle());
    let mut buffer = vec![0u16; 512];

    loop {
        let length = unsafe { GetFinalPathNameByHandleW(handle, &mut buffer, FILE_NAME_NORMALIZED) }
            as usize;

        if length == 0 {
            return Err(io::Error::last_os_error());
        }
        if length < buffer.len() {
            return Ok(String::from_utf16_lossy(&buffer[..length]));
        }
        buffer.resize(length + 1, 0);
    }
}

fn is_at(file: &File, path: &Path) -> io::Result<bool> {
    Ok(comparable(&real_path(file)?) == comparable(&path.to_string_lossy()))
}

fn require_at(file: &File, path: &Path) -> io::Result<()> {
    if is_at(file, path)? {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "The path leads through a link: {}",
            path.display()
        )))
    }
}

fn is_link(file: &File) -> io::Result<bool> {
    let mut tag = FILE_ATTRIBUTE_TAG_INFO::default();
    unsafe {
        GetFileInformationByHandleEx(
            HANDLE(file.as_raw_handle()),
            FileAttributeTagInfo,
            std::ptr::from_mut(&mut tag).cast::<c_void>(),
            std::mem::size_of_val(&tag) as u32,
        )
    }
    .map_err(|_| io::Error::last_os_error())?;
    Ok(tag.ReparseTag & NAME_SURROGATE_TAG != 0)
}

/// Whether the folder is where its path says, without a link on the way.
pub fn is_direct(folder: &Path) -> io::Result<bool> {
    let opened = OpenOptions::new()
        .access_mode(0)
        .custom_flags((FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).0)
        .open(folder)?;
    Ok(!is_link(&opened)? && is_at(&opened, folder)?)
}

/// Call it before anything is changed through the opened item.
pub fn check_opened(file: &File, path: &Path) -> io::Result<()> {
    if is_active() {
        require_at(file, path)
    } else {
        Ok(())
    }
}

fn hold(options: &mut OpenOptions, path: &Path) -> io::Result<Pin> {
    // A folder that is open without sharing deletes can't be renamed or deleted.
    let folders = path
        .ancestors()
        .skip(1)
        .filter(|folder| folder.file_name().is_some())
        .map(|folder| {
            OpenOptions::new()
                .access_mode(FILE_LIST_DIRECTORY.0)
                .share_mode((FILE_SHARE_READ | FILE_SHARE_WRITE).0)
                .custom_flags((FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).0)
                .open(folder)
        })
        .collect::<io::Result<_>>()?;
    let item = options.open(path)?;
    require_at(&item, path)?;
    Ok(Pin {
        item,
        _folders: folders,
    })
}

fn hold_file(path: &Path) -> io::Result<Pin> {
    let pin = hold(
        OpenOptions::new()
            .access_mode(FILE_GENERIC_READ.0)
            .share_mode((FILE_SHARE_READ | FILE_SHARE_WRITE).0)
            .custom_flags((FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).0),
        path,
    )?;

    if is_link(&pin.item)? {
        return Err(io::Error::other(format!("Not a file: {}", path.display())));
    }
    Ok(pin)
}

/// An empty folder can be turned into a link while it is open, so a hidden file is kept in it.
fn hold_folder_of(path: &Path) -> io::Result<Pin> {
    hold(
        OpenOptions::new()
            .write(true)
            .access_mode(GENERIC_WRITE.0 | DELETE.0)
            .share_mode(FILE_SHARE_READ.0)
            .create_new(true)
            .attributes(FILE_ATTRIBUTE_HIDDEN.0)
            .custom_flags(FILE_FLAG_DELETE_ON_CLOSE.0),
        &random_sibling(path),
    )
}

/// Call it before a file is read by its path, and keep the pin until it was read.
pub fn pin_file(path: &Path) -> io::Result<Option<Pin>> {
    is_active().then(|| hold_file(path)).transpose()
}

/// Call it before something is created at `path`, and keep the pin until it is there.
pub fn pin_folder_of(path: &Path) -> io::Result<Option<Pin>> {
    is_active().then(|| hold_folder_of(path)).transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn paths_are_compared_the_way_windows_does() {
        let same = |left: &str, right: &str| comparable(left) == comparable(right);

        assert!(same(r"\\?\C:\Program Files\App", "c:/program files/app/"));
        assert!(same(r"\\?\UNC\server\share\a", r"\\Server\share\a"));
        assert!(!same(r"\\?\C:\Windows\a", r"C:\Users\a"));
    }

    #[test]
    fn a_folder_behind_a_link_is_noticed() {
        let temp = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(temp.path()).unwrap();
        let system = root.join("system");
        let link = root.join("link");
        fs::create_dir_all(system.join("inner")).unwrap();
        fs::write(system.join("file.txt"), b"data").unwrap();
        crate::permanent_delete::tests::link_folder(&system, &link);
        let open = |path: PathBuf| File::open(path).unwrap();

        assert!(is_direct(&system).unwrap());
        assert!(is_direct(&system.join("inner")).unwrap());
        assert!(!is_direct(&link).unwrap());
        assert!(!is_direct(&link.join("inner")).unwrap());
        assert!(is_at(&open(system.join("file.txt")), &system.join("file.txt")).unwrap());
        assert!(!is_at(&open(link.join("file.txt")), &link.join("file.txt")).unwrap());
    }

    #[test]
    fn a_held_item_keeps_its_folders_in_place() {
        let temp = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(temp.path()).unwrap();
        let folder = root.join("folder");
        let inner = folder.join("inner");
        let file = inner.join("file.txt");
        fs::create_dir_all(&inner).unwrap();
        fs::write(&file, b"data").unwrap();

        for hold in [hold_file, hold_folder_of] {
            let pin = hold(&file).unwrap();
            assert!(fs::rename(&inner, folder.join("other")).is_err());
            assert!(fs::rename(&folder, root.join("other")).is_err());
            assert_eq!(fs::read(&file).unwrap(), b"data");
            fs::write(inner.join("new.txt"), b"new").unwrap();
            drop(pin);
            assert_eq!(fs::read_dir(&inner).unwrap().count(), 2);
        }

        fs::rename(&folder, root.join("other")).unwrap();
    }
}
