// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use crate::device_removal;
use crate::dir_size::lower_current_thread_priority;
use crate::utils::normalize_path;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tantivy::{Index, IndexReader};

use super::ignore::{builtin_ignored_paths, find_scan_root, IgnoredPathMatcher};
use super::index::{
    calculate_dir_size, cleanup_orphan_index_dirs, clear_index, create_index_writer,
    global_search_dir, index_dir, open_or_create_index, read_meta, validate_index, write_meta,
    GlobalSearchMeta, SCHEMA_VERSION,
};
use super::state::{
    now_millis, GlobalSearchIndexFields, GlobalSearchState, IndexedScanSettings,
    GLOBAL_SEARCH_STATE,
};
use super::sync::{
    depth_below_root, is_path_indexed, sync_folder, walk_indexable_entries, FolderSyncScope,
    IndexUpdater, SyncReach, WalkScope, INDEX_WRITE_LOCK,
};
use super::types::{
    GlobalSearchDriveScanError, GlobalSearchScanOutcome, GlobalSearchScanPhase,
    GlobalSearchSettings, GlobalSearchStatus,
};

const STATUS_UPDATE_INTERVAL: u64 = 500;
/// A first scan indexes every drive this deep before going deeper, so search works within
/// seconds while the rest is filled in.
const SHALLOW_STAGE_DEPTH: usize = 4;
const FOLDER_SYNC_QUIET_PERIOD: Duration = Duration::from_millis(1500);
const FOLDER_SYNC_MAX_WAIT: Duration = Duration::from_secs(10);

fn meta_from_status(state: &GlobalSearchState) -> GlobalSearchMeta {
    GlobalSearchMeta {
        last_scan_time: state.status.last_scan_time,
        indexed_item_count: state.status.indexed_item_count,
        schema_version: SCHEMA_VERSION,
        last_scan_outcome: state.status.last_scan_outcome.clone(),
        last_scan_reason: state.status.last_scan_reason.clone(),
        last_scan_started_time: state.status.last_scan_started_time,
        last_scan_finished_time: state.status.last_scan_finished_time,
        last_scan_duration_ms: state.status.last_scan_duration_ms,
        last_scan_indexed_item_count: state.status.last_scan_indexed_item_count,
        last_scan_error: state.status.last_scan_error.clone(),
        indexed_drive_roots: state.status.indexed_drive_roots.clone(),
        indexed_scan_depth: state
            .indexed_scan_settings
            .as_ref()
            .map(|settings| settings.scan_depth),
        indexed_ignored_paths: state
            .indexed_scan_settings
            .as_ref()
            .map(|settings| settings.ignored_paths.clone()),
    }
}

fn scan_outcome_for_result(result_succeeded: bool, was_cancelled: bool) -> GlobalSearchScanOutcome {
    if was_cancelled {
        GlobalSearchScanOutcome::Canceled
    } else if result_succeeded {
        GlobalSearchScanOutcome::Completed
    } else {
        GlobalSearchScanOutcome::Failed
    }
}

/// The index's own folder changes with every commit; indexing it would make each folder
/// sync of it produce another commit.
fn scan_ignored_matcher(base_dir: &Path, user_ignored_paths: &[String]) -> IgnoredPathMatcher {
    let ignored_paths: Vec<String> = user_ignored_paths
        .iter()
        .cloned()
        .chain(builtin_ignored_paths())
        .collect();
    IgnoredPathMatcher::new(&ignored_paths).excluding_folder(&global_search_dir(base_dir))
}

fn publish_index_status(
    state: &mut GlobalSearchState,
    base_dir: &Path,
    reader: &IndexReader,
    index_size_bytes: Option<u64>,
) {
    let doc_count = reader.searcher().num_docs();
    state.status.indexed_item_count = doc_count;
    state.status.is_index_valid = doc_count > 0;
    if let Some(index_size_bytes) = index_size_bytes {
        state.status.index_size_bytes = index_size_bytes;
    }
    let _ = write_meta(base_dir, &meta_from_status(state));
}

pub fn global_search_init(app: tauri::AppHandle) -> Result<GlobalSearchStatus, String> {
    let base_dir =
        crate::app_dirs::app_data_dir(&app).map_err(|error: tauri::Error| error.to_string())?;

    cleanup_orphan_index_dirs(&base_dir);

    let index_path = index_dir(&base_dir);
    let is_valid = validate_index(&index_path, &base_dir);

    if !is_valid {
        let _ = clear_index(&index_path);
    }

    let (index, reader, fields) = open_or_create_index(&index_path)?;

    let indexed_item_count = reader.searcher().num_docs();
    let index_size = calculate_dir_size(&index_path);
    let meta = read_meta(&base_dir).filter(|_| is_valid);

    let mut state = GLOBAL_SEARCH_STATE
        .write()
        .map_err(|error| error.to_string())?;

    state.status.indexed_item_count = indexed_item_count;
    state.status.index_size_bytes = index_size;
    state.status.last_scan_time = meta.as_ref().and_then(|meta| meta.last_scan_time);
    state.status.last_scan_outcome = meta
        .as_ref()
        .and_then(|meta| meta.last_scan_outcome.clone());
    state.status.last_scan_reason = meta.as_ref().and_then(|meta| meta.last_scan_reason.clone());
    state.status.last_scan_started_time =
        meta.as_ref().and_then(|meta| meta.last_scan_started_time);
    state.status.last_scan_finished_time =
        meta.as_ref().and_then(|meta| meta.last_scan_finished_time);
    state.status.last_scan_duration_ms = meta.as_ref().and_then(|meta| meta.last_scan_duration_ms);
    state.status.last_scan_indexed_item_count = meta
        .as_ref()
        .and_then(|meta| meta.last_scan_indexed_item_count);
    state.status.last_scan_error = meta.as_ref().and_then(|meta| meta.last_scan_error.clone());
    state.status.indexed_drive_roots = meta
        .as_ref()
        .map(|meta| meta.indexed_drive_roots.clone())
        .unwrap_or_default();
    state.indexed_scan_settings = meta.as_ref().and_then(|meta| {
        Some(IndexedScanSettings {
            scan_depth: meta.indexed_scan_depth?,
            ignored_paths: meta.indexed_ignored_paths.clone()?,
        })
    });
    state.status.is_index_valid = is_valid && indexed_item_count > 0;
    state.status.scan_phase = GlobalSearchScanPhase::Idle;
    state.status.scan_reason = None;
    state.status.scan_indexed_item_count = 0;
    state.status.current_scan_path = None;
    state.index = Some(index);
    state.reader = Some(reader);
    state.fields = Some(fields);
    state.base_dir = Some(base_dir);

    Ok(state.status.clone())
}

pub fn global_search_get_status() -> Result<GlobalSearchStatus, String> {
    let state = GLOBAL_SEARCH_STATE
        .read()
        .map_err(|error| error.to_string())?;
    Ok(state.status.clone())
}

pub fn global_search_cancel_scan() -> Result<(), String> {
    let mut state = GLOBAL_SEARCH_STATE
        .write()
        .map_err(|error| error.to_string())?;
    if state.status.is_scan_in_progress && !state.status.is_committing {
        state.cancel_flag.store(true, Ordering::SeqCst);
        state.status.scan_phase = GlobalSearchScanPhase::Canceling;
    }
    Ok(())
}

fn should_skip_commit_after_failed_scan(
    valid_drive_count: usize,
    indexed_drive_roots: &[String],
    errors: &[GlobalSearchDriveScanError],
) -> bool {
    valid_drive_count > 0 && indexed_drive_roots.is_empty() && errors.len() == valid_drive_count
}

struct LiveIndex {
    index: Index,
    reader: IndexReader,
    fields: GlobalSearchIndexFields,
    has_usable_entries: bool,
}

fn live_index(index_path: &Path) -> Result<LiveIndex, String> {
    let mut state = GLOBAL_SEARCH_STATE
        .write()
        .map_err(|error| error.to_string())?;

    if let (Some(index), Some(reader), Some(fields)) =
        (state.index.clone(), state.reader.clone(), state.fields)
    {
        return Ok(LiveIndex {
            index,
            reader,
            fields,
            has_usable_entries: state.status.is_index_valid,
        });
    }

    let (index, reader, fields) = open_or_create_index(index_path)?;
    state.index = Some(index.clone());
    state.reader = Some(reader.clone());
    state.fields = Some(fields);

    Ok(LiveIndex {
        index,
        reader,
        fields,
        has_usable_entries: false,
    })
}

fn update_scan_progress(visited_count: u64, current_path: &str) {
    if !visited_count.is_multiple_of(STATUS_UPDATE_INTERVAL) {
        return;
    }
    if let Ok(mut state) = GLOBAL_SEARCH_STATE.write() {
        state.status.scan_indexed_item_count = visited_count;
        state.status.current_scan_path = Some(current_path.to_string());
    }
}

fn finish_drive_scan(visited_count: u64) {
    if let Ok(mut state) = GLOBAL_SEARCH_STATE.write() {
        state.status.scanned_drives_count += 1;
        state.status.scan_indexed_item_count = visited_count;
    }
}

fn scan_drive(
    root: &str,
    depth_range: (usize, usize),
    ignored_matcher: &IgnoredPathMatcher,
    updater: &IndexUpdater,
    cancel_flag: &AtomicBool,
) -> Result<(), GlobalSearchDriveScanError> {
    let root_string = normalize_path(root);

    if let Err(error) = std::fs::read_dir(root) {
        return Err(GlobalSearchDriveScanError {
            drive_root: root_string,
            message: error.to_string(),
        });
    }

    if let Ok(mut state) = GLOBAL_SEARCH_STATE.write() {
        state.status.current_drive_root = Some(root_string.clone());
    }

    let _removal_subscription =
        device_removal::subscribe(Path::new(root), Arc::new(device_removal::Scan));
    let (min_depth, max_depth) = depth_range;
    walk_indexable_entries(
        Path::new(root),
        &WalkScope {
            scan_root: &root_string,
            min_depth,
            max_depth,
            ignored_matcher,
            cancel_flag,
        },
        |entry, path_string| {
            updater.record_entry(entry, &path_string);
            update_scan_progress(updater.visited_count(), &path_string);
        },
    );

    // The indexed entries of a drive that failed are kept.
    if device_removal::is_being_removed(Path::new(root)) {
        return Err(GlobalSearchDriveScanError {
            drive_root: root_string,
            message: "The drive is being ejected".to_string(),
        });
    }

    Ok(())
}

fn scan_stage_drives(
    drive_roots: &[String],
    depth_range: (usize, usize),
    parallel: bool,
    ignored_matcher: &IgnoredPathMatcher,
    updater: &IndexUpdater,
    cancel_flag: &AtomicBool,
) -> Vec<(String, Result<(), GlobalSearchDriveScanError>)> {
    if parallel && drive_roots.len() > 1 {
        return std::thread::scope(|scope| {
            let handles: Vec<_> = drive_roots
                .iter()
                .map(|root| {
                    scope.spawn(move || {
                        lower_current_thread_priority();
                        let result =
                            scan_drive(root, depth_range, ignored_matcher, updater, cancel_flag);
                        finish_drive_scan(updater.visited_count());
                        (root.clone(), result)
                    })
                })
                .collect();

            handles
                .into_iter()
                .filter_map(|handle| handle.join().ok())
                .collect()
        });
    }

    let mut results = Vec::new();
    for root in drive_roots {
        if cancel_flag.load(Ordering::SeqCst) {
            break;
        }
        let result = scan_drive(root, depth_range, ignored_matcher, updater, cancel_flag);
        finish_drive_scan(updater.visited_count());
        results.push((root.clone(), result));
    }
    results
}

struct ScanResult {
    indexed_drive_roots: Vec<String>,
    reader: IndexReader,
}

fn run_scan(
    base_dir: &Path,
    index_path: &Path,
    settings: &GlobalSearchSettings,
    cancel_flag: &AtomicBool,
) -> Result<ScanResult, String> {
    let _write_guard = INDEX_WRITE_LOCK
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let live = live_index(index_path)?;
    let writer = create_index_writer(&live.index)?;
    let is_first_build = !live.has_usable_entries;

    if is_first_build {
        writer
            .delete_all_documents()
            .map_err(|error| error.to_string())?;
    }

    let commit_base_dir = base_dir.to_path_buf();
    let mut updater = IndexUpdater::new(
        writer,
        live.reader.clone(),
        live.fields,
        Box::new(move |reader| {
            if let Ok(mut state) = GLOBAL_SEARCH_STATE.write() {
                publish_index_status(&mut state, &commit_base_dir, reader, None);
            }
        }),
    );
    let searcher_before_scan = live.reader.searcher();

    if !is_first_build {
        updater.load_indexed_entries(&searcher_before_scan)?;
    }

    let ignored_matcher = scan_ignored_matcher(base_dir, &settings.ignored_paths);
    let valid_drive_roots: Vec<String> = settings
        .drive_roots
        .iter()
        .filter(|root| Path::new(root).is_dir())
        .cloned()
        .collect();

    if valid_drive_roots.is_empty() {
        return Err("No valid drives found to scan".to_string());
    }

    let scan_depth = settings.scan_depth.max(1);
    let depth_ranges = if is_first_build && scan_depth > SHALLOW_STAGE_DEPTH {
        vec![
            (1, SHALLOW_STAGE_DEPTH),
            (SHALLOW_STAGE_DEPTH + 1, scan_depth),
        ]
    } else {
        vec![(1, scan_depth)]
    };

    if let Ok(mut state) = GLOBAL_SEARCH_STATE.write() {
        state.status.total_drives_count = (valid_drive_roots.len() * depth_ranges.len()) as u32;
    }

    let mut readable_drive_roots = valid_drive_roots.clone();
    let mut errors: Vec<GlobalSearchDriveScanError> = Vec::new();

    for depth_range in depth_ranges {
        if cancel_flag.load(Ordering::SeqCst) {
            break;
        }

        let stage_results = scan_stage_drives(
            &readable_drive_roots,
            depth_range,
            settings.parallel_scan,
            &ignored_matcher,
            &updater,
            cancel_flag,
        );

        for (root, result) in stage_results {
            if let Err(error) = result {
                readable_drive_roots.retain(|readable_root| readable_root != &root);
                errors.push(error);
            }
        }

        updater.commit()?;
    }

    let indexed_drive_roots: Vec<String> = readable_drive_roots
        .iter()
        .map(|root| normalize_path(root))
        .collect();
    let failed_drive_roots: Vec<String> = errors
        .iter()
        .map(|error| error.drive_root.clone())
        .collect();
    let was_cancelled = cancel_flag.load(Ordering::SeqCst);
    let all_drives_failed = should_skip_commit_after_failed_scan(
        valid_drive_roots.len(),
        &indexed_drive_roots,
        &errors,
    );

    if let Ok(mut state) = GLOBAL_SEARCH_STATE.write() {
        state.status.drive_scan_errors = errors;
        state.status.current_drive_root = None;
        if !was_cancelled {
            state.status.is_committing = true;
            state.status.scan_phase = GlobalSearchScanPhase::Committing;
        }
    }

    if !is_first_build && !was_cancelled && !all_drives_failed {
        updater.remove_unseen_entries(&searcher_before_scan, |path| {
            find_scan_root(&failed_drive_roots, path).is_some()
        })?;
    }

    drop(searcher_before_scan);
    updater.finish()?;

    if was_cancelled {
        return Err("Scan cancelled".to_string());
    }

    if all_drives_failed {
        return Err("All selected drives failed to scan".to_string());
    }

    Ok(ScanResult {
        indexed_drive_roots,
        reader: live.reader,
    })
}

pub async fn global_search_start_scan(
    app: tauri::AppHandle,
    settings: GlobalSearchSettings,
) -> Result<(), String> {
    let scan_started_time = now_millis();
    let scan_reason = settings.scan_reason.clone();

    {
        let mut state = GLOBAL_SEARCH_STATE
            .write()
            .map_err(|error| error.to_string())?;
        if state.status.is_scan_in_progress {
            return Ok(());
        }
        state.status.is_scan_in_progress = true;
        state.status.is_parallel_scan = settings.parallel_scan && settings.drive_roots.len() > 1;
        state.status.scan_phase = GlobalSearchScanPhase::Scanning;
        state.status.scan_reason = Some(scan_reason.clone());
        state.status.current_drive_root = None;
        state.status.current_scan_path = None;
        state.status.scan_indexed_item_count = 0;
        state.status.drive_scan_errors = vec![];
        state.status.scanned_drives_count = 0;
        state.status.total_drives_count = settings.drive_roots.len() as u32;
        state.status.last_scan_error = None;
        state.cancel_flag.store(false, Ordering::SeqCst);
    }

    let base_dir =
        crate::app_dirs::app_data_dir(&app).map_err(|error: tauri::Error| error.to_string())?;
    let index_path = index_dir(&base_dir);

    let cancel_flag = {
        let state = GLOBAL_SEARCH_STATE
            .read()
            .map_err(|error| error.to_string())?;
        state.cancel_flag.clone()
    };

    let spawn_result = std::thread::Builder::new()
        .name("global-search-scan".to_string())
        .spawn(move || {
            lower_current_thread_priority();
            let result = run_scan(&base_dir, &index_path, &settings, &cancel_flag);
            finish_scan(
                &base_dir,
                &index_path,
                &settings,
                scan_reason,
                scan_started_time,
                result,
            );
        });

    if let Err(error) = spawn_result {
        if let Ok(mut state) = GLOBAL_SEARCH_STATE.write() {
            state.status.is_scan_in_progress = false;
            state.status.scan_phase = GlobalSearchScanPhase::Idle;
        }
        return Err(error.to_string());
    }

    Ok(())
}

fn finish_scan(
    base_dir: &Path,
    index_path: &Path,
    settings: &GlobalSearchSettings,
    scan_reason: super::types::GlobalSearchScanReason,
    scan_started_time: u64,
    result: Result<ScanResult, String>,
) {
    let Ok(mut state) = GLOBAL_SEARCH_STATE.write() else {
        return;
    };

    let scan_finished_time = now_millis();
    let progress_doc_count = state.status.scan_indexed_item_count;
    let was_cancelled = state.cancel_flag.load(Ordering::SeqCst);
    let scan_outcome = scan_outcome_for_result(result.is_ok(), was_cancelled);

    state.status.is_scan_in_progress = false;
    state.status.is_committing = false;
    state.status.is_parallel_scan = false;
    state.status.scan_phase = GlobalSearchScanPhase::Idle;
    state.status.scan_reason = None;
    state.status.current_drive_root = None;
    state.status.current_scan_path = None;
    state.status.last_scan_outcome = Some(scan_outcome.clone());
    state.status.last_scan_reason = Some(scan_reason);
    state.status.last_scan_started_time = Some(scan_started_time);
    state.status.last_scan_finished_time = Some(scan_finished_time);
    state.status.last_scan_duration_ms = Some(scan_finished_time.saturating_sub(scan_started_time));
    state.status.last_scan_indexed_item_count = Some(progress_doc_count);
    state.status.last_scan_error = match (&scan_outcome, &result) {
        (GlobalSearchScanOutcome::Failed, Err(error)) => Some(error.clone()),
        _ => None,
    };
    state.status.scan_indexed_item_count = 0;

    let index_size = Some(calculate_dir_size(index_path));

    match result {
        Ok(scan_result) => {
            state.status.indexed_drive_roots = scan_result.indexed_drive_roots;
            state.status.last_scan_time = Some(scan_finished_time);
            state.indexed_scan_settings = Some(IndexedScanSettings {
                scan_depth: settings.scan_depth.max(1),
                ignored_paths: settings.ignored_paths.clone(),
            });
            publish_index_status(&mut state, base_dir, &scan_result.reader, index_size);
            state.status.last_scan_indexed_item_count = Some(state.status.indexed_item_count);
        }
        Err(_) => {
            if let Some(reader) = state.reader.clone() {
                publish_index_status(&mut state, base_dir, &reader, index_size);
            }
        }
    }
}

struct PendingFolderSyncs {
    folders: BTreeMap<String, SyncReach>,
    first_queued_at: Option<Instant>,
    last_queued_at: Option<Instant>,
    is_worker_running: bool,
}

impl PendingFolderSyncs {
    /// How long to wait before syncing: until changes stop for a moment, but no longer than
    /// the max wait, so a folder that keeps changing does not hold back the others.
    fn time_until_due(&self) -> Duration {
        let quiet_for = self
            .last_queued_at
            .map_or(FOLDER_SYNC_QUIET_PERIOD, |queued_at| queued_at.elapsed());
        let waited_for = self
            .first_queued_at
            .map_or(FOLDER_SYNC_MAX_WAIT, |queued_at| queued_at.elapsed());

        FOLDER_SYNC_QUIET_PERIOD
            .saturating_sub(quiet_for)
            .min(FOLDER_SYNC_MAX_WAIT.saturating_sub(waited_for))
    }
}

static PENDING_FOLDER_SYNCS: Mutex<PendingFolderSyncs> = Mutex::new(PendingFolderSyncs {
    folders: BTreeMap::new(),
    first_queued_at: None,
    last_queued_at: None,
    is_worker_running: false,
});

/// Bursts are batched, and the work waits for a running scan to finish.
fn queue_folders(folders: impl IntoIterator<Item = (String, SyncReach)>) {
    let mut pending = PENDING_FOLDER_SYNCS
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    let mut queued_any = false;

    for (folder, reach) in folders {
        let queued_reach = pending.folders.entry(folder).or_insert(reach);
        *queued_reach = (*queued_reach).max(reach);
        queued_any = true;
    }

    if !queued_any {
        return;
    }

    let now = Instant::now();
    pending.first_queued_at.get_or_insert(now);
    pending.last_queued_at = Some(now);

    if pending.is_worker_running {
        return;
    }

    let spawn_result = std::thread::Builder::new()
        .name("global-search-folder-sync".to_string())
        .spawn(run_folder_sync_worker);
    pending.is_worker_running = spawn_result.is_ok();
}

fn queued_folder_paths<I, P>(
    folders: I,
    reach: SyncReach,
) -> impl Iterator<Item = (String, SyncReach)>
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    folders.into_iter().filter_map(move |folder| {
        folder
            .as_ref()
            .to_str()
            .map(|folder_text| (normalize_path(folder_text), reach))
    })
}

/// For folders whose own entries changed, such as the destination of a copy, the parent of a
/// deleted item, or a watched folder.
pub fn queue_folder_sync<I, P>(folders: I)
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    queue_folders(queued_folder_paths(folders, SyncReach::ChangedFolders));
}

/// For folders that may have changed at any depth, such as a folder merged by a copy.
pub fn queue_subtree_sync<I, P>(folders: I)
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    queue_folders(queued_folder_paths(folders, SyncReach::WholeTree));
}

pub fn queue_parent_folder_sync<I, P>(paths: I)
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    let parents: Vec<PathBuf> = paths
        .into_iter()
        .filter_map(|path| path.as_ref().parent().map(Path::to_path_buf))
        .collect();
    queue_folder_sync(parents);
}

fn run_folder_sync_worker() {
    lower_current_thread_priority();

    loop {
        let folders = {
            let mut pending = PENDING_FOLDER_SYNCS
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let time_until_due = pending.time_until_due();

            if !time_until_due.is_zero() {
                drop(pending);
                std::thread::sleep(time_until_due);
                continue;
            }

            if pending.folders.is_empty() {
                pending.is_worker_running = false;
                return;
            }

            pending.first_queued_at = None;
            std::mem::take(&mut pending.folders)
        };

        match sync_folders(&folders) {
            Ok(FolderSyncOutcome::Done) => {}
            Ok(FolderSyncOutcome::ScanRunning) => queue_folders(folders),
            Err(error) => {
                log::warn!("Failed to update the search index for changed folders: {error}");
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum FolderSyncOutcome {
    Done,
    /// A scan holds or is about to hold the index; its settings and drive roots are only
    /// final once it finishes, so the folders are synced after it.
    ScanRunning,
}

fn sync_folders(folders: &BTreeMap<String, SyncReach>) -> Result<FolderSyncOutcome, String> {
    let _write_guard = INDEX_WRITE_LOCK
        .lock()
        .unwrap_or_else(PoisonError::into_inner);

    let (index, reader, fields, base_dir, indexed_drive_roots, scan_settings) = {
        let state = GLOBAL_SEARCH_STATE
            .read()
            .map_err(|error| error.to_string())?;
        if state.status.is_scan_in_progress {
            return Ok(FolderSyncOutcome::ScanRunning);
        }
        let (Some(index), Some(reader), Some(fields), Some(base_dir), Some(scan_settings)) = (
            state.index.clone(),
            state.reader.clone(),
            state.fields,
            state.base_dir.clone(),
            state.indexed_scan_settings.clone(),
        ) else {
            return Ok(FolderSyncOutcome::Done);
        };
        if !state.status.is_index_valid {
            return Ok(FolderSyncOutcome::Done);
        }
        (
            index,
            reader,
            fields,
            base_dir,
            state.status.indexed_drive_roots.clone(),
            scan_settings,
        )
    };

    let ignored_matcher = scan_ignored_matcher(&base_dir, &scan_settings.ignored_paths);
    let writer = create_index_writer(&index)?;
    let searcher = reader.searcher();
    let mut written_count = 0;

    for (queued_folder, reach) in folders {
        // Indexed paths keep the casing on disk, so the resolved path is preferred; it is
        // only used when it stays under an indexed drive, since resolving can leave the
        // scanned tree through a link, as /var does on macOS.
        let Some(canonical_folder) = dunce::canonicalize(queued_folder)
            .ok()
            .filter(|folder| folder.is_dir())
            .and_then(|folder| folder.to_str().map(normalize_path))
        else {
            continue;
        };
        let given_folder = normalize_path(queued_folder);
        let Some((folder, scan_root)) =
            [canonical_folder, given_folder]
                .into_iter()
                .find_map(|folder| {
                    find_scan_root(&indexed_drive_roots, &folder)
                        .map(|scan_root| (folder, scan_root))
                })
        else {
            continue;
        };
        let folder_depth = depth_below_root(scan_root, &folder);

        if folder_depth >= scan_settings.scan_depth
            || ignored_matcher.is_ignored(scan_root, &folder)
        {
            continue;
        }

        let parent_is_queued = Path::new(&folder)
            .parent()
            .and_then(Path::to_str)
            .is_some_and(|parent| folders.contains_key(&normalize_path(parent)));

        if parent_is_queued && !is_path_indexed(&searcher, &fields, &folder)? {
            continue;
        }

        written_count += sync_folder(
            &writer,
            &searcher,
            &fields,
            &folder,
            &FolderSyncScope {
                scan_root,
                remaining_depth: scan_settings.scan_depth - folder_depth,
                ignored_matcher: &ignored_matcher,
                reach: *reach,
            },
        )?;
    }

    drop(searcher);

    if written_count == 0 {
        return Ok(FolderSyncOutcome::Done);
    }

    let mut writer = writer;
    writer.commit().map_err(|error| error.to_string())?;
    writer
        .wait_merging_threads()
        .map_err(|error| error.to_string())?;
    reader.reload().map_err(|error| error.to_string())?;

    if let Ok(mut state) = GLOBAL_SEARCH_STATE.write() {
        publish_index_status(&mut state, &base_dir, &reader, None);
    }

    Ok(FolderSyncOutcome::Done)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_operations::tests::try_symlink_dir;
    use crate::global_search::query::{
        global_search_query_blocking, global_search_query_paths_blocking,
    };
    use crate::global_search::types::{
        GlobalSearchFilter, GlobalSearchQueryOptions, GlobalSearchResultEntry,
        GlobalSearchScanReason,
    };
    use once_cell::sync::Lazy;
    use std::sync::{Arc, Mutex as StdMutex};
    use tempfile::TempDir;

    static GLOBAL_SEARCH_TEST_LOCK: Lazy<StdMutex<()>> = Lazy::new(|| StdMutex::new(()));

    fn lock_global_search_state() -> std::sync::MutexGuard<'static, ()> {
        GLOBAL_SEARCH_TEST_LOCK
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn idle_status() -> GlobalSearchStatus {
        GlobalSearchStatus {
            is_scan_in_progress: false,
            is_committing: false,
            is_parallel_scan: false,
            scan_phase: GlobalSearchScanPhase::Idle,
            scan_reason: None,
            last_scan_time: None,
            last_scan_outcome: None,
            last_scan_reason: None,
            last_scan_started_time: None,
            last_scan_finished_time: None,
            last_scan_duration_ms: None,
            last_scan_indexed_item_count: None,
            last_scan_error: None,
            indexed_item_count: 0,
            scan_indexed_item_count: 0,
            indexed_drive_roots: vec![],
            index_size_bytes: 0,
            current_drive_root: None,
            current_scan_path: None,
            drive_scan_errors: vec![],
            is_index_valid: false,
            scanned_drives_count: 0,
            total_drives_count: 0,
        }
    }

    struct TestDrive {
        drive_temp: TempDir,
        _index_temp: TempDir,
        root: String,
        base_dir: PathBuf,
        index_path: PathBuf,
    }

    impl TestDrive {
        fn new() -> Self {
            Self::with_app_data(false)
        }

        fn with_app_data(is_app_data_on_drive: bool) -> Self {
            let drive_temp = TempDir::new().unwrap();
            let index_temp = TempDir::new().unwrap();
            let base_dir = if is_app_data_on_drive {
                drive_temp.path().join("app")
            } else {
                index_temp.path().to_path_buf()
            };
            let index_path = index_dir(&base_dir);
            let (index, reader, fields) = open_or_create_index(&index_path).unwrap();

            let mut state = GLOBAL_SEARCH_STATE.write().unwrap();
            state.status = idle_status();
            state.index = Some(index);
            state.reader = Some(reader);
            state.fields = Some(fields);
            state.indexed_scan_settings = None;
            state.base_dir = Some(base_dir.clone());
            state.cancel_flag.store(false, Ordering::SeqCst);

            Self {
                root: normalize_path(&drive_temp.path().to_string_lossy()),
                drive_temp,
                _index_temp: index_temp,
                base_dir,
                index_path,
            }
        }

        fn path(&self, relative_path: &str) -> PathBuf {
            Path::new(&self.root).join(relative_path)
        }

        fn write_file(&self, relative_path: &str, contents: &str) {
            let path = self.path(relative_path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        }

        fn scan(&self, scan_depth: usize) {
            let settings = GlobalSearchSettings {
                scan_depth,
                ignored_paths: vec![],
                drive_roots: vec![self.root.clone()],
                parallel_scan: false,
                scan_reason: GlobalSearchScanReason::Manual,
            };
            let cancel_flag = AtomicBool::new(false);
            let result = run_scan(&self.base_dir, &self.index_path, &settings, &cancel_flag);
            assert!(result.is_ok(), "{:?}", result.as_ref().err());
            finish_scan(
                &self.base_dir,
                &self.index_path,
                &settings,
                GlobalSearchScanReason::Manual,
                now_millis(),
                result,
            );
        }

        fn paths_on_disk(&self) -> Vec<String> {
            let mut paths: Vec<String> = walkdir::WalkDir::new(&self.root)
                .min_depth(1)
                .into_iter()
                .filter_map(Result::ok)
                .map(|entry| normalize_path(&entry.path().to_string_lossy()))
                .collect();
            paths.sort();
            paths
        }
    }

    fn indexed_size(path: &Path) -> Option<u64> {
        let state = GLOBAL_SEARCH_STATE.read().unwrap();
        let fields = state.fields.unwrap();
        let searcher = state.reader.as_ref().unwrap().searcher();
        let query = tantivy::query::TermQuery::new(
            tantivy::Term::from_field_text(fields.path, &normalize_path(&path.to_string_lossy())),
            tantivy::schema::IndexRecordOption::Basic,
        );
        let addresses = searcher
            .search(&query, &tantivy::collector::DocSetCollector)
            .unwrap();
        assert!(addresses.len() <= 1, "{path:?} is indexed more than once");
        let document: tantivy::TantivyDocument = searcher.doc(*addresses.iter().next()?).unwrap();
        document
            .get_first(fields.size)
            .and_then(|value| tantivy::schema::Value::as_u64(&value))
    }

    fn indexed_paths() -> Vec<String> {
        let state = GLOBAL_SEARCH_STATE.read().unwrap();
        let reader = state.reader.as_ref().unwrap();
        let fields = state.fields.unwrap();
        let searcher = reader.searcher();
        let mut paths: Vec<String> = searcher
            .search(
                &tantivy::query::AllQuery,
                &tantivy::collector::DocSetCollector,
            )
            .unwrap()
            .into_iter()
            .filter_map(|address| {
                let document: tantivy::TantivyDocument = searcher.doc(address).ok()?;
                document
                    .get_first(fields.path)
                    .and_then(|value| tantivy::schema::Value::as_str(&value))
                    .map(str::to_string)
            })
            .collect();
        paths.sort();
        paths
    }

    #[test]
    fn publishing_an_empty_index_clears_the_valid_flag_and_persists_meta() {
        let temp = TempDir::new().unwrap();
        let base_dir = temp.path();
        let (_, reader, _) = open_or_create_index(&index_dir(base_dir)).unwrap();
        let mut state = GlobalSearchState {
            status: GlobalSearchStatus {
                indexed_item_count: 999,
                is_index_valid: true,
                indexed_drive_roots: vec!["C:/".to_string()],
                ..idle_status()
            },
            index: None,
            reader: None,
            fields: None,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            indexed_scan_settings: None,
            base_dir: None,
        };

        publish_index_status(&mut state, base_dir, &reader, Some(0));

        assert!(!state.status.is_index_valid);
        assert_eq!(state.status.indexed_item_count, 0);
        let meta = read_meta(base_dir).expect("meta written");
        assert_eq!(meta.indexed_item_count, 0);
        assert_eq!(meta.indexed_drive_roots, vec!["C:/".to_string()]);
    }

    #[test]
    fn cancel_scan_sets_cancel_flag_and_canceling_phase() {
        let _lock_guard = lock_global_search_state();

        {
            let mut state = GLOBAL_SEARCH_STATE.write().unwrap();
            state.status.is_scan_in_progress = true;
            state.status.is_committing = false;
            state.status.scan_phase = GlobalSearchScanPhase::Scanning;
            state.cancel_flag.store(false, Ordering::SeqCst);
        }

        global_search_cancel_scan().unwrap();

        let state = GLOBAL_SEARCH_STATE.read().unwrap();
        assert!(state.cancel_flag.load(Ordering::SeqCst));
        assert_eq!(state.status.scan_phase, GlobalSearchScanPhase::Canceling);
        drop(state);

        let mut state = GLOBAL_SEARCH_STATE.write().unwrap();
        state.status.is_scan_in_progress = false;
        state.status.scan_phase = GlobalSearchScanPhase::Idle;
        state.cancel_flag.store(false, Ordering::SeqCst);
    }

    #[test]
    fn cancel_scan_does_not_cancel_committing_scan() {
        let _lock_guard = lock_global_search_state();

        {
            let mut state = GLOBAL_SEARCH_STATE.write().unwrap();
            state.status.is_scan_in_progress = true;
            state.status.is_committing = true;
            state.status.scan_phase = GlobalSearchScanPhase::Committing;
            state.cancel_flag.store(false, Ordering::SeqCst);
        }

        global_search_cancel_scan().unwrap();

        let state = GLOBAL_SEARCH_STATE.read().unwrap();
        assert!(!state.cancel_flag.load(Ordering::SeqCst));
        assert_eq!(state.status.scan_phase, GlobalSearchScanPhase::Committing);
        drop(state);

        let mut state = GLOBAL_SEARCH_STATE.write().unwrap();
        state.status.is_scan_in_progress = false;
        state.status.is_committing = false;
        state.status.scan_phase = GlobalSearchScanPhase::Idle;
        state.cancel_flag.store(false, Ordering::SeqCst);
    }

    #[test]
    fn a_folder_that_keeps_changing_is_synced_after_the_max_wait() {
        let now = Instant::now();
        let mut pending = PendingFolderSyncs {
            folders: BTreeMap::from([(
                "C:/Users/user/Downloads".to_string(),
                SyncReach::ChangedFolders,
            )]),
            first_queued_at: Some(now),
            last_queued_at: Some(now),
            is_worker_running: true,
        };
        assert!(pending.time_until_due() > Duration::ZERO);

        pending.first_queued_at = now.checked_sub(FOLDER_SYNC_MAX_WAIT);
        assert_eq!(pending.time_until_due(), Duration::ZERO);
    }

    #[test]
    fn cancelled_outcome_wins_even_if_result_succeeded() {
        assert_eq!(
            scan_outcome_for_result(true, true),
            GlobalSearchScanOutcome::Canceled
        );
    }

    #[test]
    fn failed_full_scan_without_successful_drives_skips_commit() {
        let errors = vec![GlobalSearchDriveScanError {
            drive_root: "C:/".to_string(),
            message: "Access denied".to_string(),
        }];

        assert!(should_skip_commit_after_failed_scan(1, &[], &errors));
    }

    #[test]
    fn empty_successful_full_scan_can_commit() {
        let indexed_drive_roots = vec!["C:/".to_string()];

        assert!(!should_skip_commit_after_failed_scan(
            1,
            &indexed_drive_roots,
            &[]
        ));
    }

    #[test]
    fn first_scan_indexes_shallow_and_deep_levels_once() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("top.txt", "top");
        drive.write_file("a/b/c/d/e/f.txt", "deep");

        drive.scan(7);

        assert_eq!(indexed_paths(), drive.paths_on_disk());
        assert!(GLOBAL_SEARCH_STATE.read().unwrap().status.is_index_valid);
    }

    #[test]
    fn scan_depth_limits_the_indexed_levels() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("a/b/c/d/e/f.txt", "deep");

        drive.scan(5);

        let paths = indexed_paths();
        assert!(paths.iter().any(|path| path.ends_with("/a/b/c/d/e")));
        assert!(!paths.iter().any(|path| path.ends_with("/f.txt")));
    }

    #[test]
    fn rescan_applies_additions_edits_renames_and_deletions() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("top.txt", "top");
        drive.write_file("a/b/c/d/e/f.txt", "deep");
        drive.write_file("a/keep.txt", "keep");
        drive.scan(7);

        std::fs::remove_file(drive.path("top.txt")).unwrap();
        drive.write_file("a/new.txt", "new");
        drive.write_file("a/keep.txt", "keep, now longer");
        std::fs::rename(drive.path("a/b/c"), drive.path("a/b/renamed")).unwrap();
        drive.scan(7);

        assert_eq!(indexed_paths(), drive.paths_on_disk());
        assert_eq!(
            indexed_size(&drive.path("a/keep.txt")),
            Some("keep, now longer".len() as u64)
        );
    }

    #[test]
    fn scan_skips_ignored_folders_below_the_drive_root() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("project/src/main.rs", "fn main() {}");
        drive.write_file("project/node_modules/package.json", "{}");
        drive.scan(10);

        let paths = indexed_paths();
        assert!(paths
            .iter()
            .any(|path| path.ends_with("/project/src/main.rs")));
        assert!(!paths.iter().any(|path| path.contains("/node_modules")));
    }

    #[test]
    fn scan_leaves_out_windows_credential_folders() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        let credential_files = [
            "Users/alex/AppData/Local/Microsoft/Credentials/DFBE70A7",
            "Users/alex/AppData/Roaming/Microsoft/Credentials/2D79F0B1",
            "Users/alex/AppData/Local/Microsoft/Vault/4BF4C442/Policy.vpol",
            "Users/alex/AppData/Roaming/Microsoft/Protect/S-1-5-21/Preferred",
        ];
        for credential_file in credential_files {
            drive.write_file(credential_file, "secret");
        }
        drive.write_file("Users/alex/AppData/Local/Microsoft/Fonts/arial.ttf", "font");
        drive.write_file("Users/alex/Credentials/notes.txt", "notes");
        drive.scan(10);

        let paths = indexed_paths();
        assert!(paths.iter().any(|path| path.ends_with("/arial.ttf")));
        assert!(paths.iter().any(|path| path.ends_with("/notes.txt")));
        for credential_file in credential_files {
            let folder = credential_file.rsplit_once('/').unwrap().0;
            assert!(
                !paths.iter().any(|path| path.contains(folder)),
                "{folder} is indexed"
            );
        }
    }

    #[test]
    fn scan_does_not_follow_folder_links() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("folder/file.txt", "file");
        let drive_folder = drive.drive_temp.path();
        if !try_symlink_dir(drive_folder, &drive_folder.join("folder").join("loop")) {
            return;
        }
        drive.scan(7);

        let paths = indexed_paths();
        assert_eq!(paths.len(), 2, "{paths:?}");
        assert!(paths.iter().any(|path| path.ends_with("/folder/file.txt")));
    }

    #[test]
    fn folder_sync_picks_up_copied_and_deleted_entries() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("a/old.txt", "old");
        drive.write_file("a/sub/inner.txt", "inner");
        drive.scan(7);

        std::fs::remove_file(drive.path("a/old.txt")).unwrap();
        drive.write_file("a/copied/nested/file.txt", "copied");
        drive.write_file("a/sub/added.txt", "added");
        std::fs::remove_dir_all(drive.path("a/sub")).unwrap();
        drive.write_file("a/sub/replacement.txt", "replacement");

        sync_folders(&changed_folder(&drive, "a")).unwrap();

        assert_eq!(indexed_paths(), drive.paths_on_disk());
    }

    fn changed_folder(drive: &TestDrive, relative_path: &str) -> BTreeMap<String, SyncReach> {
        BTreeMap::from([(
            normalize_path(&drive.path(relative_path).to_string_lossy()),
            SyncReach::ChangedFolders,
        )])
    }

    #[test]
    fn files_merged_into_existing_folders_need_a_whole_tree_sync() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("dest/proj/src/lib/a.txt", "a");
        drive.scan(7);

        drive.write_file("dest/proj/src/lib/b.txt", "b");
        sync_folders(&changed_folder(&drive, "dest/proj")).unwrap();
        assert_ne!(indexed_paths(), drive.paths_on_disk());

        sync_folders(&BTreeMap::from([(
            normalize_path(&drive.path("dest/proj").to_string_lossy()),
            SyncReach::WholeTree,
        )]))
        .unwrap();
        assert_eq!(indexed_paths(), drive.paths_on_disk());
    }

    #[test]
    fn a_copied_folder_and_its_destination_queued_together_are_indexed_once() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("dest/existing.txt", "existing");
        drive.scan(7);

        drive.write_file("dest/proj/src/main.txt", "main");
        let mut folders = changed_folder(&drive, "dest");
        folders.insert(
            normalize_path(&drive.path("dest/proj").to_string_lossy()),
            SyncReach::WholeTree,
        );
        sync_folders(&folders).unwrap();

        assert_eq!(indexed_paths(), drive.paths_on_disk());
    }

    #[test]
    fn folder_syncs_wait_while_a_scan_runs() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("a/old.txt", "old");
        drive.scan(7);
        drive.write_file("a/new.txt", "new");
        GLOBAL_SEARCH_STATE
            .write()
            .unwrap()
            .status
            .is_scan_in_progress = true;

        let outcome = sync_folders(&changed_folder(&drive, "a"));
        GLOBAL_SEARCH_STATE
            .write()
            .unwrap()
            .status
            .is_scan_in_progress = false;

        assert_eq!(outcome, Ok(FolderSyncOutcome::ScanRunning));
        assert_ne!(indexed_paths(), drive.paths_on_disk());
    }

    #[test]
    fn the_search_data_folder_is_never_indexed() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::with_app_data(true);
        drive.write_file("app/settings.json", "{}");
        drive.write_file("docs/report.txt", "report");
        drive.scan(7);
        let paths_outside_search_data = || -> Vec<String> {
            drive
                .paths_on_disk()
                .into_iter()
                .filter(|path| !path.contains("/app/global-search"))
                .collect()
        };

        assert_eq!(indexed_paths(), paths_outside_search_data());
        sync_folders(&changed_folder(&drive, "app")).unwrap();
        sync_folders(&changed_folder(&drive, "app/global-search")).unwrap();
        assert_eq!(indexed_paths(), paths_outside_search_data());
    }

    fn wait_until_index_matches_disk(drive: &TestDrive) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while indexed_paths() != drive.paths_on_disk() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    #[test]
    fn changes_in_a_watched_folder_reach_the_index() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("Downloads/old.txt", "old");
        drive.write_file("Downloads/sub/inner.txt", "inner");
        drive.scan(7);
        drive.write_file("Downloads/while-closed.txt", "while closed");
        let downloads = drive.path("Downloads").to_string_lossy().to_string();

        crate::global_search::watch::global_search_watch_folders(vec![downloads]).unwrap();
        wait_until_index_matches_disk(&drive);
        assert_eq!(indexed_paths(), drive.paths_on_disk());

        drive.write_file("Downloads/new.txt", "new");
        std::fs::remove_file(drive.path("Downloads/old.txt")).unwrap();
        #[cfg(any(windows, target_os = "macos"))]
        drive.write_file("Downloads/sub/nested.txt", "nested");
        wait_until_index_matches_disk(&drive);
        crate::global_search::watch::global_search_watch_folders(vec![]).unwrap();

        assert_eq!(indexed_paths(), drive.paths_on_disk());
    }

    fn search_options(limit: usize) -> GlobalSearchQueryOptions {
        GlobalSearchQueryOptions {
            limit,
            include_files: true,
            include_directories: true,
            exact_match: false,
            typo_tolerance: true,
            filters: vec![],
        }
    }

    fn found_names(
        drive: &TestDrive,
        query: &str,
        options: &GlobalSearchQueryOptions,
    ) -> Vec<String> {
        global_search_query_blocking(
            drive.base_dir.clone(),
            query.to_string(),
            options.clone(),
            Arc::new(AtomicBool::new(false)),
        )
        .unwrap()
        .into_iter()
        .map(|entry| entry.name)
        .collect()
    }

    fn found_names_in_priority_folder(
        drive: &TestDrive,
        query: &str,
        options: &GlobalSearchQueryOptions,
    ) -> Vec<String> {
        global_search_query_paths_blocking(
            vec![drive.root.clone()],
            query.to_string(),
            options.clone(),
            Arc::new(AtomicBool::new(false)),
        )
        .unwrap()
        .into_iter()
        .map(|entry| entry.name)
        .collect()
    }

    fn extension_filter(extensions: &[&str], negated: bool) -> GlobalSearchFilter {
        GlobalSearchFilter {
            extensions: extensions.iter().map(|text| text.to_string()).collect(),
            files: false,
            directories: false,
            negated,
        }
    }

    const HASH_NAME: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08.bin";

    #[test]
    fn the_index_and_priority_folders_find_the_same_names() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        for name in [
            "quarterlyreport.xlsx",
            "Whiteboard.png",
            "季度报告最终版.docx",
            "東京スカイツリー.jpg",
            HASH_NAME,
            "invoice [draft] (1).pdf",
            "Отчёт за год.txt",
            "unrelated.log",
        ] {
            drive.write_file(name, "x");
        }
        drive.scan(3);

        for (query, expected_name) in [
            ("quarterly", "quarterlyreport.xlsx"),
            ("board", "Whiteboard.png"),
            ("报告", "季度报告最终版.docx"),
            ("版", "季度报告最终版.docx"),
            ("スカイ", "東京スカイツリー.jpg"),
            ("9f86d081", HASH_NAME),
            ("15d6c15b0f00a08", HASH_NAME),
            (HASH_NAME, HASH_NAME),
            ("[draft]", "invoice [draft] (1).pdf"),
            ("invoice (1)", "invoice [draft] (1).pdf"),
            ("отчет", "Отчёт за год.txt"),
            ("wihteboard", "Whiteboard.png"),
        ] {
            let options = search_options(50);
            let priority_names = found_names_in_priority_folder(&drive, query, &options);

            assert_eq!(
                found_names(&drive, query, &options),
                [expected_name],
                "{query}"
            );
            assert_eq!(priority_names, [expected_name], "{query}");
        }
    }

    #[test]
    fn the_limit_is_spent_on_the_best_matches_of_the_wanted_kind() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        for index in 0..20 {
            drive.write_file(&format!("reprot{index}.txt"), "typo");
            drive.write_file(&format!("report{index}/inner.log"), "folder");
        }
        drive.write_file("old report.txt", "literal");
        drive.write_file("annualReport.txt", "literal");
        drive.scan(3);

        let files_only = GlobalSearchQueryOptions {
            include_directories: false,
            ..search_options(3)
        };
        let mut names = found_names(&drive, "report", &files_only);
        names[..2].sort();

        assert_eq!(names[..2], ["annualReport.txt", "old report.txt"]);
        assert!(
            names.len() == 3 && names[2].starts_with("reprot"),
            "{names:?}"
        );
    }

    #[test]
    fn the_limit_is_spent_after_the_filters() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        for index in 0..1500 {
            drive.write_file(&format!("report{index}.txt"), "text");
        }
        drive.write_file("the last reporting.PDF", "pdf");
        drive.scan(3);

        let options = GlobalSearchQueryOptions {
            filters: vec![extension_filter(&["pdf"], false)],
            ..search_options(1)
        };

        for query in ["report", "reprot"] {
            let expected = ["the last reporting.PDF"];
            assert_eq!(found_names(&drive, query, &options), expected);
            assert_eq!(
                found_names_in_priority_folder(&drive, query, &options),
                expected
            );
        }
    }

    #[test]
    fn filters_work_the_same_with_every_option_in_the_index_and_priority_folders() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        for name in [
            "budget.xlsx",
            "budgets.xlsx",
            "budget.tar.gz",
            "budget.gz",
            "budget.tmp",
            "notes.xlsx",
        ] {
            drive.write_file(name, "x");
        }
        std::fs::create_dir(drive.path("budget.d")).unwrap();
        std::fs::create_dir(drive.path("budget archive.gz")).unwrap();
        drive.scan(3);

        let folders = GlobalSearchFilter {
            directories: true,
            ..extension_filter(&[], false)
        };
        let xlsx = extension_filter(&["xlsx"], false);
        let not_temporary = extension_filter(&["tmp", "xlsx"], true);
        let base = search_options(50);
        let exact = GlobalSearchQueryOptions {
            exact_match: true,
            ..base.clone()
        };
        let files_only = GlobalSearchQueryOptions {
            include_directories: false,
            ..base.clone()
        };

        for (query, options, filters, expected) in [
            (
                "budget",
                &base,
                vec![&xlsx],
                vec!["budget.xlsx", "budgets.xlsx"],
            ),
            (
                "budgte",
                &base,
                vec![&xlsx],
                vec!["budget.xlsx", "budgets.xlsx"],
            ),
            ("budget", &exact, vec![&xlsx], vec!["budget.xlsx"]),
            ("budgte", &exact, vec![&xlsx], vec![]),
            (
                "budget",
                &base,
                vec![&extension_filter(&["tar.gz"], false)],
                vec!["budget.tar.gz"],
            ),
            (
                "budget",
                &base,
                vec![&not_temporary],
                vec![
                    "budget archive.gz",
                    "budget.d",
                    "budget.gz",
                    "budget.tar.gz",
                ],
            ),
            (
                "budget",
                &files_only,
                vec![&not_temporary],
                vec!["budget.gz", "budget.tar.gz"],
            ),
            (
                "",
                &base,
                vec![&folders],
                vec!["budget archive.gz", "budget.d"],
            ),
            ("", &files_only, vec![&folders], vec![]),
            ("", &base, vec![&folders, &xlsx], vec![]),
            (" ", &base, vec![], vec![]),
        ] {
            let options = GlobalSearchQueryOptions {
                filters: filters.into_iter().cloned().collect(),
                ..options.clone()
            };
            let mut indexed = found_names(&drive, query, &options);
            let mut priority = found_names_in_priority_folder(&drive, query, &options);
            indexed.sort();
            priority.sort();

            assert_eq!(indexed, expected, "{query} {options:?}");
            assert_eq!(priority, expected, "{query} {options:?}");
        }
    }

    #[test]
    fn a_filter_alone_lists_the_newest_entries_first() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        for (age_in_days, path) in [
            (3, "a/photo.jpg"),
            (1, "b/photo.jpg"),
            (2, "older.jpg"),
            (0, "today.txt"),
            (9, "oldest.jpg"),
        ] {
            drive.write_file(path, "x");
            let modified_time =
                std::time::SystemTime::now() - Duration::from_secs(age_in_days * 24 * 60 * 60);
            std::fs::File::options()
                .write(true)
                .open(drive.path(path))
                .unwrap()
                .set_modified(modified_time)
                .unwrap();
        }
        drive.scan(3);

        let options = GlobalSearchQueryOptions {
            filters: vec![extension_filter(&["jpg"], false)],
            ..search_options(3)
        };
        let found_paths = |entries: Vec<GlobalSearchResultEntry>| -> Vec<String> {
            entries
                .into_iter()
                .map(|entry| entry.path[drive.root.len() + 1..].to_string())
                .collect()
        };
        let request = || Arc::new(AtomicBool::new(false));

        assert_eq!(
            found_paths(
                global_search_query_blocking(
                    drive.base_dir.clone(),
                    String::new(),
                    options.clone(),
                    request(),
                )
                .unwrap()
            ),
            ["b/photo.jpg", "older.jpg", "a/photo.jpg"]
        );
        assert_eq!(
            found_paths(
                global_search_query_paths_blocking(
                    vec![
                        drive.root.clone(),
                        format!("{}/a", drive.root),
                        format!("{}/b", drive.root)
                    ],
                    String::new(),
                    options,
                    request(),
                )
                .unwrap()
            ),
            ["b/photo.jpg", "older.jpg", "a/photo.jpg"]
        );
    }

    #[test]
    fn search_serves_the_last_commit_while_the_next_one_is_written() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("committed-note.txt", "committed");
        drive.scan(3);

        let index = GLOBAL_SEARCH_STATE.read().unwrap().index.clone().unwrap();
        let mut writer = create_index_writer(&index).unwrap();
        writer.delete_all_documents().unwrap();
        writer.commit().unwrap();
        GLOBAL_SEARCH_STATE.write().unwrap().status.is_committing = true;
        let names = found_names(&drive, "note", &search_options(10));
        GLOBAL_SEARCH_STATE.write().unwrap().status.is_committing = false;

        assert_eq!(names, ["committed-note.txt"]);
    }

    #[test]
    fn deleted_and_renamed_entries_leave_the_results() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("a/plan.txt", "plan");
        drive.write_file("b/plan.txt", "plan");
        drive.write_file("b/planner.txt", "planner");
        drive.scan(3);

        std::fs::remove_file(drive.path("a/plan.txt")).unwrap();
        std::fs::rename(drive.path("b/planner.txt"), drive.path("b/other.txt")).unwrap();
        drive.scan(3);

        assert_eq!(
            found_names(&drive, "plan", &search_options(10)),
            ["plan.txt"]
        );
    }

    #[cfg(windows)]
    #[test]
    fn folder_sync_with_other_casing_does_not_duplicate_entries() {
        let _lock_guard = lock_global_search_state();
        let drive = TestDrive::new();
        drive.write_file("Docs/report.txt", "report");
        drive.scan(7);

        drive.write_file("Docs/added.txt", "added");
        sync_folders(&BTreeMap::from([(
            normalize_path(&drive.path("Docs").to_string_lossy()).to_uppercase(),
            SyncReach::ChangedFolders,
        )]))
        .unwrap();

        assert_eq!(indexed_paths(), drive.paths_on_disk());
    }
}
