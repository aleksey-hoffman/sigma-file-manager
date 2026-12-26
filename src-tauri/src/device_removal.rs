// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Lets go of the folders of a drive when Windows is about to eject it, and takes them back if the
//! drive stays.

#[cfg(windows)]
#[path = "device_removal/windows.rs"]
mod platform;

use crate::utils::normalize_path;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Programs that eject a drive try several times. Opening the folders again between two attempts
/// would make the next one fail.
const RESUME_DELAY: Duration = Duration::from_secs(3);
/// After a program has locked a drive, Windows may never tell how it ended.
const SILENT_REMOVAL_LIMIT: Duration = Duration::from_secs(30);

static VOLUMES: Mutex<Option<HashMap<String, Arc<Volume>>>> = Mutex::new(None);
static NEXT_HOLDER_ID: AtomicU64 = AtomicU64::new(1);
static RELEASED_VOLUME_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Something that keeps a folder open. Both calls can come more than once in a row.
pub trait FolderHolder: Send + Sync {
    /// The folder must be closed when this returns.
    fn release(&self);
    /// The drive stayed, or it is gone. A holder that needs the drive again after it came back
    /// has to subscribe again.
    fn resume(&self);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RemovalEvent {
    Requested,
    Failed,
    Removed,
}

struct Volume {
    root: String,
    /// Held while holders are called, so a holder never sees an old event after a newer one.
    transition: Mutex<()>,
    state: Mutex<VolumeState>,
}

#[derive(Default)]
struct VolumeState {
    holders: Vec<(u64, Arc<dyn FolderHolder>)>,
    /// Set while the folders are released.
    resume_at: Option<Instant>,
    #[cfg(windows)]
    registration: Option<platform::Registration>,
}

impl VolumeState {
    /// A released volume stays known, so that nothing opens it again too early.
    fn is_unused(&self) -> bool {
        self.holders.is_empty() && self.resume_at.is_none()
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Volume {
    fn new(root: String) -> Arc<Self> {
        Arc::new(Self {
            root,
            transition: Mutex::new(()),
            state: Mutex::new(VolumeState::default()),
        })
    }

    fn holders(&self) -> Vec<Arc<dyn FolderHolder>> {
        lock(&self.state)
            .holders
            .iter()
            .map(|(_, holder)| Arc::clone(holder))
            .collect()
    }

    fn is_released(&self) -> bool {
        lock(&self.state).resume_at.is_some()
    }

    fn handle_event(self: &Arc<Self>, event: RemovalEvent) {
        match event {
            RemovalEvent::Requested => self.release(SILENT_REMOVAL_LIMIT),
            RemovalEvent::Failed => {
                if let Some(resume_at) = &mut lock(&self.state).resume_at {
                    *resume_at = Instant::now() + RESUME_DELAY;
                }
            }
            RemovalEvent::Removed => {
                // The notifications belong to the device that is gone. If the drive comes back,
                // the holders subscribe to the new device.
                forget_volume(self, |_| true);
                self.release(Duration::ZERO);
            }
        }
    }

    fn release(self: &Arc<Self>, resume_after: Duration) {
        let _transition = lock(&self.transition);
        let was_released = lock(&self.state)
            .resume_at
            .replace(Instant::now() + resume_after)
            .is_some();

        if !was_released {
            RELEASED_VOLUME_COUNT.fetch_add(1, Ordering::SeqCst);
            let volume = Arc::clone(self);
            std::thread::spawn(move || volume.resume_when_due());
        }

        for holder in self.holders() {
            holder.release();
        }
    }

    fn resume_when_due(self: &Arc<Self>) {
        loop {
            {
                let _transition = lock(&self.transition);
                let is_due = lock(&self.state)
                    .resume_at
                    .is_none_or(|resume_at| resume_at <= Instant::now());

                if is_due {
                    lock(&self.state).resume_at = None;
                    RELEASED_VOLUME_COUNT.fetch_sub(1, Ordering::SeqCst);

                    for holder in self.holders() {
                        holder.resume();
                    }

                    break;
                }
            }

            std::thread::sleep(Duration::from_millis(100));
        }

        forget_volume(self, VolumeState::is_unused);
    }
}

/// Later subscribers of the same drive get a new registration.
fn forget_volume(volume: &Arc<Volume>, can_forget: fn(&VolumeState) -> bool) {
    let mut volumes = lock(&VOLUMES);

    if !can_forget(&lock(&volume.state)) {
        return;
    }

    #[cfg(windows)]
    lock(&volume.state).registration.take();

    if let Some(volumes) = volumes.as_mut() {
        if volumes
            .get(&volume.root)
            .is_some_and(|known_volume| Arc::ptr_eq(known_volume, volume))
        {
            volumes.remove(&volume.root);
        }
    }
}

pub struct RemovalSubscription {
    volume: Arc<Volume>,
    holder_id: u64,
}

impl Drop for RemovalSubscription {
    fn drop(&mut self) {
        lock(&self.volume.state)
            .holders
            .retain(|(holder_id, _)| *holder_id != self.holder_id);
        forget_volume(&self.volume, VolumeState::is_unused);
    }
}

impl RemovalSubscription {
    fn new(volume: Arc<Volume>, holder: Arc<dyn FolderHolder>) -> Self {
        let holder_id = NEXT_HOLDER_ID.fetch_add(1, Ordering::Relaxed);
        lock(&volume.state).holders.push((holder_id, holder));
        Self { volume, holder_id }
    }

    fn release_if_being_removed(self) -> Self {
        let transition = lock(&self.volume.transition);

        if self.volume.is_released() {
            let state = lock(&self.volume.state);
            let holder = state
                .holders
                .iter()
                .find(|(holder_id, _)| *holder_id == self.holder_id)
                .map(|(_, holder)| Arc::clone(holder));
            drop(state);

            if let Some(holder) = holder {
                holder.release();
            }
        }

        drop(transition);
        self
    }
}

/// Returns `None` if the drive of the folder can't be ejected. Must not be called with a lock that
/// the holder takes.
#[cfg(windows)]
pub fn subscribe(folder: &Path, holder: Arc<dyn FolderHolder>) -> Option<RemovalSubscription> {
    let root_path = platform::removable_volume_root(folder)?;
    let root = normalize_path(&root_path.to_string_lossy()).to_lowercase();
    let subscription = {
        let mut volumes = lock(&VOLUMES);
        let volumes = volumes.get_or_insert_with(HashMap::new);

        let volume = if let Some(volume) = volumes.get(&root) {
            Arc::clone(volume)
        } else {
            let volume = Volume::new(root.clone());
            let registration = platform::Registration::new(&root_path, Arc::downgrade(&volume))
                .map_err(|error| {
                    log::warn!(
                        "Ejecting {} can fail while it is open: {error}",
                        root_path.display()
                    );
                })
                .ok()?;
            lock(&volume.state).registration = Some(registration);
            volumes.insert(root, Arc::clone(&volume));
            volume
        };

        // Still under the lock, so the volume can't be forgotten as unused in between.
        RemovalSubscription::new(volume, holder)
    };

    Some(subscription.release_if_being_removed())
}

#[cfg(not(windows))]
pub fn subscribe(_folder: &Path, _holder: Arc<dyn FolderHolder>) -> Option<RemovalSubscription> {
    None
}

/// Whether the drive of the path is being ejected. Scans stop there, because they open folders.
pub fn is_being_removed(path: &Path) -> bool {
    if RELEASED_VOLUME_COUNT.load(Ordering::Relaxed) == 0 {
        return false;
    }

    let path = normalize_path(&path.to_string_lossy()).to_lowercase();

    lock(&VOLUMES).as_ref().is_some_and(|volumes| {
        volumes
            .iter()
            .any(|(root, volume)| is_in_volume(&path, root) && volume.is_released())
    })
}

fn is_in_volume(path: &str, root: &str) -> bool {
    path.strip_prefix(root.trim_end_matches('/'))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// For scans, which check `is_being_removed` while they run.
pub struct Scan;

impl FolderHolder for Scan {
    fn release(&self) {}
    fn resume(&self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Folder {
        calls: Mutex<Vec<&'static str>>,
    }

    impl FolderHolder for Folder {
        fn release(&self) {
            lock(&self.calls).push("release");
        }

        fn resume(&self) {
            lock(&self.calls).push("resume");
        }
    }

    fn subscribe_to(volume: &Arc<Volume>, folder: Arc<Folder>) -> RemovalSubscription {
        RemovalSubscription::new(Arc::clone(volume), folder).release_if_being_removed()
    }

    fn wait_for_resume(folder: &Folder) {
        let start = Instant::now();
        while lock(&folder.calls).last() != Some(&"resume") {
            assert!(start.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn a_folder_opened_during_the_removal_is_released_and_taken_back_later() {
        let volume = Volume::new("test-late:/".to_string());
        let early = Arc::new(Folder::default());
        let _early_subscription = subscribe_to(&volume, early.clone());

        volume.handle_event(RemovalEvent::Requested);
        let late = Arc::new(Folder::default());
        let _late_subscription = subscribe_to(&volume, late.clone());
        assert_eq!(*lock(&early.calls), ["release"]);
        assert_eq!(*lock(&late.calls), ["release"]);

        volume.handle_event(RemovalEvent::Failed);
        assert_eq!(*lock(&late.calls), ["release"], "resumed between attempts");
        wait_for_resume(&early);
        wait_for_resume(&late);
        assert_eq!(*lock(&early.calls), ["release", "resume"]);
    }

    #[test]
    fn a_drive_that_is_pulled_out_without_a_request_is_released() {
        let volume = Volume::new("test-pulled:/".to_string());
        let folder = Arc::new(Folder::default());
        let _subscription = subscribe_to(&volume, folder.clone());

        volume.handle_event(RemovalEvent::Removed);
        wait_for_resume(&folder);

        assert_eq!(*lock(&folder.calls), ["release", "resume"]);
    }

    #[test]
    fn only_paths_on_the_volume_belong_to_it() {
        assert!(is_in_volume("e:/photos", "e:/"));
        assert!(is_in_volume("e:/", "e:/"));
        assert!(is_in_volume("c:/mounts/usb/photos", "c:/mounts/usb/"));
        assert!(!is_in_volume("c:/mounts/usb2", "c:/mounts/usb/"));
        assert!(!is_in_volume("f:/photos", "e:/"));
    }
}
