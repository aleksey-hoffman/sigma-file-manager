// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! NTFS copies the size and times of a file to its folder only for the name the file was opened
//! by, and only when it is closed. A listing is therefore outdated for the other names of a
//! hard-linked file and for a file that is being written. The view checks the files that are on
//! screen, and the next listings open the files that turned out to be outdated.

use crate::utils::{metadata_times_unix_ms, normalize_path};
use lru::LruCache;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const MAX_OUTDATED_FILES: NonZeroUsize = NonZeroUsize::new(1000).unwrap();

static OUTDATED_FILES: Lazy<Mutex<LruCache<PathBuf, ()>>> =
    Lazy::new(|| Mutex::new(LruCache::new(MAX_OUTDATED_FILES)));

#[derive(Debug, Deserialize)]
pub struct ListedFile {
    path: String,
    size: u64,
    modified_time: u64,
}

#[derive(Debug, Serialize)]
pub struct ListedFileDetails {
    path: String,
    size: u64,
    modified_time: u64,
    accessed_time: u64,
    created_time: u64,
}

pub(super) struct OutdatedListedFiles(HashSet<PathBuf>);

impl OutdatedListedFiles {
    pub(super) fn snapshot() -> Self {
        let paths = OUTDATED_FILES
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .iter()
            .map(|(path, ())| path.clone())
            .collect();

        Self(paths)
    }

    pub(super) fn contains(&self, path: &Path) -> bool {
        !self.0.is_empty() && self.0.contains(path)
    }
}

pub(super) fn get_outdated_file_details(files: Vec<ListedFile>) -> Vec<ListedFileDetails> {
    files
        .into_iter()
        .filter_map(|file| {
            let metadata = fs::symlink_metadata(&file.path).ok()?;
            let (modified_time, accessed_time, created_time) = metadata_times_unix_ms(&metadata);

            if !metadata.is_file()
                || (metadata.len() == file.size && modified_time == file.modified_time)
            {
                return None;
            }

            OUTDATED_FILES
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .put(PathBuf::from(&file.path), ());

            Some(ListedFileDetails {
                path: normalize_path(&file.path),
                size: metadata.len(),
                modified_time,
                accessed_time,
                created_time,
            })
        })
        .collect()
}

#[cfg(all(test, windows))]
mod tests {
    use super::super::read::read_dir;
    use super::*;
    use std::io::Write;

    #[test]
    fn a_file_changed_through_another_hard_link_is_corrected_in_the_next_listing() {
        let temp_dir = tempfile::tempdir().unwrap();
        let folder = temp_dir.path().join("listed");
        fs::create_dir(&folder).unwrap();
        let listed_path = folder.join("listed.txt");
        let other_path = temp_dir.path().join("other.txt");
        fs::write(&listed_path, b"old").unwrap();
        fs::hard_link(&listed_path, &other_path).unwrap();
        fs::OpenOptions::new()
            .append(true)
            .open(&other_path)
            .unwrap()
            .write_all(b" and new")
            .unwrap();

        let list = || {
            read_dir(folder.to_string_lossy().into_owned(), None)
                .unwrap()
                .entries
                .remove(0)
        };
        let listed = list();
        let listed_file = ListedFile {
            path: listed.path.clone(),
            size: 3,
            modified_time: listed.modified_time,
        };

        assert_eq!(get_outdated_file_details(vec![listed_file])[0].size, 11);
        assert_eq!(list().size, 11);
    }
}
