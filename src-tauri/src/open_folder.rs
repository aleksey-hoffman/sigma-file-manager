// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::ffi::OsStr;
use std::fs::{File, OpenOptions};
use std::io::{Error, Result};
use std::path::Path;

/// A folder that is kept open while its contents are deleted. Items are opened and removed
/// through it by name instead of by path, so another program can't redirect the delete to a
/// different place by swapping a folder for a link.
pub struct OpenFolder(File);

#[cfg(unix)]
mod platform {
    use super::*;
    use std::ffi::CString;
    use std::os::fd::{AsRawFd, FromRawFd};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::OpenOptionsExt;

    const OPEN_FLAGS: i32 = libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;

    impl OpenFolder {
        pub fn open(path: &Path) -> Result<Self> {
            OpenOptions::new()
                .read(true)
                .custom_flags(OPEN_FLAGS)
                .open(path)
                .map(Self)
        }

        pub fn open_folder(&self, name: &OsStr) -> Result<Self> {
            let name = CString::new(name.as_bytes())?;
            let descriptor = unsafe {
                libc::openat(
                    self.0.as_raw_fd(),
                    name.as_ptr(),
                    libc::O_RDONLY | OPEN_FLAGS,
                )
            };

            if descriptor < 0 {
                return Err(Error::last_os_error());
            }

            Ok(Self(unsafe { File::from_raw_fd(descriptor) }))
        }

        pub fn remove(&self, name: &OsStr, is_folder: bool) -> Result<()> {
            let name = CString::new(name.as_bytes())?;
            let flags = if is_folder { libc::AT_REMOVEDIR } else { 0 };

            if unsafe { libc::unlinkat(self.0.as_raw_fd(), name.as_ptr(), flags) } == 0 {
                Ok(())
            } else {
                Err(Error::last_os_error())
            }
        }
    }

    pub fn remove_item(path: &Path, is_folder: bool) -> Result<()> {
        if is_folder {
            std::fs::remove_dir(path)
        } else {
            std::fs::remove_file(path)
        }
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::ffi::c_void;
    use std::io::ErrorKind;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::{AsRawHandle, FromRawHandle};
    use windows::core::PWSTR;
    use windows::Wdk::Foundation::OBJECT_ATTRIBUTES;
    use windows::Wdk::Storage::FileSystem::{
        NtOpenFile, FILE_DIRECTORY_FILE, FILE_OPEN_FOR_BACKUP_INTENT, FILE_OPEN_REPARSE_POINT,
        FILE_SYNCHRONOUS_IO_NONALERT,
    };
    use windows::Win32::Foundation::{RtlNtStatusToDosError, HANDLE, UNICODE_STRING};
    use windows::Win32::Storage::FileSystem::{
        FileDispositionInfo, FileDispositionInfoEx, SetFileInformationByHandle, DELETE,
        FILE_DISPOSITION_FLAG_DELETE, FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE,
        FILE_DISPOSITION_FLAG_POSIX_SEMANTICS, FILE_DISPOSITION_INFO, FILE_DISPOSITION_INFO_EX,
        FILE_DISPOSITION_INFO_EX_FLAGS, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        FILE_LIST_DIRECTORY, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ,
        FILE_SHARE_WRITE, FILE_WRITE_ATTRIBUTES, SYNCHRONIZE,
    };
    use windows::Win32::System::IO::IO_STATUS_BLOCK;

    const LIST_ACCESS: u32 = FILE_LIST_DIRECTORY.0 | FILE_READ_ATTRIBUTES.0 | SYNCHRONIZE.0;
    const DELETE_ACCESS: u32 = DELETE.0 | SYNCHRONIZE.0;
    const CHANGE_ACCESS: u32 = DELETE_ACCESS | FILE_READ_ATTRIBUTES.0 | FILE_WRITE_ATTRIBUTES.0;

    fn open_path(path: &Path, access: u32) -> Result<File> {
        let item = OpenOptions::new()
            .access_mode(access)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0 | FILE_FLAG_OPEN_REPARSE_POINT.0)
            .open(path)?;
        crate::guarded_path::check_opened(&item, path)?;
        Ok(item)
    }

    fn open_in_folder(folder: &File, name: &OsStr, access: u32, options: u32) -> Result<File> {
        let mut name: Vec<u16> = name.encode_wide().collect();
        let name_bytes = u16::try_from(name.len() * 2).map_err(|_| ErrorKind::InvalidFilename)?;
        let name = UNICODE_STRING {
            Length: name_bytes,
            MaximumLength: name_bytes,
            Buffer: PWSTR(name.as_mut_ptr()),
        };
        let attributes = OBJECT_ATTRIBUTES {
            Length: std::mem::size_of::<OBJECT_ATTRIBUTES>() as u32,
            RootDirectory: HANDLE(folder.as_raw_handle()),
            ObjectName: &name,
            ..Default::default()
        };
        let mut handle = HANDLE::default();
        let mut io_status = IO_STATUS_BLOCK::default();
        let status = unsafe {
            NtOpenFile(
                &mut handle,
                access,
                &attributes,
                &mut io_status,
                (FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE).0,
                (FILE_OPEN_REPARSE_POINT
                    | FILE_OPEN_FOR_BACKUP_INTENT
                    | FILE_SYNCHRONOUS_IO_NONALERT)
                    .0
                    | options,
            )
        };

        if status.is_err() {
            let code = unsafe { RtlNtStatusToDosError(status) };
            return Err(Error::from_raw_os_error(code as i32));
        }

        Ok(unsafe { File::from_raw_handle(handle.0) })
    }

    fn mark_deleted(item: &File) -> windows::core::Result<()> {
        let handle = HANDLE(item.as_raw_handle());
        let posix = FILE_DISPOSITION_INFO_EX {
            Flags: FILE_DISPOSITION_INFO_EX_FLAGS(
                FILE_DISPOSITION_FLAG_DELETE.0
                    | FILE_DISPOSITION_FLAG_POSIX_SEMANTICS.0
                    | FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE.0,
            ),
        };

        unsafe {
            SetFileInformationByHandle(
                handle,
                FileDispositionInfoEx,
                &posix as *const _ as *const c_void,
                std::mem::size_of_val(&posix) as u32,
            )
        }
        .or_else(|_| {
            let basic = FILE_DISPOSITION_INFO {
                DeleteFile: true.into(),
            };

            unsafe {
                SetFileInformationByHandle(
                    handle,
                    FileDispositionInfo,
                    &basic as *const _ as *const c_void,
                    std::mem::size_of_val(&basic) as u32,
                )
            }
        })
    }

    fn delete_opened(item: &File) -> Result<()> {
        mark_deleted(item)
            .map_err(|error| Error::from_raw_os_error((error.code().0 & 0xFFFF) as i32))
    }

    /// NTFS deletes read-only items, but FAT32 and exFAT refuse until the attribute is cleared.
    fn remove_opened(open: impl Fn(u32) -> Result<File>) -> Result<()> {
        let error = match open(DELETE_ACCESS).and_then(|item| delete_opened(&item)) {
            Err(error) if error.kind() == ErrorKind::PermissionDenied => error,
            result => return result,
        };
        let Ok(item) = open(CHANGE_ACCESS) else {
            return Err(error);
        };
        let original = item.metadata()?.permissions();

        if !original.readonly() {
            return Err(error);
        }

        let mut writable = original.clone();
        writable.set_readonly(false);
        item.set_permissions(writable)?;

        delete_opened(&item).inspect_err(|_| {
            let _ = item.set_permissions(original);
        })
    }

    impl OpenFolder {
        fn from_file(folder: File) -> Result<Self> {
            if folder.metadata()?.is_dir() {
                Ok(Self(folder))
            } else {
                Err(ErrorKind::NotADirectory.into())
            }
        }

        pub fn open(path: &Path) -> Result<Self> {
            open_path(path, LIST_ACCESS).and_then(Self::from_file)
        }

        pub fn open_folder(&self, name: &OsStr) -> Result<Self> {
            open_in_folder(&self.0, name, LIST_ACCESS, FILE_DIRECTORY_FILE.0)
                .and_then(Self::from_file)
        }

        pub fn remove(&self, name: &OsStr, _is_folder: bool) -> Result<()> {
            remove_opened(|access| open_in_folder(&self.0, name, access, 0))
        }
    }

    pub fn remove_item(path: &Path, _is_folder: bool) -> Result<()> {
        remove_opened(|access| open_path(path, access))
    }
}

pub use platform::remove_item;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::permanent_delete::tests::link_folder;
    use std::fs;

    #[test]
    fn a_folder_swapped_for_a_link_does_not_redirect_the_delete() {
        let temp = tempfile::tempdir().unwrap();
        let documents = temp.path().join("documents");
        let tree = temp.path().join("tree");
        let sub = tree.join("sub");
        fs::create_dir(&documents).unwrap();
        fs::write(documents.join("report.txt"), b"keep").unwrap();
        fs::create_dir_all(&sub).unwrap();
        fs::write(sub.join("report.txt"), b"delete").unwrap();
        let open_tree = OpenFolder::open(&tree).unwrap();
        let open_sub = open_tree.open_folder(OsStr::new("sub")).unwrap();

        fs::rename(&sub, temp.path().join("moved-away")).unwrap();
        link_folder(&documents, &sub);

        open_sub.remove(OsStr::new("report.txt"), false).unwrap();
        assert!(open_tree.open_folder(OsStr::new("sub")).is_err());
        assert!(OpenFolder::open(&sub).is_err());
        assert!(!temp.path().join("moved-away/report.txt").exists());
        assert_eq!(fs::read(documents.join("report.txt")).unwrap(), b"keep");
    }
}
