// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

mod bulk_rename;
mod copy;
mod drive_clock;
mod journal;
mod pace;
mod parallel;
mod resume;
mod retry;
mod run;
mod scan;
mod tracker;
mod transfer;
mod undo;
pub(crate) use journal::{has_lost_drive, list_saved, Journal, SavedTransfer};
pub(crate) use pace::{set_speed_limit, TransferControl};
pub(crate) use resume::Resume;
pub(crate) use bulk_rename::{read_targets, run_rename};
pub use bulk_rename::{RenameOutcome, RenameRequest, RenameTargets};
#[cfg_attr(not(windows), allow(unused_imports))]
pub(crate) use retry::{items_to_retry, retry_items, RetryItem, RetryReport};
pub(crate) use run::run_transfer;
pub use run::TransferProgress;
pub(crate) use scan::TransferScan;
pub use tracker::ItemFailure;
pub(crate) use tracker::TransferTracker;
pub(crate) use transfer::is_active_stage;
pub(crate) use undo::{run_undo, UndoRecord};
pub use undo::{UndoHandle, UndoOutcome};

use crate::recycle_bin::{bin_sources, release_moved_items, transfer_name, BinSources};
use crate::utils::{
    normalize_path, path_entry_exists, source_and_destination_same_directory,
    unique_path_with_index,
};
use copy::{copy_dir, copy_leaf, read_dir_entries};
use parallel::for_each_item;
use resume::ResumedItem;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use tracker::{FailedEntry, NewItem, TransferError};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovedPathPair {
    pub from: String,
    pub to: String,
    pub version: Option<String>,
    /// The original path of an item that was moved out of the recycle bin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_from: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileOperationResult {
    pub success: bool,
    pub error: Option<String>,
    pub copied_count: Option<u32>,
    pub failed_count: Option<u32>,
    pub skipped_count: Option<u32>,
    #[serde(default)]
    pub moved_paths: Vec<MovedPathPair>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConflictItem {
    pub source_path: String,
    pub source_name: String,
    pub source_is_dir: bool,
    pub source_size: Option<u64>,
    pub source_modified_ms: Option<u64>,
    pub destination_path: String,
    pub destination_is_dir: bool,
    pub destination_version: Option<String>,
    pub destination_size: Option<u64>,
    pub destination_modified_ms: Option<u64>,
    pub relative_path: String,
    pub replace_removes_source: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathResolution {
    pub destination_path: String,
    pub resolution: String,
    pub destination_version: Option<String>,
}

const CANCELLED_MESSAGE: &str = "Operation cancelled";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    Missing,
    Dir,
    Leaf,
}

fn entry_kind(path: &Path) -> EntryKind {
    match fs::symlink_metadata(path) {
        Err(_) => EntryKind::Missing,
        Ok(metadata) if metadata.is_dir() => EntryKind::Dir,
        Ok(_) => EntryKind::Leaf,
    }
}

pub(crate) fn summarize_failures(failed_count: u32, last_error: Option<String>) -> Option<String> {
    match (failed_count, last_error) {
        (count, Some(last)) if count > 1 => {
            Some(format!("{} items failed. Last error: {}", count, last))
        }
        (_, Some(last)) => Some(last),
        (count, None) if count > 1 => Some(format!("{} items failed", count)),
        (_, None) => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictResolution {
    Replace,
    Skip,
    AutoRename,
}

impl ConflictResolution {
    fn from_str(value: &str) -> Self {
        match value {
            "replace" => ConflictResolution::Replace,
            "skip" => ConflictResolution::Skip,
            "auto-rename" => ConflictResolution::AutoRename,
            _ => ConflictResolution::AutoRename,
        }
    }
}

fn get_unique_destination_path(destination: &Path, name: &str) -> std::path::PathBuf {
    unique_path_with_index(&destination.join(name), 1, name, None, None)
}

/// Bin items can share an original name, and the user is asked only about names that were taken
/// before the transfer. So a bin item gets a free name if this transfer already used its own.
struct TransferNames {
    bin_sources: BinSources,
    used_names: HashSet<String>,
}

impl TransferNames {
    fn new(source_paths: &[String]) -> Self {
        Self {
            bin_sources: bin_sources(source_paths),
            used_names: HashSet::new(),
        }
    }

    fn destination_path(&self, source: &Path, destination: &Path, name: &str) -> PathBuf {
        if self.used_names.contains(&name.to_lowercase()) && self.bin_sources.contains_key(source) {
            get_unique_destination_path(destination, name)
        } else {
            destination.join(name)
        }
    }

    fn mark_used(&mut self, name: &str) {
        if !self.bin_sources.is_empty() {
            self.used_names.insert(name.to_lowercase());
        }
    }
}

fn path_resolution_key(path: &Path) -> String {
    normalize_path(&path.to_string_lossy())
}

pub(crate) fn path_resolution_from_entries(
    entries: Vec<PathResolution>,
) -> HashMap<String, ConflictResolution> {
    entries
        .into_iter()
        .map(|entry| {
            (
                normalize_path(&entry.destination_path),
                ConflictResolution::from_str(&entry.resolution),
            )
        })
        .collect()
}

pub(crate) fn get_path_resolution(
    resolutions: &HashMap<String, ConflictResolution>,
    destination: &Path,
) -> ConflictResolution {
    resolutions
        .get(&path_resolution_key(destination))
        .copied()
        .unwrap_or(ConflictResolution::AutoRename)
}

fn join_relative(prefix: &str, name: &str) -> String {
    let normalized_name = name.replace('\\', "/");
    if prefix.is_empty() {
        normalized_name
    } else {
        format!("{}/{}", prefix.replace('\\', "/"), normalized_name)
    }
}

fn system_time_to_unix_ms(time: SystemTime) -> Option<u64> {
    time.duration_since(UNIX_EPOCH)
        .ok()
        .map(|duration| duration.as_millis() as u64)
}

fn push_file_conflict(
    source_path: &Path,
    dest_path: &Path,
    relative_path: &str,
    out: &mut Vec<ConflictItem>,
) {
    let source_meta = fs::metadata(source_path).ok();
    let source_size = source_meta.as_ref().map(|metadata| metadata.len());
    let source_modified_ms = source_meta
        .as_ref()
        .and_then(|metadata| metadata.modified().ok())
        .and_then(system_time_to_unix_ms);
    let dest_meta = fs::metadata(dest_path).ok();
    let destination_size = dest_meta.as_ref().map(|metadata| metadata.len());
    let destination_modified_ms = dest_meta
        .as_ref()
        .and_then(|metadata| metadata.modified().ok())
        .and_then(system_time_to_unix_ms);
    out.push(ConflictItem {
        source_path: source_path.to_string_lossy().to_string(),
        source_name: dest_path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default(),
        source_is_dir: false,
        source_size,
        source_modified_ms,
        destination_path: dest_path.to_string_lossy().to_string(),
        destination_version: transfer::review(dest_path).ok(),
        destination_is_dir: false,
        destination_size,
        destination_modified_ms,
        relative_path: relative_path.to_string(),
        replace_removes_source: replace_would_remove_source(source_path, dest_path),
    });
}

impl ConflictItem {
    pub(crate) fn for_archive_entry(
        archive_path: &Path,
        relative_path: &Path,
        source_is_dir: bool,
        source_size: Option<u64>,
        destination_path: &Path,
    ) -> Self {
        let destination_metadata = fs::metadata(destination_path).ok();
        let destination_is_dir = entry_kind(destination_path) == EntryKind::Dir;

        ConflictItem {
            source_path: archive_path
                .join(relative_path)
                .to_string_lossy()
                .to_string(),
            source_name: relative_path
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
                .unwrap_or_default(),
            source_is_dir,
            source_size,
            source_modified_ms: None,
            destination_path: destination_path.to_string_lossy().to_string(),
            destination_is_dir,
            destination_version: None,
            destination_size: destination_metadata
                .as_ref()
                .filter(|_| !destination_is_dir)
                .map(|metadata| metadata.len()),
            destination_modified_ms: destination_metadata
                .and_then(|metadata| metadata.modified().ok())
                .and_then(system_time_to_unix_ms),
            relative_path: normalize_path(&relative_path.to_string_lossy()),
            replace_removes_source: replace_would_remove_source(archive_path, destination_path),
        }
    }
}

fn push_type_mismatch_conflict(
    source_path: &Path,
    dest_path: &Path,
    relative_path: &str,
    out: &mut Vec<ConflictItem>,
) {
    let source_size = if source_path.is_file() {
        fs::metadata(source_path)
            .ok()
            .map(|metadata| metadata.len())
    } else {
        None
    };
    let destination_size = if dest_path.is_file() {
        fs::metadata(dest_path).ok().map(|metadata| metadata.len())
    } else {
        None
    };
    out.push(ConflictItem {
        source_path: source_path.to_string_lossy().to_string(),
        source_name: dest_path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default(),
        source_is_dir: entry_kind(source_path) == EntryKind::Dir,
        source_size,
        source_modified_ms: None,
        destination_path: dest_path.to_string_lossy().to_string(),
        destination_version: transfer::review(dest_path).ok(),
        destination_is_dir: entry_kind(dest_path) == EntryKind::Dir,
        destination_size,
        destination_modified_ms: None,
        relative_path: relative_path.to_string(),
        replace_removes_source: replace_would_remove_source(source_path, dest_path),
    });
}

fn push_conflict_for_kinds(
    source: &Path,
    dest: &Path,
    relative_path: &str,
    out: &mut Vec<ConflictItem>,
) {
    match (entry_kind(source), entry_kind(dest)) {
        (EntryKind::Missing, _) | (_, EntryKind::Missing) => {}
        (EntryKind::Dir, EntryKind::Dir) => {
            collect_merge_conflicts(source, dest, relative_path, out)
        }
        (EntryKind::Leaf, EntryKind::Leaf) => push_file_conflict(source, dest, relative_path, out),
        _ => push_type_mismatch_conflict(source, dest, relative_path, out),
    }
}

fn collect_merge_conflicts(
    source: &Path,
    dest: &Path,
    relative_prefix: &str,
    out: &mut Vec<ConflictItem>,
) {
    let Ok(entries) = fs::read_dir(source) else {
        return;
    };

    for entry in entries.flatten() {
        let child_source = entry.path();
        let Some(child_name) = child_source.file_name() else {
            continue;
        };
        let child_dest = dest.join(child_name);
        let rel = join_relative(relative_prefix, &child_name.to_string_lossy());
        push_conflict_for_kinds(&child_source, &child_dest, &rel, out);
    }
}

fn check_conflicts_sync(source_paths: Vec<String>, destination_path: String) -> Vec<ConflictItem> {
    let destination = Path::new(&destination_path);
    let mut conflicts = Vec::new();

    if !destination.is_dir() {
        return conflicts;
    }

    for source_path_str in &source_paths {
        let source = Path::new(source_path_str);
        let Some(file_name) = transfer_name(source) else {
            continue;
        };
        push_conflict_for_kinds(
            source,
            &destination.join(&file_name),
            &file_name.replace('\\', "/"),
            &mut conflicts,
        );
    }

    conflicts
}

/// The conflicts of a transfer that the answers of the user don't cover, because they came up
/// after the question or the item changed since.
pub(crate) fn find_new_conflicts(
    source_paths: &[String],
    destination_path: &str,
    answers: Option<&[PathResolution]>,
) -> Vec<ConflictItem> {
    let answers: HashMap<String, &PathResolution> = answers
        .unwrap_or_default()
        .iter()
        .map(|answer| (normalize_path(&answer.destination_path), answer))
        .collect();
    let mut conflicts = check_conflicts_sync(source_paths.to_vec(), destination_path.to_string());
    conflicts.retain(|conflict| {
        answers
            .get(&normalize_path(&conflict.destination_path))
            .is_none_or(|answer| {
                ConflictResolution::from_str(&answer.resolution) == ConflictResolution::Replace
                    && answer.destination_version != conflict.destination_version
            })
    });
    conflicts
}

#[tauri::command]
pub async fn check_conflicts(
    source_paths: Vec<String>,
    destination_path: String,
) -> Result<Vec<ConflictItem>, String> {
    tokio::task::spawn_blocking(move || check_conflicts_sync(source_paths, destination_path))
        .await
        .map_err(|_| "Conflict check task failed".to_string())
}

fn resolved_entry_path(path: &Path) -> Option<PathBuf> {
    let is_symlink = fs::symlink_metadata(path)
        .map(|metadata| metadata.file_type().is_symlink())
        .unwrap_or(false);

    if !is_symlink {
        if let Ok(canonical_path) = path.canonicalize() {
            return Some(canonical_path);
        }
    }

    let parent = path.parent()?;
    let name = path.file_name()?;
    Some(parent.canonicalize().ok()?.join(name))
}

fn replace_would_remove_source(source: &Path, dest: &Path) -> bool {
    let (Some(source_entry), Some(dest_entry)) =
        (resolved_entry_path(source), resolved_entry_path(dest))
    else {
        return false;
    };

    if source_entry.starts_with(&dest_entry) {
        return true;
    }

    matches!(
        (source.canonicalize(), dest.canonicalize()),
        (Ok(source_target), Ok(dest_target)) if source_target == dest_target
    )
}

pub(crate) fn ensure_replace_keeps_source(source: &Path, dest: &Path) -> Result<(), String> {
    if replace_would_remove_source(source, dest) {
        return Err(format!(
            "Cannot replace {}: it is or contains the item being transferred",
            dest.display()
        ));
    }

    Ok(())
}

fn is_dir_empty(path: &Path) -> bool {
    fs::read_dir(path)
        .map(|mut iterator| iterator.next().is_none())
        .unwrap_or(true)
}

fn resolve_existing_prefix(path: &Path) -> Option<PathBuf> {
    let mut existing_path = path;
    let mut missing_components = Vec::new();

    while !existing_path.exists() {
        missing_components.push(existing_path.file_name()?.to_os_string());
        existing_path = existing_path.parent()?;
    }

    let mut resolved_path = existing_path.canonicalize().ok()?;
    for component in missing_components.iter().rev() {
        resolved_path.push(component);
    }

    Some(resolved_path)
}

fn destination_is_inside_source_directory(source: &Path, dest: &Path) -> bool {
    if !source.is_dir() {
        return false;
    }

    let Ok(source_path) = source.canonicalize() else {
        return false;
    };

    let Some(dest_path) = resolve_existing_prefix(dest) else {
        return false;
    };

    dest_path.starts_with(&source_path)
}

fn should_fallback_to_copy_delete(error: &std::io::Error, source: &Path, dest: &Path) -> bool {
    if destination_is_inside_source_directory(source, dest) {
        return false;
    }

    if error.kind() == std::io::ErrorKind::AlreadyExists {
        return true;
    }
    if cfg!(target_os = "macos") {
        let errno = error.raw_os_error();
        errno == Some(18) || errno == Some(22)
    } else if cfg!(unix) {
        error.raw_os_error() == Some(18)
    } else if cfg!(windows) {
        error.raw_os_error() == Some(17)
    } else {
        false
    }
}

pub(crate) fn check_copy_destination(source: &Path, dest: &Path) -> Result<(), String> {
    if destination_is_inside_source_directory(source, dest) {
        return Err(format!("Cannot transfer {} into itself", source.display()));
    }
    Ok(())
}

fn moved_path_pair(from: &Path, to: &Path) -> MovedPathPair {
    MovedPathPair {
        from: normalize_path(&from.to_string_lossy()),
        to: normalize_path(&to.to_string_lossy()),
        version: None,
        display_from: None,
    }
}

/// A move that an earlier run finished. `None` when the item is not there any more.
fn present_pair(from: &Path, to: &Path) -> Option<MovedPathPair> {
    let mut pair = moved_path_pair(from, to);
    pair.version = Some(transfer::item_version(to).ok()?);
    Some(pair)
}

struct MergePlan {
    choices: HashMap<String, ConflictResolution>,
    reviewed: HashMap<String, String>,
}

impl MergePlan {
    fn new(entries: Vec<PathResolution>) -> Self {
        let reviewed = entries
            .iter()
            .filter_map(|entry| {
                entry
                    .destination_version
                    .as_ref()
                    .map(|version| (normalize_path(&entry.destination_path), version.clone()))
            })
            .collect();
        Self {
            choices: path_resolution_from_entries(entries),
            reviewed,
        }
    }

    fn replacement(
        &self,
        tracker: &TransferTracker,
        dest: &Path,
    ) -> Result<Option<&str>, TransferError> {
        if !matches!(
            get_path_resolution(&self.choices, dest),
            ConflictResolution::Replace
        ) {
            return Ok(None);
        }
        let version = self
            .reviewed
            .get(&path_resolution_key(dest))
            .ok_or_else(|| format!("Cannot verify replacement of {}", dest.display()))?;
        if transfer::review_with_cancel(tracker, dest)? != *version {
            return Err(format!("Destination changed. Review {} again.", dest.display()).into());
        }
        Ok(Some(version))
    }

    fn reviewed_version(&self, dest: &Path) -> Option<String> {
        (get_path_resolution(&self.choices, dest) == ConflictResolution::Replace)
            .then(|| self.reviewed.get(&path_resolution_key(dest)).cloned())
            .flatten()
    }
}

#[derive(Default)]
struct CopyMergeResult {
    skipped: u32,
    changed: bool,
}

/// Copies an item to a free path and notes it as new, even when a part of it failed.
fn copy_new_item(
    tracker: &TransferTracker,
    source: &Path,
    target: &Path,
) -> Result<(), TransferError> {
    tracker.note_item(source, target);
    if entry_kind(source) != EntryKind::Dir {
        let copied = copy_leaf(tracker, source, target, None)?;
        let new_item = NewItem::new(source, &copied.path);
        new_item.add_written(&copied.path, copied.stamp.as_ref());
        tracker.add_created(&new_item);
        return Ok(());
    }
    let target = copy::free_dir_path(tracker, source, target.to_owned())?;
    let new_item = NewItem::new(source, &target);
    let result = copy_dir(tracker, source, &target, Some(&new_item));
    tracker.add_created(&new_item);
    result
}

/// Goes on with an item that an earlier run began.
fn copy_resumed_item(
    tracker: &TransferTracker,
    source: &Path,
    item: &ResumedItem,
) -> Result<(), TransferError> {
    if !item.is_replacement {
        return copy_new_item(tracker, source, &item.target);
    }
    // An undo can't bring back what was replaced, so it does not remove the copy either.
    tracker.note_replaced_item();
    if entry_kind(source) == EntryKind::Dir {
        copy_dir(tracker, source, &item.target, None)
    } else {
        copy_leaf(tracker, source, &item.target, None).map(|_| ())
    }
}

fn copy_merge_children(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    resolutions: &MergePlan,
    outcome: &mut CopyMergeResult,
) -> Result<(), TransferError> {
    let copy_child = |entry: &fs::DirEntry| {
        let source_path = entry.path();
        let dest_path = dest.join(entry.file_name());
        let mut child_outcome = CopyMergeResult::default();
        if let Err(error) = copy_merge(
            tracker,
            &source_path,
            &dest_path,
            resolutions,
            &mut child_outcome,
        ) {
            tracker.record_failure(FailedEntry {
                replaced_version: resolutions.reviewed_version(&dest_path),
                source: source_path,
                target: Some(dest_path),
                copied: None,
                error,
            });
        }
        child_outcome
    };
    let (new_entries, taken_entries) = split_by_free_name(tracker, read_dir_entries(source)?, dest);
    let new_outcomes = for_each_item(tracker, source, dest, &new_entries, copy_child);

    for child_outcome in new_outcomes
        .into_iter()
        .chain(taken_entries.iter().map(copy_child))
    {
        outcome.skipped += child_outcome.skipped;
        outcome.changed |= child_outcome.changed;
    }
    tracker.check_cancel()
}

/// Items with a free name go first and don't get in each other's way. The others can be given a
/// new name, which must not be one that a new item is about to take.
fn split_by_free_name(
    tracker: &TransferTracker,
    entries: Vec<fs::DirEntry>,
    dest: &Path,
) -> (Vec<fs::DirEntry>, Vec<fs::DirEntry>) {
    let mut names = HashSet::new();
    entries.into_iter().partition(|entry| {
        let resumed = tracker.resumed_item(&entry.path());
        let target =
            resumed.map_or_else(|| dest.join(entry.file_name()), |item| item.target.clone());
        (resumed.is_some() || !path_entry_exists(&target)) && names.insert(lowercase_name(&target))
    })
}

fn lowercase_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}

/// Items of the selection that take a free name. They are collected and then transferred together.
#[derive(Default)]
struct NewItems {
    items: Vec<(PathBuf, PathBuf)>,
    names: HashSet<String>,
}

impl NewItems {
    /// Returns `false` when the item has to wait until the collected ones are done.
    fn add(&mut self, source: &Path, dest: &Path, is_resumed: bool) -> bool {
        let is_new = entry_kind(source) == EntryKind::Leaf
            && (is_resumed || !path_entry_exists(dest))
            && self.names.insert(lowercase_name(dest));

        if is_new {
            self.items.push((source.to_owned(), dest.to_owned()));
        }

        is_new
    }

    fn transfer<Output: Send>(
        &mut self,
        tracker: &TransferTracker,
        destination: &Path,
        work: impl Fn(&Path, &Path) -> Output + Send + Sync,
    ) -> Vec<Output> {
        let items = std::mem::take(self).items;
        let Some(source_folder) = items.first().and_then(|(source, _)| source.parent()) else {
            return Vec::new();
        };

        for_each_item(
            tracker,
            source_folder,
            destination,
            &items,
            |(source, dest)| work(source, dest),
        )
    }
}

fn copy_new_items(
    tracker: &TransferTracker,
    destination: &Path,
    new_items: &mut NewItems,
    resolution_for: impl Fn(&Path) -> ConflictResolution + Send + Sync,
    counts: &mut TransferCounts,
) {
    let copied = new_items.transfer(tracker, destination, |source, dest| {
        let copy = |target: &Path| copy_new_item(tracker, source, target);
        with_free_name(dest, &mut dest.to_owned(), resolution_for(dest), copy)
            .map_err(|error| tracker.fail(source, Some(dest), error))
            .is_ok()
    });
    counts.done += copied.into_iter().filter(|is_copied| *is_copied).count() as u32;
}

fn move_new_items(
    tracker: &TransferTracker,
    destination: &Path,
    new_items: &mut NewItems,
    resolution_for: impl Fn(&Path) -> ConflictResolution + Send + Sync,
    counts: &mut TransferCounts,
    moved: &mut transfer::MoveLog,
) {
    let logs = new_items.transfer(tracker, destination, |source, dest| {
        let mut log = transfer::MoveLog::default();
        let result = with_free_name(dest, &mut dest.to_owned(), resolution_for(dest), |target| {
            transfer::move_entry(tracker, source, target, None, &mut log)
        });
        if let Err(error) = result {
            tracker.fail(source, Some(dest), error);
        }
        log
    });

    for log in logs {
        counts.done += u32::from(!log.paths.is_empty());
        moved.append(log);
    }
}

/// Moves an item, also to another volume, and fails if the destination exists.
pub(crate) fn move_without_replacing(source: &Path, dest: &Path) -> Result<(), String> {
    let mut moved = transfer::MoveLog::default();
    let tracker = TransferTracker::default();
    transfer::move_entry(&tracker, source, dest, None, &mut moved)?;
    tracker.last_failure_message().map_or(Ok(()), Err)
}

pub(crate) fn unique_sibling_path(dest: &Path) -> Result<PathBuf, String> {
    let parent = dest.parent().ok_or("No parent directory")?;
    let name = dest.file_name().ok_or("Invalid destination file name")?;
    Ok(get_unique_destination_path(
        parent,
        name.to_string_lossy().as_ref(),
    ))
}

/// Another transfer can take a free name between the check and the first write. When both items
/// should be kept, the next free name after `dest` is used then, and `target` tells which one.
fn with_free_name<T>(
    dest: &Path,
    target: &mut PathBuf,
    resolution: ConflictResolution,
    mut transfer: impl FnMut(&Path) -> Result<T, TransferError>,
) -> Result<T, TransferError> {
    const MAX_RETRIES: usize = 20;

    for _ in 0..MAX_RETRIES {
        match transfer(target) {
            Err(TransferError::NameTaken(_)) if resolution == ConflictResolution::AutoRename => {
                *target = unique_sibling_path(dest)?;
            }
            result => return result,
        }
    }
    transfer(target)
}

fn copy_merge(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    resolutions: &MergePlan,
    outcome: &mut CopyMergeResult,
) -> Result<(), TransferError> {
    tracker.check_cancel()?;
    let source_kind = entry_kind(source);

    if source_kind == EntryKind::Missing {
        return Err(format!("Source path does not exist: {}", source.display()).into());
    }

    if let Some(item) = tracker.resumed_item(source) {
        outcome.changed = true;
        return copy_resumed_item(tracker, source, item);
    }

    if normalize_path(&source.to_string_lossy()) == normalize_path(&dest.to_string_lossy()) {
        if source_kind == EntryKind::Leaf {
            return match get_path_resolution(&resolutions.choices, dest) {
                ConflictResolution::Skip => {
                    outcome.skipped += 1;
                    Ok(())
                }
                ConflictResolution::Replace => Ok(()),
                ConflictResolution::AutoRename => {
                    let mut target = unique_sibling_path(dest)?;
                    with_free_name(
                        dest,
                        &mut target,
                        ConflictResolution::AutoRename,
                        |target| copy_new_item(tracker, source, target),
                    )
                }
            };
        }

        return copy_merge_children(tracker, source, source, resolutions, outcome);
    }

    if source_kind == EntryKind::Dir {
        check_copy_destination(source, dest)?;
        if entry_kind(dest) == EntryKind::Dir {
            ensure_replace_keeps_source(source, dest)?;
        }
    }
    let expected = resolutions.replacement(tracker, dest)?;
    let dest_kind = entry_kind(dest);
    if source_kind == EntryKind::Dir && dest_kind == EntryKind::Dir {
        return copy_merge_children(tracker, source, dest, resolutions, outcome);
    }

    let mut target = dest.to_owned();
    if dest_kind != EntryKind::Missing {
        match get_path_resolution(&resolutions.choices, dest) {
            ConflictResolution::Skip => {
                outcome.skipped += 1;
                return Ok(());
            }
            ConflictResolution::Replace => {
                let installed = transfer::replace_copy(
                    tracker,
                    source,
                    dest,
                    expected.ok_or("Missing replacement approval")?,
                )?;
                outcome.changed = true;
                return installed.cleanup;
            }
            ConflictResolution::AutoRename => target = unique_sibling_path(dest)?,
        }
    }
    let resolution = get_path_resolution(&resolutions.choices, dest);
    let result = with_free_name(dest, &mut target, resolution, |target| {
        copy_new_item(tracker, source, target)
    });
    outcome.changed |= path_entry_exists(&target);
    result
}

/// The target of an earlier run, unless something else is there now.
fn resumed_move<'tracker>(
    tracker: &'tracker TransferTracker,
    source: &Path,
) -> Option<&'tracker ResumedItem> {
    tracker
        .resumed_item(source)
        .filter(|item| item.is_copied || !path_entry_exists(&item.target))
}

fn move_merge(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    plan: &MergePlan,
    skipped_count: &mut u32,
    moved: &mut transfer::MoveLog,
) -> Result<(), TransferError> {
    tracker.check_cancel()?;
    let source_kind = entry_kind(source);
    if source_kind == EntryKind::Missing {
        return Err(format!("Source path does not exist: {}", source.display()).into());
    }
    if let Some(item) = resumed_move(tracker, source) {
        return transfer::move_entry(tracker, source, &item.target, None, moved);
    }
    if source_kind == EntryKind::Dir {
        check_copy_destination(source, dest)?;
    }
    let expected = plan.replacement(tracker, dest)?;
    let dest_kind = entry_kind(dest);
    if source_kind == EntryKind::Dir && dest_kind == EntryKind::Dir {
        ensure_replace_keeps_source(source, dest)?;
        let start = moved.paths.len();
        let move_child = |entry: &fs::DirEntry| {
            let source_path = entry.path();
            let dest_path = dest.join(entry.file_name());
            let mut skipped = 0;
            let mut log = transfer::MoveLog::default();
            if let Err(error) = move_merge(
                tracker,
                &source_path,
                &dest_path,
                plan,
                &mut skipped,
                &mut log,
            ) {
                tracker.record_failure(FailedEntry {
                    replaced_version: plan.reviewed_version(&dest_path),
                    source: source_path,
                    target: Some(dest_path),
                    copied: None,
                    error,
                });
            }
            (skipped, log)
        };
        let (new_entries, taken_entries) =
            split_by_free_name(tracker, read_dir_entries(source)?, dest);
        let new_results = for_each_item(tracker, source, dest, &new_entries, move_child);

        for (skipped, log) in new_results
            .into_iter()
            .chain(taken_entries.iter().map(move_child))
        {
            *skipped_count += skipped;
            moved.append(log);
        }
        tracker.check_cancel()?;
        if is_dir_empty(source) {
            crate::open_folder::remove_item(source, true)
                .map_err(|error| TransferError::from_io(source, &error))?;
            moved.removed_folders.push(source.to_owned());
            tracker.write_record(|| journal::Record::RemovedFolder {
                path: source.to_owned(),
            });
            // The parent covers ordinary descendants. Keep explicit rename exceptions.
            let children = moved.paths.split_off(start);
            moved.paths.extend(children.into_iter().filter(|pair| {
                Path::new(&pair.from).file_name() != Path::new(&pair.to).file_name()
            }));
            moved.paths.push(moved_path_pair(source, dest));
        }
        return Ok(());
    }
    let mut target = dest.to_owned();
    if dest_kind != EntryKind::Missing {
        match get_path_resolution(&plan.choices, dest) {
            ConflictResolution::Skip => {
                *skipped_count += 1;
                return Ok(());
            }
            ConflictResolution::AutoRename => target = unique_sibling_path(dest)?,
            ConflictResolution::Replace => {}
        }
    }
    let resolution = get_path_resolution(&plan.choices, dest);
    with_free_name(dest, &mut target, resolution, |target| {
        transfer::move_entry(tracker, source, target, expected, moved)
    })
}

fn transfer_rejected(error: String) -> FileOperationResult {
    FileOperationResult {
        success: false,
        error: Some(error),
        copied_count: None,
        failed_count: None,
        skipped_count: None,
        moved_paths: Vec::new(),
    }
}

fn check_destination_folder(destination: &Path) -> Result<(), FileOperationResult> {
    let problem = if !destination.exists() {
        "Destination path does not exist"
    } else if !destination.is_dir() {
        "Destination is not a directory"
    } else {
        return Ok(());
    };

    Err(transfer_rejected(format!(
        "{problem}: {}",
        destination.display()
    )))
}

struct TransferCounts {
    done: u32,
    skipped: u32,
}

/// Also returns whether the user cancelled the transfer.
fn finish_transfer(
    tracker: &TransferTracker,
    counts: TransferCounts,
    moved_paths: Vec<MovedPathPair>,
) -> (FileOperationResult, bool) {
    let failed_count = tracker.failed_count();
    let is_cancelled = tracker.is_cancelled_by_user();
    let error = tracker
        .not_enough_space()
        .map(|_| "Not enough free space at the destination".to_string())
        .or_else(|| summarize_failures(failed_count, tracker.last_failure_message()));

    (
        FileOperationResult {
            success: !tracker.is_cancelled() && failed_count == 0,
            error: error.filter(|_| !is_cancelled),
            copied_count: Some(counts.done),
            failed_count: Some(failed_count),
            skipped_count: Some(counts.skipped),
            moved_paths,
        },
        is_cancelled,
    )
}

pub(crate) fn copy_items_impl(
    source_paths: Vec<String>,
    destination_path: String,
    conflict_resolution: Option<String>,
    per_path_resolutions: Option<Vec<PathResolution>>,
    tracker: &TransferTracker,
) -> (FileOperationResult, bool) {
    let destination = Path::new(&destination_path);
    let legacy_resolution = conflict_resolution
        .as_deref()
        .map(ConflictResolution::from_str);
    let merge_map = per_path_resolutions.map(MergePlan::new);
    let resolution_for = |dest: &Path| match &merge_map {
        Some(map) => get_path_resolution(&map.choices, dest),
        None => legacy_resolution.unwrap_or(ConflictResolution::AutoRename),
    };

    if let Err(rejected) = check_destination_folder(destination) {
        return (rejected, false);
    }

    let mut counts = TransferCounts {
        done: 0,
        skipped: 0,
    };
    let mut transfer_names = TransferNames::new(&source_paths);
    let mut new_items = NewItems::default();

    for source_path_str in &source_paths {
        if tracker.is_cancelled() {
            break;
        }

        let source = Path::new(source_path_str);

        if !path_entry_exists(source) {
            tracker.fail(
                source,
                None,
                format!("Source path does not exist: {source_path_str}"),
            );
            continue;
        }

        let Some(file_name) = transfer_name(source) else {
            tracker.fail(
                source,
                None,
                format!("Invalid source path: {source_path_str}"),
            );
            continue;
        };

        let may_replace = |dest: &Path| {
            merge_map.as_ref().is_some_and(|map| {
                get_path_resolution(&map.choices, dest) == ConflictResolution::Replace
            })
        };
        let free_path = destination.join(&file_name);
        let resumed = tracker.resumed_item(source);
        let is_collected = match resumed {
            Some(item) => !item.is_replacement && new_items.add(source, &item.target, true),
            None => {
                transfer_names.bin_sources.is_empty()
                    && !may_replace(&free_path)
                    && new_items.add(source, &free_path, false)
            }
        };
        if is_collected {
            continue;
        }
        copy_new_items(
            tracker,
            destination,
            &mut new_items,
            resolution_for,
            &mut counts,
        );

        if let Some(item) = resumed {
            match copy_resumed_item(tracker, source, item) {
                Ok(()) => {
                    counts.done += 1;
                    transfer_names.mark_used(&file_name);
                }
                Err(error) => tracker.fail(source, Some(&item.target), error),
            }
            continue;
        }

        if let Some(map) = &merge_map {
            let dest_path = transfer_names.destination_path(source, destination, &file_name);
            let mut outcome = CopyMergeResult::default();
            let result = copy_merge(tracker, source, &dest_path, map, &mut outcome);
            counts.skipped += outcome.skipped;
            counts.done += u32::from(outcome.changed);
            if outcome.changed {
                transfer_names.mark_used(&file_name);
            }
            if let Err(error) = result {
                tracker.record_failure(FailedEntry {
                    source: source.to_owned(),
                    replaced_version: map.reviewed_version(&dest_path),
                    target: Some(dest_path),
                    copied: None,
                    error,
                });
            }
            continue;
        }

        let mut dest_path = if source_and_destination_same_directory(source, destination) {
            get_unique_destination_path(destination, &file_name)
        } else {
            let initial_dest = transfer_names.destination_path(source, destination, &file_name);
            if !path_entry_exists(&initial_dest) {
                initial_dest
            } else {
                match legacy_resolution.unwrap_or(ConflictResolution::AutoRename) {
                    ConflictResolution::Skip => {
                        counts.skipped += 1;
                        continue;
                    }
                    ConflictResolution::Replace => {
                        let mut replaced_version = None;
                        let replaced =
                            check_replacement(tracker, source, &initial_dest).and_then(|version| {
                                let version = replaced_version.insert(version);
                                let installed = transfer::replace_copy(
                                    tracker,
                                    source,
                                    &initial_dest,
                                    version,
                                )?;
                                counts.done += 1;
                                transfer_names.mark_used(&file_name);
                                installed.cleanup
                            });
                        if let Err(error) = replaced {
                            tracker.record_failure(FailedEntry {
                                source: source.to_owned(),
                                target: Some(initial_dest),
                                replaced_version,
                                copied: None,
                                error,
                            });
                        }
                        continue;
                    }
                    ConflictResolution::AutoRename => {
                        get_unique_destination_path(destination, &file_name)
                    }
                }
            }
        };

        let copied = check_copy_destination(source, &dest_path)
            .map_err(TransferError::from)
            .and_then(|()| {
                with_free_name(
                    &destination.join(&file_name),
                    &mut dest_path,
                    resolution_for(&destination.join(&file_name)),
                    |target| copy_new_item(tracker, source, target),
                )
            });

        match copied {
            Ok(()) => {
                counts.done += 1;
                transfer_names.mark_used(&file_name);
            }
            Err(error) => tracker.fail(source, Some(&dest_path), error),
        }
    }

    copy_new_items(
        tracker,
        destination,
        &mut new_items,
        resolution_for,
        &mut counts,
    );
    finish_transfer(tracker, counts, Vec::new())
}

/// The version of the item that a "replace all" answer covers.
fn check_replacement(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
) -> Result<String, TransferError> {
    check_copy_destination(source, dest)?;
    transfer::review_with_cancel(tracker, dest)
}

/// The folders a copy or move changes, kept before the operation takes its arguments.
pub(crate) struct TransferredPaths {
    destination_path: String,
    transferred_paths: Vec<PathBuf>,
    source_paths: Vec<String>,
    is_move: bool,
}

impl TransferredPaths {
    pub(crate) fn new(source_paths: &[String], destination_path: &str, is_move: bool) -> Self {
        let destination = Path::new(destination_path);

        Self {
            destination_path: destination_path.to_string(),
            transferred_paths: source_paths
                .iter()
                .filter_map(|source_path| transfer_name(Path::new(source_path)))
                .map(|name| destination.join(name))
                .collect(),
            source_paths: source_paths.to_vec(),
            is_move,
        }
    }

    /// An item copied onto an existing folder merges into it at any depth, so its whole
    /// destination tree is resynced.
    pub(crate) fn queue_search_index_update(&self) {
        crate::global_search::queue_folder_sync([&self.destination_path]);
        crate::global_search::queue_subtree_sync(&self.transferred_paths);

        if self.is_move {
            crate::global_search::queue_parent_folder_sync(&self.source_paths);
        }
    }
}

#[tauri::command]
pub fn copy_items(
    source_paths: Vec<String>,
    destination_path: String,
    conflict_resolution: Option<String>,
    per_path_resolutions: Option<Vec<PathResolution>>,
) -> FileOperationResult {
    let search_index_update = TransferredPaths::new(&source_paths, &destination_path, false);
    let result = copy_items_impl(
        source_paths,
        destination_path,
        conflict_resolution,
        per_path_resolutions,
        &TransferTracker::default(),
    )
    .0;
    search_index_update.queue_search_index_update();
    result
}

/// What a move leaves behind besides its result.
#[derive(Default)]
pub(crate) struct MoveReport {
    pub retained_copies: u32,
    pub steps: Vec<MovedPathPair>,
    pub removed_folders: Vec<PathBuf>,
}

pub(crate) fn move_items_impl(
    source_paths: Vec<String>,
    destination_path: String,
    conflict_resolution: Option<String>,
    per_path_resolutions: Option<Vec<PathResolution>>,
    report: &mut MoveReport,
    tracker: &TransferTracker,
) -> (FileOperationResult, bool) {
    let destination = Path::new(&destination_path);
    let legacy_resolution = conflict_resolution
        .as_deref()
        .map(ConflictResolution::from_str);
    let merge_map = per_path_resolutions.map(MergePlan::new);
    let resolution_for = |dest: &Path| match &merge_map {
        Some(map) => get_path_resolution(&map.choices, dest),
        None => legacy_resolution.unwrap_or(ConflictResolution::Skip),
    };

    if let Err(rejected) = check_destination_folder(destination) {
        return (rejected, false);
    }

    let mut counts = TransferCounts {
        done: 0,
        skipped: 0,
    };
    let mut moved = transfer::MoveLog::default();
    for (from, to) in tracker.earlier_moves() {
        let pair = present_pair(from, to);
        moved.steps.extend(pair.clone());
        moved.paths.extend(pair);
    }
    moved.removed_folders.extend(
        tracker
            .earlier_removed_folders()
            .iter()
            .filter(|folder| !path_entry_exists(folder))
            .cloned(),
    );
    let mut transfer_names = TransferNames::new(&source_paths);
    let mut new_items = NewItems::default();

    for source_path_str in &source_paths {
        if tracker.is_cancelled() {
            break;
        }

        let source = Path::new(source_path_str);

        if !path_entry_exists(source) {
            if tracker.was_moved(source) {
                counts.done += 1;
                continue;
            }
            tracker.fail(
                source,
                None,
                format!("Source path does not exist: {source_path_str}"),
            );
            continue;
        }

        if source_and_destination_same_directory(source, destination) {
            continue;
        }

        let Some(file_name) = transfer_name(source) else {
            tracker.fail(
                source,
                None,
                format!("Invalid source path: {source_path_str}"),
            );
            continue;
        };
        let may_replace = |dest: &Path| {
            merge_map.as_ref().is_some_and(|map| {
                get_path_resolution(&map.choices, dest) == ConflictResolution::Replace
            })
        };
        let free_path = destination.join(&file_name);
        let resumed = resumed_move(tracker, source);
        let is_collected = match resumed {
            Some(item) => new_items.add(source, &item.target, true),
            None => {
                transfer_names.bin_sources.is_empty()
                    && !may_replace(&free_path)
                    && new_items.add(source, &free_path, false)
            }
        };
        if is_collected {
            continue;
        }
        move_new_items(
            tracker,
            destination,
            &mut new_items,
            resolution_for,
            &mut counts,
            &mut moved,
        );

        let dest_path = transfer_names.destination_path(source, destination, &file_name);
        let start = moved.paths.len();

        if let Some(item) = resumed {
            let result = transfer::move_entry(tracker, source, &item.target, None, &mut moved);
            if let Err(error) = result {
                tracker.fail(source, Some(&item.target), error);
            }
        } else if let Some(map) = &merge_map {
            let result = move_merge(
                tracker,
                source,
                &dest_path,
                map,
                &mut counts.skipped,
                &mut moved,
            );
            if let Err(error) = result {
                tracker.record_failure(FailedEntry {
                    source: source.to_owned(),
                    replaced_version: map.reviewed_version(&dest_path),
                    target: Some(dest_path),
                    copied: None,
                    error,
                });
            }
        } else {
            let (mut final_dest_path, replace) = if path_entry_exists(&dest_path) {
                match legacy_resolution.unwrap_or(ConflictResolution::Skip) {
                    ConflictResolution::Skip => {
                        counts.skipped += 1;
                        continue;
                    }
                    ConflictResolution::Replace => (dest_path.clone(), true),
                    ConflictResolution::AutoRename => {
                        (get_unique_destination_path(destination, &file_name), false)
                    }
                }
            } else {
                (dest_path.clone(), false)
            };
            let mut replaced_version = None;
            let result = if replace {
                check_replacement(tracker, source, &final_dest_path).map(Some)
            } else {
                check_copy_destination(source, &final_dest_path)
                    .map(|()| None)
                    .map_err(TransferError::from)
            }
            .and_then(|expected| {
                replaced_version = expected;
                with_free_name(
                    &destination.join(&file_name),
                    &mut final_dest_path,
                    resolution_for(&dest_path),
                    |target| {
                        transfer::move_entry(
                            tracker,
                            source,
                            target,
                            replaced_version.as_deref(),
                            &mut moved,
                        )
                    },
                )
            });
            if let Err(error) = result {
                tracker.record_failure(FailedEntry {
                    source: source.to_owned(),
                    target: Some(final_dest_path),
                    replaced_version,
                    copied: None,
                    error,
                });
            }
        }

        if moved.paths.len() > start {
            counts.done += 1;
            transfer_names.mark_used(&file_name);
        }
    }

    move_new_items(
        tracker,
        destination,
        &mut new_items,
        resolution_for,
        &mut counts,
        &mut moved,
    );

    if tracker.is_cancelled() || tracker.failed_count() > 0 {
        counts.done = moved.paths.len() as u32;
    }
    release_moved_items(&mut moved.paths, &transfer_names.bin_sources);
    release_moved_items(&mut moved.steps, &transfer_names.bin_sources);
    *report = MoveReport {
        retained_copies: moved.retained_copies,
        steps: moved.steps,
        removed_folders: moved.removed_folders,
    };
    finish_transfer(tracker, counts, moved.paths)
}

#[tauri::command]
pub fn move_items(
    source_paths: Vec<String>,
    destination_path: String,
    conflict_resolution: Option<String>,
    per_path_resolutions: Option<Vec<PathResolution>>,
) -> FileOperationResult {
    let search_index_update = TransferredPaths::new(&source_paths, &destination_path, true);
    let result = move_items_impl(
        source_paths,
        destination_path,
        conflict_resolution,
        per_path_resolutions,
        &mut MoveReport::default(),
        &TransferTracker::default(),
    )
    .0;
    search_index_update.queue_search_index_update();
    result
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RenameConflict {
    None,
    CaseOnlySource,
    OtherEntry,
}

fn names_equal_case_insensitive(left: &OsStr, right: &OsStr) -> bool {
    if left == right {
        return true;
    }

    match (left.to_str(), right.to_str()) {
        (Some(left_text), Some(right_text)) => {
            left_text.eq_ignore_ascii_case(right_text)
                || left_text.to_lowercase() == right_text.to_lowercase()
        }
        _ => false,
    }
}

fn volume_is_case_insensitive(path: &Path) -> bool {
    match crate::dir_reader::path_volume_is_case_sensitive(path.to_string_lossy().into_owned()) {
        Ok(is_case_sensitive) => !is_case_sensitive,
        Err(_) => cfg!(windows) || cfg!(target_os = "macos"),
    }
}

fn read_directory_names(directory: &Path) -> std::io::Result<Vec<OsString>> {
    let mut names = Vec::new();

    for entry in fs::read_dir(directory)? {
        names.push(entry?.file_name());
    }

    Ok(names)
}

fn classify_rename_conflict(
    directory_names: &[OsString],
    source_name: &OsStr,
    new_name: &OsStr,
    case_insensitive: bool,
) -> RenameConflict {
    let mut source_seen = false;

    for name in directory_names {
        let is_source = name.as_os_str() == source_name
            || (case_insensitive && names_equal_case_insensitive(name.as_os_str(), source_name));

        if is_source {
            source_seen = true;
            continue;
        }

        let conflicts = if case_insensitive {
            names_equal_case_insensitive(name.as_os_str(), new_name)
        } else {
            name.as_os_str() == new_name
        };

        if conflicts {
            return RenameConflict::OtherEntry;
        }
    }

    if case_insensitive
        && source_seen
        && source_name != new_name
        && names_equal_case_insensitive(source_name, new_name)
    {
        return RenameConflict::CaseOnlySource;
    }

    RenameConflict::None
}

fn classify_unreadable_directory_rename(
    source: &Path,
    dest: &Path,
    source_name: &OsStr,
    new_name: &OsStr,
) -> RenameConflict {
    if dest.exists() && !paths_are_same_file(source, dest) {
        return RenameConflict::OtherEntry;
    }

    if dest.exists()
        && source_name != new_name
        && names_equal_case_insensitive(source_name, new_name)
        && paths_are_same_file(source, dest)
    {
        return RenameConflict::CaseOnlySource;
    }

    if dest.exists() {
        return RenameConflict::OtherEntry;
    }

    RenameConflict::None
}

fn paths_are_same_file(left: &Path, right: &Path) -> bool {
    match (fs::canonicalize(left), fs::canonicalize(right)) {
        (Ok(left_path), Ok(right_path)) => left_path == right_path,
        _ => false,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum ObservedName {
    Found(OsString),
    Missing,
    Unreadable,
}

fn read_directory_entry_name(
    directory: &Path,
    wanted: &OsStr,
) -> std::io::Result<Option<OsString>> {
    let mut case_match = None;

    for entry in fs::read_dir(directory)? {
        let name = entry?.file_name();

        if name.as_os_str() == wanted {
            return Ok(Some(name));
        }

        if case_match.is_none() && names_equal_case_insensitive(name.as_os_str(), wanted) {
            case_match = Some(name);
        }
    }

    Ok(case_match)
}

fn observe_directory_name(directory: &Path, wanted: &OsStr) -> ObservedName {
    match read_directory_entry_name(directory, wanted) {
        Ok(Some(name)) => ObservedName::Found(name),
        Ok(None) => ObservedName::Missing,
        Err(_) => match read_directory_entry_name(directory, wanted) {
            Ok(Some(name)) => ObservedName::Found(name),
            Ok(None) => ObservedName::Missing,
            Err(_) => ObservedName::Unreadable,
        },
    }
}

fn case_only_rename_needs_intermediate(
    direct_succeeded: bool,
    observed: &ObservedName,
    new_name: &OsStr,
) -> bool {
    match observed {
        ObservedName::Unreadable | ObservedName::Missing => !direct_succeeded,
        ObservedName::Found(stored_name) => stored_name.as_os_str() != new_name,
    }
}

fn rename_failed(error: String) -> FileOperationResult {
    FileOperationResult {
        success: false,
        error: Some(error),
        copied_count: None,
        failed_count: Some(1),
        skipped_count: None,
        moved_paths: Vec::new(),
    }
}

fn rename_succeeded() -> FileOperationResult {
    FileOperationResult {
        success: true,
        error: None,
        copied_count: Some(1),
        failed_count: Some(0),
        skipped_count: Some(0),
        moved_paths: Vec::new(),
    }
}

fn rename_name_already_exists(new_name: &str) -> FileOperationResult {
    transfer_rejected(format!(
        "A file or folder with the name '{new_name}' already exists"
    ))
}

#[derive(Debug)]
struct RenameFailure {
    message: String,
    stranded_at: Option<PathBuf>,
}

fn temporary_rename_candidate(parent: &Path, attempt: u32) -> PathBuf {
    parent.join(format!(
        ".sfm-rename-{}-{}-{attempt}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0),
    ))
}

fn rename_exclusive(from: &Path, to: &Path) -> std::io::Result<()> {
    #[cfg(target_os = "linux")]
    {
        rename_exclusive_linux(from, to)
    }
    #[cfg(target_os = "macos")]
    {
        rename_exclusive_macos(from, to)
    }
    #[cfg(windows)]
    {
        rename_exclusive_windows(from, to)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        match to.try_exists() {
            Ok(true) => Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "destination exists",
            )),
            Ok(false) => fs::rename(from, to),
            Err(error) => Err(error),
        }
    }
}

#[cfg(target_os = "linux")]
fn rename_exclusive_linux(from: &Path, to: &Path) -> std::io::Result<()> {
    let from_c = cstring_path(from)?;
    let to_c = cstring_path(to)?;
    let result = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            from_c.as_ptr(),
            libc::AT_FDCWD,
            to_c.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };

    if result == 0 {
        return Ok(());
    }

    let error = std::io::Error::last_os_error();
    match error.raw_os_error() {
        Some(libc::EINVAL | libc::ENOSYS) => rename_if_free(from, to),
        _ => Err(error),
    }
}

/// For network and FUSE drives that can't refuse to replace an item. A hard link can.
#[cfg(any(target_os = "linux", target_os = "macos"))]
fn rename_if_free(from: &Path, to: &Path) -> std::io::Result<()> {
    if fs::symlink_metadata(from)?.is_file() {
        match fs::hard_link(from, to) {
            Ok(()) => {
                return fs::remove_file(from).inspect_err(|_| {
                    let _ = fs::remove_file(to);
                })
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Err(error),
            Err(_) => {}
        }
    }

    if path_entry_exists(to) {
        return Err(std::io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(from, to)
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn cstring_path(path: &Path) -> std::io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt;

    std::ffi::CString::new(path.as_os_str().as_bytes()).map_err(|_| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "path contains a NUL byte")
    })
}

#[cfg(target_os = "macos")]
fn rename_exclusive_macos(from: &Path, to: &Path) -> std::io::Result<()> {
    const RENAME_EXCL: libc::c_uint = 0x0000_0004;

    let from_c = cstring_path(from)?;
    let to_c = cstring_path(to)?;
    let result = unsafe { renamex_np(from_c.as_ptr(), to_c.as_ptr(), RENAME_EXCL) };

    if result == 0 {
        return Ok(());
    }

    let error = std::io::Error::last_os_error();
    if error.raw_os_error() == Some(libc::ENOTSUP) {
        rename_if_free(from, to)
    } else {
        Err(error)
    }
}

#[cfg(target_os = "macos")]
extern "C" {
    fn renamex_np(
        from: *const libc::c_char,
        to: *const libc::c_char,
        flags: libc::c_uint,
    ) -> libc::c_int;
}

#[cfg(windows)]
fn invalid_handle(handle: *mut std::ffi::c_void) -> bool {
    handle.is_null() || handle == -1isize as *mut std::ffi::c_void
}

#[cfg(windows)]
fn rename_exclusive_windows(from: &Path, to: &Path) -> std::io::Result<()> {
    if crate::guarded_path::is_active() {
        return rename_exclusive_guarded(from, to);
    }

    let from_wide = crate::utils::windows_api_path(from);
    let to_wide = crate::utils::windows_api_path(to);
    let moved = unsafe { MoveFileExW(from_wide.as_ptr(), to_wide.as_ptr(), 0) };

    if moved == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Moves the item that was opened and checked, not whatever its path leads to by then.
#[cfg(windows)]
fn rename_exclusive_guarded(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::Storage::FileSystem::{
        FileRenameInfo, SetFileInformationByHandle as set_information, DELETE,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, SYNCHRONIZE,
    };

    let item = fs::OpenOptions::new()
        .access_mode((DELETE | SYNCHRONIZE).0)
        .custom_flags((FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT).0)
        .open(from)?;
    crate::guarded_path::check_opened(&item, from)?;
    let _pinned_folder = crate::guarded_path::pin_folder_of(to)?;
    let buffer = file_rename_info_ex_buffer(to);
    unsafe {
        set_information(
            HANDLE(item.as_raw_handle()),
            FileRenameInfo,
            buffer.as_ptr().cast(),
            buffer.len() as u32,
        )
    }
    .map_err(|error| std::io::Error::from_raw_os_error(error.code().0 & 0xFFFF))
}

#[cfg(windows)]
fn rename_case_in_place(source: &Path, dest: &Path) -> std::io::Result<()> {
    const DELETE_ACCESS: u32 = 0x0001_0000;
    const FILE_SHARE_READ: u32 = 0x0000_0001;
    const FILE_SHARE_WRITE: u32 = 0x0000_0002;
    const FILE_SHARE_DELETE: u32 = 0x0000_0004;
    const OPEN_EXISTING: u32 = 3;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const FILE_RENAME_INFO_EX: i32 = 22;

    let source_wide = crate::utils::windows_api_path(source);
    let handle = unsafe {
        CreateFileW(
            source_wide.as_ptr(),
            DELETE_ACCESS,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            std::ptr::null_mut(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            std::ptr::null_mut(),
        )
    };

    if invalid_handle(handle) {
        return Err(std::io::Error::last_os_error());
    }

    let buffer = file_rename_info_ex_buffer(dest);
    let renamed = unsafe {
        SetFileInformationByHandle(
            handle,
            FILE_RENAME_INFO_EX,
            buffer.as_ptr().cast(),
            buffer.len() as u32,
        )
    };
    unsafe {
        CloseHandle(handle);
    }

    if renamed == 0 {
        Err(std::io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(windows)]
fn file_rename_info_ex_buffer(destination: &Path) -> Vec<u8> {
    let wide = crate::utils::windows_api_path(destination);
    let name_bytes = ((wide.len() - 1) * 2) as u32;
    let header = if cfg!(target_pointer_width = "64") {
        20
    } else {
        12
    };
    let mut buffer = vec![0u8; header + (wide.len() * 2)];
    let length_offset = header - 4;
    buffer[length_offset..length_offset + 4].copy_from_slice(&name_bytes.to_ne_bytes());

    for (index, unit) in wide.iter().enumerate() {
        let offset = header + (index * 2);
        buffer[offset..offset + 2].copy_from_slice(&unit.to_ne_bytes());
    }

    buffer
}

#[cfg(windows)]
fn windows_case_rename_done(source: &Path, dest: &Path, new_name: &OsStr) -> bool {
    if rename_case_in_place(source, dest).is_err() {
        return false;
    }

    let Some(parent) = dest.parent().or_else(|| source.parent()) else {
        return true;
    };

    match observe_directory_name(parent, new_name) {
        ObservedName::Found(stored_name) => stored_name.as_os_str() == new_name,
        ObservedName::Missing | ObservedName::Unreadable => true,
    }
}

#[cfg(windows)]
extern "system" {
    fn CreateFileW(
        file_name: *const u16,
        desired_access: u32,
        share_mode: u32,
        security_attributes: *mut std::ffi::c_void,
        creation_disposition: u32,
        flags_and_attributes: u32,
        template_file: *mut std::ffi::c_void,
    ) -> *mut std::ffi::c_void;

    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;

    fn MoveFileExW(existing_name: *const u16, new_name: *const u16, flags: u32) -> i32;

    #[allow(clippy::type_complexity)]
    fn CopyFileExW(
        existing_file_name: *const u16,
        new_file_name: *const u16,
        progress_routine: Option<
            unsafe extern "system" fn(
                i64,
                i64,
                i64,
                i64,
                u32,
                u32,
                *mut std::ffi::c_void,
                *mut std::ffi::c_void,
                *const std::ffi::c_void,
            ) -> u32,
        >,
        data: *const std::ffi::c_void,
        cancel: *mut i32,
        copy_flags: u32,
    ) -> i32;

    fn SetFileInformationByHandle(
        file: *mut std::ffi::c_void,
        file_information_class: i32,
        file_information: *const std::ffi::c_void,
        buffer_size: u32,
    ) -> i32;
}

fn rename_through_temporary(
    source: &Path,
    dest: &Path,
    restore_path: &Path,
) -> Result<(), RenameFailure> {
    let parent = source.parent().ok_or_else(|| RenameFailure {
        message: "Cannot determine parent directory".to_string(),
        stranded_at: None,
    })?;

    for attempt in 0..100 {
        let temporary = temporary_rename_candidate(parent, attempt);

        match rename_exclusive(source, &temporary) {
            Ok(()) => return finish_temporary_rename(temporary, dest, restore_path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(RenameFailure {
                    message: error.to_string(),
                    stranded_at: None,
                });
            }
        }
    }

    Err(RenameFailure {
        message: "Could not choose a temporary name for the rename".to_string(),
        stranded_at: None,
    })
}

fn finish_temporary_rename(
    temporary: PathBuf,
    dest: &Path,
    restore_path: &Path,
) -> Result<(), RenameFailure> {
    if let Err(error) = rename_exclusive(&temporary, dest) {
        return match rename_exclusive(&temporary, restore_path) {
            Ok(()) => Err(RenameFailure {
                message: error.to_string(),
                stranded_at: None,
            }),
            Err(rollback_error) => {
                let temporary_path = temporary.display().to_string();
                Err(RenameFailure {
                    message: format!(
                        "{error}. Failed to restore the original name: {rollback_error}. The item is at {temporary_path}"
                    ),
                    stranded_at: Some(temporary),
                })
            }
        };
    }

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CaseOnlyListingDecision {
    SameFile,
    SeparateEntry,
    ListingFailed,
}

fn source_entry_name<'a>(
    directory_names: &'a [OsString],
    source_name: &OsStr,
) -> Option<&'a OsStr> {
    if let Some(exact_source) = directory_names
        .iter()
        .find(|name| name.as_os_str() == source_name)
    {
        return Some(exact_source.as_os_str());
    }

    let mut case_matches = directory_names
        .iter()
        .filter(|name| names_equal_case_insensitive(name.as_os_str(), source_name));
    let only_match = case_matches.next()?;

    if case_matches.next().is_some() {
        return None;
    }

    Some(only_match.as_os_str())
}

fn separate_exact_new_name_exists(
    directory_names: &[OsString],
    source_name: &OsStr,
    new_name: &OsStr,
) -> bool {
    let source_entry = source_entry_name(directory_names, source_name);

    directory_names.iter().any(|name| {
        let entry_name = name.as_os_str();
        entry_name == new_name && source_entry != Some(entry_name)
    })
}

fn decide_case_only_from_listing(
    listed_names: Option<&[OsString]>,
    source_name: &OsStr,
    new_name: &OsStr,
) -> CaseOnlyListingDecision {
    if source_name == new_name || !names_equal_case_insensitive(source_name, new_name) {
        return CaseOnlyListingDecision::SeparateEntry;
    }

    let Some(names) = listed_names else {
        return CaseOnlyListingDecision::ListingFailed;
    };

    if separate_exact_new_name_exists(names, source_name, new_name) {
        CaseOnlyListingDecision::SeparateEntry
    } else {
        CaseOnlyListingDecision::SameFile
    }
}

fn case_only_destination_is_same_file(source: &Path, dest: &Path) -> bool {
    let (Some(source_name), Some(new_name)) = (source.file_name(), dest.file_name()) else {
        return false;
    };

    if source_name == new_name || !names_equal_case_insensitive(source_name, new_name) {
        return false;
    }

    if paths_are_same_file(source, dest) {
        return true;
    }

    let Some(parent) = dest.parent().or_else(|| source.parent()) else {
        return false;
    };

    let listed_names = read_directory_names(parent).ok();

    match decide_case_only_from_listing(listed_names.as_deref(), source_name, new_name) {
        CaseOnlyListingDecision::SameFile => true,
        CaseOnlyListingDecision::SeparateEntry | CaseOnlyListingDecision::ListingFailed => false,
    }
}

fn destination_blocks_rename(source: &Path, dest: &Path) -> bool {
    path_entry_exists(dest) && !case_only_destination_is_same_file(source, dest)
}

fn finish_case_only_rename(
    direct_succeeded: bool,
    current: &Path,
    dest: &Path,
    restore_path: &Path,
    observed: ObservedName,
    new_name: &OsStr,
) -> FileOperationResult {
    if !case_only_rename_needs_intermediate(direct_succeeded, &observed, new_name) {
        return rename_succeeded();
    }

    match rename_through_temporary(current, dest, restore_path) {
        Ok(()) => rename_succeeded(),
        Err(failure) => {
            let mut result = rename_failed(failure.message);

            if let Some(stranded) = failure.stranded_at {
                result.moved_paths.push(MovedPathPair {
                    from: restore_path.display().to_string(),
                    to: stranded.display().to_string(),
                    version: None,
                    display_from: None,
                });
            }

            result
        }
    }
}

fn rename_case_only(source: &Path, dest: &Path, new_name: &str) -> FileOperationResult {
    if destination_blocks_rename(source, dest) {
        return rename_name_already_exists(new_name);
    }

    let new_name_os = OsStr::new(new_name);

    #[cfg(windows)]
    if windows_case_rename_done(source, dest, new_name_os) {
        return rename_succeeded();
    }

    let direct_succeeded = fs::rename(source, dest).is_ok();
    let current = if direct_succeeded { dest } else { source };
    let Some(parent) = current.parent() else {
        return rename_failed("Cannot determine parent directory".to_string());
    };
    let observed = observe_directory_name(parent, new_name_os);

    finish_case_only_rename(
        direct_succeeded,
        current,
        dest,
        source,
        observed,
        new_name_os,
    )
}

fn rename_without_conflict(source: &Path, dest: &Path) -> FileOperationResult {
    match rename_exclusive(source, dest) {
        Ok(()) => rename_succeeded(),
        Err(error) => rename_failed(error.to_string()),
    }
}

fn validate_item_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("Name cannot be empty".to_string());
    }

    if name.contains('/') || name.contains('\\') {
        return Err("Name contains invalid path separators".to_string());
    }

    let mut components = Path::new(name).components();
    match (components.next(), components.next()) {
        (Some(std::path::Component::Normal(_)), None) => {}
        _ => return Err(format!("Invalid name: {name}")),
    }

    if cfg!(windows) {
        validate_windows_name(name)?;
    }
    Ok(())
}

/// Windows doesn't fail on all of these: it drops a dot or a space at the end, opens a device
/// for a reserved name, and takes the text after a colon for a stream of the file.
fn validate_windows_name(name: &str) -> Result<(), String> {
    if let Some(character) = name
        .chars()
        .find(|character| character.is_ascii_control() || r#"<>:"/\|?*"#.contains(*character))
    {
        return Err(format!(
            "Name contains an invalid character: {}",
            character.escape_default()
        ));
    }

    if name.ends_with(['.', ' ']) {
        return Err("Name can't end with a dot or a space".to_string());
    }

    let stem = name.split('.').next().unwrap_or(name).trim_end_matches(' ');
    let is_reserved = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"]
        .iter()
        .any(|reserved| stem.eq_ignore_ascii_case(reserved))
        || is_numbered_device(stem);
    if is_reserved {
        return Err(format!("Name is reserved by the system: {name}"));
    }
    Ok(())
}

fn is_numbered_device(stem: &str) -> bool {
    let mut characters = stem.chars();
    let Some(number) = characters.next_back() else {
        return false;
    };
    let prefix = characters.as_str();
    matches!(number, '1'..='9' | '¹' | '²' | '³')
        && (prefix.eq_ignore_ascii_case("COM") || prefix.eq_ignore_ascii_case("LPT"))
}

/// The result of an operation that can be undone with the record of this id.
#[derive(Serialize)]
pub struct RecordedResult {
    #[serde(flatten)]
    result: FileOperationResult,
    undo_id: Option<u32>,
}

#[tauri::command]
pub fn rename_item(source_path: String, new_name: String) -> RecordedResult {
    let result = rename_and_index(source_path, new_name);
    let undo_id = result
        .moved_paths
        .first()
        .filter(|pair| result.success && pair.version.is_some())
        .and_then(|pair| UndoRecord::of_rename(pair.clone()).keep());
    RecordedResult { result, undo_id }
}

fn rename_and_index(source_path: String, new_name: String) -> FileOperationResult {
    let source = Path::new(&source_path);
    let before = transfer::Stamp::read(source).ok();
    let dest = source.with_file_name(&new_name);
    let mut result = rename_item_on_disk(source_path.clone(), new_name);
    if result.success {
        let mut pair = moved_path_pair(source, &dest);
        pair.version = before.map(|stamp| stamp.token_after_rename(&dest));
        result.moved_paths.push(pair);
        crate::global_search::queue_parent_folder_sync([&source_path]);
    }
    result
}

fn rename_item_on_disk(source_path: String, new_name: String) -> FileOperationResult {
    let source = Path::new(&source_path);

    if let Err(error) = validate_item_name(&new_name) {
        return transfer_rejected(error);
    }

    if !path_entry_exists(source) {
        return transfer_rejected(format!("Source path does not exist: {source_path}"));
    }

    let Some(parent) = source.parent() else {
        return transfer_rejected("Cannot determine parent directory".to_string());
    };
    let Some(source_name) = source.file_name() else {
        return transfer_rejected("Cannot determine parent directory".to_string());
    };

    let dest_path = parent.join(&new_name);
    let new_name_os = OsStr::new(&new_name);
    let case_insensitive = volume_is_case_insensitive(parent);
    let conflict = match read_directory_names(parent) {
        Ok(names) => classify_rename_conflict(&names, source_name, new_name_os, case_insensitive),
        Err(_) => {
            classify_unreadable_directory_rename(source, &dest_path, source_name, new_name_os)
        }
    };

    match conflict {
        RenameConflict::OtherEntry => rename_name_already_exists(&new_name),
        RenameConflict::CaseOnlySource => rename_case_only(source, &dest_path, &new_name),
        RenameConflict::None => {
            if path_entry_exists(&dest_path)
                && case_only_destination_is_same_file(source, &dest_path)
            {
                rename_case_only(source, &dest_path, &new_name)
            } else if path_entry_exists(&dest_path) {
                rename_name_already_exists(&new_name)
            } else {
                rename_without_conflict(source, &dest_path)
            }
        }
    }
}

#[tauri::command]
pub fn ensure_directory(directory_path: String) -> FileOperationResult {
    let directory = Path::new(&directory_path);

    match fs::create_dir_all(directory) {
        Ok(()) => FileOperationResult {
            success: true,
            error: None,
            copied_count: Some(1),
            failed_count: Some(0),
            skipped_count: Some(0),
            moved_paths: Vec::new(),
        },
        Err(error) => FileOperationResult {
            success: false,
            error: Some(error.to_string()),
            copied_count: None,
            failed_count: Some(1),
            skipped_count: None,
            moved_paths: Vec::new(),
        },
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatedItems {
    created_paths: Vec<String>,
    error: Option<String>,
    undo_id: Option<u32>,
}

/// Creates an item with this name in each folder. One undo removes all of them.
#[tauri::command]
pub fn create_items(
    directory_paths: Vec<String>,
    name: String,
    is_directory: bool,
) -> CreatedItems {
    let mut created_folders = Vec::new();
    let mut error = None;
    for directory_path in directory_paths {
        let result = create_item_on_disk(directory_path.clone(), name.clone(), is_directory);
        if result.success {
            created_folders.push(directory_path);
        } else {
            error = result.error;
        }
    }
    let paths: Vec<PathBuf> = created_folders
        .iter()
        .map(|folder| Path::new(folder).join(name.trim()))
        .collect();
    crate::global_search::queue_folder_sync(&created_folders);

    CreatedItems {
        undo_id: UndoRecord::of_created_paths(paths.iter().map(PathBuf::as_path)).keep(),
        created_paths: paths
            .iter()
            .map(|path| normalize_path(&path.to_string_lossy()))
            .collect(),
        error,
    }
}

fn create_item_on_disk(
    directory_path: String,
    name: String,
    is_directory: bool,
) -> FileOperationResult {
    let trimmed_name = name.trim();

    if let Err(error) = validate_item_name(trimmed_name) {
        return FileOperationResult {
            success: false,
            error: Some(error),
            copied_count: None,
            failed_count: None,
            skipped_count: None,
            moved_paths: Vec::new(),
        };
    }

    let directory = Path::new(&directory_path);

    if !directory.exists() {
        return FileOperationResult {
            success: false,
            error: Some(format!("Directory does not exist: {}", directory_path)),
            copied_count: None,
            failed_count: None,
            skipped_count: None,
            moved_paths: Vec::new(),
        };
    }

    if !directory.is_dir() {
        return FileOperationResult {
            success: false,
            error: Some(format!("Path is not a directory: {}", directory_path)),
            copied_count: None,
            failed_count: None,
            skipped_count: None,
            moved_paths: Vec::new(),
        };
    }

    let dest_path = directory.join(trimmed_name);

    if path_entry_exists(&dest_path) {
        return FileOperationResult {
            success: false,
            error: Some(format!("Path already exists: {}", dest_path.display())),
            copied_count: None,
            failed_count: None,
            skipped_count: None,
            moved_paths: Vec::new(),
        };
    }

    let result = if is_directory {
        fs::create_dir(&dest_path).map_err(|error| error.to_string())
    } else {
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&dest_path)
            .map(|_| ())
            .map_err(|error| error.to_string())
    };

    match result {
        Ok(()) => FileOperationResult {
            success: true,
            error: None,
            copied_count: Some(1),
            failed_count: Some(0),
            skipped_count: Some(0),
            moved_paths: Vec::new(),
        },
        Err(error) => FileOperationResult {
            success: false,
            error: Some(error),
            copied_count: None,
            failed_count: Some(1),
            skipped_count: None,
            moved_paths: Vec::new(),
        },
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use tempfile::tempdir;

    pub(crate) fn set_folder_modified(folder: &Path, modified: SystemTime) {
        let mut options = fs::OpenOptions::new();
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // FILE_WRITE_ATTRIBUTES and FILE_FLAG_BACKUP_SEMANTICS
            options.access_mode(0x100).custom_flags(0x0200_0000);
        }
        #[cfg(not(windows))]
        options.read(true);
        options
            .open(folder)
            .unwrap()
            .set_modified(modified)
            .unwrap();
    }

    fn write_file(path: &Path, contents: &[u8]) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }

        File::create(path).unwrap().write_all(contents).unwrap();
    }

    fn read_file(path: &Path) -> Vec<u8> {
        fs::read(path).unwrap()
    }

    #[test]
    fn only_conflicts_without_an_answer_are_new() {
        let temp = tempdir().unwrap();
        let (source, dest) = (temp.path().join("source"), temp.path().join("dest"));
        for name in ["replaced", "skipped", "edited", "added"] {
            write_file(&source.join("folder").join(name), b"new");
            if name != "added" {
                write_file(&dest.join("folder").join(name), b"old");
            }
        }
        let sources = [source.join("folder").to_string_lossy().into_owned()];
        let destination = dest.to_string_lossy();
        let answers: Vec<PathResolution> = find_new_conflicts(&sources, &destination, None)
            .into_iter()
            .map(|conflict| PathResolution {
                resolution: if conflict.source_name == "skipped" {
                    "skip"
                } else {
                    "replace"
                }
                .to_string(),
                destination_path: conflict.destination_path,
                destination_version: conflict.destination_version,
            })
            .collect();
        assert_eq!(answers.len(), 3);
        assert!(find_new_conflicts(&sources, &destination, Some(&answers)).is_empty());

        write_file(&dest.join("folder/edited"), b"longer than before");
        write_file(&dest.join("folder/skipped"), b"longer than before");
        write_file(&dest.join("folder/added"), b"somebody else");

        let mut names: Vec<String> = find_new_conflicts(&sources, &destination, Some(&answers))
            .into_iter()
            .map(|conflict| conflict.source_name)
            .collect();
        names.sort();
        assert_eq!(names, ["added", "edited"]);
    }

    #[test]
    fn copy_delete_fallback_rejects_destination_inside_source_directory() {
        let temp = tempdir().unwrap();
        let source_folder = temp.path().join("source");
        let nested_destination = source_folder.join("nested").join("source");
        fs::create_dir_all(&source_folder).unwrap();

        let error = std::io::Error::new(std::io::ErrorKind::AlreadyExists, "exists");

        assert!(!should_fallback_to_copy_delete(
            &error,
            &source_folder,
            &nested_destination
        ));
    }

    #[cfg(unix)]
    #[test]
    fn copy_delete_fallback_rejects_destination_symlinked_inside_source_directory() {
        use std::os::unix::fs::symlink;

        let temp = tempdir().unwrap();
        let source_folder = temp.path().join("source");
        let inner_folder = source_folder.join("inner");
        let destination_link = temp.path().join("destination-link");
        fs::create_dir_all(&inner_folder).unwrap();
        symlink(&inner_folder, &destination_link).unwrap();

        let error = std::io::Error::new(std::io::ErrorKind::AlreadyExists, "exists");

        assert!(!should_fallback_to_copy_delete(
            &error,
            &source_folder,
            &destination_link.join("source")
        ));
    }

    #[test]
    fn copy_delete_fallback_allows_non_descendant_destination() {
        let temp = tempdir().unwrap();
        let source_folder = temp.path().join("source");
        let destination = temp.path().join("destination").join("source");
        fs::create_dir_all(&source_folder).unwrap();

        let error = std::io::Error::new(std::io::ErrorKind::AlreadyExists, "exists");

        assert!(should_fallback_to_copy_delete(
            &error,
            &source_folder,
            &destination
        ));
    }

    #[test]
    fn check_conflicts_nested_files() {
        let temp = tempdir().unwrap();
        let dest = temp.path().join("dest");
        fs::create_dir_all(&dest).unwrap();
        let src_folder = temp.path().join("src");
        fs::create_dir_all(src_folder.join("sub")).unwrap();
        fs::create_dir_all(dest.join("src").join("sub")).unwrap();
        let a = src_folder.join("sub").join("a.txt");
        let b = dest.join("src").join("sub").join("a.txt");
        File::create(&a).unwrap().write_all(b"x").unwrap();
        File::create(&b).unwrap().write_all(b"y").unwrap();

        let conflicts = check_conflicts_sync(
            vec![src_folder.to_string_lossy().to_string()],
            dest.to_string_lossy().to_string(),
        );
        assert_eq!(conflicts.len(), 1);
        assert!(conflicts[0].relative_path.contains("a.txt"));
    }

    #[test]
    fn copy_items_merges_directory_and_preserves_unique_destination_entries() {
        let temp = tempdir().unwrap();
        let src_root = temp.path().join("source");
        let dest_root = temp.path().join("destination");
        let source_folder = src_root.join("project");
        let destination_folder = dest_root.join("project");
        let destination_conflict = destination_folder.join("common.txt");

        write_file(&source_folder.join("common.txt"), b"source");
        write_file(&source_folder.join("only-source.txt"), b"only-source");
        write_file(&destination_conflict, b"destination");
        write_file(
            &destination_folder.join("only-destination.txt"),
            b"only-destination",
        );

        let result = copy_items(
            vec![source_folder.to_string_lossy().to_string()],
            dest_root.to_string_lossy().to_string(),
            None,
            Some(vec![PathResolution {
                destination_version: transfer::review(&destination_conflict).ok(),
                destination_path: destination_conflict.to_string_lossy().to_string(),
                resolution: "replace".to_string(),
            }]),
        );

        assert!(result.success);
        assert_eq!(result.copied_count, Some(1));
        assert_eq!(result.skipped_count, Some(0));
        assert_eq!(read_file(&destination_folder.join("common.txt")), b"source");
        assert_eq!(
            read_file(&destination_folder.join("only-destination.txt")),
            b"only-destination"
        );
        assert_eq!(
            read_file(&destination_folder.join("only-source.txt")),
            b"only-source"
        );
        assert!(source_folder.exists());
    }

    #[test]
    fn copy_items_merges_directory_and_keeps_both_conflicting_files() {
        let temp = tempdir().unwrap();
        let src_root = temp.path().join("source");
        let dest_root = temp.path().join("destination");
        let source_folder = src_root.join("project");
        let destination_folder = dest_root.join("project");
        let destination_conflict = destination_folder.join("common.txt");

        write_file(&source_folder.join("common.txt"), b"source");
        write_file(&destination_conflict, b"destination");

        let result = copy_items(
            vec![source_folder.to_string_lossy().to_string()],
            dest_root.to_string_lossy().to_string(),
            None,
            Some(vec![PathResolution {
                destination_version: None,
                destination_path: destination_conflict.to_string_lossy().to_string(),
                resolution: "auto-rename".to_string(),
            }]),
        );

        assert!(result.success);
        assert_eq!(
            read_file(&destination_folder.join("common.txt")),
            b"destination"
        );
        assert_eq!(
            read_file(&destination_folder.join("common (1).txt")),
            b"source"
        );
        assert!(source_folder.exists());
    }

    #[test]
    fn move_items_merges_directory_and_leaves_skipped_conflicts_in_source() {
        let temp = tempdir().unwrap();
        let src_root = temp.path().join("source");
        let dest_root = temp.path().join("destination");
        let source_folder = src_root.join("project");
        let destination_folder = dest_root.join("project");
        let destination_conflict = destination_folder.join("common.txt");

        write_file(&source_folder.join("common.txt"), b"source");
        write_file(&source_folder.join("only-source.txt"), b"only-source");
        write_file(&destination_conflict, b"destination");
        write_file(
            &destination_folder.join("only-destination.txt"),
            b"only-destination",
        );

        let result = move_items(
            vec![source_folder.to_string_lossy().to_string()],
            dest_root.to_string_lossy().to_string(),
            None,
            Some(vec![PathResolution {
                destination_version: None,
                destination_path: destination_conflict.to_string_lossy().to_string(),
                resolution: "skip".to_string(),
            }]),
        );

        assert!(result.success);
        assert_eq!(result.copied_count, Some(1));
        assert_eq!(result.skipped_count, Some(1));
        assert_eq!(
            read_file(&destination_folder.join("common.txt")),
            b"destination"
        );
        assert_eq!(
            read_file(&destination_folder.join("only-destination.txt")),
            b"only-destination"
        );
        assert_eq!(
            read_file(&destination_folder.join("only-source.txt")),
            b"only-source"
        );
        assert_eq!(read_file(&source_folder.join("common.txt")), b"source");
        assert!(!source_folder.join("only-source.txt").exists());
        assert_eq!(result.moved_paths.len(), 1);
        assert_eq!(
            result.moved_paths[0].to,
            normalize_path(&destination_folder.join("only-source.txt").to_string_lossy())
        );
    }

    #[test]
    fn skipping_every_conflict_reports_no_changes() {
        let temp = tempdir().unwrap();
        let src = temp.path().join("source/project");
        let dest = temp.path().join("dest");
        let conflict = dest.join("project/existing");
        write_file(&src.join("existing"), b"source");
        write_file(&conflict, b"target");
        for operation in [move_items, copy_items] {
            let result = operation(
                vec![src.display().to_string()],
                dest.display().to_string(),
                None,
                Some(vec![PathResolution {
                    destination_path: conflict.display().to_string(),
                    destination_version: None,
                    resolution: "skip".into(),
                }]),
            );
            assert_eq!(result.copied_count, Some(0));
            assert_eq!(result.skipped_count, Some(1));
            assert_eq!(read_file(&conflict), b"target");
            assert!(src.join("existing").exists());
        }
    }

    fn nested_same_name_file(temp: &Path) -> (PathBuf, PathBuf, PathBuf) {
        let parent = temp.join("A");
        let containing_folder = parent.join("x");
        let source_file = containing_folder.join("x");
        write_file(&source_file, b"source");
        (parent, containing_folder, source_file)
    }

    #[test]
    fn check_conflicts_flags_replace_that_would_remove_the_source() {
        let temp = tempdir().unwrap();
        let (parent, containing_folder, source_file) = nested_same_name_file(temp.path());

        let conflicts = check_conflicts_sync(
            vec![source_file.to_string_lossy().to_string()],
            parent.to_string_lossy().to_string(),
        );

        assert_eq!(conflicts.len(), 1);
        assert!(conflicts[0].replace_removes_source);
        assert_eq!(
            normalize_path(&conflicts[0].destination_path),
            normalize_path(&containing_folder.to_string_lossy())
        );
    }

    #[test]
    fn check_conflicts_allows_replace_of_an_unrelated_item() {
        let temp = tempdir().unwrap();
        let source_file = temp.path().join("source").join("a.txt");
        let destination = temp.path().join("destination");
        write_file(&source_file, b"source");
        write_file(&destination.join("a.txt"), b"destination");

        let conflicts = check_conflicts_sync(
            vec![source_file.to_string_lossy().to_string()],
            destination.to_string_lossy().to_string(),
        );

        assert_eq!(conflicts.len(), 1);
        assert!(!conflicts[0].replace_removes_source);
    }

    #[test]
    fn move_merge_reports_where_each_item_really_went() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source");
        let target = temp.path().join("target");
        for folder in ["keep", "skip"] {
            fs::create_dir_all(source.join(folder)).unwrap();
            fs::create_dir_all(target.join(folder)).unwrap();
            fs::write(source.join(folder).join("a.txt"), b"new").unwrap();
            fs::write(target.join(folder).join("a.txt"), b"old").unwrap();
        }
        let resolution = |folder: &str, value: &str| PathResolution {
            destination_version: None,
            destination_path: target
                .join(folder)
                .join("a.txt")
                .to_string_lossy()
                .to_string(),
            resolution: value.to_string(),
        };

        let result = move_items(
            vec![
                source.join("keep").to_string_lossy().to_string(),
                source.join("skip").to_string_lossy().to_string(),
            ],
            target.to_string_lossy().to_string(),
            None,
            Some(vec![
                resolution("keep", "auto-rename"),
                resolution("skip", "skip"),
            ]),
        );

        let moved: Vec<(String, String)> = result
            .moved_paths
            .into_iter()
            .map(|pair| (pair.from, pair.to))
            .collect();
        let path_text = |path: PathBuf| normalize_path(&path.to_string_lossy());
        assert_eq!(
            moved,
            vec![
                (
                    path_text(source.join("keep").join("a.txt")),
                    path_text(target.join("keep").join("a (1).txt"))
                ),
                (
                    path_text(source.join("keep")),
                    path_text(target.join("keep"))
                ),
            ]
        );
        assert!(source.join("skip").join("a.txt").exists());
    }

    #[test]
    fn move_merge_replace_refuses_to_delete_the_folder_holding_the_source() {
        let temp = tempdir().unwrap();
        let (parent, containing_folder, source_file) = nested_same_name_file(temp.path());

        let result = move_items(
            vec![source_file.to_string_lossy().to_string()],
            parent.to_string_lossy().to_string(),
            None,
            Some(vec![PathResolution {
                destination_version: Some(transfer::review(&containing_folder).unwrap()),
                destination_path: containing_folder.to_string_lossy().to_string(),
                resolution: "replace".to_string(),
            }]),
        );

        assert!(!result.success);
        assert!(result
            .error
            .unwrap()
            .contains("contains the item being transferred"));
        assert_eq!(read_file(&source_file), b"source");
    }

    #[test]
    fn copy_merge_replace_refuses_to_delete_the_folder_holding_the_source() {
        let temp = tempdir().unwrap();
        let (parent, containing_folder, source_file) = nested_same_name_file(temp.path());

        let result = copy_items(
            vec![source_file.to_string_lossy().to_string()],
            parent.to_string_lossy().to_string(),
            None,
            Some(vec![PathResolution {
                destination_version: Some(transfer::review(&containing_folder).unwrap()),
                destination_path: containing_folder.to_string_lossy().to_string(),
                resolution: "replace".to_string(),
            }]),
        );

        assert!(!result.success);
        assert!(result
            .error
            .unwrap()
            .contains("contains the item being transferred"));
        assert_eq!(read_file(&source_file), b"source");
    }

    #[test]
    fn legacy_replace_refuses_to_delete_the_folder_holding_the_source() {
        let temp = tempdir().unwrap();
        let (parent, _, source_file) = nested_same_name_file(temp.path());

        let move_result = move_items(
            vec![source_file.to_string_lossy().to_string()],
            parent.to_string_lossy().to_string(),
            Some("replace".to_string()),
            None,
        );
        let copy_result = copy_items(
            vec![source_file.to_string_lossy().to_string()],
            parent.to_string_lossy().to_string(),
            Some("replace".to_string()),
            None,
        );

        assert!(!move_result.success);
        assert!(!copy_result.success);
        assert_eq!(read_file(&source_file), b"source");
    }

    pub(crate) fn try_symlink_dir(target: &Path, link: &Path) -> bool {
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(target, link).is_ok()
        }
        #[cfg(windows)]
        {
            std::os::windows::fs::symlink_dir(target, link).is_ok()
                || std::process::Command::new("cmd")
                    .arg("/C")
                    .arg("mklink")
                    .arg("/J")
                    .arg(link)
                    .arg(target)
                    .output()
                    .map(|output| output.status.success())
                    .unwrap_or(false)
        }
    }

    fn empty_merge() -> Option<Vec<PathResolution>> {
        Some(Vec::new())
    }

    #[test]
    fn move_merge_moves_a_linked_folder_as_a_link() {
        let temp = tempdir().unwrap();
        let outside = temp.path().join("outside");
        let source_folder = temp.path().join("source").join("project");
        let dest_root = temp.path().join("destination");
        write_file(&outside.join("secret.txt"), b"outside");
        write_file(&source_folder.join("own.txt"), b"own");
        write_file(
            &dest_root.join("project").join("link").join("existing.txt"),
            b"existing",
        );

        if !try_symlink_dir(&outside, &source_folder.join("link")) {
            return;
        }

        let result = move_items(
            vec![source_folder.to_string_lossy().to_string()],
            dest_root.to_string_lossy().to_string(),
            None,
            empty_merge(),
        );

        assert!(result.success, "{:?}", result.error);
        assert_eq!(read_file(&outside.join("secret.txt")), b"outside");
        assert!(!dest_root
            .join("project")
            .join("link")
            .join("secret.txt")
            .exists());
        assert_eq!(
            read_file(&dest_root.join("project").join("own.txt")),
            b"own"
        );
    }

    #[test]
    fn copy_merge_copies_a_looping_link_as_a_link() {
        let temp = tempdir().unwrap();
        let source_folder = temp.path().join("source").join("project");
        let dest_root = temp.path().join("destination");
        write_file(&source_folder.join("own.txt"), b"own");
        write_file(&dest_root.join("project").join("existing.txt"), b"existing");

        if !try_symlink_dir(&source_folder, &source_folder.join("loop")) {
            return;
        }

        let result = copy_items(
            vec![source_folder.to_string_lossy().to_string()],
            dest_root.to_string_lossy().to_string(),
            None,
            empty_merge(),
        );

        assert!(result.success, "{:?}", result.error);
        let copied_link = dest_root.join("project").join("loop");
        assert!(fs::symlink_metadata(&copied_link)
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(
            read_file(&dest_root.join("project").join("own.txt")),
            b"own"
        );
    }

    #[test]
    fn copy_items_keeps_a_linked_folder_as_a_link() {
        let temp = tempdir().unwrap();
        let outside = temp.path().join("outside");
        let source_folder = temp.path().join("source").join("project");
        let dest_root = temp.path().join("destination");
        write_file(&outside.join("a.txt"), b"outside");
        fs::create_dir_all(&source_folder).unwrap();
        fs::create_dir_all(&dest_root).unwrap();

        if !try_symlink_dir(&outside, &source_folder.join("link")) {
            return;
        }

        let result = copy_items(
            vec![source_folder.to_string_lossy().to_string()],
            dest_root.to_string_lossy().to_string(),
            None,
            None,
        );

        assert!(result.success, "{:?}", result.error);
        let copied_link = dest_root.join("project").join("link");
        assert!(fs::symlink_metadata(&copied_link)
            .unwrap()
            .file_type()
            .is_symlink());
        assert_eq!(read_file(&copied_link.join("a.txt")), b"outside");
    }

    #[test]
    fn rename_item_rejects_names_that_leave_the_folder() {
        let temp = tempdir().unwrap();
        let folder = temp.path().join("folder");
        let source = folder.join("a.txt");
        write_file(&source, b"a");
        fs::create_dir_all(folder.join("sub")).unwrap();

        for new_name in ["../a.txt", "sub/a.txt", "sub\\a.txt", "..", "."] {
            let result =
                rename_item_on_disk(source.to_string_lossy().to_string(), new_name.to_string());
            assert!(!result.success, "{new_name} should be rejected");
        }

        assert_eq!(read_file(&source), b"a");
    }

    #[test]
    fn names_that_windows_would_change_or_reserve_are_refused() {
        for name in [
            "CON",
            "nul.txt",
            "com1",
            "com1.tar.gz",
            "LPT9.log",
            "LPT9 .txt",
            "lpt²",
            "CONIN$",
            "trailing.",
            "trailing ",
            "a:b",
            "a?",
            "a\tb",
        ] {
            assert!(validate_windows_name(name).is_err(), "{name:?}");
        }

        for name in [
            "console.txt",
            "com",
            "com0",
            "com10",
            "null",
            "my con",
            ".con",
            "a.nul",
            "é",
            "名前.txt",
        ] {
            assert_eq!(validate_windows_name(name), Ok(()), "{name:?}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn reserved_names_are_refused_when_renaming_and_creating() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("a.txt");
        write_file(&source, b"a");

        for name in ["CON", "nul.txt", "com1", "LPT9.log", "trailing."] {
            let renamed =
                rename_item_on_disk(source.to_string_lossy().to_string(), name.to_string());
            assert!(!renamed.success, "{name}");
            let created = create_item_on_disk(
                temp.path().to_string_lossy().to_string(),
                name.to_string(),
                false,
            );
            assert!(!created.success, "{name}");
        }

        assert_eq!(fs::read_dir(temp.path()).unwrap().count(), 1);
        assert_eq!(read_file(&source), b"a");
    }

    #[cfg(windows)]
    #[test]
    fn rename_item_rejects_a_drive_relative_name() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("a.txt");
        write_file(&source, b"a");

        let result =
            rename_item_on_disk(source.to_string_lossy().to_string(), "C:a.txt".to_string());

        assert!(!result.success);
        assert_eq!(read_file(&source), b"a");
    }

    #[test]
    fn two_transfers_that_keep_both_never_take_each_others_name() {
        for round in 0..60 {
            let temp = tempdir().unwrap();
            let destination = temp.path().join("destination");
            fs::create_dir(&destination).unwrap();
            let is_move = round % 3 == 2;
            let is_file = round % 2 == 1;
            let start = std::sync::Barrier::new(4);

            std::thread::scope(|scope| {
                for index in 0..4 {
                    let item = temp.path().join(index.to_string()).join("item");
                    if is_file {
                        write_file(&item, index.to_string().as_bytes());
                    } else {
                        write_file(&item.join("a.txt"), index.to_string().as_bytes());
                    }
                    let (start, destination) = (&start, &destination);
                    scope.spawn(move || {
                        let sources = vec![item.to_string_lossy().to_string()];
                        let target = destination.to_string_lossy().to_string();
                        let keep_both = Some("auto-rename".to_string());
                        let tracker = TransferTracker::default();
                        start.wait();
                        let (result, _) = if is_move {
                            let mut report = MoveReport::default();
                            move_items_impl(sources, target, keep_both, None, &mut report, &tracker)
                        } else {
                            copy_items_impl(sources, target, keep_both, None, &tracker)
                        };
                        assert!(result.success, "{:?}", result.error);
                    });
                }
            });

            let mut contents: Vec<_> = fs::read_dir(&destination)
                .unwrap()
                .map(|entry| {
                    let path = entry.unwrap().path();
                    read_file(&if is_file { path } else { path.join("a.txt") })
                })
                .collect();
            contents.sort();
            assert_eq!(contents, [b"0", b"1", b"2", b"3"]);
        }
    }

    #[test]
    fn a_name_that_is_taken_meanwhile_fails_unless_both_are_kept() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source.txt");
        let dest = temp.path().join("dest.txt");
        write_file(&source, b"mine");
        write_file(&dest, b"other");
        let copy = |target: &mut PathBuf, resolution| {
            with_free_name(&dest, target, resolution, |target| {
                copy_new_item(&TransferTracker::default(), &source, target)
            })
        };

        for resolution in [ConflictResolution::Skip, ConflictResolution::Replace] {
            let result = copy(&mut dest.clone(), resolution);
            assert!(matches!(result, Err(TransferError::NameTaken(_))));
        }

        let mut target = dest.clone();
        copy(&mut target, ConflictResolution::AutoRename).unwrap();
        assert_ne!(target, dest);
        assert_eq!(read_file(&target), b"mine");
        assert_eq!(read_file(&dest), b"other");
    }

    #[test]
    fn cancelled_merge_reports_cancel_and_copies_nothing() {
        let temp = tempdir().unwrap();
        let source_folder = temp.path().join("source").join("project");
        let dest_root = temp.path().join("destination");
        for index in 0..20 {
            write_file(&source_folder.join(format!("{index}.txt")), b"source");
        }
        write_file(&dest_root.join("project").join("existing.txt"), b"existing");
        let tracker = TransferTracker::new(Arc::new(AtomicBool::new(true)));

        let (result, cancelled) = copy_items_impl(
            vec![source_folder.to_string_lossy().to_string()],
            dest_root.to_string_lossy().to_string(),
            None,
            empty_merge(),
            &tracker,
        );

        assert!(cancelled);
        assert!(!result.success);
        assert!(!dest_root.join("project").join("0.txt").exists());
    }

    #[test]
    fn merge_cancelled_partway_stops_copying() {
        let temp = tempdir().unwrap();
        let source_folder = temp.path().join("source").join("project");
        let dest_root = temp.path().join("destination");
        for index in 0..20 {
            write_file(&source_folder.join(format!("{index}.txt")), b"source");
        }
        write_file(&dest_root.join("project").join("existing.txt"), b"existing");
        let tracker = TransferTracker::new(Arc::new(AtomicBool::new(true)));

        let result = copy_merge_children(
            &tracker,
            &source_folder,
            &dest_root.join("project"),
            &MergePlan::new(vec![]),
            &mut CopyMergeResult::default(),
        );

        assert_eq!(result, Err(TransferError::Cancelled));
        assert_eq!(fs::read_dir(dest_root.join("project")).unwrap().count(), 1);
    }

    fn broken_folder_link(temp: &Path) -> Option<PathBuf> {
        let target = temp.join("gone");
        let link = temp.join("source").join("broken");
        fs::create_dir_all(&target).unwrap();
        fs::create_dir_all(link.parent().unwrap()).unwrap();

        if !try_symlink_dir(&target, &link) {
            return None;
        }

        fs::remove_dir(&target).unwrap();
        Some(link)
    }

    fn is_symlink(path: &Path) -> bool {
        fs::symlink_metadata(path)
            .map(|metadata| metadata.file_type().is_symlink())
            .unwrap_or(false)
    }

    #[test]
    fn copy_and_move_items_transfer_a_broken_link() {
        let temp = tempdir().unwrap();
        let Some(link) = broken_folder_link(temp.path()) else {
            return;
        };
        let copy_destination = temp.path().join("copied");
        let move_destination = temp.path().join("moved");
        fs::create_dir_all(&copy_destination).unwrap();
        fs::create_dir_all(&move_destination).unwrap();

        let copy_result = copy_items(
            vec![link.to_string_lossy().to_string()],
            copy_destination.to_string_lossy().to_string(),
            None,
            None,
        );
        let move_result = move_items(
            vec![link.to_string_lossy().to_string()],
            move_destination.to_string_lossy().to_string(),
            None,
            None,
        );

        assert!(copy_result.success, "{:?}", copy_result.error);
        assert!(move_result.success, "{:?}", move_result.error);
        assert!(is_symlink(&copy_destination.join("broken")));
        assert!(is_symlink(&move_destination.join("broken")));
        assert!(!path_entry_exists(&link));
    }

    #[test]
    fn rename_item_renames_a_broken_link() {
        let temp = tempdir().unwrap();
        let Some(link) = broken_folder_link(temp.path()) else {
            return;
        };

        let result = rename_item_on_disk(link.to_string_lossy().to_string(), "renamed".to_string());

        assert!(result.success, "{:?}", result.error);
        assert!(is_symlink(&link.parent().unwrap().join("renamed")));
    }

    #[test]
    fn check_conflicts_does_not_descend_into_a_linked_folder() {
        let temp = tempdir().unwrap();
        let outside = temp.path().join("outside");
        let source_folder = temp.path().join("source").join("project");
        let dest_root = temp.path().join("destination");
        write_file(&outside.join("a.txt"), b"outside");
        write_file(
            &dest_root.join("project").join("link").join("a.txt"),
            b"existing",
        );
        fs::create_dir_all(&source_folder).unwrap();

        if !try_symlink_dir(&outside, &source_folder.join("link")) {
            return;
        }

        let conflicts = check_conflicts_sync(
            vec![source_folder.to_string_lossy().to_string()],
            dest_root.to_string_lossy().to_string(),
        );

        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].relative_path, "project/link");
        assert!(conflicts[0].destination_is_dir);
        assert!(!conflicts[0].source_is_dir);
    }

    fn os(value: &str) -> OsString {
        OsString::from(value)
    }

    fn listed_names(directory: &Path) -> Vec<OsString> {
        let mut names: Vec<_> = fs::read_dir(directory)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name())
            .collect();
        names.sort();
        names
    }

    fn assert_no_temporary_rename_files(directory: &Path) {
        let leftovers: Vec<_> = fs::read_dir(directory)
            .unwrap()
            .flatten()
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".sfm-rename-")
            })
            .map(|entry| entry.file_name())
            .collect();

        assert!(
            leftovers.is_empty(),
            "temporary rename files left behind: {leftovers:?}"
        );
    }

    #[test]
    fn classify_rename_conflict_allows_case_only_source_when_folding() {
        let names = vec![os("file.txt"), os("other.txt")];

        assert_eq!(
            classify_rename_conflict(&names, &os("file.txt"), &os("File.txt"), true),
            RenameConflict::CaseOnlySource
        );
    }

    #[test]
    fn classify_rename_conflict_rejects_another_entry_ignoring_case() {
        let names = vec![os("file.txt"), os("Other.txt")];

        assert_eq!(
            classify_rename_conflict(&names, &os("file.txt"), &os("other.txt"), true),
            RenameConflict::OtherEntry
        );
    }

    #[test]
    fn case_only_listing_treats_a_single_stored_name_as_the_same_file() {
        let notes = vec![os("notes.txt")];
        let uber = vec![os("Über")];

        assert_eq!(
            decide_case_only_from_listing(Some(&notes), &os("notes.txt"), &os("Notes.txt")),
            CaseOnlyListingDecision::SameFile
        );
        assert_eq!(
            decide_case_only_from_listing(Some(&uber), &os("Über"), &os("über")),
            CaseOnlyListingDecision::SameFile
        );
        assert!(!separate_exact_new_name_exists(
            &notes,
            &os("notes.txt"),
            &os("Notes.txt"),
        ));
    }

    #[test]
    fn case_only_listing_allows_the_stored_name_when_it_is_already_the_target_case() {
        let names = vec![os("Notes.txt")];

        assert_eq!(
            decide_case_only_from_listing(Some(&names), &os("notes.txt"), &os("Notes.txt")),
            CaseOnlyListingDecision::SameFile
        );
        assert!(!separate_exact_new_name_exists(
            &names,
            &os("notes.txt"),
            &os("Notes.txt"),
        ));
    }

    #[test]
    fn case_only_listing_rejects_a_separate_exact_name() {
        let names = vec![os("file.txt"), os("File.txt")];

        assert_eq!(
            decide_case_only_from_listing(Some(&names), &os("file.txt"), &os("File.txt")),
            CaseOnlyListingDecision::SeparateEntry
        );
        assert!(separate_exact_new_name_exists(
            &names,
            &os("file.txt"),
            &os("File.txt"),
        ));
        assert_eq!(
            decide_case_only_from_listing(Some(&names), &os("notes.txt"), &os("other.txt"),),
            CaseOnlyListingDecision::SeparateEntry
        );
    }

    #[test]
    fn case_only_listing_refuses_when_the_directory_cannot_be_read() {
        assert_eq!(
            decide_case_only_from_listing(None, &os("notes.txt"), &os("Notes.txt")),
            CaseOnlyListingDecision::ListingFailed
        );
    }

    #[test]
    fn classify_rename_conflict_keeps_case_sensitive_entries_distinct() {
        let names = vec![os("file.txt"), os("File.txt")];

        assert_eq!(
            classify_rename_conflict(&names, &os("file.txt"), &os("File.txt"), false),
            RenameConflict::OtherEntry
        );
        assert_eq!(
            classify_rename_conflict(&names, &os("file.txt"), &os("FILE.txt"), false),
            RenameConflict::None
        );
    }

    #[test]
    fn classify_rename_conflict_does_not_treat_the_same_name_as_case_only() {
        let names = vec![os("file.txt")];

        assert_eq!(
            classify_rename_conflict(&names, &os("file.txt"), &os("file.txt"), true),
            RenameConflict::None
        );
    }

    #[test]
    fn case_only_rename_needs_intermediate_when_direct_rename_misses_the_new_case() {
        let new_name = OsStr::new("File.txt");

        assert!(case_only_rename_needs_intermediate(
            false,
            &ObservedName::Found(os("file.txt")),
            new_name,
        ));
        assert!(case_only_rename_needs_intermediate(
            true,
            &ObservedName::Found(os("file.txt")),
            new_name,
        ));
        assert!(!case_only_rename_needs_intermediate(
            true,
            &ObservedName::Found(os("File.txt")),
            new_name,
        ));
        assert!(!case_only_rename_needs_intermediate(
            true,
            &ObservedName::Unreadable,
            new_name,
        ));
        assert!(!case_only_rename_needs_intermediate(
            true,
            &ObservedName::Missing,
            new_name,
        ));
        assert!(!case_only_rename_needs_intermediate(
            false,
            &ObservedName::Found(os("File.txt")),
            new_name,
        ));
    }

    #[test]
    fn rename_item_changes_only_letter_case() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("an example name.txt");
        write_file(&source, b"hello");

        let result = rename_item_on_disk(
            source.to_string_lossy().to_string(),
            "An Example Name.txt".to_string(),
        );

        assert!(result.success, "{:?}", result.error);
        let dest = temp.path().join("An Example Name.txt");
        assert_eq!(read_file(&dest), b"hello");
        assert_eq!(listed_names(temp.path()), vec![os("An Example Name.txt")]);
        assert_no_temporary_rename_files(temp.path());
    }

    #[test]
    fn rename_item_changes_directory_letter_case_and_keeps_children() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("notes");
        write_file(&source.join("inside.txt"), b"inside");

        let result = rename_item_on_disk(source.to_string_lossy().to_string(), "Notes".to_string());

        assert!(result.success, "{:?}", result.error);
        assert_eq!(
            read_file(&temp.path().join("Notes").join("inside.txt")),
            b"inside"
        );
        assert_eq!(listed_names(temp.path()), vec![os("Notes")]);
        assert_no_temporary_rename_files(temp.path());
    }

    #[test]
    fn rename_item_rejects_a_different_existing_name() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("file.txt");
        write_file(&source, b"source");
        write_file(&temp.path().join("other.txt"), b"other");

        let result = rename_item_on_disk(
            source.to_string_lossy().to_string(),
            "other.txt".to_string(),
        );

        assert!(!result.success);
        assert_eq!(
            result.error.as_deref(),
            Some("A file or folder with the name 'other.txt' already exists")
        );
        assert_eq!(result.copied_count, None);
        assert_eq!(result.failed_count, None);
        assert_eq!(result.skipped_count, None);
        assert!(result.moved_paths.is_empty());
        assert_eq!(read_file(&source), b"source");
        assert_eq!(read_file(&temp.path().join("other.txt")), b"other");
    }

    #[test]
    fn rename_item_rejects_the_exact_same_name() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("file.txt");
        write_file(&source, b"same");

        let result =
            rename_item_on_disk(source.to_string_lossy().to_string(), "file.txt".to_string());

        assert!(!result.success);
        assert_eq!(
            result.error.as_deref(),
            Some("A file or folder with the name 'file.txt' already exists")
        );
        assert_eq!(read_file(&source), b"same");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn rename_item_rejects_a_different_case_entry_on_a_case_sensitive_volume() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("file.txt");
        let dest = temp.path().join("File.txt");
        write_file(&source, b"lower");
        write_file(&dest, b"upper");

        let result =
            rename_item_on_disk(source.to_string_lossy().to_string(), "File.txt".to_string());

        assert!(!result.success);
        assert_eq!(
            result.error.as_deref(),
            Some("A file or folder with the name 'File.txt' already exists")
        );
        assert_eq!(read_file(&source), b"lower");
        assert_eq!(read_file(&dest), b"upper");
    }

    #[test]
    fn rename_through_temporary_moves_to_the_requested_case() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("file.txt");
        let dest = temp.path().join("File.txt");
        write_file(&source, b"data");

        rename_through_temporary(&source, &dest, &source).unwrap();

        assert_eq!(listed_names(temp.path()), vec![os("File.txt")]);
        assert_eq!(read_file(&dest), b"data");
        assert_no_temporary_rename_files(temp.path());
    }

    #[test]
    fn rename_through_temporary_restores_the_source_when_the_second_rename_fails() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("file.txt");
        let blocked = temp.path().join("blocked");
        write_file(&source, b"data");
        write_file(&blocked.join("child.txt"), b"child");

        let error = rename_through_temporary(&source, &blocked, &source).unwrap_err();

        assert!(!error
            .message
            .contains("Failed to restore the original name"));
        assert_eq!(read_file(&source), b"data");
        assert_eq!(read_file(&blocked.join("child.txt")), b"child");
        assert_no_temporary_rename_files(temp.path());
    }

    #[test]
    fn rename_through_temporary_reports_when_rollback_fails() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("file.txt");
        let blocked = temp.path().join("blocked");
        let restore = temp.path().join("restore");
        write_file(&source, b"data");
        write_file(&blocked.join("child.txt"), b"child");
        write_file(&restore.join("child.txt"), b"restore");

        let error = rename_through_temporary(&source, &blocked, &restore).unwrap_err();
        let stranded = error.stranded_at.expect("temporary path");

        assert!(error
            .message
            .contains("Failed to restore the original name"));
        assert!(error.message.contains(&stranded.display().to_string()));
        assert_eq!(read_file(&stranded), b"data");
        assert_eq!(read_file(&blocked.join("child.txt")), b"child");
        assert_eq!(read_file(&restore.join("child.txt")), b"restore");
        assert!(!source.exists());
    }

    #[test]
    fn direct_rename_that_keeps_the_old_case_uses_the_temporary_name() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("file.txt");
        let dest = temp.path().join("File.txt");
        write_file(&source, b"data");

        let result = finish_case_only_rename(
            true,
            &source,
            &dest,
            &source,
            ObservedName::Found(os("file.txt")),
            OsStr::new("File.txt"),
        );

        assert!(result.success, "{:?}", result.error);
        assert_eq!(read_file(&dest), b"data");
        assert_eq!(listed_names(temp.path()), vec![os("File.txt")]);
        assert_no_temporary_rename_files(temp.path());
    }

    #[test]
    fn direct_rename_with_an_unreadable_listing_does_not_use_a_temporary_name() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("file.txt");
        let dest = temp.path().join("File.txt");
        write_file(&source, b"data");

        let result = finish_case_only_rename(
            true,
            &source,
            &dest,
            &source,
            ObservedName::Unreadable,
            OsStr::new("File.txt"),
        );

        assert!(result.success, "{:?}", result.error);
        assert!(result.moved_paths.is_empty());
        assert_eq!(read_file(&source), b"data");
        assert_eq!(listed_names(temp.path()), vec![os("file.txt")]);
        assert_no_temporary_rename_files(temp.path());
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn drives_without_an_exclusive_rename_never_replace_an_item() {
        let temp = tempfile::tempdir().unwrap();
        let path = |name: &str| temp.path().join(name);
        fs::write(path("file"), b"file").unwrap();
        fs::write(path("taken"), b"taken").unwrap();
        fs::create_dir(path("folder")).unwrap();
        fs::create_dir(path("empty")).unwrap();

        assert!(rename_if_free(&path("file"), &path("taken")).is_err());
        assert!(rename_if_free(&path("folder"), &path("empty")).is_err());
        assert_eq!(fs::read(path("taken")).unwrap(), b"taken");
        rename_if_free(&path("file"), &path("new file")).unwrap();
        rename_if_free(&path("folder"), &path("new folder")).unwrap();
        assert_eq!(fs::read(path("new file")).unwrap(), b"file");
        assert!(path("new folder").is_dir() && !path("file").exists());
    }

    #[cfg(unix)]
    #[test]
    fn rename_exclusive_does_not_replace_an_existing_file() {
        let temp = tempdir().unwrap();
        let source = temp.path().join("source.txt");
        let dest = temp.path().join("dest.txt");
        write_file(&source, b"source");
        write_file(&dest, b"dest");

        let error = rename_exclusive(&source, &dest).unwrap_err();

        assert_eq!(error.kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(read_file(&source), b"source");
        assert_eq!(read_file(&dest), b"dest");
    }

    #[cfg(unix)]
    #[test]
    fn rename_case_only_refuses_to_replace_a_different_file() {
        let temp = tempdir().unwrap();
        let volume_is_case_sensitive = crate::dir_reader::path_volume_is_case_sensitive(
            temp.path().to_string_lossy().into_owned(),
        )
        .unwrap();
        if !volume_is_case_sensitive {
            return;
        }
        let source = temp.path().join("file.txt");
        let dest = temp.path().join("File.txt");
        write_file(&source, b"lower");
        write_file(&dest, b"upper");

        let result = rename_case_only(&source, &dest, "File.txt");

        assert!(!result.success);
        assert_eq!(
            result.error.as_deref(),
            Some("A file or folder with the name 'File.txt' already exists")
        );
        assert_eq!(read_file(&source), b"lower");
        assert_eq!(read_file(&dest), b"upper");
        assert_no_temporary_rename_files(temp.path());
    }
}
