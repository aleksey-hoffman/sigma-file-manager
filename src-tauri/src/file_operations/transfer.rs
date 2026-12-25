// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::{
    copy_leaf, ensure_replace_keeps_source, entry_kind, is_cancel_requested, rename_exclusive,
    should_fallback_to_copy_delete, CancelFlag, EntryKind, CANCELLED_MESSAGE,
};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::SystemTime;

fn check_cancel(cancel: CancelFlag<'_>) -> Result<(), String> {
    if is_cancel_requested(cancel) {
        return Err(CANCELLED_MESSAGE.into());
    }
    Ok(())
}

// A watcher can refresh the destination between copying and installation.
// Exclude only live scratch directories. A retained backup must stay visible.
static STAGES: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);
const STAGE_PREFIX: &str = ".sfm-";

struct StageRegistration(PathBuf);

impl Drop for StageRegistration {
    fn drop(&mut self) {
        STAGES
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&self.0);
    }
}

struct Stage {
    directory: tempfile::TempDir,
    _registration: StageRegistration,
}

pub(crate) fn is_active_stage(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.as_encoded_bytes().starts_with(STAGE_PREFIX.as_bytes()))
        && STAGES
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(path)
}

fn staging_dir(dest: &Path) -> Result<Stage, String> {
    let mut stages = STAGES.lock().unwrap_or_else(|e| e.into_inner());
    let directory = tempfile::Builder::new()
        .prefix(STAGE_PREFIX)
        .tempdir_in(dest.parent().ok_or("Missing destination parent")?)
        .map_err(|error| error.to_string())?;
    let path = directory.path().to_owned();
    stages.insert(path.clone());
    Ok(Stage {
        directory,
        _registration: StageRegistration(path),
    })
}

// A replacement is approved for the entry shown in the conflict dialog, not
// for every future occupant of that path. Include descendants for type changes.
fn reviewed_tree(
    root: &Path,
    check: &dyn Fn() -> Result<(), String>,
) -> Result<(String, Vec<(PathBuf, Stamp)>), String> {
    use sha2::{Digest, Sha256};
    let mut digest = Sha256::new();
    let mut pending = vec![root.to_owned()];
    let mut entries = Vec::new();
    while let Some(path) = pending.pop() {
        check()?;
        let version = stamp(&path)?;
        if version.kind.is_dir() {
            let failure = |e| format!("{}: {e}", path.display());
            let mut children = Vec::new();
            for item in fs::read_dir(&path).map_err(failure)? {
                check()?;
                children.push(item.map_err(failure)?.path());
            }
            children.sort_unstable();
            pending.extend(children);
        }
        let name = path
            .strip_prefix(root)
            .unwrap()
            .as_os_str()
            .as_encoded_bytes();
        digest.update(name.len().to_le_bytes());
        digest.update(name);
        digest.update(version.token());
        entries.push((path, version));
    }
    Ok((
        digest
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect(),
        entries,
    ))
}

pub(super) fn review(path: &Path) -> Result<String, String> {
    review_with_cancel(None, path)
}

pub(super) fn review_with_cancel(cancel: CancelFlag<'_>, path: &Path) -> Result<String, String> {
    reviewed_tree(path, &|| check_cancel(cancel)).map(|(version, _)| version)
}

pub(super) fn item_version(path: &Path) -> Result<String, String> {
    stamp(path).map(|version| version.token())
}

fn remove_checked(path: &Path, expected: &Stamp) -> Result<(), String> {
    if stamp(path)? != *expected {
        return Err(format!("Item changed, kept {}", path.display()));
    }
    let result = if expected.kind.is_dir() {
        fs::remove_dir(path)
    } else if expected.kind.is_symlink() {
        crate::utils::remove_symlink(
            path,
            &fs::symlink_metadata(path).map_err(|e| e.to_string())?,
        )
    } else {
        fs::remove_file(path)
    };
    result.map_err(|e| format!("{}: {e}", path.display()))
}

// A successful rename is final, even if deleting the old backup fails.
#[must_use]
pub(super) struct Installed {
    pub cleanup: Result<(), String>,
}

fn install(
    from: &Path,
    dest: &Path,
    expected: Option<&str>,
    check: impl Fn() -> Result<(), String>,
) -> std::io::Result<Installed> {
    use std::io::Error;
    let Some(expected) = expected else {
        check().map_err(Error::other)?;
        rename_exclusive(from, dest)?;
        return Ok(Installed { cleanup: Ok(()) });
    };
    let changed = || {
        Error::other(format!(
            "Destination changed. Review {} again.",
            dest.display()
        ))
    };
    if reviewed_tree(dest, &check).map_err(Error::other)?.0 != expected {
        return Err(changed());
    }
    check().map_err(Error::other)?;

    // Never let TempDir recursively clean a displaced item on an error path.
    let backup_dir = staging_dir(dest).map_err(Error::other)?;
    let dir = backup_dir.directory.keep();
    let backup = dir.join("previous");
    if let Err(error) = rename_exclusive(dest, &backup) {
        let _ = fs::remove_dir(dir);
        return Err(error);
    }
    let commit = || {
        let (actual, entries) = reviewed_tree(&backup, &check).map_err(Error::other)?;
        if actual != expected {
            return Err(changed());
        }
        check().map_err(Error::other)?;
        rename_exclusive(from, dest)?;
        Ok(entries)
    };
    let entries = match commit() {
        Ok(entries) => entries,
        Err(error) => {
            if let Err(restore) = rename_exclusive(&backup, dest) {
                return Err(Error::other(format!(
                    "{error}. Could not restore {} ({restore}). Original saved at {}",
                    dest.display(),
                    backup.display()
                )));
            }
            let _ = fs::remove_dir(dir);
            return Err(error);
        }
    };
    #[cfg(test)]
    if let Some(after_install) = tests::AFTER_INSTALL.take() {
        after_install(&backup);
    }
    // Do not recursively erase files added to the old directory during install.
    let cleanup = entries
        .into_iter()
        .rev()
        .try_for_each(|(path, version)| remove_checked(&path, &version))
        .and_then(|()| fs::remove_dir(&dir).map_err(|e| e.to_string()))
        .map_err(|e| {
            format!(
                "Replacement installed. Could not remove backup {}: {e}",
                dir.display()
            )
        });
    Ok(Installed { cleanup })
}

pub(super) fn replace_copy(
    cancel: CancelFlag<'_>,
    source: &Path,
    dest: &Path,
    expected: &str,
) -> Result<Installed, String> {
    ensure_replace_keeps_source(source, dest)?;
    let stage = staging_dir(dest)?;
    let output = stage.directory.path().join("incoming");
    let mut entries = Vec::new();
    copy_tree(cancel, source, &output, &mut entries, &mut |_| Ok(()))?;
    verify_copy(cancel, &entries)?;
    install(&output, dest, Some(expected), || check_cancel(cancel)).map_err(|e| e.to_string())
}

#[derive(PartialEq, Eq)]
struct Stamp {
    identity: (u64, u64),
    kind: fs::FileType,
    size: u64,
    modified: Option<SystemTime>,
    created: Option<SystemTime>,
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

impl Stamp {
    fn token(&self) -> String {
        format!(
            "{:?}:{}:{}:{}:{:?}:{:?}",
            self.kind, self.identity.0, self.identity.1, self.size, self.modified, self.created
        )
    }
}

fn stamp(path: &Path) -> Result<Stamp, String> {
    let capture = || -> std::io::Result<Stamp> {
        let meta = fs::symlink_metadata(path)?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
            if meta.is_dir() && meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
                return Err(std::io::Error::other(
                    "Cannot safely traverse a directory reparse point",
                ));
            }
        }
        Ok(Stamp {
            identity: identity(path, &meta)?,
            kind: meta.file_type(),
            // Windows can inherit creation time from a previous occupant on rename.
            created: if cfg!(windows) {
                None
            } else {
                meta.created().ok()
            },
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
    unit: bool,
    target: PathBuf,
    source: PathBuf,
    before: Stamp,
    output: Stamp,
}

fn copy_tree(
    cancel: CancelFlag<'_>,
    source: &Path,
    dest: &Path,
    journal: &mut Vec<CopiedEntry>,
    report: &mut dyn FnMut(&Path) -> Result<(), String>,
) -> Result<(), String> {
    check_cancel(cancel)?;
    let before = stamp(source)?;
    let unit;
    if entry_kind(source) == EntryKind::Dir {
        fs::create_dir(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
        let entries = fs::read_dir(source)
            .and_then(|items| items.collect::<Result<Vec<_>, _>>())
            .map_err(|e| format!("{}: {e}", source.display()))?;
        unit = entries.is_empty();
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
        unit = true;
        if crate::utils::path_entry_exists(dest) {
            return Err(format!("Destination already exists: {}", dest.display()));
        }
        copy_leaf(cancel, source, dest)?;
    }
    {
        let output = stamp(dest)?;
        if before.kind.is_file() && (!output.kind.is_file() || before.size != output.size) {
            return Err(format!("Incomplete copy of {}", source.display()));
        }

        journal.push(CopiedEntry {
            unit,
            target: dest.to_owned(),
            source: source.into(),
            before,
            output,
        });
        if unit {
            report(source)?;
        }
    }
    Ok(())
}

fn verify_copy(cancel: CancelFlag<'_>, entries: &[CopiedEntry]) -> Result<(), String> {
    for entry in entries {
        check_cancel(cancel)?;
        if stamp(&entry.source)? != entry.before {
            return Err(format!(
                "Source changed during copy: {}",
                entry.source.display()
            ));
        }
        if stamp(&entry.target)? != entry.output {
            return Err(format!(
                "Destination changed during copy: {}",
                entry.target.display()
            ));
        }
    }
    check_cancel(cancel)
}

#[derive(Default)]
pub(super) struct MoveLog {
    pub paths: Vec<super::MovedPathPair>,
    pub retained_copies: u32,
}

fn copy_then_remove(
    cancel: CancelFlag<'_>,
    source: &Path,
    dest: &Path,
    expected: Option<&str>,
    moved: &mut MoveLog,
    report: &mut dyn FnMut(&Path, bool) -> Result<(), String>,
) -> Result<(), String> {
    let stage = expected.map(|_| staging_dir(dest)).transpose()?;
    let output = stage
        .as_ref()
        .map(|dir| dir.directory.path().join("incoming"));
    let mut entries = Vec::new();
    let copy = copy_tree(
        cancel,
        source,
        output.as_deref().unwrap_or(dest),
        &mut entries,
        &mut |path| report(path, false),
    );
    let start = moved.paths.len();
    let verified = copy.and_then(|()| verify_copy(cancel, &entries));
    let installed = if let Some(output) = output {
        // A failed staged copy leaves no public outputs to count.
        verified?;
        let installed =
            install(&output, dest, expected, || check_cancel(cancel)).map_err(|e| e.to_string())?;
        for entry in &mut entries {
            let relative = entry
                .target
                .strip_prefix(&output)
                .map_err(|e| e.to_string())?;
            entry.target = if relative.as_os_str().is_empty() {
                dest.to_owned()
            } else {
                dest.join(relative)
            };
        }
        installed.cleanup
    } else {
        verified
    };
    let result = installed.and_then(|()| remove_sources(cancel, &entries, moved, report));
    if let Err(error) = result {
        // Completed removals form a prefix of this journal. Only report surviving
        // copies for the remainder, including partial, non-staged copies.
        let removed = moved.paths.len() - start;
        moved.retained_copies += entries[removed..]
            .iter()
            .filter(|entry| entry.unit && stamp(&entry.target).is_ok_and(|s| s == entry.output))
            .count() as u32;
        return Err(error);
    }
    // A fully moved tree can be remapped using the root alone.
    let root = moved.paths.pop().expect("copy_tree records its root");
    moved.paths.truncate(start);
    moved.paths.push(root);
    Ok(())
}

fn remove_sources(
    cancel: CancelFlag<'_>,
    entries: &[CopiedEntry],
    moved: &mut MoveLog,
    report: &mut dyn FnMut(&Path, bool) -> Result<(), String>,
) -> Result<(), String> {
    for entry in entries {
        check_cancel(cancel)?;
        let path = &entry.source;
        let target = &entry.target;
        if stamp(target)? != entry.output {
            return Err(format!("File changed during move, kept {}", path.display()));
        }
        remove_checked(path, &entry.before)
            .map_err(|e| format!("Copy completed, could not remove {e}"))?;
        moved.paths.push(super::MovedPathPair {
            from: crate::utils::normalize_path(&path.to_string_lossy()),
            to: crate::utils::normalize_path(&target.to_string_lossy()),
            version: Some(entry.output.token()),
            display_from: None,
        });
        if entry.unit {
            report(path, true)?;
        }
    }
    Ok(())
}

pub(super) fn move_entry(
    cancel: CancelFlag<'_>,
    source: &Path,
    dest: &Path,
    expected: Option<&str>,
    moved: &mut MoveLog,
    report: &mut dyn FnMut(&Path, bool) -> Result<(), String>,
) -> Result<(), String> {
    check_cancel(cancel)?;
    if expected.is_some() {
        ensure_replace_keeps_source(source, dest)?;
    }
    let version = item_version(source).ok();
    match install(source, dest, expected, || check_cancel(cancel)) {
        Ok(installed) => {
            let mut pair = super::moved_path_pair(source, dest);
            pair.version = version;
            moved.paths.push(pair);
            installed.cleanup
        }
        Err(error) if should_fallback_to_copy_delete(&error, source, dest) => {
            copy_then_remove(cancel, source, dest, expected, moved, report)
        }
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        pub(super) static AFTER_INSTALL: std::cell::Cell<Option<fn(&Path)>> = const { std::cell::Cell::new(None) };
    }

    #[tokio::test]
    async fn listing_excludes_only_live_transfer_folders() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join(".sfm-personal")).unwrap();
        let list = || crate::dir_reader::read_dir(root.path().display().to_string(), None);
        let saved = {
            let stage = staging_dir(&root.path().join("out")).unwrap();
            let during = list().await.unwrap();
            assert_eq!(during.entries.len(), 1);
            assert_eq!(during.entries[0].name, ".sfm-personal");
            stage.directory.keep()
        };
        let after = list().await.unwrap();
        assert!(after
            .entries
            .iter()
            .any(|entry| entry.name == saved.file_name().unwrap().to_string_lossy()));
    }

    #[test]
    fn changed_destination_is_never_discarded_after_review() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("output");
        fs::write(&source, b"original").unwrap();
        fs::write(&dest, b"reviewed").unwrap();
        let version = review(&dest).unwrap();
        assert!(copy_then_remove(
            None,
            &source,
            &dest,
            Some(&version),
            &mut MoveLog::default(),
            &mut |_, _| {
                fs::rename(&dest, temp.path().join("old")).unwrap();
                fs::create_dir(&dest).unwrap();
                fs::write(dest.join("new"), b"keep").unwrap();
                Ok(())
            }
        )
        .is_err());
        let reviewed_folder = review(&dest).unwrap();
        fs::write(dest.join("new"), b"newer").unwrap();
        assert!(replace_copy(None, &source, &dest, &reviewed_folder).is_err());
        assert_eq!(fs::read(dest.join("new")).unwrap(), b"newer");
        assert_eq!(fs::read(&source).unwrap(), b"original");
        replace_copy(None, &source, &dest, &review(&dest).unwrap())
            .unwrap()
            .cleanup
            .unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"original");
    }

    #[test]
    fn cancellation_during_cleanup_reports_only_removed_sources() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("out");
        fs::create_dir(&source).unwrap();
        for name in ["one", "two"] {
            fs::write(source.join(name), name).unwrap();
        }
        let mut moved = MoveLog::default();
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let result = copy_then_remove(
            Some(&cancel),
            &source,
            &dest,
            None,
            &mut moved,
            &mut |_, cleanup| {
                if cleanup {
                    cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                Ok(())
            },
        );
        assert_eq!(result, Err(CANCELLED_MESSAGE.into()));
        assert_eq!(moved.paths.len(), 1);
        assert_eq!(moved.retained_copies, 1);
        assert!(!Path::new(&moved.paths[0].from).exists());
        assert!(Path::new(&moved.paths[0].to).exists());
        assert_eq!(fs::read_dir(source).unwrap().count(), 1);
        assert_eq!(fs::read_dir(dest).unwrap().count(), 2);
    }

    #[test]
    fn move_keeps_late_children_and_reports_incomplete_cleanup() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("output");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("original"), b"original").unwrap();
        let result = copy_then_remove(
            None,
            &source,
            &dest,
            None,
            &mut MoveLog::default(),
            &mut |_, _| {
                fs::write(source.join("arrived"), b"new").unwrap();
                Ok(())
            },
        );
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
        assert!(copy_then_remove(
            None,
            &source,
            &dest,
            Some(&review(&dest).unwrap()),
            &mut MoveLog::default(),
            &mut |_, _| {
                fs::write(&source, b"second version").unwrap();
                Ok(())
            }
        )
        .is_err());
        assert_eq!(fs::read(&source).unwrap(), b"second version");
        assert_eq!(fs::read(&dest).unwrap(), b"previous");
        copy_then_remove(
            None,
            &source,
            &dest,
            Some(&review(&dest).unwrap()),
            &mut MoveLog::default(),
            &mut |_, _| Ok(()),
        )
        .unwrap();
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
        let mut moved = MoveLog::default();
        assert!(
            copy_then_remove(None, &source, &dest, None, &mut moved, &mut |_, _| {
                fs::remove_file(&dest).unwrap();
                Ok(())
            })
            .is_err()
        );
        assert_eq!(moved.retained_copies, 0);
        assert_eq!(fs::read(&source).unwrap(), b"original");
    }

    #[test]
    fn cancellation_after_displacement_restores_the_original_tree() {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("folder");
        let source = temp.path().join("source");
        fs::create_dir(&dest).unwrap();
        fs::write(dest.join("child"), b"keep").unwrap();
        fs::write(&source, b"incoming").unwrap();
        let expected = review(&dest).unwrap();
        let result = install(&source, &dest, Some(&expected), || {
            if dest.exists() {
                Ok(())
            } else {
                Err(CANCELLED_MESSAGE.into())
            }
        });
        assert_eq!(result.err().unwrap().to_string(), CANCELLED_MESSAGE);
        assert_eq!(fs::read(dest.join("child")).unwrap(), b"keep");
        assert_eq!(fs::read(&source).unwrap(), b"incoming");
        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 2);
    }

    #[test]
    fn late_backup_child_does_not_hide_an_installed_move_or_copy() {
        for staged in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let source = temp.path().join("source");
            let dest = temp.path().join("output");
            fs::write(&source, b"incoming").unwrap();
            fs::create_dir(&dest).unwrap();
            fs::write(dest.join("child"), b"old").unwrap();
            let expected = review(&dest).unwrap();
            let mut moved = MoveLog::default();
            AFTER_INSTALL.set(Some(|backup| {
                fs::write(backup.join("late"), b"keep").unwrap()
            }));
            let transfer = if staged { copy_then_remove } else { move_entry };
            let error = transfer(
                None,
                &source,
                &dest,
                Some(&expected),
                &mut moved,
                &mut |_, _| Ok(()),
            )
            .unwrap_err();
            assert!(error.contains("Could not remove backup"), "{error}");
            let backup = fs::read_dir(temp.path())
                .unwrap()
                .map(|entry| entry.unwrap().path().join("previous"))
                .find(|path| path.is_dir())
                .unwrap();
            assert_eq!(fs::read(backup.join("late")).unwrap(), b"keep");
            assert_eq!(fs::read(&dest).unwrap(), b"incoming");
            assert_eq!(source.exists(), staged);
            assert_eq!(moved.retained_copies, u32::from(staged));
            assert_eq!(moved.paths.len(), usize::from(!staged));
            if !staged {
                assert_eq!(Path::new(&moved.paths[0].to), dest);
                assert_eq!(Path::new(&moved.paths[0].from), source);
            }
        }
    }

    #[test]
    fn failed_type_change_restores_nonempty_directory() {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("folder");
        fs::create_dir(&dest).unwrap();
        fs::write(dest.join("child"), b"keep").unwrap();
        assert!(install(
            &temp.path().join("missing"),
            &dest,
            Some(&review(&dest).unwrap()),
            || Ok(())
        )
        .is_err());
        assert_eq!(fs::read(dest.join("child")).unwrap(), b"keep");
        let source = temp.path().join("incoming");
        fs::write(&source, b"replace").unwrap();
        replace_copy(None, &source, &dest, &review(&dest).unwrap())
            .unwrap()
            .cleanup
            .unwrap();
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
        assert!(move_entry(
            None,
            &source,
            &dest,
            Some(&review(&dest).unwrap()),
            &mut MoveLog::default(),
            &mut |_, _| Ok(())
        )
        .is_err());
        assert_eq!(fs::read(&source).unwrap(), b"new");
        assert_eq!(fs::read(&dest).unwrap(), b"old");
        drop(lock);
        move_entry(
            None,
            &source,
            &dest,
            Some(&review(&dest).unwrap()),
            &mut MoveLog::default(),
            &mut |_, _| Ok(()),
        )
        .unwrap();
        assert!(!source.exists());
        assert_eq!(fs::read(&dest).unwrap(), b"new");
    }
}
