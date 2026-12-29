// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Goes on with a transfer that was interrupted. The transfer runs again from the start and
//! everything here tells it what is already in place.
//!
//! The journal says which files the app wrote, and the files have to agree. When they don't, or
//! when a write can have been lost, the content decides. A file that is neither a finished nor
//! an unfinished copy belongs to the user, so it stays and the copy gets another name.

use super::copy::{copy_file_details, same_link};
use super::drive_clock::{is_kept_time, is_same_time, DriveClock};
use super::journal::{now_ms, Record, SavedTransfer, Version};
use super::tracker::{FileProgress, TransferError, TransferTracker};
use super::transfer::{is_active_stage, is_stage_name, register_stage, EntryType, Stage, Stamp};
use super::{rename_exclusive, unique_sibling_path};
use crate::utils::path_entry_exists;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

/// The system can lose what was written this long before a crash of the computer, or before a
/// drive was pulled out.
const UNSAFE_AFTER_CRASH_MS: u64 = 10 * 60 * 1000;
const UNSAFE_AFTER_KILL_MS: u64 = 30 * 1000;
const SAME_BOOT_TOLERANCE_S: u64 = 60;
/// The journal notes at least every few seconds that the transfer is alive.
const LAST_RECORD_TOLERANCE_MS: u64 = 10 * 1000;
/// Copying a shorter part again is not slower than going on after it.
const MIN_KEPT_BYTES: u64 = 16 * 1024 * 1024;
const BLOCK_BYTES: usize = 1024 * 1024;
/// Drives write whole pages, so a part that never reached the drive is empty in these units.
const PAGE_BYTES: usize = 4096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ResumedItem {
    pub target: PathBuf,
    /// The move was copying, so the target can be incomplete.
    pub is_copied: bool,
    pub is_removing: bool,
    /// The target already took the place of another item.
    pub is_replacement: bool,
}

#[derive(Clone, Copy)]
struct Finished {
    source: Version,
    target: Version,
    is_safe: bool,
}

struct WrittenFile {
    /// The first moment at which the app can have changed it.
    written_since: u64,
    /// The last moment at which the app can have changed it.
    written_until: u64,
    finished: Option<Finished>,
}

struct Backup {
    directory: PathBuf,
    from: PathBuf,
    target: PathBuf,
    is_installed: bool,
}

#[derive(Default)]
pub(crate) struct Resume {
    items: HashMap<PathBuf, ResumedItem>,
    files: HashMap<PathBuf, WrittenFile>,
    /// The folder of each prepared replacement by its source and target.
    stages: Mutex<HashMap<(PathBuf, PathBuf), PathBuf>>,
    staged_sources: HashSet<PathBuf>,
    removing_targets: HashSet<PathBuf>,
    /// Items that an earlier run moved completely.
    moved: Vec<(PathBuf, PathBuf)>,
    removed_folders: Vec<PathBuf>,
    has_replaced_items: bool,
    destination: PathBuf,
    /// How the destination keeps times. `None` when it can't be found out.
    clock: OnceLock<Option<DriveClock>>,
}

struct Run {
    boot: u64,
    last_active: u64,
    lost_drive_at: Vec<u64>,
}

struct Started {
    run_index: usize,
    since: u64,
    done: Option<(u64, Version, Version)>,
}

fn content_of_stage(directory: &Path) -> PathBuf {
    directory.join("incoming")
}

fn is_real_stage(directory: &Path, target: &Path) -> bool {
    is_stage_name(directory)
        && directory.parent() == target.parent()
        && fs::symlink_metadata(directory).is_ok_and(|metadata| metadata.is_dir())
}

/// Puts the original back if its replacement never took its place. Returns whether it did.
fn settle_backup(backup: &Backup) -> bool {
    let Backup {
        directory,
        from,
        target,
        is_installed,
    } = backup;
    let previous = directory.join("previous");
    let is_installed = *is_installed
        || (!path_entry_exists(from) && path_entry_exists(target) && path_entry_exists(&previous));

    if !is_real_stage(directory, target) {
        return is_installed;
    }

    if is_installed {
        // It was compared with the reviewed version before the replacement took its place.
        let _ = fs::remove_dir_all(directory);
        return true;
    }

    if path_entry_exists(&previous) && rename_exclusive(&previous, target).is_err() {
        let restored =
            unique_sibling_path(target).map(|free_path| rename_exclusive(&previous, &free_path));
        if !matches!(restored, Ok(Ok(()))) {
            return false;
        }
    }
    let _ = fs::remove_dir(directory);
    false
}

impl Resume {
    pub(crate) fn new(saved: SavedTransfer) -> Self {
        let mut resume = Self {
            destination: PathBuf::from(&saved.header.request.destination_path),
            ..Self::default()
        };
        let mut runs: Vec<Run> = Vec::new();
        let mut file_ids: HashMap<u32, PathBuf> = HashMap::new();
        let mut files: HashMap<PathBuf, Started> = HashMap::new();
        let mut stages: HashMap<PathBuf, (PathBuf, PathBuf)> = HashMap::new();
        let mut backups: Vec<Backup> = Vec::new();

        for record in saved.records {
            let run_index = runs.len().saturating_sub(1);
            let mut set_active = |at: u64| {
                if let Some(run) = runs.last_mut() {
                    run.last_active = run.last_active.max(at);
                }
            };
            match record {
                Record::Run { at, boot } => runs.push(Run {
                    boot,
                    last_active: at,
                    lost_drive_at: Vec::new(),
                }),
                Record::Beat(beat) => set_active(beat.at),
                Record::Item { source, target } => {
                    resume.items.insert(
                        source,
                        ResumedItem {
                            target,
                            is_copied: false,
                            is_removing: false,
                            is_replacement: false,
                        },
                    );
                }
                Record::Copying { source } => {
                    if let Some(item) = resume.items.get_mut(&source) {
                        item.is_copied = true;
                    }
                }
                Record::Removing { source } => {
                    if let Some(item) = resume.items.get_mut(&source) {
                        item.is_copied = true;
                        item.is_removing = true;
                    }
                }
                Record::RemovedFolder { path } => resume.removed_folders.push(path),
                Record::LostDrive { at } => {
                    set_active(at);
                    if let Some(run) = runs.last_mut() {
                        run.lost_drive_at.push(at);
                    }
                }
                Record::Start { id, at, target } => {
                    set_active(at);
                    // A file that an earlier run began can still have the time from then.
                    let since = files.get(&target).map_or(at, |file| file.since.min(at));
                    let started = Started {
                        run_index,
                        since,
                        done: None,
                    };
                    files.insert(target.clone(), started);
                    file_ids.insert(id, target);
                }
                Record::Done {
                    id,
                    at,
                    source,
                    target,
                } => {
                    set_active(at);
                    if let Some(file) = file_ids.get(&id).and_then(|path| files.get_mut(path)) {
                        file.done = Some((at, source, target));
                    }
                }
                Record::Stage {
                    directory,
                    source,
                    target,
                } => {
                    stages.insert(directory, (source, target));
                }
                Record::Backup {
                    directory,
                    from,
                    target,
                } => backups.push(Backup {
                    directory,
                    from,
                    target,
                    is_installed: false,
                }),
                Record::Installed { directory } => {
                    for backup in &mut backups {
                        backup.is_installed |= backup.directory == directory;
                    }
                }
            }
        }

        let mut new_places: HashMap<PathBuf, PathBuf> = HashMap::new();
        for backup in &backups {
            if !settle_backup(backup) {
                continue;
            }
            resume.has_replaced_items = true;
            let stage = backup
                .from
                .parent()
                .and_then(|directory| stages.remove_entry(directory));
            if let Some((directory, (source, target))) = stage {
                let is_removing = resume
                    .items
                    .get(&source)
                    .is_some_and(|item| item.is_removing);
                resume.items.insert(
                    source,
                    ResumedItem {
                        target: target.clone(),
                        is_copied: true,
                        is_removing,
                        is_replacement: true,
                    },
                );
                new_places.insert(content_of_stage(&directory), target);
                if is_real_stage(&directory, &backup.target) {
                    let _ = fs::remove_dir_all(&directory);
                }
            }
        }

        let mut boots: Vec<u64> = runs.iter().skip(1).map(|run| run.boot).collect();
        boots.push(sysinfo::System::boot_time());
        for (path, file) in files {
            let run_index = file.run_index;
            let (last_active, unsafe_ms) = match (runs.get(run_index), boots.get(run_index)) {
                (Some(run), Some(next_boot))
                    if run.boot.abs_diff(*next_boot) <= SAME_BOOT_TOLERANCE_S =>
                {
                    (run.last_active, UNSAFE_AFTER_KILL_MS)
                }
                (Some(run), _) => (run.last_active, UNSAFE_AFTER_CRASH_MS),
                _ => (0, UNSAFE_AFTER_CRASH_MS),
            };
            let can_be_lost_with_drive = |done_at: u64| {
                runs.get(run_index).is_some_and(|run| {
                    run.lost_drive_at.iter().any(|lost_at| {
                        done_at <= *lost_at && *lost_at <= done_at + UNSAFE_AFTER_CRASH_MS
                    })
                })
            };
            let written = WrittenFile {
                written_since: file.since,
                written_until: last_active + LAST_RECORD_TOLERANCE_MS,
                finished: file.done.map(|(at, source, target)| Finished {
                    source,
                    target,
                    is_safe: at + unsafe_ms < last_active && !can_be_lost_with_drive(at),
                }),
            };
            resume
                .files
                .insert(in_new_place(path, &new_places), written);
        }

        for (directory, (source, target)) in stages {
            resume.staged_sources.insert(source.clone());
            if is_real_stage(&directory, &target) {
                resume
                    .stages
                    .get_mut()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert((source, target), directory);
            }
        }
        resume.removing_targets = resume
            .items
            .values()
            .filter(|item| item.is_removing)
            .map(|item| item.target.clone())
            .collect();
        resume.moved = if saved.header.request.kind == "move" {
            resume
                .items
                .iter()
                .filter(|(source, item)| resume.is_moved_away(source, item))
                .map(|(source, item)| (source.clone(), item.target.clone()))
                .collect()
        } else {
            Vec::new()
        };
        resume
    }

    fn is_moved_away(&self, source: &Path, item: &ResumedItem) -> bool {
        (item.is_removing || !item.is_copied && !self.staged_sources.contains(source))
            && !path_entry_exists(source)
            && path_entry_exists(&item.target)
    }

    pub(super) fn has_replaced_items(&self) -> bool {
        self.has_replaced_items
    }

    /// The space the transfer already uses at the destination.
    fn present_bytes(&self) -> u64 {
        self.files
            .keys()
            .filter_map(|path| fs::symlink_metadata(path).ok())
            .map(|metadata| metadata.len())
            .sum()
    }

    fn is_finished_copy(&self, source: &Path, target: &Path) -> bool {
        self.files.get(target).is_some_and(|file| {
            file.finished.is_some_and(|finished| {
                Stamp::read(target).is_ok_and(|stamp| stamp.version() == finished.target)
                    && !path_entry_exists(source)
            })
        })
    }

    /// Whether the file at `path` is still the way the app left it, and not one that the user put
    /// there or changed. When this can't be told, it counts as the user's.
    fn is_own_file(&self, path: &Path, file: &WrittenFile, source: Option<Version>) -> bool {
        let clock = self
            .clock
            .get_or_init(|| DriveClock::read(&self.destination));
        let (Some(clock), Ok(stamp)) = (clock, Stamp::read(path)) else {
            return false;
        };
        if clock.keeps_change_time {
            return clock.was_changed_before(path, file.written_until);
        }
        // A program can set the modified time, so everything else has to fit too.
        if !clock.was_created_before(path, file.written_until) {
            return false;
        }
        let version = stamp.version();
        file.finished
            .is_some_and(|finished| finished.target == version)
            || source.is_some_and(|source| {
                // The copy gets the time of its source at the end.
                source.0 == version.0 && is_same_time(source.1, version.1)
                    || version.0 <= source.0
                        && clock.was_modified_between(path, file.written_since, file.written_until)
            })
    }

    /// Removes what the transfer left unfinished or what was lost on its way to the drive. Only
    /// files that nobody changed since.
    pub(crate) fn discard(self) {
        for (path, file) in &self.files {
            if file.finished.is_some_and(|finished| finished.is_safe) {
                continue;
            }
            let Some(source) = self.source_of(path) else {
                continue;
            };
            let version = fs::metadata(&source)
                .ok()
                .map(|metadata| Stamp::version_of(&metadata));
            if !self.is_own_file(path, file, version) {
                continue;
            }
            let is_damaged = match file.finished {
                None => !is_whole_copy(&source, path),
                Some(finished) => {
                    version == Some(finished.source)
                        && has_same_content(&source, path).is_ok_and(|is_same| !is_same)
                }
            };
            if is_damaged {
                let _ = crate::open_folder::remove_item(path, false);
            }
        }
        self.remove_stages();
    }

    /// `None` when there is no source any more, so the copy can be all that is left.
    fn source_of(&self, target: &Path) -> Option<PathBuf> {
        self.items
            .iter()
            .find_map(|(source, item)| {
                let relative_path = target.strip_prefix(&item.target).ok()?;
                Some(if relative_path.as_os_str().is_empty() {
                    source.clone()
                } else {
                    source.join(relative_path)
                })
            })
            .filter(|source| source.exists())
    }

    pub(crate) fn remove_stages(&self) {
        let stages =
            std::mem::take(&mut *self.stages.lock().unwrap_or_else(PoisonError::into_inner));
        for directory in stages.into_values() {
            let _ = fs::remove_dir_all(directory);
        }
    }
}

fn in_new_place(path: PathBuf, new_places: &HashMap<PathBuf, PathBuf>) -> PathBuf {
    if new_places.is_empty() {
        return path;
    }
    let Some((old_root, new_root)) = path
        .ancestors()
        .find_map(|ancestor| new_places.get(ancestor).map(|place| (ancestor, place)))
    else {
        return path;
    };
    match path.strip_prefix(old_root) {
        Ok(relative_path) if !relative_path.as_os_str().is_empty() => new_root.join(relative_path),
        _ => new_root.clone(),
    }
}

fn has_same_content(source: &Path, copy: &Path) -> Result<bool, TransferError> {
    let size = |path: &Path| {
        fs::metadata(path)
            .map(|metadata| metadata.len())
            .map_err(|error| TransferError::from_io(path, &error))
    };
    let source_size = size(source)?;
    Ok(source_size == size(copy)?
        && compare(source, copy, true, &mut |_| Ok(()))?.matching_bytes == source_size)
}

/// Writing the details again takes as long as copying a small file, and wears out a flash drive.
fn has_same_details(
    source: &fs::Metadata,
    source_version: Version,
    copy: &Path,
    copy_version: Version,
) -> bool {
    let has_same_mode = fs::symlink_metadata(copy).is_ok_and(|copy| {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            use windows::Win32::Storage::FileSystem::{
                FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_SYSTEM,
            };
            // Every new copy has the archive attribute, and FAT drives don't keep the others.
            let kept = FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_READONLY | FILE_ATTRIBUTE_SYSTEM;
            (source.file_attributes() ^ copy.file_attributes()) & kept.0 == 0
        }
        #[cfg(not(windows))]
        {
            source.permissions() == copy.permissions()
        }
    });
    has_same_mode && is_kept_time(source_version.1, copy_version.1)
}

fn is_whole_copy(source: &Path, copy: &Path) -> bool {
    let (Ok(source_file), Ok(copy_file)) = (fs::metadata(source), fs::metadata(copy)) else {
        return false;
    };
    let (source_version, copy_version) = (
        Stamp::version_of(&source_file),
        Stamp::version_of(&copy_file),
    );
    source_version.0 == copy_version.0
        && is_same_time(source_version.1, copy_version.1)
        && has_same_content(source, copy).unwrap_or(false)
}

struct Comparison {
    /// How far both are the same from the start.
    matching_bytes: u64,
    /// The rest of the copy is empty, the way an interrupted copy leaves it.
    has_only_gaps: bool,
}

fn read_block(file: &mut File, block: &mut [u8]) -> io::Result<usize> {
    let mut length = 0;
    while length < block.len() {
        match file.read(&mut block[length..]) {
            Ok(0) => break,
            Ok(count) => length += count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(length)
}

fn compare(
    source: &Path,
    copy: &Path,
    stops_at_difference: bool,
    on_match: &mut dyn FnMut(u64) -> Result<(), TransferError>,
) -> Result<Comparison, TransferError> {
    let source_error = |error| TransferError::from_io(source, &error);
    let copy_error = |error| TransferError::from_io(copy, &error);
    let mut source_file = File::open(source).map_err(source_error)?;
    let mut copy_file = File::open(copy).map_err(copy_error)?;
    let (mut source_block, mut copy_block) = (vec![0; BLOCK_BYTES], vec![0; BLOCK_BYTES]);
    let mut comparison = Comparison {
        matching_bytes: 0,
        has_only_gaps: true,
    };
    let mut is_same = true;

    loop {
        let source_length =
            read_block(&mut source_file, &mut source_block).map_err(source_error)?;
        let copy_length = read_block(&mut copy_file, &mut copy_block).map_err(copy_error)?;
        let source_pages = source_block[..source_length].chunks(PAGE_BYTES);
        let mut copy_pages = copy_block[..copy_length].chunks(PAGE_BYTES);

        for source_page in source_pages {
            let copy_page = copy_pages.next().unwrap_or_default();
            if source_page == copy_page {
                comparison.matching_bytes += if is_same { copy_page.len() as u64 } else { 0 };
                continue;
            }
            is_same = false;
            if stops_at_difference {
                return Ok(comparison);
            }
            let written = source_page
                .iter()
                .zip(copy_page)
                .take_while(|(source_byte, copy_byte)| source_byte == copy_byte)
                .count();
            comparison.has_only_gaps &= copy_page[written..].iter().all(|byte| *byte == 0);
        }
        if copy_pages.next().is_some() || copy_length > source_length {
            comparison.has_only_gaps = false;
        }
        on_match(comparison.matching_bytes)?;
        let is_over = source_length == 0 || copy_length < copy_block.len();
        if is_over || !comparison.has_only_gaps {
            return Ok(comparison);
        }
    }
}

/// Only the content and the usual details are written by `continue_file`.
fn can_be_continued(source: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        use windows::core::PCWSTR;
        use windows::Win32::Storage::FileSystem::{
            FindClose, FindFirstStreamW, FindNextStreamW, FindStreamInfoStandard,
            FILE_ATTRIBUTE_ENCRYPTED, FILE_ATTRIBUTE_SPARSE_FILE, WIN32_FIND_STREAM_DATA,
        };

        let has_special_content = fs::metadata(source).map_or(true, |metadata| {
            metadata.file_attributes() & (FILE_ATTRIBUTE_ENCRYPTED.0 | FILE_ATTRIBUTE_SPARSE_FILE.0)
                != 0
        });
        if has_special_content {
            return false;
        }
        let path = crate::utils::windows_api_path(source);
        let mut stream = WIN32_FIND_STREAM_DATA::default();
        unsafe {
            let Ok(search) = FindFirstStreamW(
                PCWSTR(path.as_ptr()),
                FindStreamInfoStandard,
                std::ptr::from_mut(&mut stream).cast(),
                0,
            ) else {
                // Such a file system has no streams.
                return true;
            };
            let has_more_streams =
                FindNextStreamW(search, std::ptr::from_mut(&mut stream).cast()).is_ok();
            let _ = FindClose(search);
            !has_more_streams
        }
    }
    #[cfg(not(windows))]
    {
        let _ = source;
        true
    }
}

fn continue_file(
    source: &Path,
    dest: &Path,
    start: u64,
    progress: &FileProgress<'_>,
) -> io::Result<()> {
    let mut source_file = File::open(source)?;
    let mut dest_file = File::options().write(true).open(dest)?;
    source_file.seek(SeekFrom::Start(start))?;
    dest_file.seek(SeekFrom::Start(start))?;
    let mut block = vec![0; BLOCK_BYTES];
    let mut copied = start;

    loop {
        if progress.is_cancelled() {
            return Err(super::copy::cancelled_io_error());
        }
        let step = super::pace::SPEED_LIMITER
            .step_bytes()
            .min(BLOCK_BYTES as u64) as usize;
        let length = read_block(&mut source_file, &mut block[..step])?;
        if length == 0 {
            break;
        }
        dest_file.write_all(&block[..length])?;
        copied += length as u64;
        progress.advance_to(copied);
    }

    dest_file.set_len(copied)?;
    copy_file_details(source, dest, &dest_file)
}

pub(super) enum Settled {
    /// The copy is complete.
    Done(PathBuf),
    /// The path is free, and it is where the copy belongs.
    Free(PathBuf),
}

impl TransferTracker {
    pub(super) fn is_resumed(&self) -> bool {
        self.resume.is_some()
    }

    pub(super) fn resumed_item(&self, source: &Path) -> Option<&ResumedItem> {
        self.resume.as_ref()?.items.get(source)
    }

    /// What a resumed transfer still needs is less than the size of its files.
    pub(super) fn present_bytes(&self) -> u64 {
        self.resume.as_ref().map_or(0, Resume::present_bytes)
    }

    /// Whether an earlier run moved the item, or everything that was in the folder.
    pub(super) fn was_moved(&self, source: &Path) -> bool {
        self.resume
            .as_ref()
            .is_some_and(|resume| match resume.items.get(source) {
                Some(item) => resume.is_moved_away(source, item),
                None => {
                    let mut inside = resume
                        .items
                        .iter()
                        .filter(|(path, _)| path.starts_with(source))
                        .peekable();
                    inside.peek().is_some()
                        && inside.all(|(path, item)| resume.is_moved_away(path, item))
                }
            })
    }

    pub(super) fn earlier_moves(&self) -> &[(PathBuf, PathBuf)] {
        self.resume.as_ref().map_or(&[], |resume| &resume.moved)
    }

    pub(super) fn earlier_removed_folders(&self) -> &[PathBuf] {
        self.resume
            .as_ref()
            .map_or(&[], |resume| &resume.removed_folders)
    }

    /// The files inside `source` that an earlier run moved before it was interrupted.
    pub(super) fn earlier_moves_inside(
        &self,
        source: &Path,
        target: &Path,
    ) -> Vec<(PathBuf, PathBuf)> {
        let Some(resume) = &self.resume else {
            return Vec::new();
        };
        resume
            .files
            .keys()
            .filter_map(|path| {
                let relative_path = path.strip_prefix(target).ok()?;
                (!relative_path.as_os_str().is_empty())
                    .then(|| (source.join(relative_path), path.clone()))
            })
            .filter(|(source, path)| resume.is_finished_copy(source, path))
            .collect()
    }

    /// Removing the sources changes the time of their folder, and the copy already has it.
    pub(super) fn has_finished_folder(&self, target: &Path) -> bool {
        self.resume.as_ref().is_some_and(|resume| {
            !resume.removing_targets.is_empty()
                && target
                    .ancestors()
                    .any(|folder| resume.removing_targets.contains(folder))
        })
    }

    /// The folder in which an earlier run prepared the same replacement.
    pub(super) fn take_stage(&self, source: &Path, dest: &Path) -> Option<Stage> {
        let mut stages = self
            .resume
            .as_ref()?
            .stages
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        stages
            .remove(&(source.to_owned(), dest.to_owned()))
            .map(register_stage)
    }

    /// Finishes what is left of a copy at `dest`, or finds a free path for a new one.
    pub(super) fn settle_file(&self, source: &Path, dest: &Path) -> Result<Settled, TransferError> {
        let dest = self
            .resumed_item(source)
            .map_or(dest, |item| item.target.as_path());
        if !path_entry_exists(dest) {
            return Ok(Settled::Free(dest.to_owned()));
        }

        let is_staged = dest.ancestors().any(is_active_stage);
        let give_way = || {
            if is_staged {
                remove_copy(dest)
            } else {
                Ok(Settled::Free(unique_sibling_path(dest)?))
            }
        };
        let copy = Stamp::read(dest)?;
        if copy.kind != EntryType::File {
            return if same_link(source, dest) {
                self.finish_resumed_item();
                Ok(Settled::Done(dest.to_owned()))
            } else {
                give_way()
            };
        }

        let metadata =
            fs::metadata(source).map_err(|error| TransferError::from_io(source, &error))?;
        if !metadata.is_file() {
            return give_way();
        }
        let version = Stamp::version_of(&metadata);
        let resume = self.resume.as_ref();
        let written = resume.and_then(|resume| resume.files.get(dest));

        if let Some(finished) = written.and_then(|written| written.finished) {
            if copy.version() == finished.target {
                if version != finished.source {
                    return remove_copy(dest);
                }
                if finished.is_safe {
                    self.start_file(source, metadata.len()).finish_resumed();
                    return Ok(Settled::Done(dest.to_owned()));
                }
            }
        }

        let _turn = self.workers.wait_for_turn(metadata.len());
        let progress = self.start_file(source, metadata.len());
        let is_ours = is_staged
            || resume
                .zip(written)
                .is_some_and(|(resume, written)| resume.is_own_file(dest, written, Some(version)));
        let comparison = compare(source, dest, is_ours, &mut |bytes| {
            progress.confirm_to(bytes);
            self.wait_while_paused();
            self.check_cancel()
        })?;

        if comparison.matching_bytes == metadata.len() && copy.size == metadata.len() {
            if !has_same_details(&metadata, version, dest, copy.version()) {
                let details = File::options()
                    .write(true)
                    .open(dest)
                    .and_then(|file| copy_file_details(source, dest, &file));
                // A read-only copy got its details already.
                if details.is_err() && copy.version() != version {
                    return remove_copy(dest);
                }
            }
            progress.finish_resumed();
        } else if !is_ours && !comparison.has_only_gaps {
            return give_way();
        } else if comparison.matching_bytes >= MIN_KEPT_BYTES && can_be_continued(source) {
            let id = self.note_start(dest);
            if let Err(error) = continue_file(source, dest, comparison.matching_bytes, &progress) {
                let _ = fs::remove_file(dest);
                return Err(TransferError::from_io(dest, &error));
            }
            progress.finish();
            self.note_done(id, version, Stamp::read(dest).ok().as_ref());
            return Ok(Settled::Done(dest.to_owned()));
        } else {
            return remove_copy(dest);
        }

        let id = self.note_start(dest);
        self.note_done(id, version, Stamp::read(dest).ok().as_ref());
        Ok(Settled::Done(dest.to_owned()))
    }

    /// Marks an item as made by this transfer before it is there.
    pub(super) fn note_item(&self, source: &Path, target: &Path) {
        let is_known = self
            .resumed_item(source)
            .is_some_and(|item| item.target == target);
        if !is_known {
            self.write_record(|| Record::Item {
                source: source.to_owned(),
                target: target.to_owned(),
            });
        }
    }

    pub(super) fn write_record(&self, record: impl FnOnce() -> Record) {
        if let Some(journal) = &self.journal {
            journal.write(&record());
        }
    }

    pub(super) fn note_start(&self, target: &Path) -> Option<u32> {
        Some(self.journal.as_ref()?.start_file(target))
    }

    pub(super) fn note_done(&self, id: Option<u32>, source: Version, target: Option<&Stamp>) {
        if let (Some(journal), Some(id), Some(target)) = (&self.journal, id, target) {
            journal.write_later(&Record::Done {
                id,
                at: now_ms(),
                source,
                target: target.version(),
            });
        }
    }
}

fn remove_copy(path: &Path) -> Result<Settled, TransferError> {
    crate::open_folder::remove_item(path, false)
        .map_err(|error| TransferError::from_io(path, &error))?;
    Ok(Settled::Free(path.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::super::journal::Journal;
    use super::super::{
        copy_items_impl, move_items_impl, FileOperationResult, MoveReport, PathResolution,
        UndoRecord,
    };
    use super::*;
    use crate::copy_move_job::CopyMoveJobRequest;

    struct Fixture {
        temp: tempfile::TempDir,
        request: CopyMoveJobRequest,
    }

    impl Fixture {
        fn new(kind: &str) -> Self {
            let temp = tempfile::tempdir().unwrap();
            fs::create_dir(temp.path().join("dest")).unwrap();
            let source = temp.path().join("source");
            fs::create_dir_all(source.join("inner")).unwrap();
            for name in ["a", "b", "inner/c", "inner/d"] {
                fs::write(source.join(name), format!("content of {name}")).unwrap();
            }
            let text = |path: PathBuf| path.to_string_lossy().into_owned();
            let request = CopyMoveJobRequest {
                kind: kind.to_string(),
                source_paths: vec![text(source)],
                destination_path: text(temp.path().join("dest")),
                conflict_resolution: None,
                per_path_resolutions: None,
                job_id: "job".to_string(),
                ignore_free_space: false,
                is_answered: false,
                resume_id: None,
            };
            Self { temp, request }
        }

        fn path(&self, name: &str) -> PathBuf {
            self.temp.path().join(name)
        }

        fn journals(&self) -> PathBuf {
            self.path("journals")
        }

        fn begin(&self) -> TransferTracker {
            let journal = Journal::create(&self.journals(), &self.request).unwrap();
            TransferTracker::default().with_journal(Some(journal), None)
        }

        fn resume(&self) -> TransferTracker {
            let (journal, saved) = Journal::take(&self.journals(), "job").unwrap();
            assert!(saved.has_started());
            TransferTracker::default().with_journal(Some(journal), Some(Resume::new(saved)))
        }

        fn run(&self, tracker: &TransferTracker) -> (FileOperationResult, MoveReport) {
            let request = self.request.clone();
            let mut report = MoveReport::default();
            let result = if request.kind == "move" {
                move_items_impl(
                    request.source_paths,
                    request.destination_path,
                    Some("auto-rename".to_string()),
                    request.per_path_resolutions,
                    &mut report,
                    tracker,
                )
            } else {
                copy_items_impl(
                    request.source_paths,
                    request.destination_path,
                    None,
                    request.per_path_resolutions,
                    tracker,
                )
            };
            (result.0, report)
        }

        fn write_records(&self, records: &[Record]) {
            let journal = Journal::create(&self.journals(), &self.request).unwrap();
            journal.begin_run();
            for record in records {
                journal.write(record);
            }
        }

        /// Forgets that the files were finished, as if the app had stopped while writing them.
        fn forget_finished(&self, names: &[&str]) {
            let path = self.journals().join("job.transfer");
            let text = fs::read_to_string(&path).unwrap();
            let ids: Vec<String> = text
                .lines()
                .filter_map(|line| serde_json::from_str(line).ok())
                .filter_map(|record| match record {
                    Record::Start { id, target, .. }
                        if names.iter().any(|name| target == self.path(name)) =>
                    {
                        Some(format!("\"done\":{{\"id\":{id},"))
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(ids.len(), names.len());
            let kept: Vec<&str> = text
                .lines()
                .filter(|line| !ids.iter().any(|id| line.contains(id)))
                .collect();
            fs::write(&path, kept.join("\n") + "\n{\"start\":{\"id\":9").unwrap();
        }

        fn assert_copied(&self) {
            for name in ["a", "b", "inner/c", "inner/d"] {
                assert_eq!(
                    fs::read_to_string(self.path("dest/source").join(name)).unwrap(),
                    format!("content of {name}")
                );
            }
        }
    }

    fn names_in(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_copy_goes_on_and_can_be_undone_as_a_whole() {
        let fixture = Fixture::new("copy");
        drop({
            let tracker = fixture.begin();
            fixture.run(&tracker);
            tracker
        });
        fs::write(fixture.path("dest/source/a"), b"cont").unwrap();
        fs::remove_file(fixture.path("dest/source/inner/c")).unwrap();
        fixture.forget_finished(&["dest/source/a", "dest/source/inner/c"]);
        let untouched = Stamp::read(&fixture.path("dest/source/b")).unwrap();

        let tracker = fixture.resume();
        let (result, _) = fixture.run(&tracker);

        assert!(result.success, "{:?}", result.error);
        fixture.assert_copied();
        assert_eq!(
            Stamp::read(&fixture.path("dest/source/b")).unwrap(),
            untouched
        );
        assert_eq!(names_in(&fixture.path("dest")), ["source"]);
        assert_eq!(names_in(&fixture.path("dest/source")), ["a", "b", "inner"]);
        assert_eq!(tracker.finished_items(), 4);
        assert_eq!(tracker.new_items(), 2);

        let created = tracker.take_created_items();
        assert_eq!(created.len(), 1);
        tracker.close_journal(false);
        assert!(names_in(&fixture.journals()).is_empty());
        let undo = UndoRecord::Remove(created).keep().unwrap();
        let outcome = super::super::run_undo(undo, &TransferTracker::default()).unwrap();
        assert!(outcome.failures.is_empty(), "{:?}", outcome.failures);
        assert!(!fixture.path("dest/source").exists());
    }

    #[test]
    fn a_file_the_user_changed_is_kept() {
        let fixture = Fixture::new("copy");
        drop({
            let tracker = fixture.begin();
            fixture.run(&tracker);
            tracker
        });
        fs::write(fixture.path("dest/source/a"), b"my own text").unwrap();
        fs::write(fixture.path("source/b"), b"a newer version").unwrap();

        // The journal ends before the change.
        let (journal, saved) = Journal::take(&fixture.journals(), "job").unwrap();
        let mut resume = Resume::new(saved);
        for file in resume.files.values_mut() {
            file.written_until = 0;
        }
        let tracker = TransferTracker::default().with_journal(Some(journal), Some(resume));
        let (result, _) = fixture.run(&tracker);

        assert!(result.success);
        let read = |name: &str| fs::read_to_string(fixture.path(name)).unwrap();
        assert_eq!(read("dest/source/a"), "my own text");
        assert_eq!(read("dest/source/a (1)"), "content of a");
        assert_eq!(read("dest/source/b"), "a newer version");

        // The next run finds the copy under its new name.
        drop(tracker);
        let (result, _) = fixture.run(&fixture.resume());
        assert!(result.success);
        assert_eq!(
            names_in(&fixture.path("dest/source")),
            ["a", "a (1)", "b", "inner"]
        );
    }

    #[test]
    fn a_large_file_goes_on_after_the_part_that_is_right() {
        let temp = tempfile::tempdir().unwrap();
        let (source, dest) = (temp.path().join("source"), temp.path().join("dest"));
        let content: Vec<u8> = (0..MIN_KEPT_BYTES as usize + 5_000_000)
            .map(|index| (index / 7 % 255) as u8 + 1)
            .collect();
        fs::write(&source, &content).unwrap();
        let right = MIN_KEPT_BYTES as usize + 10_000;
        // Windows reserves the space first, so the missing part is empty and not cut off.
        for length in [right, content.len()] {
            let mut part = content[..right].to_vec();
            part.resize(length, 0);
            fs::write(&dest, &part).unwrap();
            let before = Stamp::read(&dest).unwrap();
            let mut tracker = TransferTracker::default();
            tracker.resume = Some(Resume::default());

            assert!(matches!(
                tracker.settle_file(&source, &dest).unwrap(),
                Settled::Done(path) if path == dest
            ));

            assert_eq!(fs::read(&dest).unwrap(), content);
            assert_eq!(tracker.copied_bytes(), content.len() as u64);
            assert_eq!(
                tracker.new_bytes(),
                (content.len() - right / PAGE_BYTES * PAGE_BYTES) as u64
            );
            let after = Stamp::read(&dest).unwrap();
            assert_ne!(before, after);
            assert_eq!(after.version(), Stamp::read(&source).unwrap().version());
        }
    }

    #[test]
    fn an_interrupted_move_keeps_every_source_until_its_copy_is_checked() {
        let fixture = Fixture::new("move");
        let (source, target) = (fixture.path("source"), fixture.path("dest/source"));
        // The app stopped while it removed the sources: "a" is moved, "b" is not whole.
        fs::create_dir_all(target.join("inner")).unwrap();
        let mut records = vec![
            Record::Item {
                source: source.clone(),
                target: target.clone(),
            },
            Record::Copying {
                source: source.clone(),
            },
        ];
        for (id, name) in ["a", "b", "inner/c"].into_iter().enumerate() {
            fs::copy(source.join(name), target.join(name)).unwrap();
            let version = Stamp::read(&source.join(name)).unwrap().version();
            records.push(Record::Start {
                id: id as u32,
                at: now_ms(),
                target: target.join(name),
            });
            records.push(Record::Done {
                id: id as u32,
                at: now_ms(),
                source: version,
                target: Stamp::read(&target.join(name)).unwrap().version(),
            });
        }
        fs::remove_file(source.join("a")).unwrap();
        fs::write(target.join("b"), b"con").unwrap();
        fixture.write_records(&records);

        let tracker = fixture.resume();
        let (result, report) = fixture.run(&tracker);

        assert!(result.success, "{:?}", result.error);
        fixture.assert_copied();
        assert!(!source.exists());
        assert_eq!(report.steps.len(), 1);
        let undo = UndoRecord::of_move(report).unwrap().keep().unwrap();
        super::super::run_undo(undo, &TransferTracker::default()).unwrap();
        assert_eq!(names_in(&source), ["a", "b", "inner"]);
    }

    #[test]
    fn a_source_that_vanished_while_it_was_copied_is_not_called_moved() {
        let fixture = Fixture::new("move");
        let (source, target) = (fixture.path("source"), fixture.path("dest/source"));
        fs::rename(&source, &target).unwrap();
        let item = Record::Item {
            source: source.clone(),
            target,
        };
        fixture.write_records(&[item.clone(), Record::Copying { source }]);
        let (result, _) = fixture.run(&fixture.resume());
        assert!(!result.success);

        fs::remove_dir_all(fixture.journals()).unwrap();
        fixture.write_records(&[item]);
        let (result, report) = fixture.run(&fixture.resume());
        assert!(result.success);
        assert_eq!(report.steps.len(), 1);
    }

    #[test]
    fn an_interrupted_replacement_brings_the_original_back_first() {
        for is_installed in [false, true] {
            let mut fixture = Fixture::new("copy");
            let (source, target) = (fixture.path("source/a"), fixture.path("dest/a"));
            fs::write(&target, b"original").unwrap();
            let text = |path: &Path| path.to_string_lossy().into_owned();
            fixture.request.source_paths = vec![text(&source)];
            fixture.request.per_path_resolutions = Some(vec![PathResolution {
                destination_path: text(&target),
                resolution: "replace".to_string(),
                destination_version: Some(super::super::transfer::review(&target).unwrap()),
            }]);
            let (stage, backup) = (fixture.path("dest/.sfm-1"), fixture.path("dest/.sfm-2"));
            fs::create_dir(&stage).unwrap();
            fs::create_dir(&backup).unwrap();
            fs::copy(&source, stage.join("incoming")).unwrap();
            fs::rename(&target, backup.join("previous")).unwrap();
            if is_installed {
                fs::rename(stage.join("incoming"), &target).unwrap();
            }
            fixture.write_records(&[
                Record::Stage {
                    directory: stage.clone(),
                    source,
                    target: target.clone(),
                },
                Record::Backup {
                    directory: backup,
                    from: stage.join("incoming"),
                    target: target.clone(),
                },
            ]);

            // Without going on, the user has what was there last.
            let (journal, saved) = Journal::take(&fixture.journals(), "job").unwrap();
            let resume = Resume::new(saved);
            let expected: &[u8] = if is_installed {
                b"content of a"
            } else {
                b"original"
            };
            assert_eq!(fs::read(&target).unwrap(), expected);

            let tracker = TransferTracker::default().with_journal(Some(journal), Some(resume));
            let (result, _) = fixture.run(&tracker);
            assert!(result.success, "{:?}", result.error);
            assert_eq!(result.copied_count, Some(1));
            assert!(tracker.has_replaced_items());
            tracker.close_journal(false);
            assert_eq!(fs::read(&target).unwrap(), b"content of a");
            assert_eq!(names_in(&fixture.path("dest")), ["a"]);
        }
    }

    #[test]
    fn discarding_removes_only_what_is_unfinished() {
        let fixture = Fixture::new("copy");
        drop({
            let tracker = fixture.begin();
            fixture.run(&tracker);
            tracker
        });
        fs::write(fixture.path("dest/source/a"), b"cont").unwrap();
        fs::write(fixture.path("dest/source/mine"), b"mine").unwrap();
        fs::create_dir(fixture.path("dest/.sfm-mine")).unwrap();
        fixture.forget_finished(&["dest/source/a", "dest/source/b"]);

        let (journal, saved) = Journal::take(&fixture.journals(), "job").unwrap();
        // Nobody else can take it now.
        assert!(super::super::list_saved(&fixture.journals()).is_empty());
        Resume::new(saved).discard();
        journal.delete();

        assert_eq!(
            names_in(&fixture.path("dest/source")),
            ["b", "inner", "mine"]
        );
        assert!(fixture.path("dest/.sfm-mine").exists());
        assert!(names_in(&fixture.journals()).is_empty());
    }

    /// A destination that works like a FAT drive: no change time, and the others in steps of two
    /// seconds.
    fn use_fat_times(resume: &Resume, offset_ms: i64) {
        let clock = DriveClock {
            offset_ms,
            keeps_change_time: false,
        };
        resume.clock.set(Some(clock)).unwrap();
    }

    fn set_time(path: &Path, time: std::time::SystemTime) {
        let file = File::options().write(true).open(path).unwrap();
        file.set_modified(time).unwrap();
    }

    fn round_up(time: std::time::SystemTime) -> std::time::SystemTime {
        let since = time.duration_since(std::time::UNIX_EPOCH).unwrap();
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(since.as_secs() / 2 * 2 + 2)
    }

    fn modified(path: &Path) -> std::time::SystemTime {
        fs::metadata(path).unwrap().modified().unwrap()
    }

    const DAY: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

    /// A copy that a FAT drive dropped out of. "a" has other content at its full size and "b" too,
    /// but with the time of its source. The user put "inner/c" there and changed "inner/d".
    fn copy_to_fat_drive_that_dropped_out() -> Fixture {
        let fixture = Fixture::new("copy");
        for name in ["a", "b", "inner/c", "inner/d"] {
            let source = fixture.path("source").join(name);
            set_time(&source, std::time::SystemTime::now() - 3 * DAY);
        }
        drop({
            let tracker = fixture.begin();
            fixture.run(&tracker);
            tracker
        });
        let target = |name: &str| fixture.path("dest/source").join(name);
        fs::write(target("a"), b"old rubbish!").unwrap();
        set_time(&target("a"), round_up(modified(&target("a"))));
        fs::write(target("b"), b"old rubbish!").unwrap();
        set_time(&target("b"), round_up(modified(&fixture.path("source/b"))));
        fs::write(target("inner/c"), b"pasted").unwrap();
        set_time(&target("inner/c"), std::time::SystemTime::now() - DAY);
        fs::write(target("inner/d"), b"edited").unwrap();
        set_time(
            &target("inner/d"),
            std::time::SystemTime::now() + std::time::Duration::from_secs(60),
        );
        fixture.forget_finished(&[
            "dest/source/a",
            "dest/source/b",
            "dest/source/inner/c",
            "dest/source/inner/d",
        ]);
        fixture
    }

    #[test]
    fn a_copy_to_a_fat_drive_replaces_only_its_own_damaged_files() {
        let fixture = copy_to_fat_drive_that_dropped_out();
        let tracker = fixture.resume();
        use_fat_times(tracker.resume.as_ref().unwrap(), 0);
        let (result, _) = fixture.run(&tracker);

        assert!(result.success, "{:?}", result.error);
        let target = fixture.path("dest/source");
        assert_eq!(names_in(&target), ["a", "b", "inner"]);
        assert_eq!(
            names_in(&target.join("inner")),
            ["c", "c (1)", "d", "d (1)"]
        );
        for (name, content) in [
            ("a", "content of a"),
            ("b", "content of b"),
            ("inner/c", "pasted"),
            ("inner/c (1)", "content of inner/c"),
            ("inner/d", "edited"),
            ("inner/d (1)", "content of inner/d"),
        ] {
            assert_eq!(fs::read_to_string(target.join(name)).unwrap(), content);
        }
    }

    #[test]
    fn discarding_a_copy_to_a_fat_drive_removes_only_its_own_damaged_files() {
        let fixture = copy_to_fat_drive_that_dropped_out();
        let (_journal, saved) = Journal::take(&fixture.journals(), "job").unwrap();
        let resume = Resume::new(saved);
        use_fat_times(&resume, 0);
        resume.discard();

        assert_eq!(names_in(&fixture.path("dest/source")), ["inner"]);
        let inner = fixture.path("dest/source/inner");
        assert_eq!(fs::read(inner.join("c")).unwrap(), b"pasted");
        assert_eq!(fs::read(inner.join("d")).unwrap(), b"edited");
    }

    #[test]
    fn a_whole_copy_on_a_fat_drive_survives_discarding() {
        let fixture = Fixture::new("copy");
        drop({
            let tracker = fixture.begin();
            fixture.run(&tracker);
            tracker
        });
        let copy = fixture.path("dest/source/a");
        set_time(&copy, round_up(modified(&fixture.path("source/a"))));
        fixture.forget_finished(&["dest/source/a"]);
        let (_journal, saved) = Journal::take(&fixture.journals(), "job").unwrap();
        let resume = Resume::new(saved);
        use_fat_times(&resume, 0);
        resume.discard();
        fixture.assert_copied();
    }

    #[test]
    fn a_drive_with_a_wrong_clock_does_not_hide_whose_file_it_is() {
        for (offset_ms, is_removed) in [(0, false), (-3_600_000, true)] {
            let fixture = Fixture::new("copy");
            drop({
                let tracker = fixture.begin();
                fixture.run(&tracker);
                tracker
            });
            let copy = fixture.path("dest/source/a");
            fs::write(&copy, b"cont").unwrap();
            let hour = std::time::Duration::from_secs(3600);
            set_time(&copy, std::time::SystemTime::now() - hour);
            fixture.forget_finished(&["dest/source/a"]);
            let (_journal, saved) = Journal::take(&fixture.journals(), "job").unwrap();
            let resume = Resume::new(saved);
            use_fat_times(&resume, offset_ms);
            // The test can't set when a file was created, so only the modified time is wrong.
            let file = &resume.files[&copy];
            let clock = resume.clock.get().unwrap().unwrap();
            assert_eq!(
                clock.was_modified_between(&copy, file.written_since, file.written_until),
                is_removed
            );
        }
    }

    #[test]
    fn nothing_is_removed_from_a_drive_that_can_not_be_checked() {
        let fixture = copy_to_fat_drive_that_dropped_out();
        let (_journal, saved) = Journal::take(&fixture.journals(), "job").unwrap();
        let resume = Resume::new(saved);
        resume.clock.set(None).unwrap();
        resume.discard();
        assert_eq!(names_in(&fixture.path("dest/source")), ["a", "b", "inner"]);
    }

    #[test]
    fn files_from_just_before_a_drive_dropped_out_are_checked_again() {
        for has_lost_drive in [false, true] {
            let fixture = Fixture::new("copy");
            drop({
                let tracker = fixture.begin();
                fixture.run(&tracker);
                if has_lost_drive {
                    let journal = tracker.journal.as_ref().unwrap();
                    journal.write(&Record::LostDrive { at: now_ms() + 1 });
                }
                // The copy went on for a while after that.
                tracker.journal.as_ref().unwrap().write(&Record::Beat(
                    super::super::journal::Beat {
                        at: now_ms() + 5 * 60 * 1000,
                        ..Default::default()
                    },
                ));
                tracker
            });
            let copy = fixture.path("dest/source/a");
            let time = modified(&copy);
            fs::write(&copy, b"old rubbish!").unwrap();
            set_time(&copy, time);

            let (result, _) = fixture.run(&fixture.resume());
            assert!(result.success, "{:?}", result.error);
            let content = fs::read_to_string(&copy).unwrap();
            assert_eq!(content == "content of a", has_lost_drive);
            assert_eq!(names_in(&fixture.path("dest/source")), ["a", "b", "inner"]);
        }
    }

    #[test]
    fn a_drive_that_comes_back_before_the_end_was_still_lost() {
        let fixture = Fixture::new("copy");
        let tracker = fixture.begin();
        let source = fixture.path("source/a");
        tracker.fail(&source, None, "broken".to_string());
        assert!(!tracker.has_lost_drive());

        fs::rename(fixture.path("dest"), fixture.path("gone")).unwrap();
        tracker.fail(&source, None, "broken".to_string());
        fs::rename(fixture.path("gone"), fixture.path("dest")).unwrap();
        tracker.fail(&source, None, "broken".to_string());

        assert!(tracker.has_lost_drive());
        tracker.close_journal(true);
        let (_, saved) = Journal::take(&fixture.journals(), "job").unwrap();
        let lost = |record: &&Record| matches!(record, Record::LostDrive { .. });
        assert_eq!(saved.records.iter().filter(lost).count(), 1);
    }

    #[test]
    fn the_clock_of_a_drive_is_read_without_leaving_anything() {
        let folder = tempfile::tempdir().unwrap();
        let clock = DriveClock::read(folder.path()).unwrap();
        assert!(clock.offset_ms.abs() < 60_000);
        assert!(clock.keeps_change_time);
        assert!(names_in(folder.path()).is_empty());
        assert!(DriveClock::read(&folder.path().join("missing")).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_whole_copy_is_checked_without_writing_to_it() {
        use std::os::unix::fs::MetadataExt;
        for has_right_mode in [true, false] {
            let fixture = Fixture::new("copy");
            drop({
                let tracker = fixture.begin();
                fixture.run(&tracker);
                tracker
            });
            let copy = fixture.path("dest/source/a");
            if !has_right_mode {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(&copy, fs::Permissions::from_mode(0o600)).unwrap();
            }
            let changed = |path: &Path| {
                let metadata = fs::metadata(path).unwrap();
                (metadata.ctime(), metadata.ctime_nsec())
            };
            let before = changed(&copy);
            fixture.forget_finished(&["dest/source/a"]);
            std::thread::sleep(std::time::Duration::from_millis(30));

            let (result, _) = fixture.run(&fixture.resume());
            assert!(result.success, "{:?}", result.error);
            fixture.assert_copied();
            assert_eq!(changed(&copy) == before, has_right_mode);
            assert_eq!(
                fs::metadata(&copy).unwrap().permissions(),
                fs::metadata(fixture.path("source/a"))
                    .unwrap()
                    .permissions()
            );
        }
    }

    #[test]
    fn an_interrupted_transfer_is_listed_with_its_missing_drive() {
        let fixture = Fixture::new("copy");
        drop(Journal::create(&fixture.journals(), &fixture.request).unwrap());
        let listed = super::super::list_saved(&fixture.journals());
        assert_eq!(listed.len(), 1);
        assert!(!listed[0].1.has_started());
        assert_eq!(listed[0].1.missing_path(), None);

        fs::remove_dir(fixture.path("dest")).unwrap();
        assert_eq!(
            listed[0].1.missing_path(),
            Some(fixture.request.destination_path.as_str())
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_name_that_is_not_unicode_survives_the_journal() {
        use std::os::unix::ffi::OsStrExt;
        let record = Record::Copying {
            source: std::ffi::OsStr::from_bytes(b"/tmp/\xff\n").into(),
        };
        let line = serde_json::to_string(&record).unwrap();
        assert_eq!(serde_json::from_str::<Record>(&line).unwrap(), record);
    }
}
