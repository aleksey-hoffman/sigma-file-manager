// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Does the items again that a copy or a move had no permission for, and nothing else. The list
//! comes from what the transfer recorded, so an answer about a taken name still counts, and an
//! item that nobody was asked about is never replaced.

#![cfg_attr(not(windows), allow(dead_code))]

use super::tracker::{
    CopyVersions, FailedEntry, FailureKind, ItemFailure, TransferError, TransferTotals,
    TransferTracker,
};
use super::transfer::{self, item_version, MoveLog};
use super::{
    check_copy_destination, copy_new_item, entry_kind, is_dir_empty, moved_path_pair,
    read_dir_entries, EntryKind, MovedPathPair,
};
use crate::open_folder::remove_item;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "step",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub(crate) enum RetryItem {
    Transfer {
        source: PathBuf,
        target: PathBuf,
        replaced_version: Option<String>,
        is_move: bool,
    },
    /// The item was copied, and only its source is left to remove.
    RemoveSource {
        source: PathBuf,
        target: PathBuf,
        versions: CopyVersions,
        /// A folder that is only left because of what was inside. It is not an item of its own.
        is_leftover_folder: bool,
    },
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RetryReport {
    pub cancelled: bool,
    pub done_count: u32,
    pub moved_paths: Vec<MovedPathPair>,
    pub failures: Vec<ItemFailure>,
    pub failed_count: u32,
}

impl RetryItem {
    fn paths(&self) -> [&Path; 2] {
        match self {
            Self::Transfer { source, target, .. } | Self::RemoveSource { source, target, .. } => {
                [source, target]
            }
        }
    }

    pub(crate) fn path_texts(&self) -> [String; 2] {
        self.paths()
            .map(|path| crate::utils::normalize_path(&path.to_string_lossy()))
    }

    fn is_leftover_folder(&self) -> bool {
        matches!(
            self,
            Self::RemoveSource {
                is_leftover_folder: true,
                ..
            }
        )
    }

    /// Whether both paths are complete, so they mean the same in another process.
    pub(crate) fn is_valid(&self) -> bool {
        self.paths().into_iter().all(|path| {
            path.is_absolute()
                && path.file_name().is_some()
                && path.to_str().is_some_and(|text| !text.contains('\0'))
                && !path
                    .components()
                    .any(|part| matches!(part, std::path::Component::ParentDir))
        })
    }
}

/// The bin of the user needs the app itself, which keeps track of what the bin stores.
fn is_in_recycle_bin(path: &Path) -> bool {
    path.components()
        .any(|part| part.as_os_str().eq_ignore_ascii_case("$recycle.bin"))
}

pub(crate) fn items_to_retry(tracker: &TransferTracker, is_move: bool) -> Vec<RetryItem> {
    let mut items: Vec<RetryItem> = tracker
        .failed_entries()
        .into_iter()
        .filter(|failed| matches!(failed.error, TransferError::AccessDenied(_)))
        .filter(|failed| !is_in_recycle_bin(&failed.source))
        .filter_map(|failed| {
            let FailedEntry { source, target, .. } = failed;
            let target = target?;
            Some(match failed.copied {
                Some(versions) => RetryItem::RemoveSource {
                    source,
                    target,
                    versions,
                    is_leftover_folder: false,
                },
                None => RetryItem::Transfer {
                    source,
                    target,
                    replaced_version: failed.replaced_version,
                    is_move,
                },
            })
        })
        .filter(RetryItem::is_valid)
        .collect();

    if !items.is_empty() {
        let folders = tracker.kept_folders().into_iter();
        items.extend(folders.map(|folder| RetryItem::RemoveSource {
            source: folder.source,
            target: folder.target,
            versions: folder.versions,
            is_leftover_folder: true,
        }));
    }
    items
}

pub(crate) fn retry_items(tracker: &TransferTracker, items: &[RetryItem]) -> RetryReport {
    set_totals(tracker, items);
    let mut moved = MoveLog::default();
    let mut done_count = 0;

    for item in items {
        if tracker.is_cancelled() {
            break;
        }

        let failed_before = tracker.failed_count();
        let result = check_links(item).and_then(|()| retry_item(tracker, item, &mut moved));

        if item.is_leftover_folder() {
            continue;
        }

        match result {
            Err(error) => {
                let [source, target] = item.paths();
                tracker.fail(source, Some(target), error);
            }
            Ok(()) if tracker.failed_count() == failed_before => done_count += 1,
            Ok(()) => {}
        }
    }

    RetryReport {
        cancelled: tracker.is_cancelled_by_user(),
        done_count,
        moved_paths: moved.paths,
        failures: tracker
            .failed_entries()
            .iter()
            .map(ItemFailure::from)
            .collect(),
        failed_count: tracker.failed_count(),
    }
}

fn set_totals(tracker: &TransferTracker, items: &[RetryItem]) {
    let mut totals = TransferTotals { bytes: 0, items: 0 };
    let mut pending: Vec<PathBuf> = items
        .iter()
        .filter_map(|item| match item {
            RetryItem::Transfer { source, .. } => Some(source.clone()),
            RetryItem::RemoveSource { .. } => None,
        })
        .collect();

    while let Some(path) = pending.pop() {
        if tracker.is_cancelled() {
            return;
        }

        let entries = if entry_kind(&path) == EntryKind::Dir {
            read_dir_entries(&path).unwrap_or_default()
        } else {
            Vec::new()
        };

        if entries.is_empty() {
            totals.items += 1;
            totals.bytes += fs::symlink_metadata(&path)
                .ok()
                .filter(fs::Metadata::is_file)
                .map_or(0, |metadata| metadata.len());
        }
        pending.extend(entries.into_iter().map(|entry| entry.path()));
    }

    tracker.set_totals(totals);
}

/// Every step checks the paths again when it changes something. This tells the user why.
#[cfg(windows)]
fn check_links(item: &RetryItem) -> Result<(), TransferError> {
    if !crate::guarded_path::is_active() {
        return Ok(());
    }

    for folder in item.paths().into_iter().filter_map(Path::parent) {
        let is_direct = crate::guarded_path::is_direct(folder)
            .map_err(|error| TransferError::from_io(folder, &error))?;

        if !is_direct {
            return Err(TransferError::Kept(FailureKind::ThroughLink));
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn check_links(_item: &RetryItem) -> Result<(), TransferError> {
    Ok(())
}

fn retry_item(
    tracker: &TransferTracker,
    item: &RetryItem,
    moved: &mut MoveLog,
) -> Result<(), TransferError> {
    match item {
        RetryItem::Transfer {
            source,
            target,
            replaced_version,
            is_move,
        } => transfer_again(
            tracker,
            source,
            target,
            replaced_version.as_deref(),
            *is_move,
            moved,
        ),
        RetryItem::RemoveSource {
            source,
            target,
            versions,
            ..
        } => {
            if entry_kind(source) == EntryKind::Missing {
                return Err(TransferError::Kept(FailureKind::Missing));
            }
            if item_version(source)? != versions.source || item_version(target)? != versions.target
            {
                return Err(TransferError::Kept(FailureKind::Changed));
            }

            remove_item(source, entry_kind(source) == EntryKind::Dir)
                .map_err(|error| TransferError::from_io(source, &error))?;
            moved.paths.push(moved_path_pair(source, target));
            Ok(())
        }
    }
}

fn transfer_again(
    tracker: &TransferTracker,
    source: &Path,
    target: &Path,
    replaced_version: Option<&str>,
    is_move: bool,
    moved: &mut MoveLog,
) -> Result<(), TransferError> {
    tracker.check_cancel()?;
    let source_kind = entry_kind(source);
    let target_kind = entry_kind(target);

    if source_kind == EntryKind::Missing {
        return Err(TransferError::Kept(FailureKind::Missing));
    }
    check_copy_destination(source, target)?;

    if target_kind == EntryKind::Missing {
        return if is_move {
            transfer::move_entry(tracker, source, target, None, moved)
        } else {
            copy_new_item(tracker, source, target)
        };
    }

    if let Some(version) = replaced_version {
        return if is_move {
            transfer::move_entry(tracker, source, target, Some(version), moved)
        } else {
            transfer::replace_copy(tracker, source, target, version)?.cleanup
        };
    }

    if source_kind != EntryKind::Dir || target_kind != EntryKind::Dir {
        return Err(format!("Destination already exists: {}", target.display()).into());
    }

    // The first try created the folder but could not read the source.
    for entry in read_dir_entries(source)? {
        let source = entry.path();
        let target = target.join(entry.file_name());

        match transfer_again(tracker, &source, &target, None, is_move, moved) {
            Err(TransferError::Cancelled) => return Err(TransferError::Cancelled),
            Err(error) => tracker.fail(&source, Some(&target), error),
            Ok(()) => {}
        }
    }

    if is_move && is_dir_empty(source) {
        remove_item(source, true).map_err(|error| TransferError::from_io(source, &error))?;
        moved.paths.push(moved_path_pair(source, target));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn denied(source: &Path, target: &Path) -> FailedEntry {
        FailedEntry {
            source: source.to_owned(),
            target: Some(target.to_owned()),
            replaced_version: None,
            copied: None,
            error: TransferError::AccessDenied("denied".into()),
        }
    }

    fn retry(tracker: &TransferTracker, is_move: bool) -> RetryReport {
        let items = items_to_retry(tracker, is_move);
        let request = serde_json::to_string(&items).unwrap();
        let received: Vec<RetryItem> = serde_json::from_str(&request).unwrap();
        assert_eq!(received, items);
        retry_items(&TransferTracker::default(), &received)
    }

    #[test]
    fn only_what_had_no_permission_is_done_again() {
        let temp = tempfile::tempdir().unwrap();
        let path = |name: &str| temp.path().join(name);
        fs::write(path("denied"), b"denied").unwrap();
        fs::write(path("in use"), b"in use").unwrap();
        let tracker = TransferTracker::default();
        tracker.record_failure(denied(&path("denied"), &path("denied copy")));
        tracker.fail(&path("in use"), Some(&path("in use copy")), "in use");
        tracker.record_failure(denied(Path::new("relative"), &path("anything")));

        let report = retry(&tracker, false);

        assert_eq!((report.done_count, report.failed_count), (1, 0));
        assert_eq!(fs::read(path("denied copy")).unwrap(), b"denied");
        assert!(path("denied").exists());
        assert!(!path("in use copy").exists());
    }

    #[test]
    fn an_item_is_replaced_only_as_it_was_reviewed() {
        let temp = tempfile::tempdir().unwrap();
        let path = |name: &str| temp.path().join(name);
        let tracker = TransferTracker::default();
        for name in ["reviewed", "changed", "new"] {
            fs::write(path(name), b"source").unwrap();
            fs::write(path(&format!("{name} target")), b"old").unwrap();
            let target = path(&format!("{name} target"));
            let mut failed = denied(&path(name), &target);
            failed.replaced_version = (name != "new").then(|| transfer::review(&target).unwrap());
            tracker.record_failure(failed);
        }
        fs::write(path("changed target"), b"changed later").unwrap();

        let report = retry(&tracker, true);

        assert_eq!((report.done_count, report.failed_count), (1, 2));
        assert_eq!(report.moved_paths.len(), 1);
        assert_eq!(fs::read(path("reviewed target")).unwrap(), b"source");
        assert_eq!(fs::read(path("changed target")).unwrap(), b"changed later");
        assert_eq!(fs::read(path("new target")).unwrap(), b"old");
        assert!(!path("reviewed").exists());
        assert!(path("changed").exists() && path("new").exists());
    }

    #[test]
    fn a_partly_made_folder_is_filled_without_replacing_anything() {
        let temp = tempfile::tempdir().unwrap();
        let (source, target) = (temp.path().join("source"), temp.path().join("target"));
        fs::create_dir_all(source.join("inner")).unwrap();
        fs::write(source.join("inner/file"), b"file").unwrap();
        fs::write(source.join("taken"), b"new").unwrap();
        fs::create_dir(&target).unwrap();
        fs::write(target.join("taken"), b"old").unwrap();
        let tracker = TransferTracker::default();
        tracker.record_failure(denied(&source, &target));

        let report = retry(&tracker, true);

        assert_eq!((report.done_count, report.failed_count), (0, 1));
        assert_eq!(
            report.failures[0].path,
            crate::utils::normalize_path(&source.join("taken").to_string_lossy())
        );
        assert_eq!(fs::read(target.join("inner/file")).unwrap(), b"file");
        assert_eq!(fs::read(target.join("taken")).unwrap(), b"old");
        assert!(source.join("taken").exists() && !source.join("inner").exists());
    }

    #[test]
    fn folders_that_a_move_had_to_keep_go_with_their_last_item() {
        let temp = tempfile::tempdir().unwrap();
        let (source, target) = (temp.path().join("source"), temp.path().join("target"));
        let files = ["a", "b"].map(|name| source.join("inner").join(name));
        fs::create_dir_all(source.join("inner")).unwrap();
        for file in &files {
            fs::write(file, b"data").unwrap();
        }
        let mut tracker = TransferTracker::default();
        let changed_files = files.clone();
        tracker.on_item = Some(Box::new(move |_, is_removed| {
            for file in changed_files
                .iter()
                .filter(|file| is_removed && file.exists())
            {
                fs::write(file, b"changed").unwrap();
            }
        }));
        transfer::copy_then_remove(&tracker, &source, &target, None, &mut MoveLog::default())
            .unwrap();
        let mut kept = tracker.failed_entries().pop().unwrap();
        assert!(files.contains(&kept.source) && kept.source.exists());

        // As if the file could not be removed because of its permissions.
        kept.error = TransferError::AccessDenied("denied".into());
        kept.copied.as_mut().unwrap().source = item_version(&kept.source).unwrap();
        tracker.record_failure(kept);
        let report = retry(&tracker, true);

        assert_eq!((report.done_count, report.failed_count), (1, 0));
        assert_eq!(report.moved_paths.len(), 3);
        assert!(!source.exists());
    }

    #[test]
    fn a_copied_source_is_removed_only_while_both_are_unchanged() {
        let temp = tempfile::tempdir().unwrap();
        let path = |name: &str| temp.path().join(name);
        let tracker = TransferTracker::default();
        for name in ["same", "source changed", "target changed"] {
            let (source, target) = (path(name), path(&format!("{name} copy")));
            fs::write(&source, b"data").unwrap();
            fs::write(&target, b"data").unwrap();
            let mut failed = denied(&source, &target);
            failed.copied = Some(CopyVersions {
                source: item_version(&source).unwrap(),
                target: item_version(&target).unwrap(),
            });
            tracker.record_failure(failed);
        }
        fs::write(path("source changed"), b"newer").unwrap();
        fs::remove_file(path("target changed copy")).unwrap();

        let report = retry(&tracker, true);

        assert_eq!((report.done_count, report.failed_count), (1, 2));
        assert!(!path("same").exists());
        assert!(path("source changed").exists() && path("target changed").exists());
    }
}
