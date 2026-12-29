// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::journal::{now_ms, Beat, Journal, Record};
use super::pace::{PauseGate, TransferControl, SPEED_LIMITER};
use super::parallel::Workers;
use super::resume::Resume;
use super::transfer::{EntryType, Stamp};
use super::CANCELLED_MESSAGE;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

/// The most failures that are kept with their reason. The rest are only counted.
const MAX_LISTED_FAILURES: usize = 2000;
/// After a drive was gone, it is not looked for again for this long.
const LOST_DRIVE_CHECK_MS: u64 = 5000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TransferError {
    Cancelled,
    AccessDenied(String),
    DiskFull(String),
    /// Something else is at the path that should get a new item.
    NameTaken(String),
    /// The item was left alone, because something would be lost otherwise.
    Kept(FailureKind),
    Failed(String),
}

/// The failures that the window explains in its own words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FailureKind {
    Changed,
    Missing,
    PlaceTaken,
    NoRecycleBin,
    NameTaken,
    Replaced,
    SwapFailed,
    ThroughLink,
}

impl FailureKind {
    fn message(self) -> &'static str {
        match self {
            Self::Changed => "It changed after the operation, so it was kept",
            Self::Missing => "It is no longer there",
            Self::PlaceTaken => "There is another item in its original place",
            Self::NoRecycleBin => {
                "There is no recycle bin for it and the original is gone, so it was kept"
            }
            Self::NameTaken => "Another item already has this name",
            Self::Replaced => "Another item has taken its place since the names were chosen",
            Self::SwapFailed => {
                "It trades names with an item that could not be renamed, so it was left alone"
            }
            Self::ThroughLink => {
                "The path leads through a link, so it was not changed as administrator"
            }
        }
    }
}

impl TransferError {
    pub(super) fn from_io(path: &Path, error: &std::io::Error) -> Self {
        let has_code = error.raw_os_error().is_some();
        let message = if has_code {
            format!("{}: {error}", path.display())
        } else {
            error.to_string()
        };

        match error.kind() {
            std::io::ErrorKind::PermissionDenied => Self::AccessDenied(message),
            std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded => {
                Self::DiskFull(message)
            }
            std::io::ErrorKind::AlreadyExists => Self::NameTaken(message),
            _ if has_code => Self::Failed(message),
            _ => message.into(),
        }
    }

    pub(super) fn with_context(self, context: &str) -> Self {
        let message = format!("{context}. {self}");

        match self {
            Self::Cancelled => self,
            Self::AccessDenied(_) => Self::AccessDenied(message),
            Self::DiskFull(_) => Self::DiskFull(message),
            Self::NameTaken(_) | Self::Kept(_) | Self::Failed(_) => Self::Failed(message),
        }
    }

    fn message(&self) -> &str {
        match self {
            Self::Cancelled => CANCELLED_MESSAGE,
            Self::Kept(kind) => kind.message(),
            Self::AccessDenied(message)
            | Self::DiskFull(message)
            | Self::NameTaken(message)
            | Self::Failed(message) => message,
        }
    }
}

impl fmt::Display for TransferError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl From<String> for TransferError {
    fn from(message: String) -> Self {
        if message == CANCELLED_MESSAGE {
            Self::Cancelled
        } else {
            Self::Failed(message)
        }
    }
}

impl From<&str> for TransferError {
    fn from(message: &str) -> Self {
        message.to_owned().into()
    }
}

/// Keeps the reason, so `from_io` gives the same error back.
impl From<TransferError> for std::io::Error {
    fn from(error: TransferError) -> Self {
        let kind = match error {
            TransferError::AccessDenied(_) => std::io::ErrorKind::PermissionDenied,
            TransferError::DiskFull(_) => std::io::ErrorKind::StorageFull,
            TransferError::NameTaken(_) => std::io::ErrorKind::AlreadyExists,
            _ => std::io::ErrorKind::Other,
        };
        Self::new(kind, error.to_string())
    }
}

impl From<TransferError> for String {
    fn from(error: TransferError) -> Self {
        error.to_string()
    }
}

#[derive(Debug, Clone)]
pub(crate) struct FailedEntry {
    pub source: PathBuf,
    pub target: Option<PathBuf>,
    /// The version of the item at the target that the user agreed to replace.
    pub replaced_version: Option<String>,
    /// Set when a move copied the item and only its source is left to remove.
    pub copied: Option<CopyVersions>,
    pub error: TransferError,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CopyVersions {
    pub source: String,
    pub target: String,
}

/// A copied folder that a move left in place because something in it could not be removed.
#[derive(Debug, Clone)]
pub(crate) struct KeptFolder {
    pub source: PathBuf,
    pub target: PathBuf,
    pub versions: CopyVersions,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ItemFailure {
    pub path: String,
    pub reason: String,
    pub kind: Option<FailureKind>,
}

fn without_path<'message>(message: &'message str, path: &Path) -> Option<&'message str> {
    message
        .strip_prefix(&path.display().to_string())?
        .strip_prefix(": ")
}

impl ItemFailure {
    pub fn new(path: &Path, message: &str) -> Self {
        Self {
            path: crate::utils::normalize_path(&path.to_string_lossy()),
            reason: without_path(message, path).unwrap_or(message).to_owned(),
            kind: None,
        }
    }

    pub fn message(&self) -> String {
        if self.path.is_empty() {
            self.reason.clone()
        } else {
            format!("{}: {}", self.path, self.reason)
        }
    }

    /// Names the item by the path the user knows, when it is kept somewhere else.
    pub fn shown_at(mut self, stored_root: &Path, visible_root: &Path) -> Self {
        if let Ok(relative_path) = Path::new(&self.path).strip_prefix(stored_root) {
            let visible_path = if relative_path.as_os_str().is_empty() {
                visible_root.to_owned()
            } else {
                visible_root.join(relative_path)
            };
            self.path = crate::utils::normalize_path(&visible_path.to_string_lossy());
        }
        self
    }
}

impl From<&FailedEntry> for ItemFailure {
    fn from(failed: &FailedEntry) -> Self {
        let message = failed.error.message();
        let target = failed.target.as_deref();
        let reason = target.and_then(|target| without_path(message, target));

        Self {
            kind: match failed.error {
                TransferError::Kept(kind) => Some(kind),
                _ => None,
            },
            ..Self::new(&failed.source, reason.unwrap_or(message))
        }
    }
}

#[derive(Default)]
struct FailureList {
    entries: Vec<FailedEntry>,
    total: u32,
    last_message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TransferTotals {
    pub bytes: u64,
    pub items: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct NotEnoughSpace {
    pub required_bytes: u64,
    pub available_bytes: u64,
}

/// Identifies the contents of a folder tree no matter in which order its entries were added, so
/// several threads can add the files they copied.
#[derive(Default)]
pub(crate) struct TreeDigest {
    low: AtomicU64,
    high: AtomicU64,
    count: AtomicU64,
    is_incomplete: AtomicBool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TreeSummary {
    low: u64,
    high: u64,
    pub count: u64,
}

impl TreeDigest {
    pub(super) fn add(&self, relative_path: &Path, stamp: &Stamp) {
        let mut hasher = Sha256::new();
        hasher.update(relative_path.as_os_str().as_encoded_bytes());
        hasher.update([0]);
        hasher.update(stamp.token());
        let hash = hasher.finalize();
        let part = |start: usize| u64::from_le_bytes(std::array::from_fn(|at| hash[start + at]));
        self.low.fetch_add(part(0), Ordering::Relaxed);
        self.high.fetch_add(part(8), Ordering::Relaxed);
        self.count.fetch_add(1, Ordering::Relaxed);
    }

    /// `None` when some entry could not be added.
    pub(super) fn summary(&self) -> Option<TreeSummary> {
        (!self.is_incomplete.load(Ordering::Relaxed)).then(|| TreeSummary {
            low: self.low.load(Ordering::Relaxed),
            high: self.high.load(Ordering::Relaxed),
            count: self.count.load(Ordering::Relaxed),
        })
    }
}

/// A file or folder that did not exist before the transfer, with everything copied into it.
pub(crate) struct NewItem {
    pub source: PathBuf,
    pub path: PathBuf,
    digest: TreeDigest,
}

impl NewItem {
    pub(super) fn new(source: &Path, path: &Path) -> Self {
        Self {
            source: source.to_owned(),
            path: path.to_owned(),
            digest: TreeDigest::default(),
        }
    }

    /// Notes an entry right after it was written, so a later change to it can be noticed.
    pub(super) fn add_written(&self, path: &Path, stamp: Option<&Stamp>) {
        let relative_path = path.strip_prefix(&self.path).unwrap_or(path);

        match stamp {
            Some(stamp) => self.digest.add(relative_path, stamp),
            None => self.digest.is_incomplete.store(true, Ordering::Relaxed),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct CreatedItem {
    /// The original, when the item is a copy.
    pub source: Option<PathBuf>,
    pub path: PathBuf,
    pub contents: TreeSummary,
}

#[cfg(test)]
type ItemHook = Box<dyn Fn(&Path, bool) + Send + Sync>;

/// The shared state of one copy or move. Everything takes `&self`, so any number of threads can
/// copy with the same tracker.
#[derive(Default)]
pub(crate) struct TransferTracker {
    cancel: Arc<AtomicBool>,
    pause: Arc<PauseGate>,
    is_stopped: AtomicBool,
    /// When a drive was last found missing, or zero.
    drive_lost_at: AtomicU64,
    not_enough_space: OnceLock<NotEnoughSpace>,
    copied_bytes: AtomicU64,
    finished_items: AtomicU64,
    /// The part of both that was there before, which says nothing about the speed.
    resumed_bytes: AtomicU64,
    resumed_items: AtomicU64,
    totals: OnceLock<TransferTotals>,
    is_removing_sources: AtomicBool,
    has_replaced_items: AtomicBool,
    current_item: Mutex<String>,
    failures: Mutex<FailureList>,
    kept_folders: Mutex<Vec<KeptFolder>>,
    created_items: Mutex<Vec<CreatedItem>>,
    pub(super) workers: Workers,
    pub(super) journal: Option<Journal>,
    pub(super) resume: Option<Resume>,
    #[cfg(test)]
    pub(super) on_item: Option<ItemHook>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl TransferTracker {
    pub(crate) fn new(control: impl Into<TransferControl>) -> Self {
        let control = control.into();
        Self {
            cancel: control.cancel,
            pause: control.pause,
            ..Self::default()
        }
    }

    /// Writes down what the transfer does, and goes on where an earlier run stopped.
    pub(crate) fn with_journal(mut self, journal: Option<Journal>, resume: Option<Resume>) -> Self {
        self.has_replaced_items = resume
            .as_ref()
            .is_some_and(Resume::has_replaced_items)
            .into();
        self.journal = journal;
        self.resume = resume;
        if let Some(journal) = &self.journal {
            journal.begin_run();
        }
        self
    }

    /// Ends the work with the journal. It is only kept when the transfer can go on later.
    pub(crate) fn close_journal(self, is_kept: bool) {
        if let Some(resume) = self.resume.filter(|_| !is_kept) {
            resume.remove_stages();
        }
        if let Some(journal) = self.journal.filter(|_| !is_kept) {
            journal.delete();
        }
    }

    pub(super) fn beat(&self) {
        if let Some(journal) = &self.journal {
            let totals = self.totals();
            journal.beat(Beat {
                at: now_ms(),
                bytes: self.copied_bytes(),
                items: self.finished_items(),
                total_bytes: totals.map(|totals| totals.bytes),
                total_items: totals.map(|totals| totals.items),
            });
        }
    }

    pub(crate) fn is_paused(&self) -> bool {
        self.pause.is_paused() && !self.is_cancelled()
    }

    /// Only called between items, never while an item is half way to its place.
    pub(super) fn wait_while_paused(&self) {
        self.pause.wait_while_paused(|| self.is_cancelled());
    }

    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed) || self.is_stopped.load(Ordering::Relaxed)
    }

    /// False when the transfer stopped by itself, because of a full disk for example.
    pub(crate) fn is_cancelled_by_user(&self) -> bool {
        self.cancel.load(Ordering::Relaxed) && !self.is_stopped.load(Ordering::Relaxed)
    }

    pub(super) fn check_cancel(&self) -> Result<(), TransferError> {
        if self.is_cancelled() {
            Err(TransferError::Cancelled)
        } else {
            Ok(())
        }
    }

    /// Ends the transfer like a cancel does, but the job reports the lack of space instead.
    pub(crate) fn stop_without_space(&self, reason: NotEnoughSpace) {
        let _ = self.not_enough_space.set(reason);
        self.is_stopped.store(true, Ordering::Relaxed);
    }

    pub(crate) fn not_enough_space(&self) -> Option<NotEnoughSpace> {
        self.not_enough_space.get().copied()
    }

    pub(crate) fn set_totals(&self, totals: TransferTotals) {
        let _ = self.totals.set(totals);
    }

    pub(crate) fn totals(&self) -> Option<TransferTotals> {
        self.totals.get().copied()
    }

    pub(crate) fn copied_bytes(&self) -> u64 {
        self.copied_bytes.load(Ordering::Relaxed)
    }

    pub(crate) fn finished_items(&self) -> u64 {
        self.finished_items.load(Ordering::Relaxed)
    }

    /// What this run did itself.
    pub(super) fn new_bytes(&self) -> u64 {
        self.copied_bytes()
            .saturating_sub(self.resumed_bytes.load(Ordering::Relaxed))
    }

    pub(super) fn new_items(&self) -> u64 {
        self.finished_items()
            .saturating_sub(self.resumed_items.load(Ordering::Relaxed))
    }

    pub(super) fn finish_resumed_item(&self) {
        self.resumed_items.fetch_add(1, Ordering::Relaxed);
        self.finish_item();
    }

    pub(crate) fn is_removing_sources(&self) -> bool {
        self.is_removing_sources.load(Ordering::Relaxed)
    }

    pub(super) fn set_removing_sources(&self, is_removing: bool) {
        self.is_removing_sources
            .store(is_removing, Ordering::Relaxed);
    }

    pub(super) fn note_replaced_item(&self) {
        self.has_replaced_items.store(true, Ordering::Relaxed);
    }

    pub(crate) fn has_replaced_items(&self) -> bool {
        self.has_replaced_items.load(Ordering::Relaxed)
    }

    pub(crate) fn current_item(&self) -> String {
        lock(&self.current_item).clone()
    }

    pub(super) fn set_current_item(&self, path: &Path) {
        let name = path.file_name().unwrap_or(path.as_os_str());
        let mut current_item = lock(&self.current_item);
        current_item.clear();
        current_item.push_str(&name.to_string_lossy());
    }

    pub(super) fn start_file(&self, source: &Path, size: u64) -> FileProgress<'_> {
        self.set_current_item(source);
        FileProgress {
            tracker: self,
            size,
            copied: AtomicU64::new(0),
            paced: AtomicU64::new(0),
            resumed: AtomicU64::new(0),
            is_finished: false,
        }
    }

    /// Counts an item that is done without copying bytes: a link, an empty folder or a rename.
    pub(super) fn finish_item(&self) {
        self.finished_items.fetch_add(1, Ordering::Relaxed);
    }

    /// A drive that drops out for a moment is back before the transfer ends, so this is checked
    /// when a file fails.
    fn look_for_lost_drive(&self) {
        let Some(journal) = &self.journal else {
            return;
        };
        let now = now_ms();
        let lost_at = self.drive_lost_at.load(Ordering::Relaxed);
        if now.saturating_sub(lost_at) >= LOST_DRIVE_CHECK_MS && journal.is_drive_gone() {
            self.drive_lost_at.store(now, Ordering::Relaxed);
            journal.write(&Record::LostDrive { at: now });
        }
    }

    pub(crate) fn has_lost_drive(&self) -> bool {
        self.drive_lost_at.load(Ordering::Relaxed) > 0
    }

    /// A full disk fails every file that is left, so it ends the transfer.
    pub(super) fn record_failure(&self, failed: FailedEntry) {
        if failed.error == TransferError::Cancelled {
            return;
        }

        // Files that were copied at the same time run into the same full disk.
        if matches!(failed.error, TransferError::DiskFull(_))
            && self.is_stopped.swap(true, Ordering::Relaxed)
        {
            return;
        }

        self.look_for_lost_drive();

        let mut failures = lock(&self.failures);
        failures.total += 1;
        failures.last_message = Some(failed.error.to_string());

        if failures.entries.len() < MAX_LISTED_FAILURES {
            failures.entries.push(failed);
        }
    }

    pub(super) fn fail(
        &self,
        source: &Path,
        target: Option<&Path>,
        error: impl Into<TransferError>,
    ) {
        self.record_failure(FailedEntry {
            source: source.to_owned(),
            target: target.map(Path::to_owned),
            replaced_version: None,
            copied: None,
            error: error.into(),
        });
    }

    pub(crate) fn failed_count(&self) -> u32 {
        lock(&self.failures).total
    }

    pub(super) fn last_failure_message(&self) -> Option<String> {
        lock(&self.failures).last_message.clone()
    }

    pub(crate) fn failed_entries(&self) -> Vec<FailedEntry> {
        lock(&self.failures).entries.clone()
    }

    pub(super) fn note_kept_folder(&self, folder: KeptFolder) {
        lock(&self.kept_folders).push(folder);
    }

    pub(super) fn kept_folders(&self) -> Vec<KeptFolder> {
        lock(&self.kept_folders).clone()
    }

    pub(super) fn add_created(&self, item: &NewItem) {
        if let Some(contents) = item.digest.summary().filter(|contents| contents.count > 0) {
            lock(&self.created_items).push(CreatedItem {
                source: Some(item.source.clone()),
                path: item.path.clone(),
                contents,
            });
        }
    }

    pub(crate) fn take_created_items(&self) -> Vec<CreatedItem> {
        std::mem::take(&mut lock(&self.created_items))
    }

    #[cfg(test)]
    pub(super) fn notify_item(&self, path: &Path, is_removed: bool) {
        if let Some(on_item) = &self.on_item {
            on_item(path, is_removed);
        }
    }

    #[cfg(not(test))]
    pub(super) fn notify_item(&self, _path: &Path, _is_removed: bool) {}
}

/// The bytes of one file. They are taken back if the file is not finished.
pub(crate) struct FileProgress<'tracker> {
    tracker: &'tracker TransferTracker,
    size: u64,
    copied: AtomicU64,
    /// The bytes the speed limit already knows about.
    paced: AtomicU64,
    /// The bytes that were there before.
    resumed: AtomicU64,
    is_finished: bool,
}

impl FileProgress<'_> {
    pub(super) fn is_cancelled(&self) -> bool {
        self.tracker.is_cancelled()
    }

    pub(super) fn set_copied(&self, copied: u64) {
        let copied = copied.min(self.size);
        let previous = self.copied.swap(copied, Ordering::Relaxed);

        if copied >= previous {
            self.tracker
                .copied_bytes
                .fetch_add(copied - previous, Ordering::Relaxed);
        } else {
            self.tracker
                .copied_bytes
                .fetch_sub(previous - copied, Ordering::Relaxed);
        }
    }

    /// Reports the bytes and holds the thread back while the transfer is paused or too fast.
    pub(super) fn advance_to(&self, copied: u64) {
        self.set_copied(copied);
        let paced = self.paced.fetch_max(copied, Ordering::Relaxed);
        SPEED_LIMITER.take(copied.saturating_sub(paced), || {
            self.tracker.is_cancelled() || self.tracker.is_paused()
        });
        self.tracker.wait_while_paused();
    }

    /// Counts bytes that did not have to be copied again.
    pub(super) fn confirm_to(&self, size: u64) {
        let added = size.saturating_sub(self.resumed.fetch_max(size, Ordering::Relaxed));
        self.tracker
            .resumed_bytes
            .fetch_add(added, Ordering::Relaxed);
        self.paced.fetch_max(size, Ordering::Relaxed);
        self.set_copied(size);
    }

    pub(super) fn finish_resumed(mut self) {
        self.confirm_to(self.size);
        self.is_finished = true;
        self.tracker.finish_resumed_item();
    }

    pub(super) fn finish(mut self) {
        self.advance_to(self.size);
        self.is_finished = true;
        self.tracker.finish_item();
    }
}

impl Drop for FileProgress<'_> {
    fn drop(&mut self) {
        if !self.is_finished {
            self.set_copied(0);
            self.tracker
                .resumed_bytes
                .fetch_sub(self.resumed.load(Ordering::Relaxed), Ordering::Relaxed);
        }
    }
}

/// Reads the tree the way `NewItem` recorded it.
pub(crate) fn read_tree_summary(
    root: &Path,
    check: &dyn Fn() -> Result<(), TransferError>,
) -> Result<TreeSummary, TransferError> {
    let digest = TreeDigest::default();
    let mut pending = vec![root.to_owned()];

    while let Some(path) = pending.pop() {
        check()?;
        let stamp = Stamp::read(&path)?;
        digest.add(path.strip_prefix(root).unwrap_or(&path), &stamp);

        if stamp.kind == EntryType::Dir {
            let entries =
                std::fs::read_dir(&path).map_err(|error| TransferError::from_io(&path, &error))?;

            for entry in entries {
                pending.push(
                    entry
                        .map_err(|error| TransferError::from_io(&path, &error))?
                        .path(),
                );
            }
        }
    }

    digest
        .summary()
        .ok_or_else(|| TransferError::from("The tree could not be read"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unfinished_file_gives_its_bytes_back() {
        let tracker = TransferTracker::default();
        let finished = tracker.start_file(Path::new("a"), 10);
        finished.set_copied(4);
        finished.finish();
        let failed = tracker.start_file(Path::new("b"), 100);
        failed.set_copied(60);
        assert_eq!(tracker.copied_bytes(), 70);
        drop(failed);
        assert_eq!(tracker.copied_bytes(), 10);
        assert_eq!(tracker.finished_items(), 1);
    }

    #[test]
    fn a_paused_file_goes_on_where_it_was() {
        let control = TransferControl::default();
        let tracker = TransferTracker::new(control.clone());
        let file = tracker.start_file(Path::new("a"), 10);
        control.pause.set_paused(true);

        std::thread::scope(|scope| {
            let copying = scope.spawn(|| file.advance_to(4));
            std::thread::sleep(std::time::Duration::from_millis(50));
            assert!(!copying.is_finished());
            assert_eq!(tracker.copied_bytes(), 4);
            control.pause.set_paused(false);
        });
        file.finish();

        assert_eq!(tracker.copied_bytes(), 10);
    }

    #[test]
    fn many_threads_share_one_tracker() {
        let tracker = TransferTracker::default();

        std::thread::scope(|scope| {
            for thread in 0..8 {
                let tracker = &tracker;
                scope.spawn(move || {
                    for file in 0..500 {
                        let name = format!("{thread}-{file}");
                        let progress = tracker.start_file(Path::new(&name), 3);

                        if file % 2 == 0 {
                            progress.finish();
                        } else {
                            tracker.fail(Path::new(&name), None, "no");
                        }
                    }
                });
            }
        });

        assert_eq!(tracker.copied_bytes(), 8 * 250 * 3);
        assert_eq!(tracker.finished_items(), 8 * 250);
        assert_eq!(tracker.failed_count(), 8 * 250);
    }

    #[test]
    fn a_reason_does_not_repeat_the_path() {
        let path = Path::new("folder").join("file.txt");
        let failure = ItemFailure::new(&path, &format!("{}: in use", path.display()));
        assert_eq!(failure.reason, "in use");

        let target = Path::new("backup").join("file.txt");
        let failure = ItemFailure::from(&FailedEntry {
            source: path,
            error: TransferError::Failed(format!("{}: disk is full", target.display())),
            target: Some(target),
            replaced_version: None,
            copied: None,
        });
        assert_eq!(failure.path, "folder/file.txt");
        assert_eq!(failure.reason, "disk is full");
    }
}
