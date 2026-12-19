// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::{
    copy_leaf, ensure_replace_keeps_source, entry_kind, is_cancel_requested, is_regular_file,
    rename_exclusive, should_fallback_to_copy_delete, CancelFlag, EntryKind, CANCELLED_MESSAGE,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

fn check_cancel(cancel: CancelFlag<'_>) -> Result<(), String> {
    if is_cancel_requested(cancel) {
        return Err(CANCELLED_MESSAGE.into());
    }
    Ok(())
}

fn staging_dir(dest: &Path) -> Result<tempfile::TempDir, String> {
    tempfile::Builder::new()
        .prefix(".sfm-")
        .tempdir_in(dest.parent().ok_or("Missing destination parent")?)
        .map_err(|error| error.to_string())
}

// A directory or a change of type cannot portably replace an existing entry in one rename.
// Keep the backup outside automatic cleanup until installation or restoration succeeds.
fn install(from: &Path, dest: &Path, replace: bool) -> std::io::Result<()> {
    if !replace {
        return rename_exclusive(from, dest);
    }
    if is_regular_file(from) && is_regular_file(dest) {
        return fs::rename(from, dest);
    }
    let backup_dir = staging_dir(dest).map_err(std::io::Error::other)?;
    let backup = backup_dir.path().join("previous");
    rename_exclusive(dest, &backup)?;
    let dir = backup_dir.keep();
    if let Err(error) = rename_exclusive(from, dest) {
        if let Err(restore) = rename_exclusive(&backup, dest) {
            return Err(std::io::Error::other(format!(
                "{error}. Could not restore {} ({restore}). Original saved at {}",
                dest.display(),
                backup.display()
            )));
        }
        let _ = fs::remove_dir(dir);
        return Err(error);
    }
    crate::utils::remove_dir_or_file(&backup).map_err(|e| {
        std::io::Error::other(format!(
            "Replacement installed. Could not remove backup {}: {e}",
            backup.display()
        ))
    })?;
    let _ = fs::remove_dir(dir);
    Ok(())
}

pub(super) fn replace_copy(
    cancel: CancelFlag<'_>,
    source: &Path,
    dest: &Path,
) -> Result<(), String> {
    ensure_replace_keeps_source(source, dest)?;
    let stage = staging_dir(dest)?;
    let output = stage.path().join("incoming");
    copy_tree(cancel, source, &output, &mut None, &mut |_| Ok(()))?;
    check_cancel(cancel)?;
    install(&output, dest, true).map_err(|e| e.to_string())
}

#[derive(PartialEq, Eq)]
struct Stamp {
    identity: (u64, u64),
    kind: fs::FileType,
    size: u64,
    modified: Option<SystemTime>,
}

#[cfg(windows)]
fn identity(path: &Path, _: &fs::Metadata) -> std::io::Result<(u64, u64)> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{
        GetFileInformationByHandle, BY_HANDLE_FILE_INFORMATION, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_REPARSE_POINT,
    };
    let file = fs::OpenOptions::new()
        .access_mode(0)
        .custom_flags((FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).0)
        .open(path)?;
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    unsafe { GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut info)? };
    Ok((
        info.dwVolumeSerialNumber.into(),
        (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
    ))
}

#[cfg(unix)]
fn identity(_: &Path, metadata: &fs::Metadata) -> std::io::Result<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    Ok((metadata.dev(), metadata.ino()))
}

fn stamp(path: &Path) -> Result<Stamp, String> {
    let capture = || -> std::io::Result<Stamp> {
        let meta = fs::symlink_metadata(path)?;
        Ok(Stamp {
            identity: identity(path, &meta)?,
            kind: meta.file_type(),
            size: if meta.is_dir() { 0 } else { meta.len() },
            modified: if meta.is_dir() {
                None
            } else {
                Some(meta.modified()?)
            },
        })
    };
    capture().map_err(|e| format!("{}: {e}", path.display()))
}

struct CopiedEntry {
    source: PathBuf,
    before: Stamp,
    output: Stamp,
}

fn copy_tree(
    cancel: CancelFlag<'_>,
    source: &Path,
    dest: &Path,
    journal: &mut Option<Vec<CopiedEntry>>,
    report: &mut dyn FnMut(&Path) -> Result<(), String>,
) -> Result<(), String> {
    check_cancel(cancel)?;
    let before = journal.as_ref().map(|_| stamp(source)).transpose()?;
    if entry_kind(source) == EntryKind::Dir {
        fs::create_dir(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
        let entries = fs::read_dir(source)
            .and_then(|items| items.collect::<Result<Vec<_>, _>>())
            .map_err(|e| format!("{}: {e}", source.display()))?;
        if entries.is_empty() {
            report(source)?;
        }
        for item in entries {
            copy_tree(
                cancel,
                &item.path(),
                &dest.join(item.file_name()),
                journal,
                report,
            )?;
        }
    } else {
        if crate::utils::path_entry_exists(dest) {
            return Err(format!("Destination already exists: {}", dest.display()));
        }
        copy_leaf(cancel, source, dest)?;
    }
    if let (Some(entries), Some(before)) = (journal, before) {
        let output = stamp(dest)?;
        if before.kind.is_file() && (!output.kind.is_file() || before.size != output.size) {
            return Err(format!("Incomplete copy of {}", source.display()));
        }
        let leaf = !before.kind.is_dir();
        entries.push(CopiedEntry {
            source: source.into(),
            before,
            output,
        });
        if leaf {
            report(source)?;
        }
    }
    Ok(())
}

fn copy_then_remove(
    cancel: CancelFlag<'_>,
    source: &Path,
    dest: &Path,
    replace: bool,
    report: &mut dyn FnMut(&Path) -> Result<(), String>,
) -> Result<(), String> {
    let stage = replace.then(|| staging_dir(dest)).transpose()?;
    let output = stage.as_ref().map(|dir| dir.path().join("incoming"));
    let mut journal = Some(Vec::new());
    copy_tree(
        cancel,
        source,
        output.as_deref().unwrap_or(dest),
        &mut journal,
        report,
    )?;
    check_cancel(cancel)?;
    let entries = journal.unwrap();
    for entry in &entries {
        if stamp(&entry.source)? != entry.before {
            return Err(format!(
                "Source changed during copy: {}",
                entry.source.display()
            ));
        }
    }
    check_cancel(cancel)?;
    if let Some(output) = output {
        install(&output, dest, true).map_err(|e| e.to_string())?;
    }

    // Children precede their parents. Never recursively delete a live source tree.
    for entry in entries {
        check_cancel(cancel)?;
        let path = &entry.source;
        let relative = path.strip_prefix(source).map_err(|e| e.to_string())?;
        let target = if relative.as_os_str().is_empty() {
            dest.to_owned()
        } else {
            dest.join(relative)
        };
        if stamp(&target)? != entry.output || stamp(path)? != entry.before {
            return Err(format!("File changed during move, kept {}", path.display()));
        }
        let result = if entry.before.kind.is_dir() {
            fs::remove_dir(path)
        } else if entry.before.kind.is_symlink() {
            crate::utils::remove_symlink(
                path,
                &fs::symlink_metadata(path).map_err(|e| e.to_string())?,
            )
        } else {
            fs::remove_file(path)
        };
        result.map_err(|e| format!("Copy completed, could not remove {}: {e}", path.display()))?;
    }
    Ok(())
}

pub(super) fn move_entry(
    cancel: CancelFlag<'_>,
    source: &Path,
    dest: &Path,
    replace: bool,
    report: &mut dyn FnMut(&Path) -> Result<(), String>,
) -> Result<(), String> {
    check_cancel(cancel)?;
    if replace {
        ensure_replace_keeps_source(source, dest)?;
    }
    match install(source, dest, replace) {
        Ok(()) => Ok(()),
        Err(error) if should_fallback_to_copy_delete(&error, source, dest) => {
            copy_then_remove(cancel, source, dest, replace, report)
        }
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_keeps_late_children_and_reports_incomplete_cleanup() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("output");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("original"), b"original").unwrap();
        let result = copy_then_remove(None, &source, &dest, false, &mut |_| {
            fs::write(source.join("arrived"), b"new").unwrap();
            Ok(())
        });
        assert!(result.is_err());
        assert_eq!(fs::read(source.join("arrived")).unwrap(), b"new");
        assert_eq!(fs::read(dest.join("original")).unwrap(), b"original");
        assert!(!source.join("original").exists());
    }

    #[test]
    fn replacement_keeps_both_originals_if_source_changes_before_commit() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("output");
        fs::write(&source, b"first").unwrap();
        fs::write(&dest, b"previous").unwrap();
        assert!(copy_then_remove(None, &source, &dest, true, &mut |_| {
            fs::write(&source, b"second version").unwrap();
            Ok(())
        })
        .is_err());
        assert_eq!(fs::read(&source).unwrap(), b"second version");
        assert_eq!(fs::read(&dest).unwrap(), b"previous");
        copy_then_remove(None, &source, &dest, true, &mut |_| Ok(())).unwrap();
        assert!(!source.exists());
        assert_eq!(fs::read(&dest).unwrap(), b"second version");
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
    }

    #[test]
    fn cleanup_preserves_source_if_output_disappears() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("output");
        fs::write(&source, b"original").unwrap();
        assert!(copy_then_remove(None, &source, &dest, false, &mut |_| {
            fs::remove_file(&dest).unwrap();
            Ok(())
        })
        .is_err());
        assert_eq!(fs::read(&source).unwrap(), b"original");
    }

    #[test]
    fn failed_type_change_restores_nonempty_directory() {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("folder");
        fs::create_dir(&dest).unwrap();
        fs::write(dest.join("child"), b"keep").unwrap();
        assert!(install(&temp.path().join("missing"), &dest, true).is_err());
        assert_eq!(fs::read(dest.join("child")).unwrap(), b"keep");
        let source = temp.path().join("incoming");
        fs::write(&source, b"replace").unwrap();
        replace_copy(None, &source, &dest).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"replace");
    }

    #[cfg(windows)]
    #[test]
    fn locked_move_does_not_destroy_destination() {
        use std::os::windows::fs::OpenOptionsExt;
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("output");
        fs::write(&source, b"new").unwrap();
        fs::write(&dest, b"old").unwrap();
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&source)
            .unwrap();
        assert!(move_entry(None, &source, &dest, true, &mut |_| Ok(())).is_err());
        assert_eq!(fs::read(&source).unwrap(), b"new");
        assert_eq!(fs::read(&dest).unwrap(), b"old");
        drop(lock);
        move_entry(None, &source, &dest, true, &mut |_| Ok(())).unwrap();
        assert!(!source.exists());
        assert_eq!(fs::read(&dest).unwrap(), b"new");
    }
}
