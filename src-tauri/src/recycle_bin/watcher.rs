// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::platform;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

const QUIET_PERIOD: Duration = Duration::from_millis(200);
const MAX_DELAY: Duration = Duration::from_secs(1);
const FOLDER_CHECK_INTERVAL: Duration = Duration::from_secs(2);

enum Signal {
    Changed,
    Stop,
}

/// Reports changes of the bin until it is dropped.
pub struct RecycleBinWatcher {
    signals: Sender<Signal>,
}

impl RecycleBinWatcher {
    pub(super) fn start(on_change: impl Fn() + Send + 'static) -> Result<Self, String> {
        Self::start_with(platform::folders, platform::can_keep_open, on_change)
    }

    fn start_with(
        find_folders: impl Fn() -> Vec<PathBuf> + Send + 'static,
        can_keep_open: impl Fn(&Path) -> bool + Send + 'static,
        on_change: impl Fn() + Send + 'static,
    ) -> Result<Self, String> {
        let (signals, received_signals) = std::sync::mpsc::channel();
        let event_signals = signals.clone();
        let watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            let is_change = event.is_ok_and(|event| !matches!(event.kind, EventKind::Access(_)));

            if is_change {
                let _ = event_signals.send(Signal::Changed);
            }
        })
        .map_err(|error| error.to_string())?;
        let mut folders = BinFolders {
            watcher,
            can_keep_open,
            tracking_by_folder: HashMap::new(),
        };
        folders.update(find_folders());

        std::thread::spawn(move || {
            report_changes(&received_signals, folders, find_folders, on_change);
        });
        Ok(Self { signals })
    }
}

impl Drop for RecycleBinWatcher {
    fn drop(&mut self) {
        let _ = self.signals.send(Signal::Stop);
    }
}

enum Tracking {
    Events,
    /// Compared at every check. A folder is tracked this way if events are not available for it.
    Fingerprint(u64),
}

struct BinFolders<CanKeepOpen> {
    watcher: RecommendedWatcher,
    can_keep_open: CanKeepOpen,
    tracking_by_folder: HashMap<PathBuf, Tracking>,
}

impl<CanKeepOpen: Fn(&Path) -> bool> BinFolders<CanKeepOpen> {
    /// Drives come and go, and a drive gets its bin folder only with the first deleted item.
    /// Returns whether the content of the bin may have changed.
    fn update(&mut self, current_folders: Vec<PathBuf>) -> bool {
        let current_folders: HashSet<PathBuf> = current_folders.into_iter().collect();
        let mut has_changed = false;

        self.tracking_by_folder.retain(|folder, tracking| {
            let is_kept = current_folders.contains(folder);

            if !is_kept {
                has_changed = true;

                if matches!(tracking, Tracking::Events) {
                    let _ = self.watcher.unwatch(folder);
                }
            }

            is_kept
        });

        for folder in current_folders {
            match self.tracking_by_folder.get_mut(&folder) {
                Some(Tracking::Events) => {}
                Some(Tracking::Fingerprint(known_fingerprint)) => {
                    let current_fingerprint = fingerprint(&folder);
                    has_changed |= *known_fingerprint != current_fingerprint;
                    *known_fingerprint = current_fingerprint;
                }
                None => {
                    has_changed = true;
                    let tracking = self.track(&folder);
                    self.tracking_by_folder.insert(folder, tracking);
                }
            }
        }

        has_changed
    }

    fn track(&mut self, folder: &Path) -> Tracking {
        if (self.can_keep_open)(folder) {
            match self.watcher.watch(folder, RecursiveMode::NonRecursive) {
                Ok(()) => return Tracking::Events,
                Err(error) => log::warn!("Failed to watch {}: {error}", folder.display()),
            }
        }

        Tracking::Fingerprint(fingerprint(folder))
    }
}

/// Some file systems, such as exFAT, don't update the time of a folder when its content changes,
/// so the names are compared instead.
fn fingerprint(folder: &Path) -> u64 {
    std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            let mut hasher = DefaultHasher::new();
            entry.file_name().hash(&mut hasher);
            hasher.finish()
        })
        .fold(0, u64::wrapping_add)
}

fn report_changes<CanKeepOpen: Fn(&Path) -> bool>(
    signals: &Receiver<Signal>,
    mut folders: BinFolders<CanKeepOpen>,
    find_folders: impl Fn() -> Vec<PathBuf>,
    on_change: impl Fn(),
) {
    let mut last_check = Instant::now();

    loop {
        if last_check.elapsed() >= FOLDER_CHECK_INTERVAL {
            if folders.update(find_folders()) {
                on_change();
            }

            last_check = Instant::now();
        }

        let time_to_check = FOLDER_CHECK_INTERVAL.saturating_sub(last_check.elapsed());

        match signals.recv_timeout(time_to_check) {
            Ok(Signal::Changed) => {
                if !wait_for_last_change(signals) {
                    return;
                }

                on_change();
            }
            Err(RecvTimeoutError::Timeout) => {}
            Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Deleting many items sends an event for each of them, so events are reported in groups.
/// Returns `false` when the watcher was stopped.
fn wait_for_last_change(signals: &Receiver<Signal>) -> bool {
    let first_change = Instant::now();

    while first_change.elapsed() < MAX_DELAY {
        match signals.recv_timeout(QUIET_PERIOD) {
            Ok(Signal::Changed) => {}
            Err(RecvTimeoutError::Timeout) => break,
            Ok(Signal::Stop) | Err(RecvTimeoutError::Disconnected) => return false,
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_that_appears_later_is_tracked_with_and_without_events() {
        for can_keep_open in [true, false] {
            let temp = tempfile::tempdir().unwrap();
            let folder = temp.path().join("bin");
            let found_folder = folder.clone();
            let (change_sender, changes) = std::sync::mpsc::channel();
            let wait_for_change = || changes.recv_timeout(Duration::from_secs(20)).unwrap();
            let _watcher = RecycleBinWatcher::start_with(
                move || {
                    Some(found_folder.clone())
                        .filter(|path| path.is_dir())
                        .into_iter()
                        .collect()
                },
                move |_| can_keep_open,
                move || {
                    let _ = change_sender.send(());
                },
            )
            .unwrap();

            std::fs::create_dir(&folder).unwrap();
            wait_for_change();
            std::fs::write(folder.join("item"), b"data").unwrap();
            wait_for_change();
            std::fs::remove_dir_all(&folder).unwrap();
            wait_for_change();
        }
    }
}
