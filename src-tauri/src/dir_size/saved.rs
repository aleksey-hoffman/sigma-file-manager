// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The last complete measurement of each folder. It has no expiry, because it is only shown until
//! the folder is measured again.

use super::{get_current_timestamp_ms, lock_mutex, remap_cached_path, CacheEntry};
use crate::utils::{normalize_path, write_file_atomically};
use lru::LruCache;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::fs;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, Once, OnceLock};
use std::time::Duration;

const SAVED_SIZES_FILE_NAME: &str = "folder-sizes.json";
const SAVED_SIZES_FORMAT_VERSION: u32 = 1;
const MAX_SAVED_SIZES: NonZeroUsize = NonZeroUsize::new(5000).unwrap();
const MAX_SAVED_SIZES_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_SAVED_SIZE_AGE_MS: u64 = 180 * 24 * 60 * 60 * 1000;
const SAVE_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedDirSize {
    pub path: String,
    pub size: u64,
    pub file_count: u64,
    pub dir_count: u64,
    pub skipped_count: u64,
    pub calculated_at: u64,
    #[serde(flatten)]
    identity: FolderIdentity,
}

/// Tells a folder from another one that has the same path now, such as a folder on another drive
/// that got the same letter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct FolderIdentity {
    volume: u32,
    created_time: u64,
}

impl FolderIdentity {
    fn read(path: &str) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;

        Some(Self {
            volume: volume_serial_number(path)?,
            created_time: crate::utils::system_time_unix_ms(metadata.created()),
        })
    }
}

#[cfg(windows)]
fn volume_serial_number(path: &str) -> Option<u32> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::GetVolumeInformationW;

    let Some(drive) = path.get(..2).filter(|drive| drive.ends_with(':')) else {
        return Some(0);
    };
    let mut serial_number = 0;

    unsafe {
        GetVolumeInformationW(
            &HSTRING::from(format!("{drive}\\")),
            None,
            Some(&mut serial_number),
            None,
            None,
            None,
        )
    }
    .ok()
    .map(|()| serial_number)
}

/// Device numbers change between mounts, so only the creation time identifies the folder.
#[cfg(not(windows))]
fn volume_serial_number(_path: &str) -> Option<u32> {
    Some(0)
}

#[derive(Serialize, Deserialize)]
struct SavedSizesFile {
    version: u32,
    sizes: Vec<SavedDirSize>,
}

pub(super) struct SavedSizes {
    sizes: LruCache<String, SavedDirSize>,
}

impl SavedSizes {
    pub(super) fn new() -> Self {
        Self {
            sizes: LruCache::new(MAX_SAVED_SIZES),
        }
    }

    fn insert(&mut self, saved: SavedDirSize) {
        self.sizes.put(saved.path.clone(), saved);
    }

    /// A folder that was only measured as a part of its parent never pushes out another one.
    fn insert_unviewed(&mut self, saved: SavedDirSize) {
        if let Some(existing) = self.sizes.peek_mut(&saved.path) {
            *existing = saved;
        } else if self.sizes.len() < self.sizes.cap().get() {
            let path = saved.path.clone();
            self.sizes.put(path.clone(), saved);
            self.sizes.demote(&path);
        }
    }

    pub(super) fn rename(&mut self, old_path: &str, new_path: &str, case_insensitive: bool) {
        let moved: Vec<(String, String)> = self
            .sizes
            .iter()
            .filter_map(|(path, _)| {
                let renamed = remap_cached_path(path, old_path, new_path, case_insensitive)?;
                (renamed != *path).then(|| (path.clone(), renamed))
            })
            .collect();

        for (path, renamed) in moved {
            if let Some(mut saved) = self.sizes.pop(&path) {
                saved.path = renamed;
                self.insert(saved);
            }
        }
    }

    pub(super) fn to_bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(&SavedSizesFile {
            version: SAVED_SIZES_FORMAT_VERSION,
            sizes: self.sizes.iter().map(|(_, saved)| saved.clone()).collect(),
        })
        .map_err(|error| error.to_string())
    }

    fn accepts_unviewed(&self, path: &str) -> bool {
        self.sizes.len() < self.sizes.cap().get() || self.sizes.contains(path)
    }

    /// Adds sizes from a file after the ones already here, which are newer. Folders that were not
    /// measured for months are left out, so that deleted folders don't stay in the file forever.
    pub(super) fn add_from_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        let file: SavedSizesFile =
            serde_json::from_slice(bytes).map_err(|error| error.to_string())?;

        if file.version != SAVED_SIZES_FORMAT_VERSION {
            return Err(format!("Unknown format version {}", file.version));
        }

        let now = get_current_timestamp_ms();

        for saved in file.sizes {
            let is_recent =
                saved.calculated_at <= now && now - saved.calculated_at <= MAX_SAVED_SIZE_AGE_MS;

            if is_recent && !self.sizes.contains(&saved.path) {
                self.insert_unviewed(saved);
            }
        }

        Ok(())
    }
}

static SAVED_SIZES: Lazy<Mutex<SavedSizes>> = Lazy::new(|| Mutex::new(SavedSizes::new()));
static SAVED_SIZES_PATH: OnceLock<PathBuf> = OnceLock::new();
static LOAD_SAVED_SIZES: Once = Once::new();
static SAVING: Mutex<()> = Mutex::new(());
static HAS_UNSAVED_CHANGES: AtomicBool = AtomicBool::new(false);

pub fn start_saving(app_data_dir: &Path) {
    if SAVED_SIZES_PATH
        .set(app_data_dir.join(SAVED_SIZES_FILE_NAME))
        .is_err()
    {
        return;
    }

    let _ = std::thread::Builder::new()
        .name("dir-size-saver".to_string())
        .spawn(|| loop {
            std::thread::sleep(SAVE_INTERVAL);
            save();
        });
}

pub fn save() {
    let Some(path) = SAVED_SIZES_PATH.get() else {
        return;
    };
    // On exit this waits for a save that is still running, so that it is not cut off.
    let _saving = lock_mutex(&SAVING);

    if !HAS_UNSAVED_CHANGES.swap(false, Ordering::SeqCst) {
        return;
    }

    let bytes = with_saved_sizes(|sizes| sizes.to_bytes());

    if let Err(error) = bytes.and_then(|bytes| write_file_atomically(path, &bytes)) {
        HAS_UNSAVED_CHANGES.store(true, Ordering::SeqCst);
        log::warn!("Failed to save folder sizes: {error}");
    }
}

fn load(path: &Path, sizes: &mut SavedSizes) {
    let is_too_large =
        fs::metadata(path).is_ok_and(|metadata| metadata.len() > MAX_SAVED_SIZES_FILE_BYTES);
    let Some(bytes) = (!is_too_large).then(|| fs::read(path).ok()).flatten() else {
        return;
    };

    if let Err(error) = sizes.add_from_bytes(&bytes) {
        log::warn!("Ignoring saved folder sizes: {error}");
    }
}

fn with_saved_sizes<T>(action: impl FnOnce(&mut SavedSizes) -> T) -> T {
    let mut sizes = lock_mutex(&SAVED_SIZES);

    if let Some(path) = SAVED_SIZES_PATH.get() {
        LOAD_SAVED_SIZES.call_once(|| load(path, &mut sizes));
    }

    action(&mut sizes)
}

pub(super) fn record(path: &str, entry: &CacheEntry, is_viewed: bool) {
    if !is_viewed && !with_saved_sizes(|sizes| sizes.accepts_unviewed(path)) {
        return;
    }

    let Some(identity) = FolderIdentity::read(path) else {
        return;
    };
    let saved = SavedDirSize {
        path: path.to_string(),
        size: entry.size,
        file_count: entry.file_count,
        dir_count: entry.dir_count,
        skipped_count: entry.skipped_count,
        calculated_at: get_current_timestamp_ms(),
        identity,
    };

    with_saved_sizes(|sizes| {
        if is_viewed {
            sizes.insert(saved);
        } else {
            sizes.insert_unviewed(saved);
        }
    });
    HAS_UNSAVED_CHANGES.store(true, Ordering::SeqCst);
}

pub(super) fn find(path: &str) -> Option<SavedDirSize> {
    let path = normalize_path(path);
    let saved = with_saved_sizes(|sizes| sizes.sizes.get(&path).cloned())?;

    (FolderIdentity::read(&path)? == saved.identity).then_some(saved)
}

pub(super) fn rename(old_path: &str, new_path: &str, case_insensitive: bool) {
    with_saved_sizes(|sizes| sizes.rename(old_path, new_path, case_insensitive));
    HAS_UNSAVED_CHANGES.store(true, Ordering::SeqCst);
}

pub(super) fn clear() {
    with_saved_sizes(|sizes| sizes.sizes.clear());
    HAS_UNSAVED_CHANGES.store(true, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved_size(path: &str, size: u64) -> SavedDirSize {
        SavedDirSize {
            path: path.to_string(),
            size,
            file_count: 1,
            dir_count: 0,
            skipped_count: 0,
            calculated_at: get_current_timestamp_ms(),
            identity: FolderIdentity {
                volume: 7,
                created_time: 500,
            },
        }
    }

    #[test]
    fn sizes_survive_a_restart_without_replacing_newer_ones() {
        let mut before = SavedSizes::new();
        before.insert(saved_size("C:/first", 1));
        before.insert(saved_size("C:/second", 2));

        let mut after = SavedSizes::new();
        after.insert(saved_size("C:/first", 10));
        after.add_from_bytes(&before.to_bytes().unwrap()).unwrap();

        assert_eq!(after.sizes.peek("C:/first").unwrap().size, 10);
        assert_eq!(
            after.sizes.peek("C:/second"),
            before.sizes.peek("C:/second")
        );
    }

    #[test]
    fn sizes_that_were_not_measured_for_months_are_left_out() {
        let recent = saved_size("C:/recent", 1);
        let old = SavedDirSize {
            calculated_at: recent.calculated_at - MAX_SAVED_SIZE_AGE_MS - 1000,
            ..saved_size("C:/old", 1)
        };
        let mut before = SavedSizes::new();
        before.insert(recent);
        before.insert(old);

        let mut after = SavedSizes::new();
        after.add_from_bytes(&before.to_bytes().unwrap()).unwrap();

        assert!(after.sizes.contains("C:/recent"));
        assert!(!after.sizes.contains("C:/old"));
    }

    #[test]
    fn damaged_and_unknown_files_are_ignored() {
        let temp_dir = tempfile::tempdir().unwrap();
        let path = temp_dir.path().join(SAVED_SIZES_FILE_NAME);
        let mut valid = SavedSizes::new();
        valid.insert(saved_size("C:/first", 1));
        let valid_bytes = valid.to_bytes().unwrap();
        let newer_version = String::from_utf8(valid_bytes.clone())
            .unwrap()
            .replace("\"version\":1", "\"version\":2");

        for (bytes, expected_count) in [
            (&valid_bytes[..valid_bytes.len() / 2], 0),
            (newer_version.as_bytes(), 0),
            (valid_bytes.as_slice(), 1),
        ] {
            fs::write(&path, bytes).unwrap();
            let mut loaded = SavedSizes::new();
            load(&path, &mut loaded);
            assert_eq!(loaded.sizes.len(), expected_count);
        }
    }

    #[test]
    fn folders_nobody_opened_do_not_push_out_the_others() {
        let mut sizes = SavedSizes::new();
        sizes.insert(saved_size("C:/viewed", 1));
        for index in 1..MAX_SAVED_SIZES.get() {
            sizes.insert_unviewed(saved_size(&format!("C:/child-{index}"), 1));
        }

        sizes.insert_unviewed(saved_size("C:/one-too-many", 1));
        assert!(!sizes.sizes.contains("C:/one-too-many"));

        sizes.insert(saved_size("C:/also-viewed", 1));
        assert!(sizes.sizes.contains("C:/viewed"));
        assert_eq!(sizes.sizes.len(), MAX_SAVED_SIZES.get());
    }

    #[test]
    fn size_of_another_folder_with_the_same_path_is_not_used() {
        let temp_dir = tempfile::tempdir().unwrap();
        let path = normalize_path(&temp_dir.path().to_string_lossy());
        let identity = FolderIdentity::read(&path).unwrap();
        let folder = SavedDirSize {
            identity,
            ..saved_size(&path, 5)
        };

        with_saved_sizes(|sizes| sizes.insert(folder.clone()));
        assert_eq!(find(&path), Some(folder.clone()));

        let other_volume = FolderIdentity {
            volume: identity.volume.wrapping_add(1),
            ..identity
        };
        with_saved_sizes(|sizes| {
            sizes.insert(SavedDirSize {
                identity: other_volume,
                ..folder
            })
        });
        assert_eq!(find(&path), None);
    }
}
