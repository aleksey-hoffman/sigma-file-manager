// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use crate::file_operations::ItemFailure;
use crate::open_folder::{remove_item, OpenFolder};
use crate::utils::{path_is_gone, remove_dir_or_file};
use rayon::prelude::*;
use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

// More threads barely help on an SSD and slow down a hard drive.
const DELETE_THREADS: usize = 4;
const DELETE_THREAD_STACK_BYTES: usize = 16 * 1024 * 1024;

static DELETE_POOL: LazyLock<rayon::ThreadPool> = LazyLock::new(|| {
    rayon::ThreadPoolBuilder::new()
        .num_threads(DELETE_THREADS)
        .thread_name(|index| format!("delete-{index}"))
        .stack_size(DELETE_THREAD_STACK_BYTES)
        .build()
        .expect("delete thread pool")
});

struct PlannedFolder {
    path: PathBuf,
    files: Vec<OsString>,
    subfolders: Vec<usize>,
}

impl PlannedFolder {
    fn name(&self) -> &OsStr {
        self.path.file_name().unwrap_or(self.path.as_os_str())
    }
}

enum PlannedRoot {
    File,
    Folder(usize),
}

struct DeleteRun<'run> {
    cancel: &'run AtomicBool,
    on_progress: &'run (dyn Fn(u64, u64, &Path) + Sync),
    folders: Vec<PlannedFolder>,
    total: u64,
    processed: AtomicU64,
    failures: Mutex<Vec<(PathBuf, String)>>,
}

impl DeleteRun<'_> {
    fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    fn add_folder(&mut self, path: PathBuf) -> usize {
        self.total += 1;
        self.folders.push(PlannedFolder {
            path,
            files: Vec::new(),
            subfolders: Vec::new(),
        });
        self.folders.len() - 1
    }

    /// Links are listed as files and never entered, so what they point to is left alone.
    fn plan_root(&mut self, root: &Path) -> PlannedRoot {
        if !std::fs::symlink_metadata(root).is_ok_and(|metadata| metadata.is_dir()) {
            self.total += 1;
            return PlannedRoot::File;
        }

        let root_index = self.add_folder(root.to_path_buf());
        let mut next_index = root_index;

        while next_index < self.folders.len() && !self.is_cancelled() {
            let entries = std::fs::read_dir(&self.folders[next_index].path);

            for entry in entries.into_iter().flatten().flatten() {
                if entry.file_type().is_ok_and(|file_type| file_type.is_dir()) {
                    let subfolder_index = self.add_folder(entry.path());
                    self.folders[next_index].subfolders.push(subfolder_index);
                } else {
                    self.total += 1;
                    self.folders[next_index].files.push(entry.file_name());
                }
            }

            next_index += 1;
        }

        PlannedRoot::Folder(root_index)
    }

    fn finish_item(&self, path: &Path, result: std::io::Result<()>) {
        if let Err(error) = result {
            if let Ok(mut failures) = self.failures.lock() {
                failures.push((path.to_path_buf(), error.to_string()));
            }
        }

        let processed = self.processed.fetch_add(1, Ordering::Relaxed) + 1;
        (self.on_progress)(processed, self.total, path);
    }

    fn delete_contents(&self, folder: &OpenFolder, planned: &PlannedFolder) {
        planned.files.par_iter().for_each(|name| {
            if !self.is_cancelled() {
                self.finish_item(&planned.path.join(name), folder.remove(name, false));
            }
        });

        planned.subfolders.par_iter().for_each(|index| {
            let subfolder = &self.folders[*index];

            self.delete_folder(
                subfolder,
                || folder.open_folder(subfolder.name()),
                || folder.remove(subfolder.name(), true),
            );
        });
    }

    fn delete_folder(
        &self,
        planned: &PlannedFolder,
        open: impl Fn() -> std::io::Result<OpenFolder>,
        remove: impl Fn() -> std::io::Result<()>,
    ) {
        if self.is_cancelled() {
            return;
        }

        let opened = open().map(|folder| self.delete_contents(&folder, planned));

        if !self.is_cancelled() {
            self.finish_item(&planned.path, opened.and_then(|()| remove()));
        }
    }

    fn delete_root(&self, path: &Path, root: &PlannedRoot) {
        match root {
            PlannedRoot::Folder(index) => self.delete_folder(
                &self.folders[*index],
                || OpenFolder::open(path),
                || remove_item(path, true),
            ),
            PlannedRoot::File if !self.is_cancelled() => {
                self.finish_item(path, remove_item(path, false));
            }
            PlannedRoot::File => {}
        }
    }
}

/// A folder can't be deleted while something in it is left, so only what was left there is named.
fn failures_under(path: &Path, failures: &[(PathBuf, String)]) -> Vec<ItemFailure> {
    let failures_here: Vec<_> = failures
        .iter()
        .filter(|(failed_path, _)| failed_path.starts_with(path))
        .collect();
    let folders_with_failures: HashSet<&Path> = failures_here
        .iter()
        .flat_map(|(failed_path, _)| failed_path.ancestors().skip(1))
        .collect();

    failures_here
        .into_iter()
        .filter(|(failed_path, _)| !folders_with_failures.contains(failed_path.as_path()))
        .map(|(failed_path, reason)| ItemFailure::new(failed_path, reason))
        .collect()
}

/// Returns a result for each path, in order. Items that are left after a cancel are not errors:
/// their result is `Ok(false)`.
pub fn delete_permanently(
    paths: &[&Path],
    cancel: &AtomicBool,
    on_progress: &(dyn Fn(u64, u64, &Path) + Sync),
) -> Vec<Result<bool, Vec<ItemFailure>>> {
    let mut run = DeleteRun {
        cancel,
        on_progress,
        folders: Vec::new(),
        total: 0,
        processed: AtomicU64::new(0),
        failures: Mutex::new(Vec::new()),
    };
    let roots: Vec<PlannedRoot> = paths.iter().map(|path| run.plan_root(path)).collect();

    DELETE_POOL.install(|| {
        paths
            .par_iter()
            .zip(&roots)
            .for_each(|(path, root)| run.delete_root(path, root));
    });

    let failures = run.failures.into_inner().unwrap_or_default();

    paths
        .iter()
        .map(|path| {
            if path_is_gone(path) {
                return Ok(true);
            }

            if cancel.load(Ordering::Relaxed) {
                return Ok(false);
            }

            let Err(error) = remove_dir_or_file(path) else {
                return Ok(true);
            };

            let failures_here = failures_under(path, &failures);
            Err(if failures_here.is_empty() {
                vec![ItemFailure::new(path, &error)]
            } else {
                failures_here
            })
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::utils::path_entry_exists;
    use std::fs;

    fn delete(paths: &[&Path], cancel: &AtomicBool) -> Vec<Result<bool, Vec<ItemFailure>>> {
        delete_permanently(paths, cancel, &|_, _, _| {})
    }

    #[cfg(windows)]
    pub(crate) fn link_folder(target: &Path, link: &Path) {
        let status = std::process::Command::new("cmd")
            .args(["/c", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .stdout(std::process::Stdio::null())
            .status()
            .unwrap();
        assert!(status.success());
    }

    #[cfg(unix)]
    pub(crate) fn link_folder(target: &Path, link: &Path) {
        std::os::unix::fs::symlink(target, link).unwrap();
    }

    #[test]
    fn deletes_a_tree_and_keeps_what_its_links_point_to() {
        let temp = tempfile::tempdir().unwrap();
        let kept = temp.path().join("kept");
        let tree = temp.path().join("tree");
        fs::create_dir_all(&kept).unwrap();
        fs::write(kept.join("important.txt"), b"keep").unwrap();
        fs::create_dir_all(tree.join("a/b/empty")).unwrap();
        fs::write(tree.join("a/b/file.txt"), b"data").unwrap();
        link_folder(&kept, &tree.join("a").join("link"));
        let selected_link = temp.path().join("selected-link");
        link_folder(&kept, &selected_link);

        let results = delete(&[&tree, &selected_link], &AtomicBool::new(false));

        assert_eq!(results, vec![Ok(true), Ok(true)]);
        assert!(!path_entry_exists(&tree));
        assert!(!path_entry_exists(&selected_link));
        assert_eq!(fs::read(kept.join("important.txt")).unwrap(), b"keep");
    }

    #[test]
    fn cancel_stops_inside_a_folder() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("folder");
        fs::create_dir(&folder).unwrap();
        for index in 0..500 {
            fs::write(folder.join(format!("{index}.txt")), b"data").unwrap();
        }
        let cancel = AtomicBool::new(false);

        let results = delete_permanently(&[&folder], &cancel, &|_, _, _| {
            cancel.store(true, Ordering::Relaxed);
        });

        assert_eq!(results, vec![Ok(false)]);
        assert!(fs::read_dir(&folder).unwrap().count() >= 500 - DELETE_THREADS);
    }

    #[test]
    fn deletes_read_only_files() {
        let temp = tempfile::tempdir().unwrap();
        let tree = temp.path().join("tree");
        let nested_file = tree.join("nested.txt");
        let selected_file = temp.path().join("selected.txt");
        fs::create_dir(&tree).unwrap();

        for file in [&nested_file, &selected_file] {
            fs::write(file, b"delete").unwrap();
            let mut permissions = fs::metadata(file).unwrap().permissions();
            permissions.set_readonly(true);
            fs::set_permissions(file, permissions).unwrap();
        }

        let results = delete(&[&tree, &selected_file], &AtomicBool::new(false));

        assert_eq!(results, vec![Ok(true), Ok(true)]);
        assert!(!path_entry_exists(&tree));
        assert!(!path_entry_exists(&selected_file));
    }

    #[test]
    fn a_path_that_cannot_be_reached_is_not_reported_as_deleted() {
        let temp = tempfile::tempdir().unwrap();
        let unreachable = temp.path().join("disconnected-drive").join("photos");

        let results = delete(&[&unreachable], &AtomicBool::new(false));

        assert!(results[0].is_err());
    }

    #[cfg(windows)]
    #[test]
    fn a_file_in_use_is_named_and_the_other_items_are_deleted() {
        use std::os::windows::fs::OpenOptionsExt;

        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("folder");
        let other = temp.path().join("other.txt");
        let locked_files = [folder.join("locked.txt"), folder.join("nested/locked.txt")];
        fs::create_dir_all(folder.join("nested")).unwrap();
        fs::write(&other, b"data").unwrap();
        let _locks = locked_files.each_ref().map(|file| {
            fs::write(file, b"data").unwrap();
            fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(file)
                .unwrap()
        });

        let results = delete(&[&folder, &other], &AtomicBool::new(false));

        let mut failed_paths: Vec<_> = results[0]
            .as_ref()
            .unwrap_err()
            .iter()
            .map(|failure| PathBuf::from(&failure.path))
            .collect();
        failed_paths.sort();
        assert_eq!(failed_paths, locked_files);
        assert_eq!(results[1], Ok(true));
        assert!(locked_files.iter().all(|file| file.exists()));
    }
}
