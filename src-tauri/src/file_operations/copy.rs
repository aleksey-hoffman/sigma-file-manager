// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Copies one file, link or folder to a path that is still free.

#[cfg(not(any(windows, target_os = "macos")))]
use super::pace::SPEED_LIMITER;
use super::parallel::for_each_item;
use super::resume::Settled;
use super::tracker::{FileProgress, NewItem, TransferError, TransferTracker};
use super::transfer::Stamp;
use super::{
    check_copy_destination, entry_kind, unique_sibling_path, EntryKind, CANCELLED_MESSAGE,
};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn copy_symlink(source: &Path, dest: &Path) -> io::Result<()> {
    #[cfg(windows)]
    let _pinned_folder = crate::guarded_path::pin_folder_of(dest)?;
    let target = fs::read_link(source)?;
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&target, dest)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileTypeExt;

        let meta = fs::symlink_metadata(source)?;
        if !meta.file_type().is_symlink_dir() {
            return std::os::windows::fs::symlink_file(&target, dest);
        }

        match std::os::windows::fs::symlink_dir(&target, dest) {
            Err(error) if symlink_create_failed_use_file_copy_instead(&error) => {
                let absolute_target = match source.parent() {
                    Some(parent) if target.is_relative() => parent.join(&target),
                    _ => target.clone(),
                };
                crate::link_operations::create_junction(&absolute_target, dest, true)
                    .map_err(|_| error)
            }
            result => result,
        }
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (source, dest, target);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "symlinks are not supported on this platform",
        ))
    }
}

fn symlink_create_failed_use_file_copy_instead(error: &io::Error) -> bool {
    #[cfg(windows)]
    {
        matches!(error.raw_os_error(), Some(1314) | Some(5))
    }
    #[cfg(unix)]
    {
        matches!(
            error.kind(),
            io::ErrorKind::PermissionDenied | io::ErrorKind::Unsupported,
        )
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = error;
        false
    }
}

pub(super) fn cancelled_io_error() -> io::Error {
    io::Error::other(CANCELLED_MESSAGE)
}

/// Fails if the destination exists, and leaves nothing there if the copy does not finish.
#[cfg(windows)]
fn copy_file_once(source: &Path, dest: &Path, progress: &FileProgress<'_>) -> io::Result<()> {
    if !crate::guarded_path::is_active() {
        return copy_file_by_path(source, dest, progress);
    }

    let _pinned_source = crate::guarded_path::pin_file(source)?;
    let _pinned_folder = crate::guarded_path::pin_folder_of(dest)?;
    // A link with the name of the copy could make the system write somewhere else.
    let unfinished = crate::guarded_path::random_sibling(dest);
    copy_file_by_path(source, &unfinished, progress)?;
    super::rename_exclusive(&unfinished, dest).inspect_err(|_| {
        let _ = crate::open_folder::remove_item(&unfinished, false);
    })
}

#[cfg(windows)]
fn copy_file_by_path(source: &Path, dest: &Path, progress: &FileProgress<'_>) -> io::Result<()> {
    const PROGRESS_CONTINUE: u32 = 0;
    const PROGRESS_CANCEL: u32 = 1;
    const ERROR_REQUEST_ABORTED: i32 = 1235;
    const COPY_FILE_FAIL_IF_EXISTS: u32 = 1;

    unsafe extern "system" fn progress_routine(
        _total_file_size: i64,
        total_bytes_transferred: i64,
        _stream_size: i64,
        _stream_bytes_transferred: i64,
        _stream_number: u32,
        _callback_reason: u32,
        _source_file: *mut std::ffi::c_void,
        _destination_file: *mut std::ffi::c_void,
        data: *const std::ffi::c_void,
    ) -> u32 {
        let progress = unsafe { &*(data as *const FileProgress<'_>) };

        if progress.is_cancelled() {
            return PROGRESS_CANCEL;
        }

        progress.advance_to(total_bytes_transferred.max(0) as u64);

        if progress.is_cancelled() {
            PROGRESS_CANCEL
        } else {
            PROGRESS_CONTINUE
        }
    }

    let source_wide = crate::utils::windows_api_path(source);
    let dest_wide = crate::utils::windows_api_path(dest);
    let progress_pointer: *const FileProgress<'_> = progress;
    let copied = unsafe {
        super::CopyFileExW(
            source_wide.as_ptr(),
            dest_wide.as_ptr(),
            Some(progress_routine),
            progress_pointer.cast(),
            std::ptr::null_mut(),
            COPY_FILE_FAIL_IF_EXISTS,
        )
    };

    if copied != 0 {
        return Ok(());
    }

    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(ERROR_REQUEST_ABORTED) {
        return Err(cancelled_io_error());
    }
    Err(error)
}

/// Fails if the destination exists, and leaves nothing there if the copy does not finish.
#[cfg(not(any(windows, target_os = "macos")))]
fn copy_file_once(source: &Path, dest: &Path, progress: &FileProgress<'_>) -> io::Result<()> {
    use std::io::Read;

    let mut source_file = fs::File::open(source)?;
    let metadata = source_file.metadata()?;
    let mut dest_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(dest)?;
    let mut copy = || {
        let mut copied_bytes = 0u64;

        loop {
            if progress.is_cancelled() {
                return Err(cancelled_io_error());
            }

            let step = SPEED_LIMITER.step_bytes();
            let chunk_bytes = io::copy(&mut (&mut source_file).take(step), &mut dest_file)?;
            if chunk_bytes == 0 {
                break;
            }
            copied_bytes += chunk_bytes;
            progress.advance_to(copied_bytes);
        }

        // Some mounted file systems keep neither, and the content is still copied.
        let _ = dest_file.set_permissions(metadata.permissions());
        if let Ok(modified) = metadata.modified() {
            let _ = dest_file.set_modified(modified);
        }
        Ok(())
    };
    let result = copy();

    if result.is_err() {
        let _ = fs::remove_file(dest);
    }
    result
}

/// Fails if the destination exists, and leaves nothing there if the copy does not finish.
///
/// `fs::copy` can't do this: when the file exists, it is overwritten.
#[cfg(target_os = "macos")]
fn copy_file_once(source: &Path, dest: &Path, progress: &FileProgress<'_>) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    use std::os::unix::ffi::OsStrExt;

    if progress.is_cancelled() {
        return Err(cancelled_io_error());
    }

    let source_file = fs::File::open(source)?;
    let dest_text = std::ffi::CString::new(dest.as_os_str().as_bytes())?;
    // Shares the blocks with the original where the file system can. It never replaces a file.
    let is_cloned = unsafe {
        libc::fclonefileat(
            source_file.as_raw_fd(),
            libc::AT_FDCWD,
            dest_text.as_ptr(),
            0,
        )
    } == 0;
    if is_cloned {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    if error.kind() == io::ErrorKind::AlreadyExists {
        return Err(error);
    }

    copy_file_content(&source_file, dest, progress)
}

/// For another drive, or for a file system that can't share blocks.
#[cfg(target_os = "macos")]
fn copy_file_content(
    source_file: &fs::File,
    dest: &Path,
    progress: &FileProgress<'_>,
) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    /// Smaller files don't push much else out of the cache.
    const UNCACHED_FILE_BYTES: u64 = 16 * 1024 * 1024;

    extern "C" fn on_progress(
        what: libc::c_int,
        stage: libc::c_int,
        state: libc::copyfile_state_t,
        _source: *const libc::c_char,
        _dest: *const libc::c_char,
        data: *mut libc::c_void,
    ) -> libc::c_int {
        let progress = unsafe { &*(data as *const FileProgress<'_>) };

        if what == libc::COPYFILE_COPY_DATA && stage == libc::COPYFILE_PROGRESS {
            let mut copied: libc::off_t = 0;
            unsafe {
                libc::copyfile_state_get(
                    state,
                    libc::COPYFILE_STATE_COPIED as u32,
                    std::ptr::from_mut(&mut copied).cast(),
                )
            };
            progress.advance_to(copied.max(0) as u64);
        }

        if progress.is_cancelled() {
            libc::COPYFILE_QUIT
        } else {
            libc::COPYFILE_CONTINUE
        }
    }

    let metadata = source_file.metadata()?;
    let dest_file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(metadata.permissions().mode())
        .open(dest)?;
    let result = unsafe {
        if metadata.len() >= UNCACHED_FILE_BYTES {
            libc::fcntl(source_file.as_raw_fd(), libc::F_NOCACHE, 1);
            libc::fcntl(dest_file.as_raw_fd(), libc::F_NOCACHE, 1);
        }
        let state = libc::copyfile_state_alloc();
        libc::copyfile_state_set(
            state,
            libc::COPYFILE_STATE_STATUS_CB as u32,
            on_progress as *const () as *const libc::c_void,
        );
        libc::copyfile_state_set(
            state,
            libc::COPYFILE_STATE_STATUS_CTX as u32,
            std::ptr::from_ref(progress).cast(),
        );
        let status = libc::fcopyfile(
            source_file.as_raw_fd(),
            dest_file.as_raw_fd(),
            state,
            libc::COPYFILE_METADATA | libc::COPYFILE_DATA,
        );
        let error = io::Error::last_os_error();
        libc::copyfile_state_free(state);
        if status == 0 {
            Ok(())
        } else {
            Err(error)
        }
    };

    result.map_err(|error| {
        // The file is the one that was created above.
        let _ = fs::remove_file(dest);
        if progress.is_cancelled() {
            cancelled_io_error()
        } else {
            error
        }
    })
}

fn copy_file_resilient(source: &Path, dest: &Path, progress: &FileProgress<'_>) -> io::Result<()> {
    #[cfg(windows)]
    {
        for attempt in 0u32..6 {
            if attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(20 * attempt as u64));
            }
            match copy_file_once(source, dest, progress) {
                Ok(()) => return Ok(()),
                Err(error) => {
                    let is_transient =
                        matches!(error.raw_os_error(), Some(32) | Some(33) | Some(5));
                    if !is_transient || attempt == 5 {
                        return Err(error);
                    }
                }
            }
        }
        unreachable!()
    }
    #[cfg(not(windows))]
    {
        copy_file_once(source, dest, progress)
    }
}

fn copy_file(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    metadata: &fs::Metadata,
) -> Result<Option<Stamp>, TransferError> {
    let size = metadata.len();
    let _turn = tracker.workers.wait_for_turn(size);
    tracker.wait_while_paused();
    tracker.check_cancel()?;
    let progress = tracker.start_file(source, size);
    let id = tracker.note_start(dest);
    copy_file_resilient(source, dest, &progress).map_err(|error| {
        // An error about the source would otherwise be reported with the name of the copy.
        let failed_path = if fs::File::open(source).is_err() {
            source
        } else {
            dest
        };
        TransferError::from_io(failed_path, &error)
    })?;
    let stamp = Stamp::read(dest).ok();
    tracker.note_done(id, Stamp::version_of(metadata), stamp.as_ref());
    progress.finish();
    Ok(stamp)
}

/// Reading a pipe or a device would never end.
fn is_special_file(source: &Path, metadata: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        let _ = source;
        !metadata.is_file() && !metadata.file_type().is_symlink()
    }
    #[cfg(not(unix))]
    {
        let _ = (source, metadata);
        false
    }
}

pub(super) struct CopiedLeaf {
    /// Differs from the wanted path when a resumed transfer finds something else there.
    pub path: PathBuf,
    pub stamp: Option<Stamp>,
}

pub(super) fn same_link(source: &Path, dest: &Path) -> bool {
    match (fs::read_link(source), fs::read_link(dest)) {
        (Ok(source_target), Ok(dest_target)) => source_target == dest_target,
        _ => false,
    }
}

/// Copies a file or a link. A link is copied as a link where the system allows that.
pub(super) fn copy_leaf(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    new_item: Option<&NewItem>,
) -> Result<CopiedLeaf, TransferError> {
    tracker.check_cancel()?;
    let metadata =
        fs::symlink_metadata(source).map_err(|error| TransferError::from_io(source, &error))?;
    let written = |path: &Path, stamp: Option<Stamp>| {
        if let Some(new_item) = new_item {
            new_item.add_written(path, stamp.as_ref());
        }
        CopiedLeaf {
            path: path.to_owned(),
            stamp,
        }
    };
    let settled = if tracker.is_resumed() && !is_special_file(source, &metadata) {
        tracker.settle_file(source, dest)?
    } else {
        Settled::Free(dest.to_owned())
    };
    let path = match settled {
        Settled::Done(path) => return Ok(written(&path, Stamp::read(&path).ok())),
        Settled::Free(path) => path,
    };
    if path != dest {
        tracker.note_item(source, &path);
    }
    let dest = path.as_path();

    if !metadata.file_type().is_symlink() {
        if is_special_file(source, &metadata) {
            return Err(format!("{}: Not a regular file", source.display()).into());
        }
        return Ok(written(dest, copy_file(tracker, source, dest, &metadata)?));
    }

    match copy_symlink(source, dest) {
        Ok(()) => {
            tracker.set_current_item(source);
            tracker.finish_item();
            Ok(written(dest, Stamp::read(dest).ok()))
        }
        Err(error) if symlink_create_failed_use_file_copy_instead(&error) => {
            if source.is_dir() {
                check_copy_destination(source, dest)?;
                copy_dir(tracker, source, dest, new_item)?;
                Ok(CopiedLeaf {
                    path: dest.to_owned(),
                    stamp: Stamp::read(dest).ok(),
                })
            } else {
                let target =
                    fs::metadata(source).map_err(|error| TransferError::from_io(source, &error))?;
                Ok(written(dest, copy_file(tracker, source, dest, &target)?))
            }
        }
        Err(error) => Err(TransferError::from_io(dest, &error)),
    }
}

/// Copies a folder to a new one. An entry that fails is recorded and the others are still copied.
pub(super) fn copy_dir(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    new_item: Option<&NewItem>,
) -> Result<(), TransferError> {
    tracker.check_cancel()?;
    let is_new = !(tracker.is_resumed() && reuse_dir(dest));
    if is_new {
        create_dir_like(source, dest)?;
    }
    let stamp = new_item.and_then(|_| Stamp::read(dest).ok());
    let result = copy_dir_entries(tracker, source, dest, new_item);
    if is_new && remove_if_cancelled(&result, dest) {
        return result;
    }
    if let Some(new_item) = new_item {
        new_item.add_written(dest, stamp.as_ref());
    }
    result
}

/// A folder without anything in it is no use after a cancel. Returns whether it's gone.
pub(super) fn remove_if_cancelled<T>(result: &Result<T, TransferError>, folder: &Path) -> bool {
    // This fails when something is in the folder.
    matches!(result, Err(TransferError::Cancelled)) && fs::remove_dir(folder).is_ok()
}

fn copy_dir_entries(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    new_item: Option<&NewItem>,
) -> Result<(), TransferError> {
    let entries = read_dir_entries(source)?;

    if entries.is_empty() {
        tracker.finish_item();
    }

    for_each_item(tracker, source, dest, &entries, |entry| {
        let source_path = entry.path();
        let dest_path = dest.join(entry.file_name());
        let result = if entry_kind(&source_path) == EntryKind::Dir {
            free_dir_path(tracker, &source_path, dest_path.clone())
                .and_then(|target| copy_dir(tracker, &source_path, &target, new_item))
        } else {
            copy_leaf(tracker, &source_path, &dest_path, new_item).map(|_| ())
        };

        // A cancel is not a failure, and it ends the other items too.
        if let Err(error) = result {
            tracker.fail(&source_path, Some(&dest_path), error);
        }
    });
    tracker.check_cancel()?;

    finish_dir(source, dest);
    Ok(())
}

/// A resumed transfer goes on in a folder that it created before.
pub(super) fn reuse_dir(dest: &Path) -> bool {
    if entry_kind(dest) != EntryKind::Dir {
        return false;
    }
    // A finished folder has the mode of the source, which can forbid to write into it.
    #[cfg(unix)]
    if let Ok(metadata) = fs::metadata(dest) {
        use std::os::unix::fs::PermissionsExt;
        let mode = metadata.permissions().mode();
        if mode & 0o700 != 0o700 {
            let _ = fs::set_permissions(dest, fs::Permissions::from_mode(mode | 0o700));
        }
    }
    true
}

/// Somebody can have put a file where a resumed transfer wants its folder.
pub(super) fn free_dir_path(
    tracker: &TransferTracker,
    source: &Path,
    dest: PathBuf,
) -> Result<PathBuf, TransferError> {
    let dest = tracker
        .resumed_item(source)
        .map_or(dest, |item| item.target.clone());
    if !tracker.is_resumed() || entry_kind(&dest) != EntryKind::Leaf {
        return Ok(dest);
    }
    let free_path = unique_sibling_path(&dest)?;
    tracker.note_item(source, &free_path);
    Ok(free_path)
}

pub(super) fn read_dir_entries(directory: &Path) -> Result<Vec<fs::DirEntry>, TransferError> {
    fs::read_dir(directory)
        .and_then(|entries| entries.collect())
        .map_err(|error| TransferError::from_io(directory, &error))
}

/// Creates a folder that gets the mode of the source, but stays writable until `finish_dir`.
pub(super) fn create_dir_like(source: &Path, dest: &Path) -> Result<(), TransferError> {
    #[cfg(unix)]
    let created = {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        let source_mode = fs::metadata(source).map_or(0o777, |folder| folder.permissions().mode());
        fs::DirBuilder::new()
            .mode((source_mode & 0o777) | 0o700)
            .create(dest)
    };
    #[cfg(not(unix))]
    let created = {
        let _ = source;
        #[cfg(windows)]
        let _pinned_folder = crate::guarded_path::pin_folder_of(dest)
            .map_err(|error| TransferError::from_io(dest, &error))?;
        fs::create_dir(dest)
    };

    created.map_err(|error| TransferError::from_io(dest, &error))
}

/// Gives a file what `copy_file_once` gives it besides its content.
pub(super) fn copy_file_details(
    source: &Path,
    dest: &Path,
    dest_file: &fs::File,
) -> io::Result<()> {
    let metadata = fs::metadata(source)?;

    #[cfg(target_os = "macos")]
    {
        use std::os::unix::ffi::OsStrExt;
        let path_text = |path: &Path| std::ffi::CString::new(path.as_os_str().as_bytes());
        let (source_text, dest_text) = (path_text(source)?, path_text(dest)?);
        unsafe {
            libc::copyfile(
                source_text.as_ptr(),
                dest_text.as_ptr(),
                std::ptr::null_mut(),
                libc::COPYFILE_METADATA,
            )
        };
    }
    // Some mounted file systems keep neither, and the content is still copied.
    #[cfg(unix)]
    {
        let _ = dest;
        let _ = dest_file.set_permissions(metadata.permissions());
    }
    if let Ok(modified) = metadata.modified() {
        let _ = dest_file.set_modified(modified);
    }
    #[cfg(windows)]
    copy_attributes(&metadata, dest);
    Ok(())
}

#[cfg(windows)]
fn copy_attributes(metadata: &fs::Metadata, dest: &Path) {
    use std::os::windows::fs::MetadataExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        SetFileAttributesW, FILE_ATTRIBUTE_ARCHIVE, FILE_ATTRIBUTE_HIDDEN,
        FILE_ATTRIBUTE_NOT_CONTENT_INDEXED, FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_SYSTEM,
        FILE_FLAGS_AND_ATTRIBUTES,
    };

    let copied_attributes = FILE_ATTRIBUTE_ARCHIVE
        | FILE_ATTRIBUTE_HIDDEN
        | FILE_ATTRIBUTE_NOT_CONTENT_INDEXED
        | FILE_ATTRIBUTE_READONLY
        | FILE_ATTRIBUTE_SYSTEM;
    let attributes = metadata.file_attributes() & copied_attributes.0;

    if attributes != 0 {
        let dest_wide = crate::utils::windows_api_path(dest);
        let _ = unsafe {
            SetFileAttributesW(
                PCWSTR(dest_wide.as_ptr()),
                FILE_FLAGS_AND_ATTRIBUTES(attributes),
            )
        };
    }
}

/// Gives a copied folder the attributes and the modified time of the source. This comes after the
/// content is written, because writing changes the time and a read-only folder can refuse it.
/// Not every file system stores these, so a failure does not fail the copy.
pub(super) fn finish_dir(source: &Path, dest: &Path) {
    let Ok(metadata) = fs::metadata(source) else {
        return;
    };

    #[cfg(windows)]
    {
        use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::Storage::FileSystem::{
            FileBasicInfo, SetFileInformationByHandle, FILE_ATTRIBUTE_ARCHIVE,
            FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_NOT_CONTENT_INDEXED, FILE_ATTRIBUTE_READONLY,
            FILE_ATTRIBUTE_SYSTEM, FILE_BASIC_INFO, FILE_FLAG_BACKUP_SEMANTICS,
            FILE_FLAG_OPEN_REPARSE_POINT, FILE_WRITE_ATTRIBUTES,
        };

        let copied_attributes = FILE_ATTRIBUTE_ARCHIVE
            | FILE_ATTRIBUTE_HIDDEN
            | FILE_ATTRIBUTE_NOT_CONTENT_INDEXED
            | FILE_ATTRIBUTE_READONLY
            | FILE_ATTRIBUTE_SYSTEM;
        // What is zero is left as it is.
        let info = FILE_BASIC_INFO {
            LastWriteTime: metadata.last_write_time() as i64,
            FileAttributes: metadata.file_attributes() & copied_attributes.0,
            ..Default::default()
        };
        let opened = fs::OpenOptions::new()
            .access_mode(FILE_WRITE_ATTRIBUTES.0)
            .custom_flags((FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).0)
            .open(dest)
            .and_then(|folder| {
                crate::guarded_path::check_opened(&folder, dest)?;
                Ok(folder)
            });

        if let Ok(folder) = opened {
            let _ = unsafe {
                SetFileInformationByHandle(
                    HANDLE(folder.as_raw_handle()),
                    FileBasicInfo,
                    std::ptr::from_ref(&info).cast(),
                    std::mem::size_of_val(&info) as u32,
                )
            };
        }
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        // A set-group-ID bit comes from the destination folder and has to stay.
        let inherited_bits = fs::metadata(dest).map_or(0, |folder| folder.permissions().mode());
        let mode = (metadata.permissions().mode() & 0o777) | (inherited_bits & 0o7000);

        if let (Ok(folder), Ok(modified)) = (fs::File::open(dest), metadata.modified()) {
            let _ = folder.set_modified(modified);
        }
        let _ = fs::set_permissions(dest, fs::Permissions::from_mode(mode));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::path_entry_exists;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use std::time::{Duration, SystemTime};

    #[test]
    fn cancelled_file_copy_leaves_no_partial_file() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("big.bin");
        let dest = temp.path().join("copy.bin");
        fs::write(&source, vec![7u8; 4 * 1024 * 1024]).unwrap();
        let tracker = TransferTracker::new(Arc::new(AtomicBool::new(true)));

        let progress = tracker.start_file(&source, 4 * 1024 * 1024);
        assert!(copy_file_once(&source, &dest, &progress).is_err());

        assert!(!path_entry_exists(&dest));
    }

    #[test]
    fn a_copied_file_is_complete_and_never_replaces_another_one() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("big.bin");
        let dest = temp.path().join("copy.bin");
        let contents: Vec<u8> = (0..3 * 1024 * 1024)
            .map(|index| (index % 251) as u8)
            .collect();
        fs::write(&source, &contents).unwrap();
        let tracker = TransferTracker::default();

        copy_leaf(&tracker, &source, &dest, None).unwrap();

        assert_eq!(fs::read(&dest).unwrap(), contents);
        assert_eq!(tracker.copied_bytes(), contents.len() as u64);

        fs::write(&dest, b"newer").unwrap();
        assert!(copy_leaf(&tracker, &source, &dest, None).is_err());
        assert_eq!(fs::read(&dest).unwrap(), b"newer");
        assert_eq!(tracker.copied_bytes(), contents.len() as u64);
    }

    #[test]
    fn only_one_of_many_copies_gets_the_name() {
        // The larger size is over the limit for files that are copied without the cache.
        for size in [10, 17 * 1024 * 1024] {
            for _ in 0..if size == 10 { 50 } else { 2 } {
                let temp = tempfile::tempdir().unwrap();
                let dest = temp.path().join("copy.bin");
                let start = std::sync::Barrier::new(4);
                let copied: Vec<Option<u8>> = std::thread::scope(|scope| {
                    let copies: Vec<_> = (0..4u8)
                        .map(|index| {
                            let source = temp.path().join(index.to_string());
                            fs::write(&source, vec![index; size]).unwrap();
                            let (start, dest) = (&start, &dest);
                            scope.spawn(move || {
                                let tracker = TransferTracker::default();
                                let progress = tracker.start_file(&source, size as u64);
                                start.wait();
                                match copy_file_once(&source, dest, &progress) {
                                    Ok(()) => Some(index),
                                    Err(error) => {
                                        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
                                        None
                                    }
                                }
                            })
                        })
                        .collect();
                    copies
                        .into_iter()
                        .map(|copy| copy.join().unwrap())
                        .collect()
                });

                let winners: Vec<u8> = copied.into_iter().flatten().collect();
                assert_eq!(winners.len(), 1);
                assert!(fs::read(&dest).unwrap() == vec![winners[0]; size]);
            }
        }
    }

    /// A copy to another drive, which can't share the blocks.
    #[cfg(target_os = "macos")]
    #[test]
    fn a_file_that_is_not_cloned_is_whole_and_keeps_its_details() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source.bin");
        let dest = temp.path().join("copy.bin");
        let old_time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_500_000_000);
        for size in [0, 10, 17 * 1024 * 1024] {
            let content: Vec<u8> = (0..size).map(|index| (index % 251) as u8).collect();
            fs::write(&source, &content).unwrap();
            let tagged = std::process::Command::new("xattr")
                .args(["-w", "com.example.note", "hello"])
                .arg(&source)
                .status()
                .unwrap();
            assert!(tagged.success());
            let file = fs::File::options().write(true).open(&source).unwrap();
            file.set_modified(old_time).unwrap();
            fs::set_permissions(&source, fs::Permissions::from_mode(0o444)).unwrap();

            let source_file = fs::File::open(&source).unwrap();
            let tracker = TransferTracker::default();
            let progress = tracker.start_file(&source, size);
            copy_file_content(&source_file, &dest, &progress).unwrap();
            assert_eq!(tracker.copied_bytes(), size);
            let error = copy_file_content(&source_file, &dest, &progress).unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);

            assert!(fs::read(&dest).unwrap() == content);
            let metadata = fs::metadata(&dest).unwrap();
            assert_eq!(metadata.modified().unwrap(), old_time);
            assert_eq!(metadata.permissions().mode() & 0o777, 0o444);
            let note = std::process::Command::new("xattr")
                .args(["-p", "com.example.note"])
                .arg(&dest)
                .output()
                .unwrap();
            assert_eq!(note.stdout, b"hello\n");

            fs::remove_file(&source).unwrap();
            fs::remove_file(&dest).unwrap();
        }
    }

    #[test]
    fn a_copied_folder_keeps_its_modified_time() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("dest");
        fs::create_dir_all(source.join("nested")).unwrap();
        fs::write(source.join("nested/file"), b"data").unwrap();
        let old_time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_500_000_000);
        for folder in [source.join("nested"), source.clone()] {
            crate::file_operations::tests::set_folder_modified(&folder, old_time);
        }

        copy_dir(&TransferTracker::default(), &source, &dest, None).unwrap();

        for folder in [dest.join("nested"), dest] {
            assert_eq!(fs::metadata(folder).unwrap().modified().unwrap(), old_time);
        }
    }

    #[cfg(windows)]
    #[test]
    fn copied_and_moved_folders_keep_their_attributes() {
        use crate::file_operations::transfer::{copy_then_remove, MoveLog};
        use std::os::windows::fs::MetadataExt;

        const READ_ONLY_HIDDEN_SYSTEM: u32 = 1 | 2 | 4;
        let attributes = |path: &Path| fs::metadata(path).unwrap().file_attributes() & 7;
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let icon_folder = source.join("with icon");
        fs::create_dir_all(&icon_folder).unwrap();
        fs::write(icon_folder.join("desktop.ini"), b"[.ShellClassInfo]").unwrap();
        for path in [icon_folder.join("desktop.ini"), icon_folder] {
            let status = std::process::Command::new("attrib")
                .args(["+r", "+h", "+s"])
                .arg(path)
                .status()
                .unwrap();
            assert!(status.success());
        }

        let copied = temp.path().join("copied");
        let moved = temp.path().join("moved");
        copy_dir(&TransferTracker::default(), &source, &copied, None).unwrap();
        let tracker = TransferTracker::default();
        copy_then_remove(&tracker, &source, &moved, None, &mut MoveLog::default()).unwrap();

        assert_eq!(tracker.failed_count(), 0);
        assert!(!source.exists());
        for folder in [copied, moved] {
            let folder = folder.join("with icon");
            assert_eq!(attributes(&folder), READ_ONLY_HIDDEN_SYSTEM);
            assert_eq!(
                attributes(&folder.join("desktop.ini")),
                READ_ONLY_HIDDEN_SYSTEM
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_private_folder_stays_private() {
        use std::os::unix::fs::PermissionsExt;
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("dest");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("file"), b"data").unwrap();
        fs::set_permissions(&source, fs::Permissions::from_mode(0o500)).unwrap();

        copy_dir(&TransferTracker::default(), &source, &dest, None).unwrap();

        let mode = fs::metadata(&dest).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o500);
        assert_eq!(fs::read(dest.join("file")).unwrap(), b"data");
        for folder in [source, dest] {
            fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
}
