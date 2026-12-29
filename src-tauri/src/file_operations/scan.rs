// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Counts what a transfer has to do, next to the transfer itself.

use super::tracker::{NotEnoughSpace, TransferTotals, TransferTracker};
use super::{path_resolution_key, ConflictResolution, PathResolution};
use crate::disk_space;
use crate::utils::path_entry_exists;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

pub(crate) struct TransferScan {
    sources: Vec<PathBuf>,
    destination: PathBuf,
    is_move: bool,
    /// The answer for a top-level name that is taken. `None` when the user chose per file.
    taken_name: Option<ConflictResolution>,
    skipped_paths: HashSet<String>,
    replaced_paths: Vec<PathBuf>,
    checks_space: bool,
}

#[derive(Default)]
struct ScanSums {
    total_bytes: u64,
    total_items: u64,
    required_bytes: u64,
}

impl TransferScan {
    pub(crate) fn new(
        source_paths: &[String],
        destination_path: &str,
        is_move: bool,
        conflict_resolution: Option<&str>,
        per_path_resolutions: Option<&[PathResolution]>,
        checks_space: bool,
    ) -> Self {
        let resolutions = per_path_resolutions.unwrap_or_default();
        let paths_with = |wanted: ConflictResolution| {
            resolutions
                .iter()
                .filter(move |entry| ConflictResolution::from_str(&entry.resolution) == wanted)
                .map(|entry| PathBuf::from(&entry.destination_path))
        };
        let default_resolution = if is_move {
            ConflictResolution::Skip
        } else {
            ConflictResolution::AutoRename
        };

        Self {
            sources: source_paths.iter().map(PathBuf::from).collect(),
            destination: PathBuf::from(destination_path),
            is_move,
            taken_name: per_path_resolutions.is_none().then(|| {
                conflict_resolution.map_or(default_resolution, ConflictResolution::from_str)
            }),
            skipped_paths: paths_with(ConflictResolution::Skip)
                .map(|path| path_resolution_key(&path))
                .collect(),
            replaced_paths: paths_with(ConflictResolution::Replace).collect(),
            checks_space,
        }
    }

    fn target_of(&self, source: &Path) -> Option<PathBuf> {
        super::transfer_name(source).map(|name| self.destination.join(name))
    }

    fn is_skipped(&self, target: Option<&Path>) -> bool {
        !self.skipped_paths.is_empty()
            && target.is_some_and(|path| self.skipped_paths.contains(&path_resolution_key(path)))
    }

    /// Sets the totals, or stops the transfer when the files can't fit. The space is only
    /// reported as missing when that is certain, so what a replaced file frees is subtracted.
    /// Before `wait_until` the transfer has not started, so the count goes on to show how much
    /// space is really needed.
    pub(crate) fn run(&self, tracker: &TransferTracker, is_over: &AtomicBool, wait_until: Instant) {
        let mut sums = ScanSums::default();
        let available_bytes = self
            .checks_space
            .then(|| disk_space::available_bytes(&self.destination))
            .flatten()
            .map(|available| available.saturating_add(self.freed_bytes(is_over)));
        let present_bytes = available_bytes.map_or(0, |_| tracker.present_bytes());
        let missing_space = |sums: &ScanSums| {
            let required_bytes = sums.required_bytes.saturating_sub(present_bytes);
            available_bytes
                .filter(|available| required_bytes > *available)
                .map(|available_bytes| NotEnoughSpace {
                    required_bytes,
                    available_bytes,
                })
        };
        let clones_files = disk_space::can_clone_files(&self.destination);

        for source in &self.sources {
            let target = self.target_of(source);

            if self.taken_name == Some(ConflictResolution::Skip)
                && !tracker.is_resumed()
                && target.as_deref().is_some_and(path_entry_exists)
            {
                continue;
            }

            let is_same_volume = source
                .parent()
                .is_some_and(|folder| disk_space::is_same_volume(folder, &self.destination));
            let is_rename = self.is_move && is_same_volume;

            if is_rename && self.taken_name.is_some() {
                sums.total_items += 1;
                continue;
            }

            let needs_space = !is_rename && !(is_same_volume && clones_files);
            let is_done = self.walk(
                source,
                target,
                &mut |bytes, sums: &mut ScanSums| {
                    sums.total_items += 1;

                    if !is_rename {
                        sums.total_bytes += bytes;
                    }
                    if needs_space {
                        sums.required_bytes += bytes;
                    }

                    tracker.wait_while_paused();
                    if is_over.load(Ordering::Relaxed) || tracker.is_cancelled() {
                        return false;
                    }
                    if let Some(missing) = missing_space(sums) {
                        if Instant::now() >= wait_until {
                            tracker.stop_without_space(missing);
                            return false;
                        }
                    }
                    true
                },
                &mut sums,
            );

            if !is_done {
                return;
            }
        }

        if let Some(missing) = missing_space(&sums) {
            tracker.stop_without_space(missing);
        }

        tracker.set_totals(TransferTotals {
            bytes: sums.total_bytes,
            items: sums.total_items,
        });
    }

    /// Counts the entries the copy counts: files, links and empty folders. Entries that can't be
    /// read are left to the copy, which reports them.
    fn walk(
        &self,
        source: &Path,
        target: Option<PathBuf>,
        add: &mut dyn FnMut(u64, &mut ScanSums) -> bool,
        sums: &mut ScanSums,
    ) -> bool {
        let Ok(metadata) = fs::symlink_metadata(source) else {
            return true;
        };

        if !metadata.is_dir() {
            return self.is_skipped(target.as_deref()) || add(entry_bytes(&metadata), sums);
        }

        let mut pending = vec![(source.to_owned(), target)];

        while let Some((folder, folder_target)) = pending.pop() {
            let mut is_empty = true;

            for entry in fs::read_dir(&folder).into_iter().flatten().flatten() {
                is_empty = false;
                let target = folder_target
                    .as_deref()
                    .filter(|_| !self.skipped_paths.is_empty())
                    .map(|folder| folder.join(entry.file_name()));
                let Ok(metadata) = entry.metadata() else {
                    continue;
                };

                if metadata.is_dir() {
                    pending.push((entry.path(), target));
                } else if !self.is_skipped(target.as_deref()) && !add(entry_bytes(&metadata), sums)
                {
                    return false;
                }
            }

            if is_empty && !add(0, sums) {
                return false;
            }
        }

        true
    }

    fn freed_bytes(&self, is_over: &AtomicBool) -> u64 {
        let replaced_targets = self
            .sources
            .iter()
            .filter(|_| self.taken_name == Some(ConflictResolution::Replace))
            .filter_map(|source| self.target_of(source));

        self.replaced_paths
            .iter()
            .cloned()
            .chain(replaced_targets)
            .flat_map(walkdir::WalkDir::new)
            .take_while(|_| !is_over.load(Ordering::Relaxed))
            .flatten()
            .filter_map(|entry| entry.metadata().ok())
            .map(|metadata| entry_bytes(&metadata))
            .sum()
    }
}

fn entry_bytes(metadata: &fs::Metadata) -> u64 {
    if metadata.is_file() {
        metadata.len()
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(scan: &TransferScan) -> TransferTracker {
        let tracker = TransferTracker::default();
        scan.run(&tracker, &AtomicBool::new(false), Instant::now());
        tracker
    }

    #[test]
    fn totals_match_what_the_copy_counts() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("project");
        let destination = temp.path().join("destination");
        fs::create_dir_all(source.join("nested/empty")).unwrap();
        fs::create_dir_all(destination.join("project")).unwrap();
        fs::write(source.join("skipped"), [0; 1000]).unwrap();
        fs::write(source.join("nested/copied"), [0; 30]).unwrap();
        fs::write(destination.join("project/skipped"), b"kept").unwrap();
        let sources = vec![source.to_string_lossy().into_owned()];
        let destination_path = destination.to_string_lossy().into_owned();
        let resolutions = || {
            vec![PathResolution {
                destination_path: destination
                    .join("project")
                    .join("skipped")
                    .to_string_lossy()
                    .into_owned(),
                resolution: "skip".to_string(),
                destination_version: None,
            }]
        };

        let tracker = scan(&TransferScan::new(
            &sources,
            &destination_path,
            false,
            None,
            Some(&resolutions()),
            true,
        ));
        super::super::copy_items_impl(
            sources,
            destination_path,
            None,
            Some(resolutions()),
            &tracker,
        );

        assert_eq!(
            tracker.totals(),
            Some(TransferTotals {
                bytes: 30,
                items: 2
            })
        );
        assert_eq!(tracker.copied_bytes(), 30);
        assert_eq!(tracker.finished_items(), 2);
    }

    #[test]
    fn a_move_inside_a_volume_needs_no_space_or_bytes() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("folder");
        let destination = temp.path().join("destination");
        fs::create_dir_all(&source).unwrap();
        fs::create_dir(&destination).unwrap();
        fs::write(source.join("file"), [0; 1000]).unwrap();

        let tracker = scan(&TransferScan::new(
            &[source.to_string_lossy().into_owned()],
            &destination.to_string_lossy(),
            true,
            None,
            None,
            true,
        ));

        assert_eq!(
            tracker.totals(),
            Some(TransferTotals { bytes: 0, items: 1 })
        );
    }

    /// A file that is larger than the disk, but takes no space itself.
    #[cfg(windows)]
    #[test]
    fn a_file_that_cannot_fit_stops_the_transfer() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("huge.bin");
        let destination = temp.path().join("destination");
        fs::create_dir(&destination).unwrap();
        let huge_file = fs::File::create(&source).unwrap();
        let is_sparse = std::process::Command::new("fsutil")
            .args(["sparse", "setflag"])
            .arg(&source)
            .output()
            .is_ok_and(|output| output.status.success());
        let available = disk_space::available_bytes(temp.path()).unwrap();
        let size = available + (8 << 30);
        if !is_sparse || disk_space::can_clone_files(&destination) {
            return;
        }
        if huge_file.set_len(size).is_err() {
            return;
        }
        let sources = [source.to_string_lossy().into_owned()];
        let destination_path = destination.to_string_lossy();

        let refused = scan(&TransferScan::new(
            &sources,
            &destination_path,
            false,
            None,
            None,
            true,
        ));
        assert_eq!(refused.not_enough_space().unwrap().required_bytes, size);
        assert!(refused.is_cancelled());
        assert!(!refused.is_cancelled_by_user());

        let unchecked = scan(&TransferScan::new(
            &sources,
            &destination_path,
            false,
            None,
            None,
            false,
        ));
        assert!(!unchecked.is_cancelled());
    }
}
