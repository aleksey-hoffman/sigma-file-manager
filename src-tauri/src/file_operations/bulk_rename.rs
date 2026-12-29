// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Renames many items as one operation.
//!
//! Every rename fails when the new name is taken, so nothing is ever replaced, not even by an item
//! that appears in the middle of the operation. An item that can't be renamed is reported and the
//! others go on.

use super::tracker::{FailureKind, ItemFailure, TransferError, TransferTotals, TransferTracker};
use super::transfer::Stamp;
use super::undo::UndoRecord;
use super::{
    read_directory_names, rename_exclusive, temporary_rename_candidate, validate_item_name,
    MovedPathPair,
};
use crate::utils::{normalize_path, path_entry_exists, unique_path_with_index};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const MAX_NAME_ATTEMPTS: u32 = 100;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameRequest {
    pub path: String,
    pub new_name: String,
    /// What the item was when the new name was chosen.
    pub version: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameOutcome {
    pub cancelled: bool,
    pub moved_paths: Vec<MovedPathPair>,
    pub failures: Vec<ItemFailure>,
    pub failed_count: u32,
    pub undo_id: Option<u32>,
}

/// What names a folder can have, and which of them are taken.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameFolder {
    path: String,
    /// Missing when the folder can't be read.
    names: Option<Vec<String>>,
    ignores_case: bool,
    has_windows_names: bool,
    max_name_bytes: Option<u64>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameTargets {
    folders: Vec<RenameFolder>,
    /// One for each path.
    items: Vec<RenameItem>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameItem {
    exists: bool,
    version: Option<String>,
}

#[derive(Debug, Clone, Copy, Default)]
struct VolumeNames {
    ignores_case: bool,
    has_windows_names: bool,
    max_bytes: Option<u64>,
}

#[cfg(target_os = "linux")]
fn volume_names(folder: &Path) -> VolumeNames {
    const FAT: u32 = 0x4d44;
    const EXFAT: u32 = 0x2011_bab0;
    const NTFS: u32 = 0x5346_544e;
    const NTFS3: u32 = 0x7366_746e;
    const SMB: [u32; 3] = [0x517b, 0xff53_4d42, 0xfe53_4d42];

    let mut stats = std::mem::MaybeUninit::<libc::statfs>::uninit();
    let is_read = super::cstring_path(folder)
        .is_ok_and(|path| unsafe { libc::statfs(path.as_ptr(), stats.as_mut_ptr()) } == 0);
    if !is_read {
        return VolumeNames::default();
    }

    let stats = unsafe { stats.assume_init() };
    let file_system = stats.f_type as u32;
    let ignores_case = matches!(file_system, FAT | EXFAT) || SMB.contains(&file_system);
    VolumeNames {
        ignores_case,
        has_windows_names: ignores_case || matches!(file_system, NTFS | NTFS3),
        max_bytes: Some(stats.f_namelen as u64).filter(|length| *length > 0),
    }
}

#[cfg(not(target_os = "linux"))]
fn volume_names(folder: &Path) -> VolumeNames {
    VolumeNames {
        ignores_case: super::volume_is_case_insensitive(folder),
        has_windows_names: cfg!(windows),
        max_bytes: None,
    }
}

fn folded(name: &OsStr) -> OsString {
    name.to_str()
        .map_or_else(|| name.to_owned(), |name| name.to_lowercase().into())
}

/// A single folder can tell upper and lower case apart on a drive that otherwise does not.
fn folder_ignores_case(volume: VolumeNames, names: &[OsString]) -> bool {
    let mut seen = HashSet::with_capacity(names.len());
    volume.ignores_case && names.iter().all(|name| seen.insert(folded(name)))
}

/// Everything the window needs to find conflicts while the names are being edited.
pub(crate) fn read_targets(paths: &[String]) -> RenameTargets {
    let mut seen = HashSet::new();
    let folders = paths
        .iter()
        .filter_map(|path| Path::new(path).parent())
        .filter(|folder| seen.insert(folder.to_path_buf()))
        .map(|folder| {
            let volume = volume_names(folder);
            let names = read_directory_names(folder).ok();
            RenameFolder {
                path: normalize_path(&folder.to_string_lossy()),
                ignores_case: names.as_ref().map_or(volume.ignores_case, |names| {
                    folder_ignores_case(volume, names)
                }),
                names: names.map(|names| {
                    names
                        .iter()
                        .map(|name| name.to_string_lossy().into_owned())
                        .collect()
                }),
                has_windows_names: volume.has_windows_names,
                max_name_bytes: volume.max_bytes,
            }
        })
        .collect();

    RenameTargets {
        folders,
        items: paths
            .iter()
            .map(|path| {
                let path = Path::new(path);
                RenameItem {
                    exists: path_entry_exists(path),
                    version: read_version(path),
                }
            })
            .collect(),
    }
}

fn read_version(path: &Path) -> Option<String> {
    Stamp::read(path).ok().map(|stamp| stamp.item_token())
}

/// The name as the drive has it, which can differ by case from the one in the path.
#[cfg(windows)]
fn stored_name(path: &Path) -> Option<OsString> {
    use std::os::windows::ffi::OsStringExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{FindClose, FindFirstFileW, WIN32_FIND_DATAW};

    let path = crate::utils::windows_api_path(path);
    let mut data = WIN32_FIND_DATAW::default();
    unsafe {
        let search = FindFirstFileW(PCWSTR(path.as_ptr()), &mut data).ok()?;
        let _ = FindClose(search);
    }
    let length = data.cFileName.iter().position(|unit| *unit == 0)?;
    Some(OsString::from_wide(&data.cFileName[..length]))
}

/// Both paths are in the same folder.
#[derive(Debug, Clone)]
struct RenameStep {
    from: PathBuf,
    to: PathBuf,
    /// The item as it was at `from`.
    version: Option<String>,
}

/// When a folder and an item in it are both renamed, one of them has to go first, and the paths of
/// the steps depend on which one it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FolderOrder {
    DeepestFirst,
    ShallowestFirst,
}

#[derive(Debug, Clone)]
pub(crate) struct RenameBatch {
    steps: Vec<RenameStep>,
    order: FolderOrder,
}

#[derive(Default)]
struct BatchLog {
    /// `version` is the item as it is at `to`.
    done: Vec<RenameStep>,
    /// Not started because of a cancel.
    remaining: Vec<RenameStep>,
    /// Where the items are that did not get the name `to`.
    kept_at: HashMap<PathBuf, PathBuf>,
}

struct FolderRename<'batch> {
    tracker: &'batch TransferTracker,
    folder: &'batch Path,
    ignores_case: bool,
    is_undo: bool,
}

impl FolderRename<'_> {
    fn key(&self, path: &Path) -> OsString {
        let name = path.file_name().unwrap_or_default();
        if self.ignores_case {
            folded(name)
        } else {
            name.to_owned()
        }
    }

    fn name_taken(&self) -> TransferError {
        TransferError::Kept(if self.is_undo {
            FailureKind::PlaceTaken
        } else {
            FailureKind::NameTaken
        })
    }

    fn check(&self, step: &RenameStep) -> Result<(), TransferError> {
        if !path_entry_exists(&step.from) {
            return Err(TransferError::Kept(FailureKind::Missing));
        }
        let is_same = match &step.version {
            Some(version) => Stamp::read(&step.from)?.is_same_item(version),
            None => true,
        };
        if !is_same {
            return Err(TransferError::Kept(if self.is_undo {
                FailureKind::Changed
            } else {
                FailureKind::Replaced
            }));
        }
        Ok(())
    }

    fn explain(&self, from: &Path, error: &std::io::Error) -> TransferError {
        match error.kind() {
            ErrorKind::AlreadyExists => self.name_taken(),
            ErrorKind::NotFound if !path_entry_exists(from) => {
                TransferError::Kept(FailureKind::Missing)
            }
            _ => TransferError::from_io(from, error),
        }
    }

    fn move_aside(&self, from: &Path) -> Result<PathBuf, TransferError> {
        let mut attempt = 0;
        loop {
            let temporary = temporary_rename_candidate(self.folder, attempt);
            attempt += 1;
            match rename_exclusive(from, &temporary) {
                Ok(()) => return Ok(temporary),
                Err(error)
                    if error.kind() == ErrorKind::AlreadyExists && attempt < MAX_NAME_ATTEMPTS => {}
                Err(error) => return Err(self.explain(from, &error)),
            }
        }
    }

    /// Gives the item its original name back, or a similar one when that was taken in the meantime.
    /// Fails with the temporary path only when the folder can't be changed anymore.
    fn move_out_of_temporary(&self, temporary: &Path, original: &Path) -> Result<PathBuf, PathBuf> {
        for _ in 0..MAX_NAME_ATTEMPTS {
            let place = unique_path_with_index(original, 1, "item", None, None);
            match rename_exclusive(temporary, &place) {
                Ok(()) => return Ok(place),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(_) => break,
            }
        }
        Err(temporary.to_owned())
    }

    fn finish(&self, step: &RenameStep, to: &Path, log: &mut BatchLog) {
        log.done.push(RenameStep {
            from: step.from.clone(),
            to: to.to_owned(),
            version: read_version(to),
        });
        self.tracker.set_current_item(&step.from);
        self.tracker.finish_item();
    }

    fn fail(&self, step: &RenameStep, error: TransferError, log: &mut BatchLog) {
        log.kept_at.insert(step.to.clone(), step.from.clone());
        self.tracker.fail(&step.from, None, error);
    }

    fn run_step(&self, step: &RenameStep, log: &mut BatchLog) {
        self.tracker.notify_item(&step.from, false);

        if self.key(&step.from) == self.key(&step.to) {
            // The new name only becomes free while the item has a name of another kind.
            if !self.has_changed_case_in_place(step) {
                return self.run_circle(&[step], log);
            }
        } else if let Err(error) = rename_exclusive(&step.from, &step.to) {
            return self.fail(step, self.explain(&step.from, &error), log);
        }
        self.finish(step, &step.to, log);
    }

    #[cfg(windows)]
    fn has_changed_case_in_place(&self, step: &RenameStep) -> bool {
        super::rename_case_in_place(&step.from, &step.to).is_ok()
            && stored_name(&step.to)
                .is_none_or(|name| Some(name.as_os_str()) == step.to.file_name())
    }

    #[cfg(not(windows))]
    fn has_changed_case_in_place(&self, _step: &RenameStep) -> bool {
        false
    }

    /// The items pass their names around in a circle: each one takes the name of the next one, and
    /// the last one takes the name of the first. A single item changes the case of its own name. Either all of them get their new name or none.
    fn run_circle(&self, circle: &[&RenameStep], log: &mut BatchLog) {
        let (first, others) = circle.split_first().expect("a circle has items");
        let temporary = match self.move_aside(&first.from) {
            Ok(temporary) => temporary,
            Err(error) => return self.fail_circle(circle, first, error, log),
        };
        let mut renamed: Vec<&RenameStep> = Vec::new();
        let mut failure = None;

        for step in others.iter().rev() {
            self.tracker.notify_item(&step.from, false);
            match rename_exclusive(&step.from, &step.to) {
                Ok(()) => renamed.push(step),
                Err(error) => {
                    failure = Some((*step, self.explain(&step.from, &error)));
                    break;
                }
            }
        }

        let last = match &failure {
            None => rename_exclusive(&temporary, &first.to),
            Some(_) => Ok(()),
        };
        if let Err(error) = last {
            failure = Some((first, self.explain(&temporary, &error)));
        }

        let Some((failed_step, error)) = failure else {
            for step in circle {
                self.finish(step, &step.to, log);
            }
            return;
        };

        let mut taken_back = Vec::new();
        for step in renamed.into_iter().rev() {
            match rename_exclusive(&step.to, &step.from) {
                Ok(()) => taken_back.push(step),
                Err(_) => self.finish(step, &step.to, log),
            }
        }
        let finished: HashSet<&Path> = log.done.iter().map(|step| step.from.as_path()).collect();
        let unfinished: Vec<&RenameStep> = circle
            .iter()
            .filter(|step| !finished.contains(step.from.as_path()))
            .copied()
            .collect();
        self.fail_circle(&unfinished, failed_step, error, log);

        let place = self
            .move_out_of_temporary(&temporary, &first.from)
            .unwrap_or_else(|temporary| temporary);
        if place != first.from {
            log.kept_at.insert(first.to.clone(), place.clone());
            log.done.push(RenameStep {
                from: first.from.clone(),
                version: read_version(&place),
                to: place,
            });
        }
    }

    fn fail_circle(
        &self,
        circle: &[&RenameStep],
        failed_step: &RenameStep,
        error: TransferError,
        log: &mut BatchLog,
    ) {
        for step in circle {
            let reason = if step.from == failed_step.from {
                error.clone()
            } else {
                TransferError::Kept(FailureKind::SwapFailed)
            };
            self.fail(step, reason, log);
        }
    }

    fn run(&self, steps: Vec<RenameStep>, log: &mut BatchLog) {
        let mut targets = HashSet::new();
        let mut ready = Vec::with_capacity(steps.len());

        for step in steps {
            if step.from == step.to {
                self.tracker.finish_item();
                continue;
            }
            let checked = self.check(&step).and_then(|()| {
                if targets.insert(self.key(&step.to)) {
                    Ok(())
                } else {
                    Err(self.name_taken())
                }
            });
            match checked {
                Ok(()) => ready.push(step),
                Err(error) => self.fail(&step, error, log),
            }
        }

        let positions: HashMap<OsString, usize> = ready
            .iter()
            .enumerate()
            .map(|(position, step)| (self.key(&step.from), position))
            .collect();
        // The item that has to give up its name first.
        let waits_for: Vec<Option<usize>> = ready
            .iter()
            .enumerate()
            .map(|(position, step)| {
                positions
                    .get(&self.key(&step.to))
                    .copied()
                    .filter(|other| *other != position)
            })
            .collect();
        let mut is_started = vec![false; ready.len()];

        for start in 0..ready.len() {
            let mut line = Vec::new();
            let mut next = Some(start);
            while let Some(position) = next.filter(|position| !is_started[*position]) {
                is_started[position] = true;
                line.push(&ready[position]);
                next = waits_for[position];
            }

            // Two items never want the same name, so a line can only come back to its start.
            let is_circle = line.len() > 1 && next == Some(start);
            if is_circle {
                self.tracker.wait_while_paused();
                if self.tracker.is_cancelled() {
                    log.remaining.extend(line.into_iter().cloned());
                } else {
                    self.run_circle(&line, log);
                }
                continue;
            }
            for step in line.into_iter().rev() {
                self.tracker.wait_while_paused();
                if self.tracker.is_cancelled() {
                    log.remaining.push(step.clone());
                } else {
                    self.run_step(step, log);
                }
            }
        }
    }
}

/// A folder that was meant to be renamed before its items can still have its old name.
fn current_folder(folder: &Path, kept_at: &HashMap<PathBuf, PathBuf>) -> PathBuf {
    let (Some(parent), Some(name)) = (folder.parent(), folder.file_name()) else {
        return folder.to_owned();
    };
    let folder = current_folder(parent, kept_at).join(name);
    kept_at.get(&folder).cloned().unwrap_or(folder)
}

/// Replaces the renamed folders in a path, from the deepest one up.
struct FolderNames {
    renamed: HashMap<PathBuf, PathBuf>,
    known: HashMap<PathBuf, PathBuf>,
}

impl FolderNames {
    fn new(renamed: impl Iterator<Item = (PathBuf, PathBuf)>) -> Self {
        Self {
            renamed: renamed.collect(),
            known: HashMap::new(),
        }
    }

    fn translate(&mut self, folder: &Path) -> PathBuf {
        if let Some(known) = self.known.get(folder) {
            return known.clone();
        }

        let renamed = self.renamed.get(folder).cloned();
        let name = renamed.as_deref().unwrap_or(folder).file_name();
        let translated = match (folder.parent(), name) {
            (Some(parent), Some(name)) => self.translate(parent).join(name),
            _ => folder.to_owned(),
        };
        self.known.insert(folder.to_owned(), translated.clone());
        translated
    }

    fn translate_item(&mut self, path: &Path) -> PathBuf {
        match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => self.translate(parent).join(name),
            _ => path.to_owned(),
        }
    }
}

/// Where each item was before the whole batch and where it is after it.
fn moved_paths(done: &[RenameStep], order: FolderOrder) -> Vec<MovedPathPair> {
    let mut names = FolderNames::new(done.iter().map(|step| match order {
        FolderOrder::DeepestFirst => (step.from.clone(), step.to.clone()),
        FolderOrder::ShallowestFirst => (step.to.clone(), step.from.clone()),
    }));

    done.iter()
        .map(|step| match order {
            FolderOrder::DeepestFirst => {
                super::moved_path_pair(&step.from, &names.translate_item(&step.to))
            }
            FolderOrder::ShallowestFirst => {
                super::moved_path_pair(&names.translate_item(&step.from), &step.to)
            }
        })
        .collect()
}

pub(super) struct BatchResult {
    pub moved_paths: Vec<MovedPathPair>,
    pub reverse: RenameBatch,
    pub remaining: RenameBatch,
}

impl RenameBatch {
    fn of_requests(requests: Vec<RenameRequest>) -> Result<Self, String> {
        let steps = requests
            .into_iter()
            .map(|request| {
                validate_item_name(&request.new_name)?;
                let from = PathBuf::from(&request.path);
                if from.file_name().is_none() {
                    return Err(format!("{} can't be renamed", request.path));
                }
                Ok(RenameStep {
                    to: from.with_file_name(&request.new_name),
                    from,
                    version: request.version,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;

        Ok(Self {
            steps,
            order: FolderOrder::DeepestFirst,
        })
    }

    pub(super) fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    fn into_folders(self) -> Vec<(PathBuf, Vec<RenameStep>)> {
        let mut positions: HashMap<PathBuf, usize> = HashMap::new();
        let mut folders: Vec<(PathBuf, Vec<RenameStep>)> = Vec::new();

        for step in self.steps {
            let folder = step.from.parent().unwrap_or(Path::new("")).to_owned();
            let position = *positions.entry(folder.clone()).or_insert_with(|| {
                folders.push((folder, Vec::new()));
                folders.len() - 1
            });
            folders[position].1.push(step);
        }

        folders.sort_by_cached_key(|(folder, _)| {
            let depth = folder.components().count() as isize;
            match self.order {
                FolderOrder::DeepestFirst => -depth,
                FolderOrder::ShallowestFirst => depth,
            }
        });
        folders
    }

    pub(super) fn run(self, tracker: &TransferTracker, is_undo: bool) -> BatchResult {
        let order = self.order;
        let mut log = BatchLog::default();
        tracker.set_totals(TransferTotals {
            bytes: 0,
            items: self.steps.len() as u64,
        });

        for (planned_folder, mut steps) in self.into_folders() {
            let mut folder = planned_folder;
            if order == FolderOrder::ShallowestFirst && !log.kept_at.is_empty() {
                folder = current_folder(&folder, &log.kept_at);
                for step in &mut steps {
                    step.from = folder.join(step.from.file_name().unwrap_or_default());
                    step.to = folder.join(step.to.file_name().unwrap_or_default());
                }
            }

            if tracker.is_cancelled() {
                log.remaining.extend(steps);
                continue;
            }

            let names = read_directory_names(&folder).unwrap_or_default();
            FolderRename {
                tracker,
                folder: &folder,
                ignores_case: folder_ignores_case(volume_names(&folder), &names),
                is_undo,
            }
            .run(steps, &mut log);
        }

        let moved_paths = moved_paths(&log.done, order);
        BatchResult {
            moved_paths,
            reverse: Self {
                steps: log
                    .done
                    .into_iter()
                    .map(|step| RenameStep {
                        from: step.to,
                        to: step.from,
                        version: step.version,
                    })
                    .collect(),
                order: match order {
                    FolderOrder::DeepestFirst => FolderOrder::ShallowestFirst,
                    FolderOrder::ShallowestFirst => FolderOrder::DeepestFirst,
                },
            },
            remaining: Self {
                steps: log.remaining,
                order,
            },
        }
    }
}

pub(crate) fn run_rename(
    requests: Vec<RenameRequest>,
    tracker: &TransferTracker,
) -> Result<RenameOutcome, String> {
    let result = RenameBatch::of_requests(requests)?.run(tracker, false);
    crate::global_search::queue_parent_folder_sync(
        result
            .moved_paths
            .iter()
            .flat_map(|pair| [&pair.from, &pair.to]),
    );

    Ok(RenameOutcome {
        cancelled: tracker.is_cancelled_by_user(),
        moved_paths: result.moved_paths,
        failures: tracker
            .failed_entries()
            .iter()
            .map(ItemFailure::from)
            .collect(),
        failed_count: tracker.failed_count(),
        undo_id: UndoRecord::Rename(result.reverse).keep(),
    })
}

#[cfg(test)]
mod tests {
    use super::super::undo::run_undo;
    use super::*;
    use std::collections::BTreeMap;
    use std::fs;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    struct Folder(tempfile::TempDir);

    impl Folder {
        /// The content of each file is its first name, so it can be told apart after a rename.
        fn with(files: &[&str]) -> Self {
            let folder = Self(tempfile::tempdir().unwrap());
            for file in files {
                let path = folder.path(file);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, file).unwrap();
            }
            folder
        }

        fn path(&self, name: &str) -> PathBuf {
            self.0.path().join(name)
        }

        fn files(&self) -> BTreeMap<String, String> {
            let mut files = BTreeMap::new();
            let mut pending = vec![self.0.path().to_owned()];
            while let Some(folder) = pending.pop() {
                for entry in fs::read_dir(folder).unwrap() {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        pending.push(path);
                    } else {
                        let name = path.strip_prefix(self.0.path()).unwrap();
                        files.insert(
                            normalize_path(&name.to_string_lossy()),
                            fs::read_to_string(&path).unwrap(),
                        );
                    }
                }
            }
            files
        }

        fn requests(&self, names: &[(&str, &str)]) -> Vec<RenameRequest> {
            names
                .iter()
                .map(|(from, to)| RenameRequest {
                    path: self.path(from).to_string_lossy().into_owned(),
                    new_name: to.to_string(),
                    version: read_version(&self.path(from)),
                })
                .collect()
        }

        fn rename(&self, names: &[(&str, &str)]) -> RenameOutcome {
            run_rename(self.requests(names), &TransferTracker::default()).unwrap()
        }

        fn moved(&self, outcome: &[MovedPathPair]) -> BTreeMap<String, String> {
            let root = format!("{}/", normalize_path(&self.0.path().to_string_lossy()));
            let relative = |path: &str| path.strip_prefix(&root).unwrap().to_owned();
            outcome
                .iter()
                .map(|pair| (relative(&pair.from), relative(&pair.to)))
                .collect()
        }
    }

    fn map(names: &[(&str, &str)]) -> BTreeMap<String, String> {
        names
            .iter()
            .map(|(left, right)| (left.to_string(), right.to_string()))
            .collect()
    }

    fn kinds(failures: &[ItemFailure]) -> Vec<Option<FailureKind>> {
        failures.iter().map(|failure| failure.kind).collect()
    }

    /// `on_item` runs right before each rename.
    fn tracker_with(
        cancel: Arc<AtomicBool>,
        on_item: impl Fn(&Path, bool) + Send + Sync + 'static,
    ) -> TransferTracker {
        let mut tracker = TransferTracker::new(cancel);
        tracker.on_item = Some(Box::new(on_item));
        tracker
    }

    /// Undoes and redoes twice, and checks the files after each step.
    fn assert_undo_and_redo(folder: &Folder, before: &BTreeMap<String, String>, undo_id: u32) {
        let after = folder.files();
        let mut record = undo_id;
        for expected in [before, &after, before, &after] {
            let outcome = run_undo(record, &TransferTracker::default()).unwrap();
            assert_eq!(kinds(&outcome.failures), []);
            assert_eq!(&folder.files(), expected);
            record = outcome.reverse_id.unwrap();
        }
    }

    #[test]
    fn swaps_circles_and_chains_keep_every_item() {
        let folder = Folder::with(&["a", "b", "c", "d", "e", "f", "g"]);
        let before = folder.files();
        let names = [
            ("a", "b"),
            ("b", "a"),
            ("c", "d"),
            ("d", "e"),
            ("e", "c"),
            ("f", "g"),
            ("g", "h"),
        ];

        let outcome = folder.rename(&names);

        assert_eq!(outcome.failed_count, 0);
        assert_eq!(folder.moved(&outcome.moved_paths), map(&names));
        assert_eq!(
            folder.files(),
            map(&[
                ("a", "b"),
                ("b", "a"),
                ("c", "e"),
                ("d", "c"),
                ("e", "d"),
                ("g", "f"),
                ("h", "g"),
            ])
        );
        assert_undo_and_redo(&folder, &before, outcome.undo_id.unwrap());
    }

    #[test]
    fn a_folder_and_the_items_in_it_are_renamed_together() {
        let folder = Folder::with(&["a/x/1", "a/x/2", "b/x/3"]);
        let before = folder.files();

        let outcome = folder.rename(&[
            ("a", "b"),
            ("b", "a"),
            ("a/x", "y"),
            ("a/x/1", "2"),
            ("a/x/2", "1"),
        ]);

        assert_eq!(outcome.failed_count, 0);
        assert_eq!(
            folder.files(),
            map(&[("b/y/2", "a/x/1"), ("b/y/1", "a/x/2"), ("a/x/3", "b/x/3")])
        );
        assert_eq!(
            folder.moved(&outcome.moved_paths),
            map(&[
                ("a", "b"),
                ("b", "a"),
                ("a/x", "b/y"),
                ("a/x/1", "b/y/2"),
                ("a/x/2", "b/y/1"),
            ])
        );

        let undone = run_undo(outcome.undo_id.unwrap(), &TransferTracker::default()).unwrap();
        assert_eq!(folder.files(), before);
        assert_eq!(folder.moved(&undone.moved_paths)["b/y/2"], "a/x/1");
        let redone = run_undo(undone.reverse_id.unwrap(), &TransferTracker::default()).unwrap();
        assert_undo_and_redo(&folder, &before, redone.reverse_id.unwrap());
    }

    #[test]
    fn a_taken_name_stops_only_the_items_that_need_it() {
        let folder = Folder::with(&["a", "b", "c", "other"]);

        let outcome = folder.rename(&[("a", "b"), ("b", "other"), ("c", "d")]);

        assert_eq!(
            kinds(&outcome.failures),
            [Some(FailureKind::NameTaken), Some(FailureKind::NameTaken)]
        );
        assert_eq!(folder.moved(&outcome.moved_paths), map(&[("c", "d")]));
        assert_eq!(
            folder.files(),
            map(&[("a", "a"), ("b", "b"), ("d", "c"), ("other", "other")])
        );
    }

    #[test]
    fn items_that_are_gone_or_replaced_are_left_alone() {
        let folder = Folder::with(&["gone", "replaced", "edited"]);
        let requests = folder.requests(&[("gone", "1"), ("replaced", "2"), ("edited", "3")]);
        fs::remove_file(folder.path("gone")).unwrap();
        fs::write(folder.path("new"), "something else").unwrap();
        fs::rename(folder.path("new"), folder.path("replaced")).unwrap();
        fs::write(folder.path("edited"), "edited in place").unwrap();

        let outcome = run_rename(requests, &TransferTracker::default()).unwrap();

        assert_eq!(
            kinds(&outcome.failures),
            [Some(FailureKind::Missing), Some(FailureKind::Replaced)]
        );
        assert_eq!(
            folder.files(),
            map(&[("replaced", "something else"), ("3", "edited in place")])
        );
    }

    #[test]
    fn a_circle_that_is_disturbed_is_taken_back() {
        for (disturbed, expected) in [
            ("b", [("a", "a"), ("c", "c")]),
            ("c", [("a", "a"), ("b", "b")]),
        ] {
            let folder = Folder::with(&["a", "b", "c"]);
            let lost = folder.path(disturbed);
            let tracker = tracker_with(Arc::default(), move |path, _| {
                if path == lost {
                    let _ = fs::remove_file(path);
                }
            });
            let requests = folder.requests(&[("a", "b"), ("b", "c"), ("c", "a")]);

            let outcome = run_rename(requests, &tracker).unwrap();

            assert_eq!(outcome.failed_count, 3);
            assert!(outcome.moved_paths.is_empty() && outcome.undo_id.is_none());
            assert_eq!(folder.files(), map(&expected));
        }
    }

    #[test]
    fn an_item_whose_names_are_both_taken_gets_a_similar_name() {
        let folder = Folder::with(&["a.txt", "b.txt"]);
        let (old, new) = (folder.path("a.txt"), folder.path("b.txt"));
        let tracker = tracker_with(Arc::default(), move |path, _| {
            if path == new {
                fs::write(&old, "outsider").unwrap();
            }
        });
        let requests = folder.requests(&[("a.txt", "b.txt"), ("b.txt", "a.txt")]);

        let outcome = run_rename(requests, &tracker).unwrap();

        assert_eq!(outcome.failed_count, 2);
        assert_eq!(
            folder.files(),
            map(&[
                ("a.txt", "outsider"),
                ("a (1).txt", "a.txt"),
                ("b.txt", "b.txt")
            ])
        );
        assert_eq!(
            folder.moved(&outcome.moved_paths),
            map(&[("a.txt", "a (1).txt")])
        );
    }

    #[test]
    fn a_name_is_never_used_twice() {
        let folder = Folder::with(&["a", "b"]);
        let outcome = folder.rename(&[("a", "c"), ("b", "c")]);
        assert_eq!(kinds(&outcome.failures), [Some(FailureKind::NameTaken)]);
        assert_eq!(folder.files(), map(&[("b", "b"), ("c", "a")]));
    }

    #[test]
    fn names_that_leave_the_folder_are_refused_before_anything_changes() {
        let folder = Folder::with(&["a", "b"]);
        for name in ["../x", "", "..", "x/y", "x\\y"] {
            let requests = folder.requests(&[("a", "c"), ("b", name)]);
            assert!(run_rename(requests, &TransferTracker::default()).is_err());
        }
        assert_eq!(folder.files(), map(&[("a", "a"), ("b", "b")]));
    }

    #[cfg(windows)]
    #[test]
    fn reserved_names_are_refused_before_anything_changes() {
        let folder = Folder::with(&["a", "b"]);
        for name in ["CON", "nul.txt", "com1", "LPT9.log", "trailing."] {
            let requests = folder.requests(&[("a", "c"), ("b", name)]);
            assert!(run_rename(requests, &TransferTracker::default()).is_err());
        }
        assert_eq!(folder.files(), map(&[("a", "a"), ("b", "b")]));
    }

    #[test]
    fn changing_only_the_case_works_when_the_folder_ignores_it() {
        let folder = Folder::with(&["a", "b", "c"]);
        let before = folder.files();
        let tracker = TransferTracker::default();
        let mut log = BatchLog::default();
        let steps = [("a", "B"), ("b", "A"), ("c", "C")]
            .iter()
            .map(|(from, to)| RenameStep {
                from: folder.path(from),
                to: folder.path(to),
                version: None,
            })
            .collect();

        FolderRename {
            tracker: &tracker,
            folder: folder.0.path(),
            ignores_case: true,
            is_undo: false,
        }
        .run(steps, &mut log);

        assert_eq!(tracker.failed_count(), 0);
        assert_eq!(before.len(), 3);
        assert_eq!(folder.files(), map(&[("A", "b"), ("B", "a"), ("C", "c")]));
    }

    #[test]
    fn an_undo_that_can_not_rename_a_folder_still_renames_its_items() {
        let folder = Folder::with(&["a/x", "a/y"]);
        let outcome = folder.rename(&[("a", "b"), ("a/x", "z")]);
        fs::write(folder.path("a"), "in the way").unwrap();

        let undone = run_undo(outcome.undo_id.unwrap(), &TransferTracker::default()).unwrap();

        assert_eq!(kinds(&undone.failures), [Some(FailureKind::PlaceTaken)]);
        assert_eq!(folder.moved(&undone.moved_paths), map(&[("b/z", "b/x")]));
        assert_eq!(
            folder.files(),
            map(&[("a", "in the way"), ("b/x", "a/x"), ("b/y", "a/y")])
        );
        run_undo(undone.reverse_id.unwrap(), &TransferTracker::default()).unwrap();
        assert!(folder.path("b/z").exists());
    }

    #[test]
    fn a_cancel_keeps_whole_names_and_can_be_undone_or_continued() {
        let folder = Folder::with(&["a", "b", "c", "d"]);
        let before = folder.files();
        let cancel_at = |name: &str| {
            let cancel = Arc::new(AtomicBool::new(false));
            let path = folder.path(name);
            tracker_with(cancel.clone(), move |item, _| {
                if item == path {
                    cancel.store(true, Ordering::Relaxed);
                }
            })
        };
        let names = [("a", "1"), ("b", "c"), ("c", "b"), ("d", "2")];

        let outcome = run_rename(folder.requests(&names), &cancel_at("a")).unwrap();
        assert!(outcome.cancelled);
        assert_eq!(folder.moved(&outcome.moved_paths), map(&[("a", "1")]));
        run_undo(outcome.undo_id.unwrap(), &TransferTracker::default()).unwrap();
        assert_eq!(folder.files(), before);

        let outcome = folder.rename(&names);
        let after = folder.files();
        let undone = run_undo(outcome.undo_id.unwrap(), &cancel_at("1")).unwrap();
        assert!(undone.cancelled);
        assert_ne!(folder.files(), after);
        run_undo(undone.remaining_id.unwrap(), &TransferTracker::default()).unwrap();
        assert_eq!(folder.files(), before);
    }

    #[test]
    fn many_items_move_up_by_one() {
        const COUNT: usize = 10_000;
        let folder = Folder::with(&[]);
        for index in 0..COUNT {
            fs::write(folder.path(&index.to_string()), index.to_string()).unwrap();
        }
        let names: Vec<(String, String)> = (0..COUNT)
            .map(|index| (index.to_string(), (index + 1).to_string()))
            .collect();
        let names: Vec<(&str, &str)> = names
            .iter()
            .map(|(from, to)| (from.as_str(), to.as_str()))
            .collect();

        let outcome = folder.rename(&names);

        assert_eq!(outcome.failed_count, 0);
        assert_eq!(outcome.moved_paths.len(), COUNT);
        assert_eq!(fs::read_to_string(folder.path("10000")).unwrap(), "9999");
        run_undo(outcome.undo_id.unwrap(), &TransferTracker::default()).unwrap();
        assert_eq!(fs::read_to_string(folder.path("0")).unwrap(), "0");
        assert_eq!(folder.files().len(), COUNT);
    }

    #[test]
    fn the_preview_gets_the_names_and_the_state_of_each_item() {
        let folder = Folder::with(&["a", "b"]);
        let paths: Vec<String> = ["a", "gone"]
            .iter()
            .map(|name| folder.path(name).to_string_lossy().into_owned())
            .collect();

        let targets = read_targets(&paths);

        assert_eq!(targets.folders.len(), 1);
        let mut names = targets.folders[0].names.clone().unwrap();
        names.sort();
        assert_eq!(names, ["a", "b"]);
        assert!(targets.items[0].exists && targets.items[0].version.is_some());
        assert!(!targets.items[1].exists);
    }

    #[test]
    fn a_folder_with_names_that_differ_by_case_does_not_ignore_it() {
        let volume = VolumeNames {
            ignores_case: true,
            ..VolumeNames::default()
        };
        assert!(folder_ignores_case(volume, &["a".into(), "b".into()]));
        assert!(!folder_ignores_case(volume, &["a".into(), "A".into()]));
        assert!(!folder_ignores_case(VolumeNames::default(), &["a".into()]));
    }
}
