// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Works on several items of one transfer at the same time. Most of the time of a small file goes
//! into opening and creating it, and drives without moving parts do that for many files at once.

use super::tracker::TransferTracker;
use crate::disk_space::is_spinning_disk;
use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};
use std::path::Path;
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

const WORKERS: usize = 8;
/// Folders inside folders are copied on the stack of a worker.
const WORKER_STACK_BYTES: usize = 16 * 1024 * 1024;
/// One file of this size already keeps a drive busy.
const LARGE_FILE_BYTES: u64 = 16 * 1024 * 1024;

/// Belongs to one transfer, so a slow one never holds up another.
#[derive(Default)]
pub(super) struct Workers {
    /// `None` when the items have to go one by one.
    pool: OnceLock<Option<ThreadPool>>,
    large_file_turn: Mutex<()>,
}

impl Workers {
    fn pool(&self, source: &Path, dest: &Path) -> Option<&ThreadPool> {
        self.pool
            .get_or_init(|| {
                // The administrator helper holds the folders it works in, one item at a time.
                #[cfg(windows)]
                if crate::guarded_path::is_active() {
                    return None;
                }

                // The drive that runs the tests should not decide what they cover.
                if !cfg!(test) && (is_spinning_disk(source) || is_spinning_disk(dest)) {
                    return None;
                }

                ThreadPoolBuilder::new()
                    .num_threads(WORKERS)
                    .stack_size(WORKER_STACK_BYTES)
                    .thread_name(|index| format!("transfer-{index}"))
                    .build()
                    .ok()
            })
            .as_ref()
    }

    /// Large files wait for each other, small ones don't.
    pub(super) fn wait_for_turn(&self, size: u64) -> Option<MutexGuard<'_, ()>> {
        (size >= LARGE_FILE_BYTES).then(|| {
            self.large_file_turn
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        })
    }
}

/// Runs `work` for every item and returns the results in the order of the items. `source` and
/// `dest` are existing folders on the drives of the transfer.
pub(super) fn for_each_item<Item: Sync, Output: Send>(
    tracker: &TransferTracker,
    source: &Path,
    dest: &Path,
    items: &[Item],
    work: impl Fn(&Item) -> Output + Send + Sync,
) -> Vec<Output> {
    let pool = (items.len() > 1)
        .then(|| tracker.workers.pool(source, dest))
        .flatten();

    match pool {
        Some(pool) => pool.install(|| items.par_iter().with_max_len(1).map(work).collect()),
        None => items.iter().map(work).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::super::{copy_items_impl, move_items_impl, MoveReport};
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;

    fn write_tree(root: &Path) {
        for folder in 0..12 {
            let folder = root.join(format!("folder {folder}")).join("inner");
            fs::create_dir_all(&folder).unwrap();
            for file in 0..12 {
                fs::write(folder.join(format!("{file}.txt")), file.to_string()).unwrap();
            }
        }
    }

    fn read_tree(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
        walkdir::WalkDir::new(root)
            .into_iter()
            .map(Result::unwrap)
            .filter(|entry| entry.file_type().is_file())
            .map(|entry| {
                let relative_path = entry.path().strip_prefix(root).unwrap().to_owned();
                (relative_path, fs::read(entry.path()).unwrap())
            })
            .collect()
    }

    fn path_text(path: &Path) -> String {
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn folders_keep_their_dates_when_their_items_are_copied_together() {
        let temp = tempfile::tempdir().unwrap();
        let (source, dest) = (temp.path().join("source"), temp.path().join("dest"));
        write_tree(&source);
        fs::create_dir(&dest).unwrap();
        let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
        let folders = ["folder 3/inner", "folder 3", ""];
        for folder in folders {
            super::super::tests::set_folder_modified(&source.join(folder), old);
        }

        let (result, _) = copy_items_impl(
            vec![path_text(&source)],
            path_text(&dest),
            None,
            None,
            &TransferTracker::default(),
        );

        assert!(result.success, "{:?}", result.error);
        let copy = dest.join("source");
        assert_eq!(read_tree(&copy), read_tree(&source));
        for folder in folders {
            let metadata = fs::metadata(copy.join(folder)).unwrap();
            assert_eq!(metadata.modified().unwrap(), old);
        }
    }

    #[test]
    fn renamed_items_never_take_the_name_of_a_new_one() {
        for is_move in [false, true] {
            let temp = tempfile::tempdir().unwrap();
            let (source, dest) = (temp.path().join("source"), temp.path().join("dest"));
            let dest_folder = dest.join("source");
            fs::create_dir(&source).unwrap();
            fs::create_dir_all(&dest_folder).unwrap();
            fs::write(dest_folder.join("a.txt"), "old").unwrap();
            let renamed = super::super::get_unique_destination_path(&dest_folder, "a.txt");
            let renamed = renamed.file_name().unwrap();
            fs::write(source.join("a.txt"), "conflict").unwrap();
            fs::write(source.join(renamed), "new").unwrap();

            let sources = vec![path_text(&source)];
            let tracker = TransferTracker::default();
            let (result, _) = if is_move {
                move_items_impl(
                    sources,
                    path_text(&dest),
                    None,
                    Some(Vec::new()),
                    &mut MoveReport::default(),
                    &tracker,
                )
            } else {
                copy_items_impl(sources, path_text(&dest), None, Some(Vec::new()), &tracker)
            };

            assert!(result.success, "{:?}", result.error);
            assert_eq!(fs::read(dest_folder.join("a.txt")).unwrap(), b"old");
            assert_eq!(fs::read(dest_folder.join(renamed)).unwrap(), b"new");
            let contents = read_tree(&dest_folder).into_values().collect::<Vec<_>>();
            assert_eq!(contents.len(), 3);
            assert!(contents.contains(&b"conflict".to_vec()));
        }
    }

    #[test]
    fn a_selection_with_equal_names_keeps_every_file() {
        let temp = tempfile::tempdir().unwrap();
        let dest = temp.path().join("dest");
        fs::create_dir(&dest).unwrap();
        let sources = (0..20)
            .map(|index| {
                let folder = temp.path().join(index.to_string());
                fs::create_dir(&folder).unwrap();
                let file = folder.join(if index % 2 == 0 {
                    "same.txt"
                } else {
                    "Same.txt"
                });
                fs::write(&file, index.to_string()).unwrap();
                path_text(&file)
            })
            .collect::<Vec<_>>();

        let tracker = TransferTracker::default();
        let (result, _) = copy_items_impl(sources, path_text(&dest), None, None, &tracker);

        assert!(result.success, "{:?}", result.error);
        let mut contents = read_tree(&dest).into_values().collect::<Vec<_>>();
        contents.sort();
        let mut expected = (0..20)
            .map(|index| index.to_string().into_bytes())
            .collect::<Vec<_>>();
        expected.sort();
        assert_eq!(contents, expected);
    }
}
