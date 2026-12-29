// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::copy::{
    copy_leaf, create_dir_like, finish_dir, free_dir_path, read_dir_entries, remove_if_cancelled,
    reuse_dir,
};
use super::journal::{Record, Version};
use super::parallel::for_each_item;
use super::tracker::{CopyVersions, FailedEntry, KeptFolder, TransferError, TransferTracker};
use super::{ensure_replace_keeps_source, rename_exclusive, should_fallback_to_copy_delete};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};

// A watcher can refresh the destination between copying and installation.
// Exclude only live scratch directories. A retained backup must stay visible.
static STAGES: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);
const STAGE_PREFIX: &str = ".sfm-";

struct StageRegistration(PathBuf);

impl Drop for StageRegistration {
    fn drop(&mut self) {
        STAGES
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .remove(&self.0);
    }
}

/// Removes the folder with everything in it when it is dropped.
struct StageDir(Option<PathBuf>);

impl StageDir {
    fn path(&self) -> &Path {
        self.0.as_deref().expect("The folder is only given up once")
    }

    fn keep(mut self) -> PathBuf {
        self.0.take().expect("The folder is only given up once")
    }
}

impl Drop for StageDir {
    fn drop(&mut self) {
        if let Some(path) = self.0.take() {
            let _ = fs::remove_dir_all(path);
        }
    }
}

pub(super) struct Stage {
    directory: StageDir,
    _registration: StageRegistration,
    #[cfg(windows)]
    _pinned_folder: Option<crate::guarded_path::Pin>,
}

pub(super) fn is_stage_name(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.as_encoded_bytes().starts_with(STAGE_PREFIX.as_bytes()))
}

pub(crate) fn is_active_stage(path: &Path) -> bool {
    is_stage_name(path)
        && STAGES
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .contains(path)
}

pub(super) fn register_stage(path: PathBuf) -> Stage {
    STAGES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(path.clone());
    Stage {
        directory: StageDir(Some(path.clone())),
        _registration: StageRegistration(path),
        // The administrator helper, which needs it, never continues a transfer.
        #[cfg(windows)]
        _pinned_folder: None,
    }
}

/// A folder next to `dest` for a copy of `source` that replaces it later.
fn staging_dir_for(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
) -> Result<Stage, TransferError> {
    if let Some(stage) = tracker.take_stage(source, dest) {
        return Ok(stage);
    }
    let stage = staging_dir(dest)?;
    tracker.write_record(|| Record::Stage {
        directory: stage.directory.path().to_owned(),
        source: source.to_owned(),
        target: dest.to_owned(),
    });
    Ok(stage)
}

fn staging_dir(dest: &Path) -> Result<Stage, TransferError> {
    #[cfg(windows)]
    let pinned_folder = crate::guarded_path::pin_folder_of(dest)
        .map_err(|error| TransferError::from_io(dest, &error))?;
    // Held until the folder is registered, so a listing never shows it.
    let mut stages = STAGES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let directory = tempfile::Builder::new()
        .prefix(STAGE_PREFIX)
        .tempdir_in(dest.parent().ok_or("Missing destination parent")?)
        .map_err(|error| TransferError::from_io(dest, &error))?;
    let path = directory.keep();
    stages.insert(path.clone());
    Ok(Stage {
        directory: StageDir(Some(path.clone())),
        _registration: StageRegistration(path),
        #[cfg(windows)]
        _pinned_folder: pinned_folder,
    })
}

// A replacement is approved for the entry shown in the conflict dialog, not
// for every future occupant of that path. Include descendants for type changes.
fn reviewed_tree(
    root: &Path,
    check: &dyn Fn() -> Result<(), TransferError>,
) -> Result<(String, Vec<(PathBuf, Stamp)>), TransferError> {
    use sha2::{Digest, Sha256};
    let mut digest = Sha256::new();
    let mut pending = vec![root.to_owned()];
    let mut entries = Vec::new();
    while let Some(path) = pending.pop() {
        check()?;
        let version = Stamp::read(&path)?;
        if version.kind == EntryType::Dir {
            let failure = |error| TransferError::from_io(&path, &error);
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
    reviewed_tree(path, &|| Ok(()))
        .map(|(version, _)| version)
        .map_err(String::from)
}

pub(super) fn review_with_cancel(
    tracker: &TransferTracker,
    path: &Path,
) -> Result<String, TransferError> {
    reviewed_tree(path, &|| tracker.check_cancel()).map(|(version, _)| version)
}

pub(super) fn item_version(path: &Path) -> Result<String, TransferError> {
    Stamp::read(path).map(|version| version.token())
}

fn remove_checked(path: &Path, expected: &Stamp) -> Result<(), TransferError> {
    if Stamp::read(path)? != *expected {
        return Err(format!("Item changed, kept {}", path.display()).into());
    }
    crate::open_folder::remove_item(path, expected.kind == EntryType::Dir)
        .map_err(|error| TransferError::from_io(path, &error))
}

// A successful rename is final, even if deleting the old backup fails.
#[must_use]
pub(super) struct Installed {
    pub cleanup: Result<(), TransferError>,
}

fn install(
    tracker: &TransferTracker,
    from: &Path,
    dest: &Path,
    expected: Option<&str>,
    check: impl Fn() -> Result<(), TransferError>,
) -> std::io::Result<Installed> {
    use std::io::Error;
    let Some(expected) = expected else {
        check()?;
        rename_exclusive(from, dest)?;
        return Ok(Installed { cleanup: Ok(()) });
    };
    let changed = || {
        Error::other(format!(
            "Destination changed. Review {} again.",
            dest.display()
        ))
    };
    if reviewed_tree(dest, &check)?.0 != expected {
        return Err(changed());
    }
    check()?;

    // Never let TempDir recursively clean a displaced item on an error path.
    let backup_dir = staging_dir(dest)?;
    let dir = backup_dir.directory.keep();
    let backup = dir.join("previous");
    tracker.write_record(|| Record::Backup {
        directory: dir.clone(),
        from: from.to_owned(),
        target: dest.to_owned(),
    });
    if let Err(error) = rename_exclusive(dest, &backup) {
        let _ = fs::remove_dir(dir);
        return Err(error);
    }
    let commit = || {
        let (actual, entries) = reviewed_tree(&backup, &check)?;
        if actual != expected {
            return Err(changed());
        }
        check()?;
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
    tracker.write_record(|| Record::Installed {
        directory: dir.clone(),
    });
    #[cfg(test)]
    if let Some(after_install) = tests::AFTER_INSTALL.take() {
        after_install(&backup);
    }
    // Do not recursively erase files added to the old directory during install.
    let cleanup = entries
        .into_iter()
        .rev()
        .try_for_each(|(path, version)| remove_checked(&path, &version))
        .and_then(|()| fs::remove_dir(&dir).map_err(|error| TransferError::from_io(&dir, &error)))
        .map_err(|error| {
            format!(
                "Replacement installed. Could not remove backup {}: {error}",
                dir.display()
            )
            .into()
        });
    Ok(Installed { cleanup })
}

pub(super) fn replace_copy(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    expected: &str,
) -> Result<Installed, TransferError> {
    ensure_replace_keeps_source(source, dest)?;
    let stage = staging_dir_for(tracker, source, dest)?;
    let output = stage.directory.path().join("incoming");
    let mut entries = Vec::new();
    copy_tree(tracker, source, &output, &mut entries, OnFailure::Stop)?;
    verify_copy(tracker, source, &output, &entries)?;
    let installed = install(tracker, &output, dest, Some(expected), || {
        tracker.check_cancel()
    })
    .map_err(|error| TransferError::from_io(dest, &error))?;
    tracker.note_replaced_item();
    Ok(installed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EntryType {
    File,
    Dir,
    Link,
    #[cfg(unix)]
    Other,
}

#[cfg(windows)]
type FileTimestamp = u64;
#[cfg(not(windows))]
type FileTimestamp = std::time::SystemTime;

/// What an entry looked like at one moment. The same entry has a different stamp after its content
/// changes or after another entry takes its path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Stamp {
    identity: (u64, u64),
    pub kind: EntryType,
    pub size: u64,
    modified: Option<FileTimestamp>,
    created: Option<FileTimestamp>,
}

impl Stamp {
    pub(super) fn token(&self) -> String {
        format!(
            "{:?}:{}:{}:{}:{:?}:{:?}",
            self.kind, self.identity.0, self.identity.1, self.size, self.modified, self.created
        )
    }

    /// Finds the item again after its name or its content changed, or after a program saved the same
    /// content as a new file.
    pub(super) fn item_token(&self) -> String {
        let content = self
            .modified
            .map(|modified| format!("{}:{modified:?}:{:?}", self.size, self.created))
            .unwrap_or_default();
        format!(
            "{:?}|{}:{}|{content}",
            self.kind, self.identity.0, self.identity.1
        )
    }

    pub(super) fn is_same_item(&self, item_token: &str) -> bool {
        let token = self.item_token();
        let mut parts = token.split('|').zip(item_token.split('|'));
        parts.next().is_some_and(|(left, right)| left == right)
            && parts.any(|(left, right)| !left.is_empty() && left == right)
    }

    /// FAT drives identify an entry by its place in the folder, so a rename gives it a new identity.
    pub(super) fn token_after_rename(&self, renamed: &Path) -> String {
        match Self::read(renamed) {
            Ok(stamp) if stamp.has_same_content(self) => stamp.token(),
            _ => self.token(),
        }
    }

    pub(super) fn version(&self) -> Version {
        #[cfg(windows)]
        let modified = self.modified.unwrap_or_default() as i64;
        #[cfg(not(windows))]
        let modified = self.modified.map_or(0, unix_nanoseconds);
        (self.size, modified)
    }

    /// The version of the file that a link points to, unlike `read`.
    pub(super) fn version_of(metadata: &fs::Metadata) -> Version {
        #[cfg(windows)]
        let modified = std::os::windows::fs::MetadataExt::last_write_time(metadata) as i64;
        #[cfg(not(windows))]
        let modified = metadata.modified().map_or(0, unix_nanoseconds);
        (metadata.len(), modified)
    }

    #[cfg(windows)]
    pub(super) fn volume(&self) -> u64 {
        self.identity.0
    }

    fn has_same_content(&self, other: &Self) -> bool {
        (self.kind, self.size, self.modified) == (other.kind, other.size, other.modified)
    }

    pub(super) fn read(path: &Path) -> Result<Self, TransferError> {
        Self::capture(path).map_err(|error| match error.raw_os_error() {
            Some(_) => TransferError::from_io(path, &error),
            None => format!("{}: {error}", path.display()).into(),
        })
    }

    #[cfg(windows)]
    fn capture(path: &Path) -> std::io::Result<Self> {
        use std::os::windows::fs::OpenOptionsExt;
        use windows::Win32::Storage::FileSystem::{
            FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        };

        let file = fs::OpenOptions::new()
            .access_mode(0)
            .custom_flags((FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).0)
            .open(path)?;
        Self::of_open_file(&file)
    }

    #[cfg(windows)]
    pub(super) fn of_open_file(file: &fs::File) -> std::io::Result<Self> {
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::{FILETIME, HANDLE};
        use windows::Win32::Storage::FileSystem::{
            FileAttributeTagInfo, GetFileInformationByHandle, GetFileInformationByHandleEx,
            BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
            FILE_ATTRIBUTE_TAG_INFO,
        };

        const NAME_SURROGATE_TAG: u32 = 0x2000_0000;

        let handle = HANDLE(file.as_raw_handle());
        let mut info = BY_HANDLE_FILE_INFORMATION::default();
        unsafe { GetFileInformationByHandle(handle, &mut info)? };
        let is_directory = info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY.0 != 0;
        let mut kind = if is_directory {
            EntryType::Dir
        } else {
            EntryType::File
        };

        if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
            let mut tag = FILE_ATTRIBUTE_TAG_INFO::default();
            unsafe {
                GetFileInformationByHandleEx(
                    handle,
                    FileAttributeTagInfo,
                    std::ptr::from_mut(&mut tag).cast(),
                    std::mem::size_of_val(&tag) as u32,
                )?
            };
            if tag.ReparseTag & NAME_SURROGATE_TAG != 0 {
                kind = EntryType::Link;
            } else if is_directory {
                return Err(std::io::Error::other(
                    "Cannot safely traverse a directory reparse point",
                ));
            }
        }

        let joined = |high: u32, low: u32| (u64::from(high) << 32) | u64::from(low);
        let ticks = |time: FILETIME| joined(time.dwHighDateTime, time.dwLowDateTime);

        Ok(Self {
            identity: (
                info.dwVolumeSerialNumber.into(),
                joined(info.nFileIndexHigh, info.nFileIndexLow),
            ),
            kind,
            size: if kind == EntryType::Dir {
                0
            } else {
                joined(info.nFileSizeHigh, info.nFileSizeLow)
            },
            modified: (kind != EntryType::Dir).then(|| ticks(info.ftLastWriteTime)),
            // Windows can inherit creation time from a previous occupant on rename.
            created: None,
        })
    }

    #[cfg(unix)]
    fn capture(path: &Path) -> std::io::Result<Self> {
        use std::os::unix::fs::MetadataExt;

        let metadata = fs::symlink_metadata(path)?;
        let kind = if metadata.is_dir() {
            EntryType::Dir
        } else if metadata.file_type().is_symlink() {
            EntryType::Link
        } else if metadata.is_file() {
            EntryType::File
        } else {
            EntryType::Other
        };

        Ok(Self {
            identity: (metadata.dev(), metadata.ino()),
            kind,
            size: if metadata.is_dir() { 0 } else { metadata.len() },
            modified: if metadata.is_dir() {
                None
            } else {
                Some(metadata.modified()?)
            },
            // macOS moves the creation time of a folder back when it gets an older modified time.
            created: if cfg!(target_os = "macos") && metadata.is_dir() {
                None
            } else {
                metadata.created().ok()
            },
        })
    }
}

#[cfg(not(windows))]
fn unix_nanoseconds(time: std::time::SystemTime) -> i64 {
    match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_nanos() as i64,
        Err(error) => -(error.duration().as_nanos() as i64),
    }
}

struct CopiedEntry {
    unit: bool,
    target: PathBuf,
    source: PathBuf,
    before: Stamp,
    output: Stamp,
    is_source_removed: bool,
}

impl CopiedEntry {
    fn versions(&self) -> CopyVersions {
        CopyVersions {
            source: self.before.token(),
            target: self.output.token(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnFailure {
    /// A replacement is installed as a whole, so the first failure ends it.
    Stop,
    /// The entry is recorded as failed and the others are still copied.
    Continue,
}

/// Copies a tree and records what was copied, children before their folder. Returns whether
/// everything was copied. A folder with a failed entry is left out of the journal, so its source
/// is not removed.
fn copy_tree(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    journal: &mut Vec<CopiedEntry>,
    on_failure: OnFailure,
) -> Result<bool, TransferError> {
    tracker.check_cancel()?;
    let before = Stamp::read(source)?;
    let unit;
    let target;
    let output;
    if before.kind == EntryType::Dir {
        target = free_dir_path(tracker, source, dest.to_owned())?;
        let dest = target.as_path();
        let is_new = !(tracker.is_resumed() && reuse_dir(dest));
        if is_new {
            create_dir_like(source, dest)?;
        }
        let entries = read_dir_entries(source)?;
        unit = entries.is_empty();
        let is_stopped = AtomicBool::new(false);
        let children = for_each_item(tracker, source, dest, &entries, |item| {
            let mut copied = Vec::new();
            if is_stopped.load(Ordering::Relaxed) {
                return (Ok(false), copied);
            }
            let source_path = item.path();
            let dest_path = dest.join(item.file_name());
            let result = match copy_tree(tracker, &source_path, &dest_path, &mut copied, on_failure)
            {
                Err(error)
                    if on_failure == OnFailure::Continue && error != TransferError::Cancelled =>
                {
                    tracker.fail(&source_path, Some(&dest_path), error);
                    Ok(false)
                }
                result => result,
            };
            if result.is_err() {
                is_stopped.store(true, Ordering::Relaxed);
            }
            (result, copied)
        });
        let mut is_complete = true;
        let mut first_error = None;
        for (result, copied) in children {
            journal.extend(copied);
            match result {
                Ok(is_child_complete) => is_complete &= is_child_complete,
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        if let Some(error) = first_error {
            let result = Err(error);
            if is_new {
                remove_if_cancelled(&result, dest);
            }
            return result;
        }
        if !tracker.has_finished_folder(dest) {
            finish_dir(source, dest);
        }
        if !is_complete {
            return Ok(false);
        }
        if unit {
            tracker.finish_item();
        }
        output = Stamp::read(dest)?;
    } else {
        unit = true;
        if !tracker.is_resumed() && crate::utils::path_entry_exists(dest) {
            return Err(TransferError::NameTaken(format!(
                "Destination already exists: {}",
                dest.display()
            )));
        }
        let copied = copy_leaf(tracker, source, dest, None)?;
        output = match copied.stamp {
            Some(stamp) => stamp,
            None => Stamp::read(&copied.path)?,
        };
        target = copied.path;
    }
    if before.kind == EntryType::File
        && (output.kind != EntryType::File || before.size != output.size)
    {
        return Err(format!("Incomplete copy of {}", source.display()).into());
    }

    journal.push(CopiedEntry {
        unit,
        target,
        source: source.into(),
        before,
        output,
        is_source_removed: false,
    });
    if unit {
        tracker.notify_item(source, false);
    }
    Ok(true)
}

fn verify_copy(
    tracker: &TransferTracker,
    source: &Path,
    output: &Path,
    entries: &[CopiedEntry],
) -> Result<(), TransferError> {
    let has_failed = AtomicBool::new(false);
    let verify = |entry: &CopiedEntry| {
        tracker.wait_while_paused();
        tracker.check_cancel()?;
        if has_failed.load(Ordering::Relaxed) {
            return Ok(());
        }
        if Stamp::read(&entry.source)? != entry.before {
            return Err(format!("Source changed during copy: {}", entry.source.display()).into());
        }
        if Stamp::read(&entry.target)? != entry.output {
            return Err(format!(
                "Destination changed during copy: {}",
                entry.target.display()
            )
            .into());
        }
        Ok(())
    };
    for_each_item(tracker, source, output, entries, |entry| {
        verify(entry).inspect_err(|_| has_failed.store(true, Ordering::Relaxed))
    })
    .into_iter()
    .collect::<Result<(), TransferError>>()?;
    tracker.check_cancel()
}

#[derive(Default)]
pub(super) struct MoveLog {
    /// What the app has to follow. A folder stands for everything that was inside it.
    pub paths: Vec<super::MovedPathPair>,
    pub retained_copies: u32,
    /// Every item that has to go back to undo the move.
    pub steps: Vec<super::MovedPathPair>,
    /// The folders that were removed after their items were moved out one by one.
    pub removed_folders: Vec<PathBuf>,
}

impl MoveLog {
    pub(super) fn append(&mut self, other: Self) {
        self.paths.extend(other.paths);
        self.retained_copies += other.retained_copies;
        self.steps.extend(other.steps);
        self.removed_folders.extend(other.removed_folders);
    }
}

pub(super) fn copy_then_remove(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    expected: Option<&str>,
    moved: &mut MoveLog,
) -> Result<(), TransferError> {
    let stage = expected
        .map(|_| staging_dir_for(tracker, source, dest))
        .transpose()?;
    if stage.is_none() {
        tracker.write_record(|| Record::Copying {
            source: source.to_owned(),
        });
    }
    let output = stage
        .as_ref()
        .map(|dir| dir.directory.path().join("incoming"));
    let mut entries = Vec::new();
    let copy = copy_tree(
        tracker,
        source,
        output.as_deref().unwrap_or(dest),
        &mut entries,
        if output.is_some() {
            OnFailure::Stop
        } else {
            OnFailure::Continue
        },
    );
    let start = moved.paths.len();
    let verified = copy.and_then(|is_complete| {
        verify_copy(tracker, source, output.as_deref().unwrap_or(dest), &entries)?;
        Ok(is_complete)
    });
    let installed = if let Some(output) = output {
        // A failed staged copy leaves no public outputs to count.
        verified?;
        let installed = install(tracker, &output, dest, expected, || tracker.check_cancel())
            .map_err(|error| TransferError::from_io(dest, &error))?;
        tracker.note_replaced_item();
        for entry in &mut entries {
            let relative = entry
                .target
                .strip_prefix(&output)
                .map_err(|error| error.to_string())?;
            entry.target = if relative.as_os_str().is_empty() {
                dest.to_owned()
            } else {
                dest.join(relative)
            };
        }
        installed.cleanup.map(|()| true)
    } else {
        verified
    };
    if let Ok(is_complete) = installed {
        make_durable(&entries);
        if is_complete {
            tracker.write_record(|| Record::Removing {
                source: source.to_owned(),
            });
        }
    }
    // A single file is gone at once, and other files can still be copying.
    let shows_removal = entries.len() > 1;
    if shows_removal {
        tracker.set_removing_sources(true);
    }
    let result = installed.and_then(|is_complete| {
        remove_sources(tracker, &mut entries, moved).map(|are_removed| is_complete && are_removed)
    });
    if shows_removal {
        tracker.set_removing_sources(false);
    }

    if let Ok(true) = result {
        // A fully moved tree can be remapped using the root alone.
        let root = moved.paths.pop().expect("copy_tree records its root");
        moved.paths.truncate(start);
        moved.steps.push(root.clone());
        moved.paths.push(root);
        return Ok(());
    }

    let removed_entries = entries.iter().filter(|entry| entry.is_source_removed);
    for (entry, pair) in removed_entries.zip(&moved.paths[start..]) {
        if entry.unit {
            moved.steps.push(pair.clone());
        } else {
            moved.removed_folders.push(entry.source.clone());
        }
    }
    for (source, target) in tracker.earlier_moves_inside(source, dest) {
        moved.steps.extend(super::present_pair(&source, &target));
    }
    // Only report surviving copies for the rest, including partial, non-staged copies.
    moved.retained_copies += entries
        .iter()
        .filter(|entry| {
            entry.unit
                && !entry.is_source_removed
                && Stamp::read(&entry.target).is_ok_and(|stamp| stamp == entry.output)
        })
        .count() as u32;
    result.map(|_| ())
}

/// The system writes the copies to the drive later. A power loss before that must not find the
/// sources gone already. Small files are left to the system, because waiting for each of them
/// would make a move many times slower.
fn make_durable(entries: &[CopiedEntry]) {
    const LARGE_FILE_BYTES: u64 = 16 * 1024 * 1024;
    let is_large = |entry: &&CopiedEntry| {
        entry.output.kind == EntryType::File && entry.output.size >= LARGE_FILE_BYTES
    };

    #[cfg(target_os = "linux")]
    {
        use std::os::fd::AsRawFd;
        if entries.len() > 1 || entries.iter().any(|entry| is_large(&entry)) {
            if let Some(file) = entries
                .last()
                .and_then(|entry| fs::File::open(entry.target.parent()?).ok())
            {
                unsafe { libc::syncfs(file.as_raw_fd()) };
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    for entry in entries.iter().filter(is_large) {
        let _ = fs::File::options()
            .write(true)
            .open(&entry.target)
            .and_then(|file| file.sync_all());
    }
}

/// Returns whether every source was removed. One that can't be is recorded as failed.
fn remove_sources(
    tracker: &TransferTracker,
    entries: &mut [CopiedEntry],
    moved: &mut MoveLog,
) -> Result<bool, TransferError> {
    let mut kept_folders: HashSet<PathBuf> = HashSet::new();

    for entry in entries {
        tracker.wait_while_paused();
        tracker.check_cancel()?;
        let path = entry.source.as_path();
        let target = &entry.target;
        let removed = if kept_folders.contains(path) {
            None
        } else if Stamp::read(target).ok().as_ref() != Some(&entry.output) {
            Some(Err(format!(
                "File changed during move, kept {}",
                path.display()
            )
            .into()))
        } else {
            Some(remove_checked(path, &entry.before))
        };

        if !matches!(removed, Some(Ok(()))) {
            if let Some(Err(error)) = removed {
                tracker.record_failure(FailedEntry {
                    source: path.to_owned(),
                    target: Some(target.clone()),
                    replaced_version: None,
                    copied: Some(entry.versions()),
                    error: error.with_context("Copied, but not removed"),
                });
            } else {
                tracker.note_kept_folder(KeptFolder {
                    source: path.to_owned(),
                    target: target.clone(),
                    versions: entry.versions(),
                });
            }
            kept_folders.extend(path.parent().map(Path::to_owned));
            continue;
        }

        moved.paths.push(super::MovedPathPair {
            from: crate::utils::normalize_path(&path.to_string_lossy()),
            to: crate::utils::normalize_path(&target.to_string_lossy()),
            version: Some(entry.output.token()),
            display_from: None,
        });
        if entry.unit {
            tracker.notify_item(path, true);
        }
        entry.is_source_removed = true;
    }
    Ok(kept_folders.is_empty())
}

pub(super) fn move_entry(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    expected: Option<&str>,
    moved: &mut MoveLog,
) -> Result<(), TransferError> {
    tracker.wait_while_paused();
    tracker.check_cancel()?;
    if let Some(item) = tracker.resumed_item(source).filter(|item| item.is_copied) {
        if item.is_replacement {
            tracker.note_replaced_item();
        }
        return copy_then_remove(tracker, source, &item.target, None, moved);
    }
    if expected.is_some() {
        ensure_replace_keeps_source(source, dest)?;
    }
    tracker.note_item(source, dest);
    let before = Stamp::read(source).ok();
    match install(tracker, source, dest, expected, || tracker.check_cancel()) {
        Ok(installed) => {
            if expected.is_some() {
                tracker.note_replaced_item();
            }
            let mut pair = super::moved_path_pair(source, dest);
            pair.version = before.map(|stamp| stamp.token_after_rename(dest));
            moved.steps.push(pair.clone());
            moved.paths.push(pair);
            tracker.set_current_item(source);
            tracker.finish_item();
            installed.cleanup
        }
        Err(error) if should_fallback_to_copy_delete(&error, source, dest) => {
            copy_then_remove(tracker, source, dest, expected, moved)
        }
        Err(error) => Err(TransferError::from_io(source, &error)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        pub(super) static AFTER_INSTALL: std::cell::Cell<Option<fn(&Path)>> = const { std::cell::Cell::new(None) };
    }

    fn tracker_with_hook(on_item: impl Fn(&Path, bool) + Send + Sync + 'static) -> TransferTracker {
        let mut tracker = TransferTracker::default();
        tracker.on_item = Some(Box::new(on_item));
        tracker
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
    fn a_cancelled_move_to_another_drive_leaves_no_empty_folder() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        for folder in 0..30 {
            let folder = source.join(folder.to_string()).join("inner");
            fs::create_dir_all(&folder).unwrap();
            fs::write(folder.join("file"), b"content").unwrap();
        }
        let dest = temp.path().join("dest");
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let mut tracker = TransferTracker::new(cancel.clone());
        tracker.on_item = Some(Box::new(move |_, _| cancel.store(true, Ordering::Relaxed)));

        let result = copy_then_remove(&tracker, &source, &dest, None, &mut MoveLog::default());

        assert_eq!(result, Err(TransferError::Cancelled));
        for entry in walkdir::WalkDir::new(&dest).into_iter().map(Result::unwrap) {
            let is_empty_folder =
                entry.file_type().is_dir() && fs::read_dir(entry.path()).unwrap().count() == 0;
            assert!(!is_empty_folder, "{}", entry.path().display());
        }
        assert_eq!(fs::read_dir(&source).unwrap().count(), 30);
    }

    #[cfg(windows)]
    #[test]
    fn a_replacement_in_a_protected_folder_can_be_retried_as_administrator() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let folder = temp.path().join("protected");
        let dest = folder.join("file");
        fs::create_dir(&folder).unwrap();
        fs::write(&source, b"new").unwrap();
        fs::write(&dest, b"old").unwrap();
        let version = review(&dest).unwrap();
        let denied = std::process::Command::new("icacls")
            .arg(&folder)
            .args(["/deny", "*S-1-1-0:(AD)"])
            .output()
            .unwrap();
        assert!(denied.status.success());
        let tracker = TransferTracker::default();

        let copied = replace_copy(&tracker, &source, &dest, &version).map(|_| ());
        let moved = move_entry(
            &tracker,
            &source,
            &dest,
            Some(&version),
            &mut MoveLog::default(),
        );

        for result in [copied, moved] {
            assert!(
                matches!(result, Err(TransferError::AccessDenied(_))),
                "{result:?}"
            );
        }
        assert_eq!(fs::read(&source).unwrap(), b"new");
        assert_eq!(fs::read(&dest).unwrap(), b"old");
    }

    #[test]
    fn changed_destination_is_never_discarded_after_review() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("output");
        fs::write(&source, b"original").unwrap();
        fs::write(&dest, b"reviewed").unwrap();
        let version = review(&dest).unwrap();
        let (changed_dest, old) = (dest.clone(), temp.path().join("old"));
        let tracker = tracker_with_hook(move |_, _| {
            fs::rename(&changed_dest, &old).unwrap();
            fs::create_dir(&changed_dest).unwrap();
            fs::write(changed_dest.join("new"), b"keep").unwrap();
        });
        assert!(copy_then_remove(
            &tracker,
            &source,
            &dest,
            Some(&version),
            &mut MoveLog::default(),
        )
        .is_err());
        let tracker = TransferTracker::default();
        let reviewed_folder = review(&dest).unwrap();
        fs::write(dest.join("new"), b"newer").unwrap();
        assert!(replace_copy(&tracker, &source, &dest, &reviewed_folder).is_err());
        assert_eq!(fs::read(dest.join("new")).unwrap(), b"newer");
        assert_eq!(fs::read(&source).unwrap(), b"original");
        replace_copy(&tracker, &source, &dest, &review(&dest).unwrap())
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
        let hook_cancel = cancel.clone();
        let mut tracker = TransferTracker::new(cancel);
        tracker.on_item = Some(Box::new(move |_, is_removed| {
            if is_removed {
                hook_cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }));
        let result = copy_then_remove(&tracker, &source, &dest, None, &mut moved);
        assert_eq!(result, Err(TransferError::Cancelled));
        assert_eq!(moved.paths.len(), 1);
        assert_eq!(moved.steps.len(), 1);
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
        let arrived = source.join("arrived");
        let tracker = tracker_with_hook(move |_, _| fs::write(&arrived, b"new").unwrap());
        let mut moved = MoveLog::default();
        copy_then_remove(&tracker, &source, &dest, None, &mut moved).unwrap();
        assert_eq!(tracker.failed_count(), 1);
        assert_eq!(moved.paths.len(), 1);
        assert_eq!(
            Path::new(&moved.paths[0].from).file_name().unwrap(),
            "original"
        );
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
        let changed_source = source.clone();
        let tracker =
            tracker_with_hook(move |_, _| fs::write(&changed_source, b"second version").unwrap());
        assert!(copy_then_remove(
            &tracker,
            &source,
            &dest,
            Some(&review(&dest).unwrap()),
            &mut MoveLog::default(),
        )
        .is_err());
        assert_eq!(fs::read(&source).unwrap(), b"second version");
        assert_eq!(fs::read(&dest).unwrap(), b"previous");
        copy_then_remove(
            &TransferTracker::default(),
            &source,
            &dest,
            Some(&review(&dest).unwrap()),
            &mut MoveLog::default(),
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
        let removed_copy = dest.clone();
        let tracker = tracker_with_hook(move |_, _| fs::remove_file(&removed_copy).unwrap());
        assert!(copy_then_remove(&tracker, &source, &dest, None, &mut moved).is_err());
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
        let result = install(
            &TransferTracker::default(),
            &source,
            &dest,
            Some(&expected),
            || {
                if dest.exists() {
                    Ok(())
                } else {
                    Err(TransferError::Cancelled)
                }
            },
        );
        assert_eq!(
            result.err().unwrap().to_string(),
            TransferError::Cancelled.to_string()
        );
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
            let tracker = TransferTracker::default();
            let error = transfer(&tracker, &source, &dest, Some(&expected), &mut moved)
                .unwrap_err()
                .to_string();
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
            &TransferTracker::default(),
            &temp.path().join("missing"),
            &dest,
            Some(&review(&dest).unwrap()),
            || Ok(())
        )
        .is_err());
        assert_eq!(fs::read(dest.join("child")).unwrap(), b"keep");
        let source = temp.path().join("incoming");
        fs::write(&source, b"replace").unwrap();
        let tracker = TransferTracker::default();
        replace_copy(&tracker, &source, &dest, &review(&dest).unwrap())
            .unwrap()
            .cleanup
            .unwrap();
        assert_eq!(fs::read(&dest).unwrap(), b"replace");
    }

    #[cfg(windows)]
    #[test]
    fn one_locked_file_does_not_stop_the_rest_of_a_move() {
        use std::os::windows::fs::OpenOptionsExt;
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        let dest = temp.path().join("output");
        fs::create_dir_all(source.join("locked folder")).unwrap();
        fs::create_dir_all(source.join("free folder")).unwrap();
        for name in [
            "locked folder/locked",
            "locked folder/free",
            "free folder/free",
        ] {
            fs::write(source.join(name), name).unwrap();
        }
        let locked = source.join("locked folder/locked");
        let lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&locked)
            .unwrap();
        let tracker = TransferTracker::default();
        let mut moved = MoveLog::default();
        copy_then_remove(&tracker, &source, &dest, None, &mut moved).unwrap();
        drop(lock);
        assert_eq!(tracker.failed_count(), 1);
        assert_eq!(tracker.failed_entries()[0].source, locked);
        assert!(locked.exists());
        assert!(!source.join("locked folder/free").exists());
        assert!(!source.join("free folder").exists());
        assert!(dest.join("free folder/free").exists());
        assert!(dest.join("locked folder/free").exists());
        assert!(!dest.join("locked folder/locked").exists());
        assert_eq!(moved.steps.len(), 2);
        assert_eq!(moved.removed_folders, [source.join("free folder")]);
        assert_eq!(moved.retained_copies, 0);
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
        let tracker = TransferTracker::default();
        assert!(move_entry(
            &tracker,
            &source,
            &dest,
            Some(&review(&dest).unwrap()),
            &mut MoveLog::default(),
        )
        .is_err());
        assert_eq!(fs::read(&source).unwrap(), b"new");
        assert_eq!(fs::read(&dest).unwrap(), b"old");
        drop(lock);
        move_entry(
            &tracker,
            &source,
            &dest,
            Some(&review(&dest).unwrap()),
            &mut MoveLog::default(),
        )
        .unwrap();
        assert!(!source.exists());
        assert_eq!(fs::read(&dest).unwrap(), b"new");
    }
}
