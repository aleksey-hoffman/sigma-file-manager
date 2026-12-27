// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The system recycle bin: listing, restoring, deleting and watching it.
//! Only `commands` knows about Tauri. The rest must stay usable from any other UI.

pub mod commands;
mod send;
mod watcher;

#[cfg(target_os = "linux")]
#[path = "recycle_bin/linux.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "recycle_bin/macos.rs"]
mod platform;
#[cfg(windows)]
#[path = "recycle_bin/windows.rs"]
mod platform;

pub use send::{move_to_trash, unavailable_paths, BinLookup};
pub use watcher::RecycleBinWatcher;

use crate::dir_reader::{
    get_mime_type, read_listed_entry, DirContents, DirEntry, OpenedDirectoryTimes, TrashMetadata,
};
use crate::file_operations::{
    move_without_replacing, unique_sibling_path, ItemFailure, MovedPathPair,
};
use crate::permanent_delete::delete_permanently;
use crate::utils::{normalize_path, path_entry_exists, path_extension_lowercase};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// The bin has no folder of its own, so lists and watchers use this path for it.
pub const RECYCLE_BIN_PATH: &str = "sfm://recycle-bin";

#[derive(Clone, Debug)]
pub struct TrashedItem {
    /// Where the item is kept while it is in the bin.
    stored_path: PathBuf,
    /// The file that describes the item, on systems that keep one next to it.
    info_path: Option<PathBuf>,
    /// Unknown on macOS for items that another app moved to the trash.
    original_path: Option<PathBuf>,
    /// Unknown for folders on systems that don't store it.
    size: Option<u64>,
    deleted_at_ms: u64,
}

impl TrashedItem {
    /// The system can reuse the name of an item that left the bin, so the path alone could point
    /// an outdated list at another item.
    fn id(&self) -> String {
        let stored_path = self
            .stored_path
            .to_str()
            .map(str::to_string)
            .unwrap_or_else(|| format!("{:?}", self.stored_path));

        format!("{}:{}", self.deleted_at_ms, stored_path)
    }

    fn visible_path(&self) -> &Path {
        self.original_path.as_deref().unwrap_or(&self.stored_path)
    }

    fn name(&self) -> String {
        let path = self.visible_path();

        path.file_name()
            .unwrap_or(path.as_os_str())
            .to_string_lossy()
            .into_owned()
    }

    fn describe(&self, entry: &mut DirEntry) {
        let original_path = self.original_path.as_deref();
        entry.name = self.name();
        entry.ext = path_extension_lowercase(self.visible_path());
        entry.mime = entry.is_file.then(|| get_mime_type(&entry.ext)).flatten();
        entry.trash_metadata = Some(TrashMetadata {
            id: self.id(),
            original_path: original_path.map(|path| normalize_path(&path.to_string_lossy())),
            original_folder: original_path
                .and_then(Path::parent)
                .map(|folder| normalize_path(&folder.to_string_lossy())),
            deleted_at: self.deleted_at_ms,
            size: self.size,
        });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OccupiedPath {
    Refuse,
    UseFreeName,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoredItem {
    pub original_path: String,
    pub restored_path: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreFailure {
    pub name: String,
    #[serde(skip)]
    pub original_path: PathBuf,
    pub error: String,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreReport {
    pub restored: Vec<RestoredItem>,
    pub failed: Vec<RestoreFailure>,
}

/// Undo can bring back only some of the items, and the app still has to know which ones.
#[derive(Debug)]
pub struct RestoreOutcome {
    pub restored_paths: Vec<String>,
    /// These have no item in the bin that was trashed in the given time.
    pub missing_paths: Vec<String>,
    pub failures: Vec<(PathBuf, String)>,
}

#[derive(Debug, Default)]
pub struct DeleteReport {
    pub deleted_paths: Vec<String>,
    pub failures: Vec<ItemFailure>,
    pub cancelled: bool,
}

/// Lists the bin the way a folder is listed.
pub fn contents() -> Result<DirContents, String> {
    let entries: Vec<DirEntry> = platform::list()?
        .par_iter()
        .filter_map(|item| {
            let mut entry = read_listed_entry(&item.stored_path)?;
            item.describe(&mut entry);
            Some(entry)
        })
        .collect();
    let dir_count = entries.iter().filter(|entry| entry.is_dir).count();

    Ok(DirContents {
        path: RECYCLE_BIN_PATH.to_string(),
        total_count: entries.len(),
        file_count: entries.len() - dir_count,
        dir_count,
        entries,
        archive: None,
        opened_directory_times: OpenedDirectoryTimes {
            modified_time: 0,
            accessed_time: 0,
            created_time: 0,
        },
    })
}

pub fn is_empty() -> Result<bool, String> {
    #[cfg(windows)]
    return Ok(platform::is_empty());

    #[cfg(not(windows))]
    platform::list().map(|items| items.is_empty())
}

/// Fills in what the bin knows about an entry, if the bin keeps it.
pub(crate) fn describe_trashed_entry(path: &Path, entry: &mut DirEntry) {
    if let Some(item) = item_at(path) {
        item.describe(entry);
    }
}

fn item_at(path: &Path) -> Option<TrashedItem> {
    platform::is_stored_path(path)
        .then(|| platform::read_item(path.to_path_buf()))
        .flatten()
}

/// The name an item gets when it is copied or moved. The bin stores items under other names, so
/// they get their original one.
pub(crate) fn transfer_name(path: &Path) -> Option<String> {
    item_at(path).map(|item| item.name()).or_else(|| {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
    })
}

/// The bin items among the given paths, with their original paths. It has to be read before a move,
/// because the bin can't tell where an item came from once the item is gone.
pub(crate) type BinSources = HashMap<PathBuf, Option<PathBuf>>;

pub(crate) fn bin_sources(paths: &[String]) -> BinSources {
    paths
        .iter()
        .filter_map(|path| item_at(Path::new(path)))
        .map(|item| (item.stored_path, item.original_path))
        .collect()
}

/// Clears what the bin still stores about items that were moved out of it by their stored path.
pub(crate) fn release_moved_items(moved_paths: &mut [MovedPathPair], bin_sources: &BinSources) {
    let mut has_released_items = false;

    for pair in moved_paths {
        let stored_path = Path::new(&pair.from);
        let Some(original_path) = bin_sources.get(stored_path) else {
            continue;
        };

        if path_entry_exists(stored_path) {
            continue;
        }

        pair.display_from = original_path
            .as_deref()
            .map(|path| normalize_path(&path.to_string_lossy()));

        if let Some(info_path) = platform::info_path_of(stored_path) {
            remove_info_file(&info_path);
        }

        #[cfg(target_os = "macos")]
        platform::forget_trashed_item(stored_path, Path::new(&pair.to));
        // Undoing the move can't put the item back: the bin no longer knows about it.
        pair.version = None;
        has_released_items = true;
    }

    if has_released_items {
        platform::notify_changed();
    }
}

pub fn restore(ids: &[String]) -> Result<RestoreReport, String> {
    let items = platform::list()?;
    let selected = select_by_id(items, ids);
    let missing_count = ids.len().saturating_sub(selected.len());
    let mut report = restore_items(selected, OccupiedPath::UseFreeName);

    report
        .failed
        .extend((0..missing_count).map(|_| RestoreFailure {
            name: String::new(),
            original_path: PathBuf::new(),
            error: "The item is no longer in the trash".to_string(),
        }));
    platform::notify_changed();
    Ok(report)
}

/// Puts back the item of each path that was trashed in the given time, or the newest of them.
/// Nothing is restored if a path is taken.
pub fn restore_original_paths(
    paths: &[String],
    trashed_at_ms: RangeInclusive<u64>,
) -> Result<RestoreOutcome, String> {
    if let Some(existing_path) = paths.iter().find(|path| path_entry_exists(Path::new(path))) {
        return Err(format!("Path already exists: {existing_path}"));
    }

    let trashed_items = platform::list_for_undo()?
        .into_iter()
        .filter(|item| trashed_at_ms.contains(&item.deleted_at_ms))
        .collect();
    let (items, missing_paths) = select_newest_by_original_path(trashed_items, paths);
    let report = restore_items(items, OccupiedPath::Refuse);
    platform::notify_changed();
    let is_restored = |path: &String| path_entry_exists(Path::new(path));

    Ok(RestoreOutcome {
        restored_paths: paths
            .iter()
            .filter(|path| is_restored(path))
            .cloned()
            .collect(),
        missing_paths: missing_paths
            .into_iter()
            .filter(|path| !is_restored(path))
            .collect(),
        failures: report
            .failed
            .into_iter()
            .map(|failure| (failure.original_path, failure.error))
            .collect(),
    })
}

/// Deletes the given items for good, or everything in the bin when `ids` is `None`.
pub fn delete(
    ids: Option<&[String]>,
    cancel: &AtomicBool,
    on_progress: &(dyn Fn(u64, u64, &Path) + Sync),
) -> Result<DeleteReport, String> {
    let items = platform::list()?;
    let selected = match ids {
        Some(ids) => select_by_id(items, ids),
        None => items,
    };
    let report = delete_items(selected, cancel, on_progress);
    platform::notify_changed();
    Ok(report)
}

pub fn watch(on_change: impl Fn() + Send + 'static) -> Result<RecycleBinWatcher, String> {
    RecycleBinWatcher::start(on_change)
}

fn select_by_id(items: Vec<TrashedItem>, ids: &[String]) -> Vec<TrashedItem> {
    let wanted_ids: HashSet<&str> = ids.iter().map(String::as_str).collect();

    items
        .into_iter()
        .filter(|item| wanted_ids.contains(item.id().as_str()))
        .collect()
}

fn original_path_key(path: &Path) -> String {
    let normalized = normalize_path(&path.to_string_lossy());

    if cfg!(windows) {
        normalized.to_lowercase()
    } else {
        normalized
    }
}

/// Also returns the paths that have no item in the bin.
fn select_newest_by_original_path(
    items: Vec<TrashedItem>,
    paths: &[String],
) -> (Vec<TrashedItem>, Vec<String>) {
    let wanted_keys: HashSet<String> = paths
        .iter()
        .map(|path| original_path_key(Path::new(path)))
        .collect();
    let mut newest_items: HashMap<String, TrashedItem> = HashMap::new();

    for item in items {
        let Some(key) = item.original_path.as_deref().map(original_path_key) else {
            continue;
        };

        if !wanted_keys.contains(&key) {
            continue;
        }

        let is_newest = newest_items
            .get(&key)
            .is_none_or(|current| item.deleted_at_ms > current.deleted_at_ms);

        if is_newest {
            newest_items.insert(key, item);
        }
    }

    let missing_paths = paths
        .iter()
        .filter(|path| !newest_items.contains_key(&original_path_key(Path::new(path))))
        .cloned()
        .collect();

    (newest_items.into_values().collect(), missing_paths)
}

fn restore_items(mut items: Vec<TrashedItem>, occupied_path: OccupiedPath) -> RestoreReport {
    // A folder goes back before the items that were deleted from inside it. Otherwise restoring
    // such an item creates the folder, and the real one then finds its place taken.
    items.sort_by_key(|item| item.visible_path().components().count());
    let mut report = RestoreReport::default();

    for item in items {
        match restore_item(&item, occupied_path) {
            Ok(restored_path) => report.restored.push(RestoredItem {
                original_path: normalize_path(&item.visible_path().to_string_lossy()),
                restored_path: normalize_path(&restored_path.to_string_lossy()),
            }),
            Err(error) => report.failed.push(RestoreFailure {
                name: item.name(),
                original_path: item.visible_path().to_path_buf(),
                error,
            }),
        }
    }

    report
}

fn restore_item(item: &TrashedItem, occupied_path: OccupiedPath) -> Result<PathBuf, String> {
    let original_path = item
        .original_path
        .as_deref()
        .ok_or_else(|| format!("The original location of {} is unknown", item.name()))?;

    if let Some(parent) = original_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not recreate {}: {error}", parent.display()))?;
    }

    let destination = if !path_entry_exists(original_path) {
        original_path.to_path_buf()
    } else if occupied_path == OccupiedPath::UseFreeName {
        unique_sibling_path(original_path)?
    } else {
        return Err(format!("Path already exists: {}", original_path.display()));
    };

    move_without_replacing(&item.stored_path, &destination)
        .map_err(|error| format!("Could not restore {}: {error}", original_path.display()))?;
    remove_item_info(item);
    #[cfg(target_os = "macos")]
    platform::forget_trashed_item(&item.stored_path, &destination);
    Ok(destination)
}

fn delete_items(
    items: Vec<TrashedItem>,
    cancel: &AtomicBool,
    on_progress: &(dyn Fn(u64, u64, &Path) + Sync),
) -> DeleteReport {
    let stored_paths: Vec<&Path> = items
        .iter()
        .map(|item| item.stored_path.as_path())
        .collect();
    let visible_paths: HashMap<&Path, &Path> = items
        .iter()
        .map(|item| (item.stored_path.as_path(), item.visible_path()))
        .collect();
    let results = delete_permanently(&stored_paths, cancel, &|processed, total, path| {
        let visible_path = visible_paths.get(path).copied().unwrap_or(path);
        on_progress(processed, total, visible_path);
    });
    let mut report = DeleteReport::default();

    for (item, result) in items.iter().zip(results) {
        match result {
            Ok(true) => {
                remove_item_info(item);
                report
                    .deleted_paths
                    .push(normalize_path(&item.visible_path().to_string_lossy()));
            }
            Ok(false) => report.cancelled = true,
            Err(failures) => report.failures.extend(
                failures
                    .into_iter()
                    .map(|failure| failure.shown_at(&item.stored_path, item.visible_path())),
            ),
        }
    }

    report
}

fn remove_item_info(item: &TrashedItem) {
    if let Some(info_path) = &item.info_path {
        remove_info_file(info_path);
    }
}

fn remove_info_file(info_path: &Path) {
    if let Err(error) = std::fs::remove_file(info_path) {
        log::warn!(
            "Failed to remove the trash record {}: {error}",
            info_path.display()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn trashed_item(
        bin: &Path,
        stored_name: &str,
        original_path: Option<PathBuf>,
        deleted_at_ms: u64,
    ) -> TrashedItem {
        let stored_path = bin.join(stored_name);
        let info_path = bin.join(format!("{stored_name}.info"));
        fs::write(&stored_path, stored_name).unwrap();
        fs::write(&info_path, b"info").unwrap();

        TrashedItem {
            stored_path,
            info_path: Some(info_path),
            original_path,
            size: Some(1),
            deleted_at_ms,
        }
    }

    #[test]
    fn undo_selects_the_newest_item_of_a_path() {
        let bin = tempfile::tempdir().unwrap();
        let original = bin.path().join("docs").join("a.txt");
        let items = vec![
            trashed_item(bin.path(), "old", Some(original.clone()), 100),
            trashed_item(bin.path(), "new", Some(original.clone()), 200),
            trashed_item(
                bin.path(),
                "other",
                Some(original.with_file_name("b.txt")),
                300,
            ),
            trashed_item(bin.path(), "unknown", None, 400),
        ];
        let wanted = normalize_path(&original.to_string_lossy());

        let missing = original
            .with_file_name("c.txt")
            .to_string_lossy()
            .into_owned();

        let (selected, missing_paths) =
            select_newest_by_original_path(items, &[missing.clone(), wanted]);
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].deleted_at_ms, 200);
        assert_eq!(missing_paths, [missing]);
    }

    #[test]
    fn an_outdated_id_does_not_match_a_later_item_with_the_same_name() {
        let bin = tempfile::tempdir().unwrap();
        let outdated_id = trashed_item(bin.path(), "a.txt", None, 100).id();
        let later_item = trashed_item(bin.path(), "a.txt", None, 200);

        assert!(select_by_id(vec![later_item], &[outdated_id]).is_empty());
    }

    #[test]
    fn restore_recreates_the_folder_and_keeps_a_file_that_took_the_place() {
        let bin = tempfile::tempdir().unwrap();
        let folder = bin.path().join("gone").join("deeper");
        let original = folder.join("a.txt");
        let first = trashed_item(bin.path(), "first", Some(original.clone()), 100);
        let second = trashed_item(bin.path(), "second", Some(original.clone()), 200);
        let third = trashed_item(bin.path(), "third", Some(original.clone()), 300);
        let info_path = first.info_path.clone().unwrap();

        let report = restore_items(vec![first, second], OccupiedPath::UseFreeName);

        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert_eq!(fs::read_to_string(&original).unwrap(), "first");
        assert_eq!(
            fs::read_to_string(folder.join("a (1).txt")).unwrap(),
            "second"
        );
        assert!(!info_path.exists());

        let stored_path = third.stored_path.clone();
        let report = restore_items(vec![third], OccupiedPath::Refuse);
        assert_eq!(report.failed.len(), 1);
        assert_eq!(fs::read_to_string(&original).unwrap(), "first");
        assert!(stored_path.exists());
    }

    #[test]
    fn restore_puts_a_folder_back_before_the_items_deleted_from_it() {
        let bin = tempfile::tempdir().unwrap();
        let folder = bin.path().join("project");
        let child = trashed_item(bin.path(), "child", Some(folder.join("child.txt")), 100);
        let stored_folder = bin.path().join("stored-folder");
        fs::create_dir(&stored_folder).unwrap();
        fs::write(stored_folder.join("rest.txt"), b"rest").unwrap();
        let folder_item = TrashedItem {
            stored_path: stored_folder,
            info_path: None,
            original_path: Some(folder.clone()),
            size: None,
            deleted_at_ms: 200,
        };

        let report = restore_items(vec![child, folder_item], OccupiedPath::UseFreeName);

        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert!(folder.join("rest.txt").exists());
        assert!(folder.join("child.txt").exists());
    }

    #[test]
    fn restore_reports_an_item_without_a_known_location_and_keeps_it() {
        let bin = tempfile::tempdir().unwrap();
        let item = trashed_item(bin.path(), "unknown", None, 100);
        let stored_path = item.stored_path.clone();

        let report = restore_items(vec![item], OccupiedPath::UseFreeName);

        assert!(report.restored.is_empty());
        assert_eq!(report.failed.len(), 1);
        assert!(stored_path.exists());
    }

    #[test]
    fn delete_removes_the_record_only_together_with_the_item() {
        let bin = tempfile::tempdir().unwrap();
        let item = trashed_item(bin.path(), "item", None, 100);
        let paths = [item.stored_path.clone(), item.info_path.clone().unwrap()];

        let report = delete_items(vec![item.clone()], &AtomicBool::new(true), &|_, _, _| {});
        assert!(report.cancelled);
        assert!(report.deleted_paths.is_empty());
        assert!(paths.iter().all(|path| path.exists()));

        let report = delete_items(vec![item], &AtomicBool::new(false), &|_, _, _| {});
        assert!(!report.cancelled);
        assert_eq!(report.deleted_paths.len(), 1);
        assert!(paths.iter().all(|path| !path.exists()));
    }

    fn trash(path: &Path) {
        assert_eq!(
            move_to_trash(&[path], &AtomicBool::new(false)),
            vec![Ok(true)]
        );
        assert!(!path.exists());
    }

    fn find_trashed(original_path: &Path) -> Option<TrashedItem> {
        let key = original_path_key(original_path);
        platform::list_for_undo()
            .unwrap()
            .into_iter()
            .find(|item| item.original_path.as_deref().map(original_path_key) == Some(key.clone()))
    }

    #[test]
    fn a_trashed_file_leaves_the_bin_under_its_original_name() {
        let folder = tempfile::tempdir().unwrap();
        let file_path = folder.path().join("sfm moved from the bin.TXT");
        let target_folder = folder.path().join("target");
        fs::create_dir(&target_folder).unwrap();
        fs::write(&file_path, b"content").unwrap();
        trash(&file_path);
        let item = find_trashed(&file_path).unwrap();
        let sources = vec![item.stored_path.to_string_lossy().into_owned()];
        let destination = target_folder.to_string_lossy().into_owned();
        let target = target_folder.join("sfm moved from the bin.TXT");

        let mut entry = read_listed_entry(&item.stored_path).unwrap();
        describe_trashed_entry(&item.stored_path, &mut entry);
        assert_eq!(entry.name, "sfm moved from the bin.TXT");
        assert_eq!(entry.ext.as_deref(), Some("txt"));
        assert_eq!(entry.trash_metadata.unwrap().id, item.id());

        let (copied, _) = crate::file_operations::copy_items_impl(
            sources.clone(),
            destination.clone(),
            None,
            None,
            &Default::default(),
        );
        assert!(copied.success, "{:?}", copied.error);
        assert_eq!(fs::read(&target).unwrap(), b"content");
        assert!(find_trashed(&file_path).is_some());
        fs::remove_file(&target).unwrap();

        let (moved, _) = crate::file_operations::move_items_impl(
            sources,
            destination,
            None,
            None,
            &mut Default::default(),
            &Default::default(),
        );
        assert!(moved.success, "{:?}", moved.error);
        assert!(moved.moved_paths[0].version.is_none());
        assert_eq!(
            moved.moved_paths[0]
                .display_from
                .as_deref()
                .map(|path| original_path_key(Path::new(path))),
            Some(original_path_key(&file_path))
        );
        assert_eq!(fs::read(&target).unwrap(), b"content");
        assert!(find_trashed(&file_path).is_none());
        assert!(item.info_path.is_none_or(|info_path| !info_path.exists()));
    }

    #[test]
    fn items_with_the_same_original_name_all_arrive() {
        let folder = tempfile::tempdir().unwrap();
        let target_folder = folder.path().join("target");
        fs::create_dir(&target_folder).unwrap();
        fs::write(target_folder.join("sfm same name.txt"), b"existing").unwrap();
        let sources: Vec<String> = ["one", "two"]
            .into_iter()
            .map(|name| {
                let file_path = folder.path().join(name).join("sfm same name.txt");
                fs::create_dir(file_path.parent().unwrap()).unwrap();
                fs::write(&file_path, name).unwrap();
                trash(&file_path);
                let item = find_trashed(&file_path).unwrap();
                item.stored_path.to_string_lossy().into_owned()
            })
            .collect();
        let destination = target_folder.to_string_lossy().into_owned();
        let arrived = || {
            ["sfm same name.txt", "sfm same name (1).txt"]
                .map(|name| fs::read_to_string(target_folder.join(name)).unwrap())
        };
        let replace = Some("replace".to_string());

        let (copied, _) = crate::file_operations::copy_items_impl(
            sources.clone(),
            destination.clone(),
            replace.clone(),
            None,
            &Default::default(),
        );
        assert!(copied.success, "{:?}", copied.error);
        assert_eq!(arrived(), ["one", "two"]);

        for name in ["sfm same name.txt", "sfm same name (1).txt"] {
            fs::remove_file(target_folder.join(name)).unwrap();
        }

        let (moved, _) = crate::file_operations::move_items_impl(
            sources,
            destination,
            None,
            None,
            &mut Default::default(),
            &Default::default(),
        );
        assert!(moved.success, "{:?}", moved.error);
        assert_eq!(moved.skipped_count, Some(0));
        assert_eq!(arrived(), ["one", "two"]);
    }

    #[test]
    fn a_really_trashed_file_can_be_listed_restored_and_deleted() {
        let folder = tempfile::tempdir().unwrap();
        let file_path = folder.path().join("sfm recycle bin тест.txt");
        let path_text = file_path.to_string_lossy().into_owned();
        let find = || find_trashed(&file_path);

        fs::write(&file_path, b"content").unwrap();
        trash(&file_path);
        let item = find().expect("the trashed file is listed");
        assert_eq!(item.size, Some(7));
        let age_ms = crate::utils::system_time_unix_ms(Ok(std::time::SystemTime::now()))
            .abs_diff(item.deleted_at_ms);
        assert!(age_ms < 60_000, "deleted {age_ms} ms ago");

        let outcome =
            restore_original_paths(std::slice::from_ref(&path_text), 0..=u64::MAX).unwrap();
        assert_eq!(outcome.restored_paths, vec![path_text]);
        assert!(outcome.missing_paths.is_empty());
        assert!(outcome.failures.is_empty());
        assert_eq!(fs::read(&file_path).unwrap(), b"content");
        assert!(find().is_none());

        trash(&file_path);
        let item = find().expect("the file is listed again");
        let stored_path = item.stored_path.clone();
        let report = delete_items(vec![item], &AtomicBool::new(false), &|_, _, _| {});
        assert_eq!(report.failures, []);
        assert!(!stored_path.exists());
        assert!(find().is_none());
    }
}
