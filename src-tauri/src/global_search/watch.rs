// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::scan::{queue_folder_sync, queue_parent_folder_sync, queue_subtree_sync};
use super::state::GLOBAL_SEARCH_STATE;

/// Windows and macOS watch a whole folder tree with one handle. On Linux every subfolder takes
/// an inotify watch from a limit shared with other apps, so there only the folders themselves are watched.
#[cfg(any(windows, target_os = "macos"))]
const WATCH_MODE: RecursiveMode = RecursiveMode::Recursive;
#[cfg(not(any(windows, target_os = "macos")))]
const WATCH_MODE: RecursiveMode = RecursiveMode::NonRecursive;

struct FolderWatch {
    folders: Vec<PathBuf>,
    has_unwatched_folders: bool,
    _watcher: RecommendedWatcher,
}

static FOLDER_WATCH: Mutex<Option<FolderWatch>> = Mutex::new(None);

fn is_index_change(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::Create(_) | EventKind::Remove(_) | EventKind::Modify(_)
    )
}

fn handle_watch_event(result: notify::Result<notify::Event>, folders: &[PathBuf]) {
    match result {
        Ok(event) if event.need_rescan() => queue_subtree_sync(folders),
        Ok(event) if is_index_change(&event.kind) => queue_parent_folder_sync(&event.paths),
        Ok(_) => {}
        Err(error) => {
            log::warn!("Search folder watcher error: {error}");
            queue_folder_sync(folders);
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
    let handler_folders = folders.clone();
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
        _watcher: watcher,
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
    *folder_watch = Some(start_watcher(folders)?);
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
