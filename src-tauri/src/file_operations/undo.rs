// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! What has to be known to take a file operation back. The records stay here and the window only
//! gets their ids, so it can't ask to move or remove anything else.
//!
//! Every item is compared with how the operation left it. An item that changed is kept.

use super::tracker::{read_tree_summary, CreatedItem, ItemFailure, TransferError, TransferTracker};
use super::transfer::{self, EntryType, MoveLog, Stamp};
use super::{MoveReport, MovedPathPair};
use crate::recycle_bin::{self, BinLookup};
use crate::utils::{normalize_path, path_entry_exists};
use serde::Serialize;
use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_RECORDS: usize = 200;
/// A move that was split into more steps than this is not worth its memory.
const MAX_STEPS: usize = 200_000;
/// Windows notes the time of the last clock tick, other systems can round it down to a second.
const BIN_TIME_TOLERANCE_MS: u64 = if cfg!(windows) { 50 } else { 1000 };

#[derive(Debug, Clone)]
pub(crate) enum UndoRecord {
    MoveBack(MoveBack),
    /// Removes the items that an operation created.
    Remove(Vec<CreatedItem>),
    Restore(TrashedItems),
}

#[derive(Debug, Clone, Default)]
pub(crate) struct MoveBack {
    steps: Vec<MovedPathPair>,
    /// Folders the move emptied and removed.
    missing_folders: Vec<PathBuf>,
    /// Folders that are only there because of the move.
    extra_folders: Vec<PathBuf>,
}

/// Several items in the bin can have the same original path, so the time tells them apart.
#[derive(Debug, Clone)]
pub(crate) struct TrashedItems {
    paths: Vec<String>,
    trashed_after_ms: u64,
    trashed_before_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UndoHandle {
    pub record_id: u32,
    /// The operation replaced items, and nothing can bring those back.
    pub has_replaced_items: bool,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UndoOutcome {
    pub cancelled: bool,
    pub moved_paths: Vec<MovedPathPair>,
    pub removed_paths: Vec<String>,
    pub restored_paths: Vec<String>,
    pub changed_folders: Vec<String>,
    pub failures: Vec<ItemFailure>,
    pub failed_count: u32,
    /// The record that does it again.
    pub reverse_id: Option<u32>,
    /// The record of what is left after a cancel.
    pub remaining_id: Option<u32>,
}

#[derive(Default)]
struct UndoRecords {
    last_id: u32,
    records: VecDeque<(u32, UndoRecord)>,
}

static RECORDS: LazyLock<Mutex<UndoRecords>> = LazyLock::new(Mutex::default);

impl UndoRecords {
    fn add(&mut self, record: UndoRecord) -> u32 {
        self.last_id += 1;
        self.records.push_back((self.last_id, record));

        if self.records.len() > MAX_RECORDS {
            self.records.pop_front();
        }

        self.last_id
    }

    fn take(&mut self, id: u32) -> Option<UndoRecord> {
        let position = self
            .records
            .iter()
            .position(|(record_id, _)| *record_id == id)?;
        self.records.remove(position).map(|(_, record)| record)
    }
}

fn with_records<T>(action: impl FnOnce(&mut UndoRecords) -> T) -> T {
    action(
        &mut RECORDS
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()),
    )
}

impl UndoRecord {
    fn is_empty(&self) -> bool {
        match self {
            Self::MoveBack(record) => record.steps.is_empty() && record.missing_folders.is_empty(),
            Self::Remove(items) => items.is_empty(),
            Self::Restore(items) => items.paths.is_empty(),
        }
    }

    pub(crate) fn keep(self) -> Option<u32> {
        (!self.is_empty()).then(|| with_records(|records| records.add(self)))
    }

    pub(crate) fn keep_for(self, tracker: &TransferTracker) -> Option<UndoHandle> {
        self.keep().map(|record_id| UndoHandle {
            record_id,
            has_replaced_items: tracker.has_replaced_items(),
        })
    }

    /// `None` when the move can't be undone as a whole, like a move out of the recycle bin.
    pub(crate) fn of_move(report: MoveReport) -> Option<Self> {
        let is_reversible = report.steps.len() <= MAX_STEPS
            && report.steps.iter().all(|step| step.version.is_some());

        is_reversible.then_some(Self::MoveBack(MoveBack {
            steps: report.steps,
            missing_folders: report.removed_folders,
            extra_folders: Vec::new(),
        }))
    }

    /// Notes an item that is already there, the way it is now.
    pub(crate) fn of_created_paths<'path>(paths: impl IntoIterator<Item = &'path Path>) -> Self {
        Self::Remove(
            paths
                .into_iter()
                .filter_map(|path| {
                    Some(CreatedItem {
                        source: None,
                        path: path.to_owned(),
                        contents: read_tree_summary(path, &|| Ok(())).ok()?,
                    })
                })
                .collect(),
        )
    }

    pub(crate) fn of_trashed(paths: Vec<String>, started: SystemTime) -> Self {
        Self::Restore(TrashedItems {
            paths,
            trashed_after_ms: unix_ms(started).saturating_sub(BIN_TIME_TOLERANCE_MS),
            // On macOS the time is that of the last change to the item, also after it was trashed.
            trashed_before_ms: if cfg!(target_os = "macos") {
                u64::MAX
            } else {
                unix_ms(SystemTime::now())
            },
        })
    }
}

fn unix_ms(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

pub(crate) fn run_undo(record_id: u32, tracker: &TransferTracker) -> Result<UndoOutcome, String> {
    let record = with_records(|records| records.take(record_id))
        .ok_or("This operation is too old to be undone")?;
    let mut outcome = UndoOutcome::default();
    let (reverse, remaining) = match record {
        UndoRecord::MoveBack(record) => move_back(record, tracker, &mut outcome),
        UndoRecord::Remove(items) => remove_items(items, tracker, &mut outcome),
        UndoRecord::Restore(items) => (Some(restore_items(items, &mut outcome)?), None),
    };

    outcome.cancelled = tracker.is_cancelled_by_user();
    outcome.reverse_id = reverse.and_then(UndoRecord::keep);
    outcome.remaining_id = remaining.and_then(UndoRecord::keep);
    outcome.failures = tracker
        .failed_entries()
        .iter()
        .map(ItemFailure::from)
        .collect();
    outcome.failed_count = tracker.failed_count();
    outcome.changed_folders = changed_folders(&outcome);
    crate::global_search::queue_folder_sync(&outcome.changed_folders);
    crate::global_search::queue_subtree_sync(
        outcome
            .moved_paths
            .iter()
            .map(|pair| &pair.to)
            .chain(&outcome.restored_paths),
    );
    Ok(outcome)
}

fn changed_folders(outcome: &UndoOutcome) -> Vec<String> {
    let folders: BTreeSet<String> = outcome
        .moved_paths
        .iter()
        .flat_map(|pair| [&pair.from, &pair.to])
        .chain(&outcome.removed_paths)
        .chain(&outcome.restored_paths)
        .filter_map(|path| Path::new(path).parent())
        .map(|folder| normalize_path(&folder.to_string_lossy()))
        .collect();
    folders.into_iter().collect()
}

/// Creates a folder with its missing parents and notes them, parents first.
fn create_missing_folders(folder: &Path, created: &mut Vec<PathBuf>) -> Result<(), TransferError> {
    let mut missing: Vec<&Path> = folder
        .ancestors()
        .take_while(|ancestor| !path_entry_exists(ancestor))
        .collect();

    while let Some(path) = missing.pop() {
        fs::create_dir(path).map_err(|error| TransferError::from_io(path, &error))?;
        created.push(path.to_owned());
    }

    Ok(())
}

fn move_step_back(
    step: &MovedPathPair,
    tracker: &TransferTracker,
    moved: &mut MoveLog,
    created_folders: &mut Vec<PathBuf>,
) -> Result<(), TransferError> {
    let current = Path::new(&step.to);
    let original = Path::new(&step.from);

    if !path_entry_exists(current) {
        return Err("It is no longer there".into());
    }
    if step.version.as_ref() != Some(&transfer::item_version(current)?) {
        return Err("It changed after the operation, so it was kept".into());
    }
    if path_entry_exists(original) {
        return Err(format!("Its original place is taken: {}", step.from).into());
    }
    if let Some(parent) = original.parent() {
        create_missing_folders(parent, created_folders)?;
    }

    transfer::move_entry(tracker, current, original, None, moved)
}

fn move_back(
    mut record: MoveBack,
    tracker: &TransferTracker,
    outcome: &mut UndoOutcome,
) -> (Option<UndoRecord>, Option<UndoRecord>) {
    let mut moved = MoveLog::default();
    let mut created_folders = Vec::new();

    // Later steps can depend on earlier ones, so they go back in the opposite order.
    while let Some(step) = record.steps.pop() {
        let result = tracker
            .check_cancel()
            .and_then(|()| move_step_back(&step, tracker, &mut moved, &mut created_folders));

        match result {
            Err(TransferError::Cancelled) => {
                // What was copied before the cancel stays where it was, so the step can run again.
                if path_entry_exists(Path::new(&step.to)) {
                    record.steps.push(step);
                }
                break;
            }
            Err(error) => tracker.fail(Path::new(&step.to), None, error),
            Ok(()) => {}
        }
    }

    let is_finished = record.steps.is_empty();
    let mut removed_folders = moved.removed_folders;

    if is_finished {
        for folder in record.missing_folders.drain(..).rev() {
            if let Err(error) = create_missing_folders(&folder, &mut created_folders) {
                tracker.fail(&folder, None, error);
            }
        }
        // Only an empty folder can be removed this way.
        for folder in record.extra_folders.drain(..).rev() {
            if fs::remove_dir(&folder).is_ok() {
                removed_folders.push(folder);
            }
        }
    }

    outcome.moved_paths = moved.paths;
    let reverse = UndoRecord::MoveBack(MoveBack {
        steps: moved.steps,
        missing_folders: removed_folders,
        extra_folders: created_folders,
    });
    (
        Some(reverse),
        (!is_finished).then_some(UndoRecord::MoveBack(record)),
    )
}

/// Whether the source still has everything that is in the copy.
fn has_same_contents(source: &Path, copy: &Path) -> Result<bool, TransferError> {
    // FAT drives round the time to two seconds.
    const TIME_TOLERANCE: Duration = Duration::from_secs(2);

    let source_kind = Stamp::read(source)?;
    let copy_kind = Stamp::read(copy)?;

    if source_kind.kind != copy_kind.kind || source_kind.size != copy_kind.size {
        return Ok(false);
    }

    match copy_kind.kind {
        EntryType::Dir => {
            for entry in super::copy::read_dir_entries(copy)? {
                let source_entry = source.join(entry.file_name());

                if !path_entry_exists(&source_entry)
                    || !has_same_contents(&source_entry, &entry.path())?
                {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        EntryType::File => {
            let modified = |path: &Path| fs::metadata(path).and_then(|file| file.modified());
            let (Ok(source_time), Ok(copy_time)) = (modified(source), modified(copy)) else {
                return Ok(false);
            };
            let difference = source_time
                .duration_since(copy_time)
                .unwrap_or_else(|error| error.duration());
            Ok(difference <= TIME_TOLERANCE)
        }
        _ => Ok(true),
    }
}

/// Without a recycle bin an item is only removed when nothing is lost with it.
fn can_be_deleted_for_good(item: &CreatedItem) -> bool {
    let is_empty = item.contents.count == 1
        && Stamp::read(&item.path)
            .is_ok_and(|stamp| stamp.kind != EntryType::Link && stamp.size == 0);

    is_empty
        || item
            .source
            .as_deref()
            .is_some_and(|source| has_same_contents(source, &item.path).unwrap_or(false))
}

fn check_unchanged(item: &CreatedItem, tracker: &TransferTracker) -> Result<(), TransferError> {
    if !path_entry_exists(&item.path) {
        return Err("It is no longer there".into());
    }
    if read_tree_summary(&item.path, &|| tracker.check_cancel())? != item.contents {
        return Err("It changed after the operation, so it was kept".into());
    }
    Ok(())
}

fn remove_items(
    items: Vec<CreatedItem>,
    tracker: &TransferTracker,
    outcome: &mut UndoOutcome,
) -> (Option<UndoRecord>, Option<UndoRecord>) {
    let started = SystemTime::now();
    let mut bins = BinLookup::default();
    let mut trashed_paths = Vec::new();
    let mut remaining = Vec::new();

    for item in items.into_iter().rev() {
        let checked = tracker
            .check_cancel()
            .and_then(|()| check_unchanged(&item, tracker));

        match checked {
            Err(TransferError::Cancelled) => {
                remaining.insert(0, item);
                continue;
            }
            Err(error) => {
                tracker.fail(&item.path, None, error);
                continue;
            }
            Ok(()) => {}
        }

        let path = item.path.to_string_lossy().into_owned();
        let is_recyclable =
            bins.is_available(&path) && recycle_bin::unavailable_paths(vec![path]).is_empty();
        let path = normalize_path(&item.path.to_string_lossy());

        if is_recyclable {
            match trash(&item.path) {
                Ok(()) => {
                    trashed_paths.push(path.clone());
                    outcome.removed_paths.push(path);
                }
                Err(error) => tracker.fail(&item.path, None, error),
            }
        } else if can_be_deleted_for_good(&item) {
            match delete_for_good(&item.path) {
                Ok(()) => outcome.removed_paths.push(path),
                Err(failures) => {
                    for failure in failures {
                        tracker.fail(Path::new(&failure.path), None, failure.reason);
                    }
                }
            }
        } else {
            tracker.fail(
                &item.path,
                None,
                "There is no recycle bin for it and the original is gone, so it was kept",
            );
        }
    }

    (
        Some(UndoRecord::of_trashed(trashed_paths, started)),
        Some(UndoRecord::Remove(remaining)),
    )
}

fn trash(path: &Path) -> Result<(), String> {
    recycle_bin::move_to_trash(&[path], &AtomicBool::new(false))
        .pop()
        .unwrap_or(Ok(true))
        .map(|_| ())
}

fn delete_for_good(path: &Path) -> Result<(), Vec<ItemFailure>> {
    crate::permanent_delete::delete_permanently(&[path], &AtomicBool::new(false), &|_, _, _| {})
        .pop()
        .unwrap_or(Ok(true))
        .map(|_| ())
}

fn restore_items(items: TrashedItems, outcome: &mut UndoOutcome) -> Result<UndoRecord, String> {
    let restored = recycle_bin::restore_original_paths(
        &items.paths,
        items.trashed_after_ms..=items.trashed_before_ms,
    )?;
    outcome.restored_paths = restored.restored_paths;

    if let Some(error) = restored.error {
        outcome
            .failures
            .push(ItemFailure::new(Path::new(""), &error));
    }

    Ok(UndoRecord::of_created_paths(
        outcome.restored_paths.iter().map(Path::new),
    ))
}

#[cfg(test)]
mod tests {
    use super::super::{copy_items_impl, move_items_impl, PathResolution};
    use super::*;

    struct Folders {
        root: tempfile::TempDir,
        source: PathBuf,
        target: PathBuf,
    }

    fn folders() -> Folders {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source");
        let target = root.path().join("target");
        fs::create_dir(&source).unwrap();
        fs::create_dir(&target).unwrap();
        Folders {
            root,
            source,
            target,
        }
    }

    fn text(path: &Path) -> String {
        path.to_string_lossy().into_owned()
    }

    fn copy(source: &Path, target: &Path) -> u32 {
        let tracker = TransferTracker::default();
        let (result, _) = copy_items_impl(vec![text(source)], text(target), None, None, &tracker);
        assert!(result.success, "{:?}", result.error);
        UndoRecord::Remove(tracker.take_created_items())
            .keep()
            .unwrap()
    }

    fn move_to(source: &Path, target: &Path, resolutions: Option<Vec<PathResolution>>) -> u32 {
        let mut report = MoveReport::default();
        let (result, _) = move_items_impl(
            vec![text(source)],
            text(target),
            None,
            resolutions,
            &mut report,
            &TransferTracker::default(),
        );
        assert!(result.success, "{:?}", result.error);
        UndoRecord::of_move(report).unwrap().keep().unwrap()
    }

    fn undo(record_id: u32) -> UndoOutcome {
        run_undo(record_id, &TransferTracker::default()).unwrap()
    }

    #[test]
    fn a_copy_can_be_undone_and_redone() {
        let folders = folders();
        let album = folders.source.join("sfm undo album");
        fs::create_dir(&album).unwrap();
        fs::write(album.join("photo"), b"photo").unwrap();
        let copied = folders.target.join("sfm undo album");

        let undone = undo(copy(&album, &folders.target));
        assert_eq!(undone.failures, []);
        assert_eq!(undone.removed_paths.len(), 1);
        assert!(!copied.exists());
        assert!(album.join("photo").exists());

        if let Some(redo_id) = undone.reverse_id {
            let redone = undo(redo_id);
            assert_eq!(redone.failures, []);
            assert_eq!(fs::read(copied.join("photo")).unwrap(), b"photo");
            assert!(undo(redone.reverse_id.unwrap()).failures.is_empty());
            assert!(!copied.exists());
        }
    }

    #[test]
    fn a_copy_that_changed_is_kept() {
        let folders = folders();
        let album = folders.source.join("album");
        fs::create_dir(&album).unwrap();
        fs::write(album.join("photo"), b"photo").unwrap();
        let record_id = copy(&album, &folders.target);
        let added = folders.target.join("album/added");
        fs::write(&added, b"mine").unwrap();

        let outcome = undo(record_id);
        assert_eq!(outcome.failed_count, 1);
        assert!(outcome.removed_paths.is_empty());
        assert_eq!(outcome.reverse_id, None);
        assert_eq!(fs::read(added).unwrap(), b"mine");
        assert!(folders.target.join("album/photo").exists());
    }

    #[test]
    fn a_created_file_is_only_removed_while_it_is_untouched() {
        let folders = folders();
        let path = folders.source.join("sfm undo new file.txt");
        fs::write(&path, b"").unwrap();
        let record_id = UndoRecord::of_created_paths([path.as_path()])
            .keep()
            .unwrap();
        assert_eq!(undo(record_id).failures, []);
        assert!(!path.exists());

        fs::write(&path, b"").unwrap();
        let record_id = UndoRecord::of_created_paths([path.as_path()])
            .keep()
            .unwrap();
        fs::write(&path, b"text").unwrap();
        assert_eq!(undo(record_id).failed_count, 1);
        assert_eq!(fs::read(&path).unwrap(), b"text");
    }

    #[test]
    fn a_merged_move_goes_back_and_forth() {
        let folders = folders();
        let album = folders.source.join("album");
        let merged = folders.target.join("album");
        for folder in [&album, &merged] {
            fs::create_dir(folder).unwrap();
        }
        fs::write(album.join("new"), b"new").unwrap();
        fs::write(album.join("same"), b"incoming").unwrap();
        fs::write(merged.join("same"), b"existing").unwrap();
        fs::write(merged.join("old"), b"old").unwrap();
        let resolutions = vec![PathResolution {
            destination_path: text(&merged.join("same")),
            resolution: "auto-rename".to_string(),
            destination_version: None,
        }];

        let record_id = move_to(&album, &folders.target, Some(resolutions));
        assert!(!album.exists());
        assert_eq!(fs::read_dir(&merged).unwrap().count(), 4);

        let undone = undo(record_id);
        assert_eq!(undone.failures, []);
        assert_eq!(fs::read(album.join("new")).unwrap(), b"new");
        assert_eq!(fs::read(album.join("same")).unwrap(), b"incoming");
        assert_eq!(fs::read(merged.join("same")).unwrap(), b"existing");
        assert_eq!(fs::read_dir(&merged).unwrap().count(), 2);

        let redone = undo(undone.reverse_id.unwrap());
        assert_eq!(redone.failures, []);
        assert!(!album.exists());
        assert_eq!(fs::read_dir(&merged).unwrap().count(), 4);
    }

    #[test]
    fn a_move_back_never_overwrites_or_takes_a_changed_file() {
        let folders = folders();
        for name in ["changed", "taken", "fine"] {
            fs::write(folders.source.join(name), name).unwrap();
        }
        let mut report = MoveReport::default();
        move_items_impl(
            ["changed", "taken", "fine"]
                .map(|name| text(&folders.source.join(name)))
                .to_vec(),
            text(&folders.target),
            None,
            None,
            &mut report,
            &TransferTracker::default(),
        );
        fs::write(folders.target.join("changed"), b"edited later").unwrap();
        fs::write(folders.source.join("taken"), b"other").unwrap();

        let outcome = undo(UndoRecord::of_move(report).unwrap().keep().unwrap());
        assert_eq!(outcome.failed_count, 2);
        assert_eq!(outcome.moved_paths.len(), 1);
        assert_eq!(fs::read(folders.source.join("fine")).unwrap(), b"fine");
        assert_eq!(fs::read(folders.source.join("taken")).unwrap(), b"other");
        assert_eq!(fs::read(folders.target.join("taken")).unwrap(), b"taken");
        assert_eq!(
            fs::read(folders.target.join("changed")).unwrap(),
            b"edited later"
        );
    }

    #[test]
    fn undo_recreates_a_folder_that_is_gone_and_redo_removes_it() {
        let folders = folders();
        fs::write(folders.source.join("file"), b"file").unwrap();
        let record_id = move_to(&folders.source.join("file"), &folders.target, None);
        fs::remove_dir(&folders.source).unwrap();

        let undone = undo(record_id);
        assert_eq!(fs::read(folders.source.join("file")).unwrap(), b"file");
        assert_eq!(undo(undone.reverse_id.unwrap()).failures, []);
        assert!(!folders.source.exists());
        assert_eq!(fs::read(folders.target.join("file")).unwrap(), b"file");
        assert_eq!(fs::read_dir(folders.root.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_cancelled_undo_can_be_continued() {
        let folders = folders();
        fs::write(folders.source.join("file"), b"file").unwrap();
        let record_id = move_to(&folders.source.join("file"), &folders.target, None);
        let cancelled = TransferTracker::new(std::sync::Arc::new(AtomicBool::new(true)));

        let outcome = run_undo(record_id, &cancelled).unwrap();
        assert!(outcome.cancelled);
        assert_eq!(outcome.reverse_id, None);
        assert!(folders.target.join("file").exists());

        assert_eq!(undo(outcome.remaining_id.unwrap()).failures, []);
        assert!(folders.source.join("file").exists());
    }

    #[cfg(any(windows, target_os = "linux"))]
    #[test]
    fn a_trashed_version_is_not_mixed_up_with_a_later_one() {
        let folders = folders();
        let path = folders.source.join("sfm undo versions.txt");
        let mut record_ids = Vec::new();

        for version in ["first", "second"] {
            fs::write(&path, version).unwrap();
            let started = SystemTime::now();
            trash(&path).unwrap();
            record_ids.push(
                UndoRecord::of_trashed(vec![text(&path)], started)
                    .keep()
                    .unwrap(),
            );
            std::thread::sleep(Duration::from_millis(if cfg!(windows) {
                100
            } else {
                2100
            }));
        }

        let restored = undo(record_ids[0]);
        assert_eq!(fs::read(&path).unwrap(), b"first");
        assert_eq!(undo(restored.reverse_id.unwrap()).failures, []);
        undo(record_ids[1]);
        assert_eq!(fs::read(&path).unwrap(), b"second");
    }
}
