// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use crate::utils::{path_entry_exists, remove_dir_or_file};
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex};

// More threads barely help on an SSD and slow down a hard drive.
const DELETE_THREADS: usize = 4;

static DELETE_POOL: LazyLock<rayon::ThreadPool> = LazyLock::new(|| {
    rayon::ThreadPoolBuilder::new()
        .num_threads(DELETE_THREADS)
        .thread_name(|index| format!("delete-{index}"))
        .build()
        .expect("delete thread pool")
});

#[derive(Default)]
struct DeletePlan {
    files: Vec<PathBuf>,
    folders: Vec<PathBuf>,
}

/// Links are listed as files and never entered, so what they point to is left alone.
/// A folder always comes before the folders inside it.
fn list_items(root: &Path, cancel: &AtomicBool, plan: &mut DeletePlan) {
    let is_folder =
        |path: &Path| std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_dir());

    if !is_folder(root) {
        plan.files.push(root.to_path_buf());
        return;
    }

    let mut pending = vec![root.to_path_buf()];

    while let Some(folder) = pending.pop() {
        if cancel.load(Ordering::Relaxed) {
            return;
        }

        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            if entry.file_type().is_ok_and(|file_type| file_type.is_dir()) {
                pending.push(entry.path());
            } else {
                plan.files.push(entry.path());
            }
        }

        plan.folders.push(folder);
    }
}

/// Returns a result for each path, in order. Items that are left after a cancel are not errors:
/// their result is `Ok(false)`.
pub fn delete_permanently(
    paths: &[&Path],
    cancel: &AtomicBool,
    on_progress: &(dyn Fn(u64, u64, &Path) + Sync),
) -> Vec<Result<bool, String>> {
    let mut plan = DeletePlan::default();

    for path in paths {
        list_items(path, cancel, &mut plan);
    }

    let total = (plan.files.len() + plan.folders.len()) as u64;
    let processed = AtomicU64::new(0);
    let failures: Mutex<Vec<(PathBuf, String)>> = Mutex::new(Vec::new());

    DELETE_POOL.install(|| {
        plan.files.par_iter().for_each(|file| {
            if cancel.load(Ordering::Relaxed) {
                return;
            }

            if let Err(error) = remove_dir_or_file(file) {
                if let Ok(mut failures) = failures.lock() {
                    failures.push((file.clone(), error));
                }
            }

            on_progress(processed.fetch_add(1, Ordering::Relaxed) + 1, total, file);
        });
    });

    for folder in plan.folders.iter().rev() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }

        let _ = std::fs::remove_dir(folder);
        on_progress(processed.fetch_add(1, Ordering::Relaxed) + 1, total, folder);
    }

    let failures = failures.into_inner().unwrap_or_default();

    paths
        .iter()
        .map(|path| {
            if !path_entry_exists(path) {
                return Ok(true);
            }

            if cancel.load(Ordering::Relaxed) {
                return Ok(false);
            }

            let Err(error) = remove_dir_or_file(path) else {
                return Ok(true);
            };

            Err(failures
                .iter()
                .find(|(failed_path, _)| failed_path.starts_with(path))
                .map(|(failed_path, reason)| format!("{}: {reason}", failed_path.display()))
                .unwrap_or(error))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn delete(paths: &[&Path], cancel: &AtomicBool) -> Vec<Result<bool, String>> {
        delete_permanently(paths, cancel, &|_, _, _| {})
    }

    #[cfg(windows)]
    fn link_folder(target: &Path, link: &Path) {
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
    fn link_folder(target: &Path, link: &Path) {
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
        let read_only = tree.join("a/read-only.txt");
        fs::write(&read_only, b"data").unwrap();
        let mut permissions = fs::metadata(&read_only).unwrap().permissions();
        permissions.set_readonly(true);
        fs::set_permissions(&read_only, permissions).unwrap();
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

    #[cfg(windows)]
    #[test]
    fn a_file_in_use_is_named_and_the_other_items_are_deleted() {
        use std::os::windows::fs::OpenOptionsExt;

        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("folder");
        let other = temp.path().join("other.txt");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("locked.txt"), b"data").unwrap();
        fs::write(&other, b"data").unwrap();
        let _lock = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(folder.join("locked.txt"))
            .unwrap();

        let results = delete(&[&folder, &other], &AtomicBool::new(false));

        assert!(results[0].as_ref().unwrap_err().contains("locked.txt"));
        assert_eq!(results[1], Ok(true));
        assert!(folder.join("locked.txt").exists());
    }
}
