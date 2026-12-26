// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use super::scan::{queue_folder_sync, queue_parent_folder_sync, queue_subtree_sync};
use super::state::GLOBAL_SEARCH_STATE;
use crate::device_removal::{self, FolderHolder, RemovalSubscription};

/// Windows and macOS watch a whole folder tree with one handle. On Linux every subfolder takes
/// an inotify watch from a limit shared with other apps, so there only the folders themselves are watched.
#[cfg(any(windows, target_os = "macos"))]
const WATCH_MODE: RecursiveMode = RecursiveMode::Recursive;
#[cfg(not(any(windows, target_os = "macos")))]
const WATCH_MODE: RecursiveMode = RecursiveMode::NonRecursive;

struct FolderWatch {
    folders: Vec<PathBuf>,
    has_unwatched_folders: bool,
    watcher: RecommendedWatcher,
    /// Dropped before the watcher, which closes the folders.
    removal_subscriptions: Vec<RemovalSubscription>,
}

/// The watcher keeps the search folder open, which would block ejecting its drive.
struct SearchFolder(PathBuf);

impl SearchFolder {
    fn with_watch(&self, action: impl FnOnce(&mut FolderWatch)) {
        let mut folder_watch = FOLDER_WATCH.lock().unwrap_or_else(PoisonError::into_inner);

        if let Some(watch) = folder_watch
            .as_mut()
            .filter(|watch| watch.folders.contains(&self.0))
        {
            action(watch);
        }
    }
}

impl FolderHolder for SearchFolder {
    fn release(&self) {
        self.with_watch(|watch| {
            crate::utils::close_watched_folder(&mut watch.watcher, &self.0);
            // Asking for the same folders again has to open them again.
            watch.has_unwatched_folders = true;
        });
    }

    fn resume(&self) {
        self.with_watch(|watch| {
            let _ = watch.watcher.unwatch(&self.0);

            if self.0.is_dir() && watch.watcher.watch(&self.0, WATCH_MODE).is_ok() {
                queue_subtree_sync([&self.0]);
            }
        });
    }
}

static FOLDER_WATCH: Mutex<Option<FolderWatch>> = Mutex::new(None);

fn is_index_change(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(_)
    )
}

/// A watched folder as it was asked for, and with links resolved. macOS reports events under
/// the resolved path, while the index keeps the path the folder was reached by.
struct WatchedFolder {
    path: PathBuf,
    resolved_path: PathBuf,
}

fn path_as_watched(path: &Path, folders: &[WatchedFolder]) -> PathBuf {
    folders
        .iter()
        .find_map(|folder| {
            path.strip_prefix(&folder.resolved_path)
                .ok()
                .map(|relative_path| folder.path.join(relative_path))
        })
        .unwrap_or_else(|| path.to_path_buf())
}

fn handle_watch_event(result: notify::Result<notify::Event>, folders: &[WatchedFolder]) {
    let folder_paths = || folders.iter().map(|folder| &folder.path);
    match result {
        Ok(event) if event.need_rescan() => queue_subtree_sync(folder_paths()),
        Ok(event) if is_index_change(&event.kind) => queue_parent_folder_sync(
            event
                .paths
                .iter()
                .map(|path| path_as_watched(path, folders)),
        ),
        Ok(_) => {}
        Err(error) => {
            log::warn!("Search folder watcher error: {error}");
            queue_folder_sync(folder_paths());
        }
    }
}

/// A folder that holds the index itself would see every index write as a change to sync.
fn folders_to_watch(folders: &[String], index_base_dir: &Path) -> Vec<PathBuf> {
    let mut watched: Vec<PathBuf> = folders
        .iter()
        .filter(|folder| {
            dunce::canonicalize(folder).is_ok_and(|canonical_folder| {
                canonical_folder.is_dir()
                    && !dunce::canonicalize(index_base_dir)
                        .unwrap_or_else(|_| index_base_dir.to_path_buf())
                        .starts_with(&canonical_folder)
            })
        })
        .map(PathBuf::from)
        .collect();
    watched.sort();
    watched.dedup();
    watched
}

fn start_watcher(folders: Vec<PathBuf>) -> Result<FolderWatch, String> {
    let handler_folders: Vec<WatchedFolder> = folders
        .iter()
        .map(|folder| WatchedFolder {
            path: folder.clone(),
            resolved_path: dunce::canonicalize(folder).unwrap_or_else(|_| folder.clone()),
        })
        .collect();
    let mut watcher = RecommendedWatcher::new(
        move |result| handle_watch_event(result, &handler_folders),
        Config::default(),
    )
    .map_err(|error| error.to_string())?;

    let mut has_unwatched_folders = false;

    for folder in &folders {
        if let Err(error) = watcher.watch(folder, WATCH_MODE) {
            log::warn!("Failed to watch {} for search: {error}", folder.display());
            has_unwatched_folders = true;
        }
    }

    Ok(FolderWatch {
        folders,
        has_unwatched_folders,
        watcher,
        removal_subscriptions: Vec::new(),
    })
}

/// An empty list stops watching. Asking again with the same list retries folders that could
/// not be watched last time.
pub(super) fn global_search_watch_folders(folders: Vec<String>) -> Result<(), String> {
    let index_base_dir = GLOBAL_SEARCH_STATE
        .read()
        .map_err(|error| error.to_string())?
        .base_dir
        .clone()
        .ok_or("Global search is not initialized")?;
    let folders = folders_to_watch(&folders, &index_base_dir);
    let mut folder_watch = FOLDER_WATCH.lock().unwrap_or_else(PoisonError::into_inner);

    let is_already_watched = folder_watch
        .as_ref()
        .is_some_and(|watch| watch.folders == folders && !watch.has_unwatched_folders);

    if is_already_watched || (folder_watch.is_none() && folders.is_empty()) {
        return Ok(());
    }

    *folder_watch = None;

    if folders.is_empty() {
        return Ok(());
    }

    queue_folder_sync(&folders);
    *folder_watch = Some(start_watcher(folders.clone())?);
    drop(folder_watch);

    // A holder can be asked to release its folder right away, which takes the lock.
    let removal_subscriptions = folders
        .iter()
        .filter_map(|folder| {
            device_removal::subscribe(folder, Arc::new(SearchFolder(folder.clone())))
        })
        .collect();

    if let Some(watch) = FOLDER_WATCH
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_mut()
        .filter(|watch| watch.folders == folders)
    {
        watch.removal_subscriptions = removal_subscriptions;
    }

    Ok(())
}

/// Folders open in the navigator feed the index only while search folder watching is on.
pub fn queue_viewed_folder_sync(folder: &Path) {
    let is_watching = FOLDER_WATCH
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some();

    if is_watching {
        queue_folder_sync([folder]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn events_under_a_resolved_path_map_back_to_the_watched_path() {
        let folders = [WatchedFolder {
            path: PathBuf::from("/var/user/Downloads"),
            resolved_path: PathBuf::from("/private/var/user/Downloads"),
        }];

        assert_eq!(
            path_as_watched(
                Path::new("/private/var/user/Downloads/sub/new.txt"),
                &folders
            ),
            PathBuf::from("/var/user/Downloads/sub/new.txt"),
        );
        assert_eq!(
            path_as_watched(Path::new("/var/user/Downloads/new.txt"), &folders),
            PathBuf::from("/var/user/Downloads/new.txt"),
        );
    }

    #[test]
    fn folders_holding_the_index_are_not_watched() {
        let temp = TempDir::new().unwrap();
        let home = temp.path().join("home");
        let documents = home.join("Documents");
        let index_base_dir = home.join("AppData").join("sfm");
        std::fs::create_dir_all(&documents).unwrap();
        std::fs::create_dir_all(&index_base_dir).unwrap();
        let index_base_dir = dunce::canonicalize(index_base_dir).unwrap();

        let watched = folders_to_watch(
            &[
                home.to_string_lossy().to_string(),
                documents.to_string_lossy().to_string(),
                documents.to_string_lossy().to_string(),
                temp.path().join("missing").to_string_lossy().to_string(),
            ],
            &index_base_dir,
        );

        assert_eq!(watched, vec![documents]);
    }
}
