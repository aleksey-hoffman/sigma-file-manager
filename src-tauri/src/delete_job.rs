// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use crate::permanent_delete::delete_permanently;
use crate::recycle_bin::{move_to_trash, BinLookup};
use crate::utils::{minimize_delete_paths, normalize_path, path_entry_exists};
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc::UnboundedSender;

const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);
const FIRST_TRASH_BATCH_SIZE: usize = 4;
// Only Windows is slow to start a trash operation. Elsewhere a batch would just delay a cancel.
const MAX_TRASH_BATCH_SIZE: usize = if cfg!(windows) { 50 } else { 1 };

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteJobProgressPayload {
    pub job_id: String,
    pub percent: u32,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub processed_count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_count: Option<u64>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteJobFinishedPayload {
    pub job_id: String,
    pub success: bool,
    pub cancelled: bool,
    pub use_trash: bool,
    pub error: Option<String>,
    pub deleted_paths: Vec<String>,
}

static DELETE_JOBS: LazyLock<Mutex<HashMap<String, Arc<AtomicBool>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

struct DeleteProgress {
    percent: u32,
    detail: String,
    processed_count: u64,
    total_count: u64,
}

/// Each update redraws the status center, so a job that deletes thousands of files a second
/// reports only some of them. The last update always goes through.
struct ProgressReporter {
    sender: UnboundedSender<DeleteProgress>,
    last_sent: Mutex<Option<Instant>>,
}

impl ProgressReporter {
    fn new(sender: UnboundedSender<DeleteProgress>) -> Self {
        Self {
            sender,
            last_sent: Mutex::new(None),
        }
    }

    fn report(&self, processed_count: u64, total_count: u64, path: &Path) {
        let is_last = processed_count >= total_count;

        {
            let Ok(mut last_sent) = self.last_sent.lock() else {
                return;
            };

            if !is_last && last_sent.is_some_and(|sent| sent.elapsed() < PROGRESS_INTERVAL) {
                return;
            }

            *last_sent = Some(Instant::now());
        }

        let detail = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string_lossy().into_owned());

        let _ = self.sender.send(DeleteProgress {
            percent: (processed_count * 100 / total_count.max(1)) as u32,
            detail,
            processed_count,
            total_count,
        });
    }
}

#[derive(Default)]
pub struct DeleteOutcome {
    pub deleted_paths: Vec<String>,
    pub cancelled: bool,
    pub failed_count: u32,
    last_error: Option<String>,
    partly_deleted_paths: Vec<String>,
}

impl DeleteOutcome {
    fn sync_search_index(&self) {
        crate::global_search::queue_parent_folder_sync(&self.deleted_paths);
        crate::global_search::queue_subtree_sync(&self.partly_deleted_paths);
    }

    fn record_failure(&mut self, error: String) {
        self.failed_count += 1;
        self.last_error = Some(error);
    }

    pub fn error(&self) -> Option<String> {
        let last_error = self.last_error.as_ref()?;

        Some(if self.failed_count > 1 {
            format!(
                "{} paths failed. Last error: {}",
                self.failed_count, last_error
            )
        } else {
            last_error.clone()
        })
    }
}

pub fn delete_paths(
    paths: Vec<String>,
    use_trash: bool,
    cancel: &AtomicBool,
    on_progress: &(dyn Fn(u64, u64, &Path) + Sync),
) -> DeleteOutcome {
    let mut outcome = DeleteOutcome::default();

    if cancel.load(Ordering::Relaxed) {
        outcome.cancelled = true;
        return outcome;
    }

    let mut bins = BinLookup::default();
    let mut existing_paths = Vec::new();

    for path in minimize_delete_paths(paths) {
        if !path_entry_exists(Path::new(&path)) {
            outcome.record_failure(format!("Path does not exist: {}", path));
        } else if use_trash && !bins.is_available(&path) {
            outcome.record_failure("Recycle Bin is not available for this location".to_string());
        } else {
            existing_paths.push(path);
        }
    }

    if use_trash {
        trash_paths(&existing_paths, cancel, on_progress, &mut outcome);
        return outcome;
    }

    let targets: Vec<&Path> = existing_paths.iter().map(Path::new).collect();
    let results = delete_permanently(&targets, cancel, on_progress);

    for (path, result) in existing_paths.iter().zip(results) {
        match result {
            Ok(true) => outcome.deleted_paths.push(path.clone()),
            Ok(false) => {
                outcome.cancelled = true;
                outcome.partly_deleted_paths.push(path.clone());
            }
            Err(error) => {
                outcome.record_failure(error);
                outcome.partly_deleted_paths.push(path.clone());
            }
        }
    }

    outcome
}

/// Cancel takes effect between batches, so a batch should not take longer than a moment.
fn next_trash_batch_size(size: usize, elapsed: Duration) -> usize {
    if elapsed > Duration::from_secs(1) {
        (size / 2).max(1)
    } else if elapsed < Duration::from_millis(500) {
        (size * 2).min(MAX_TRASH_BATCH_SIZE)
    } else {
        size
    }
}

fn trash_paths(
    paths: &[String],
    cancel: &AtomicBool,
    on_progress: &(dyn Fn(u64, u64, &Path) + Sync),
    outcome: &mut DeleteOutcome,
) {
    let mut processed_count = 0;
    let mut batch_size = FIRST_TRASH_BATCH_SIZE.min(MAX_TRASH_BATCH_SIZE);

    while processed_count < paths.len() {
        if cancel.load(Ordering::Relaxed) {
            outcome.cancelled = true;
            return;
        }

        let batch_end = (processed_count + batch_size).min(paths.len());
        let batch = &paths[processed_count..batch_end];
        let targets: Vec<&Path> = batch.iter().map(Path::new).collect();
        on_progress(processed_count as u64, paths.len() as u64, targets[0]);
        let started = Instant::now();

        for (path, result) in batch.iter().zip(move_to_trash(&targets, cancel)) {
            match result {
                Ok(true) => outcome.deleted_paths.push(path.clone()),
                Ok(false) => outcome.cancelled = true,
                Err(error) => outcome.record_failure(error),
            }
        }

        batch_size = next_trash_batch_size(batch_size, started.elapsed());
        processed_count = batch_end;
        on_progress(
            processed_count as u64,
            paths.len() as u64,
            targets[targets.len() - 1],
        );
    }
}

#[tauri::command]
pub async fn recycle_bin_unavailable_paths(paths: Vec<String>) -> Result<Vec<String>, String> {
    tokio::task::spawn_blocking(move || crate::recycle_bin::unavailable_paths(paths))
        .await
        .map_err(|error| format!("Recycle Bin check failed: {}", error))
}

#[cfg(not(target_os = "macos"))]
fn trashed_item_order(item: &trash::TrashItem) -> i64 {
    // On Linux the trash crate may not know the deletion time, so use the .trashinfo file's time.
    #[cfg(unix)]
    {
        std::fs::metadata(&item.id)
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|elapsed| elapsed.as_nanos() as i64)
            .unwrap_or(0)
    }

    #[cfg(not(unix))]
    {
        item.time_deleted
    }
}

#[cfg(not(target_os = "macos"))]
fn original_path_key(path: &Path) -> String {
    let normalized = normalize_path(&path.to_string_lossy());

    if cfg!(windows) {
        normalized.to_lowercase()
    } else {
        normalized
    }
}

#[cfg(not(target_os = "macos"))]
fn select_trashed_items(
    trashed_items: Vec<trash::TrashItem>,
    paths: &[String],
) -> Result<Vec<trash::TrashItem>, String> {
    let wanted_keys: std::collections::HashSet<String> = paths
        .iter()
        .map(|path| original_path_key(Path::new(path)))
        .collect();
    let mut newest_items: HashMap<String, trash::TrashItem> = HashMap::new();

    for item in trashed_items {
        let key = original_path_key(&item.original_path());

        if !wanted_keys.contains(&key) {
            continue;
        }

        let is_newest = newest_items
            .get(&key)
            .is_none_or(|current| trashed_item_order(&item) > trashed_item_order(current));

        if is_newest {
            newest_items.insert(key, item);
        }
    }

    paths
        .iter()
        .map(|path| {
            newest_items
                .remove(&original_path_key(Path::new(path)))
                .ok_or_else(|| format!("Not found in the trash: {}", path))
        })
        .collect()
}

/// A restore can bring back only some of the items, and the app still has to know which ones.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreOutcome {
    restored_paths: Vec<String>,
    error: Option<String>,
}

#[cfg(not(target_os = "macos"))]
fn restore_trashed_items_blocking(paths: Vec<String>) -> Result<RestoreOutcome, String> {
    if let Some(existing_path) = paths.iter().find(|path| path_entry_exists(Path::new(path))) {
        return Err(format!("Path already exists: {}", existing_path));
    }

    let trashed_items = trash::os_limited::list().map_err(crate::utils::format_trash_error)?;
    let items = select_trashed_items(trashed_items, &paths)?;
    #[cfg(windows)]
    let bin_paths: Vec<std::path::PathBuf> =
        items.iter().map(|item| item.id.clone().into()).collect();
    let result = trash::os_limited::restore_all(items).map_err(crate::utils::format_trash_error);
    #[cfg(windows)]
    crate::recycle_bin::remove_stale_bin_records(&bin_paths);

    // Windows also reports success when it skipped some of the items.
    let (restored_paths, missing_paths): (Vec<String>, Vec<String>) = paths
        .into_iter()
        .partition(|path| path_entry_exists(Path::new(path)));
    let error = result.err().or_else(|| {
        missing_paths
            .first()
            .map(|path| format!("Could not restore {}", path))
    });

    Ok(RestoreOutcome {
        restored_paths,
        error,
    })
}

#[cfg(target_os = "macos")]
static MACOS_TRASH_RECORDS: LazyLock<Mutex<HashMap<String, std::path::PathBuf>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[cfg(target_os = "macos")]
pub fn record_macos_trashed_item(original_path: &str, trashed_path: std::path::PathBuf) {
    if let Ok(mut records) = MACOS_TRASH_RECORDS.lock() {
        records.insert(normalize_path(original_path), trashed_path);
    }
}

#[cfg(target_os = "macos")]
fn recorded_macos_trash_path(original_path: &str) -> Option<std::path::PathBuf> {
    MACOS_TRASH_RECORDS
        .lock()
        .ok()
        .and_then(|records| records.get(&normalize_path(original_path)).cloned())
}

#[cfg(target_os = "macos")]
fn forget_macos_trash_record(original_path: &str) {
    if let Ok(mut records) = MACOS_TRASH_RECORDS.lock() {
        records.remove(&normalize_path(original_path));
    }
}

#[cfg(target_os = "macos")]
fn restore_macos_trashed_item(trashed_path: &Path, original_path: &Path) -> Result<(), String> {
    if let Some(parent) = original_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not recreate {}: {}", parent.display(), error))?;
    }

    match std::fs::rename(trashed_path, original_path) {
        Ok(()) => Ok(()),
        Err(_) => {
            if trashed_path.is_dir() {
                return Err(format!(
                    "Could not restore {} from the trash",
                    original_path.display()
                ));
            }

            std::fs::copy(trashed_path, original_path).map_err(|error| {
                format!("Could not restore {}: {}", original_path.display(), error)
            })?;
            std::fs::remove_file(trashed_path).map_err(|error| {
                format!(
                    "Could not remove {} from the trash: {}",
                    trashed_path.display(),
                    error
                )
            })?;
            Ok(())
        }
    }
}

#[cfg(target_os = "macos")]
fn restore_recorded_item(path: &str) -> Result<(), String> {
    let Some(trashed_path) = recorded_macos_trash_path(path) else {
        return Err(format!("Not found in the trash: {}", path));
    };
    let is_missing = !path_entry_exists(&trashed_path);

    if !is_missing {
        restore_macos_trashed_item(&trashed_path, Path::new(path))?;
    }

    forget_macos_trash_record(path);

    if is_missing {
        Err(format!("Not found in the trash: {}", path))
    } else {
        Ok(())
    }
}

#[cfg(target_os = "macos")]
fn restore_trashed_items_blocking(paths: Vec<String>) -> Result<RestoreOutcome, String> {
    if let Some(existing_path) = paths.iter().find(|path| path_entry_exists(Path::new(path))) {
        return Err(format!("Path already exists: {}", existing_path));
    }

    let mut outcome = RestoreOutcome::default();

    for path in paths {
        match restore_recorded_item(&path) {
            Ok(()) => outcome.restored_paths.push(path),
            Err(error) => outcome.error = Some(error),
        }
    }

    Ok(outcome)
}

#[tauri::command]
pub async fn restore_trashed_items(paths: Vec<String>) -> Result<RestoreOutcome, String> {
    tokio::task::spawn_blocking(move || {
        let result = restore_trashed_items_blocking(paths.clone());
        crate::global_search::queue_parent_folder_sync(&paths);
        result
    })
    .await
    .map_err(|error| format!("Restore task failed: {}", error))?
}

#[tauri::command]
pub async fn start_delete_job(
    app: AppHandle,
    paths: Vec<String>,
    use_trash: bool,
    job_id: String,
) -> Result<(), String> {
    if paths.iter().all(|path| path.trim().is_empty()) {
        return Err("No paths to delete".to_string());
    }

    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut guard = DELETE_JOBS
            .lock()
            .map_err(|_| "Delete job registry lock failed".to_string())?;
        if guard.contains_key(&job_id) {
            return Err("Delete job already running".into());
        }
        guard.insert(job_id.clone(), cancel.clone());
    }

    let (progress_tx, mut progress_rx) = tokio::sync::mpsc::unbounded_channel::<DeleteProgress>();

    let app_progress = app.clone();
    let job_id_progress = job_id.clone();
    let emit_progress = tokio::spawn(async move {
        while let Some(progress) = progress_rx.recv().await {
            let payload = DeleteJobProgressPayload {
                job_id: job_id_progress.clone(),
                percent: progress.percent,
                detail: progress.detail,
                processed_count: Some(progress.processed_count),
                total_count: Some(progress.total_count),
            };
            let _ = app_progress.emit("delete-job-progress", &payload);
        }
    });

    let app_done = app.clone();
    let job_id_done = job_id.clone();
    let use_trash_done = use_trash;
    tokio::spawn(async move {
        let work_result = tokio::task::spawn_blocking(move || {
            let reporter = ProgressReporter::new(progress_tx);
            delete_paths(paths, use_trash, &cancel, &|processed, total, path| {
                reporter.report(processed, total, path);
            })
        })
        .await;

        let _ = emit_progress.await;

        if let Ok(outcome) = &work_result {
            outcome.sync_search_index();
        }

        let finished = match work_result {
            Ok(outcome) => DeleteJobFinishedPayload {
                job_id: job_id_done.clone(),
                success: !outcome.cancelled && outcome.failed_count == 0,
                cancelled: outcome.cancelled,
                use_trash: use_trash_done,
                error: if outcome.cancelled {
                    None
                } else {
                    outcome.error()
                },
                deleted_paths: outcome.deleted_paths,
            },
            Err(join_error) => DeleteJobFinishedPayload {
                job_id: job_id_done.clone(),
                success: false,
                cancelled: false,
                use_trash: use_trash_done,
                error: Some(format!("Delete task failed: {}", join_error)),
                deleted_paths: Vec::new(),
            },
        };

        let _ = app_done.emit("delete-job-finished", &finished);

        if let Ok(mut guard) = DELETE_JOBS.lock() {
            guard.remove(&job_id_done);
        }
    });

    Ok(())
}

#[tauri::command]
pub fn cancel_delete_job(job_id: String) -> bool {
    let Ok(guard) = DELETE_JOBS.lock() else {
        return false;
    };
    if let Some(flag) = guard.get(&job_id) {
        flag.store(true, Ordering::Relaxed);
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{delete_paths, ProgressReporter};
    use std::fs;
    use std::path::Path;
    use std::sync::atomic::AtomicBool;
    use tokio::sync::mpsc::unbounded_channel;

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn restore_selects_the_newest_trashed_item_for_each_path() {
        use std::path::PathBuf;

        let temp = tempfile::tempdir().unwrap();
        let original_parent = temp.path().to_path_buf();
        let trashed_item = |id: &str, name: &str, time_deleted: i64| {
            let info_path: PathBuf = temp.path().join(id);
            fs::write(&info_path, b"info").unwrap();
            fs::File::options()
                .write(true)
                .open(&info_path)
                .unwrap()
                .set_modified(
                    std::time::UNIX_EPOCH + std::time::Duration::from_secs(time_deleted as u64),
                )
                .unwrap();
            trash::TrashItem {
                id: info_path.into_os_string(),
                name: name.into(),
                original_parent: original_parent.clone(),
                time_deleted,
            }
        };
        let items = vec![
            trashed_item("old", "a.txt", 100),
            trashed_item("new", "a.txt", 200),
            trashed_item("other", "b.txt", 300),
        ];
        let wanted = original_parent
            .join("a.txt")
            .to_string_lossy()
            .replace('\\', "/");

        let selected = super::select_trashed_items(items, &[wanted]).unwrap();
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].time_deleted, 200);

        let missing = original_parent.join("c.txt").to_string_lossy().to_string();
        assert!(super::select_trashed_items(Vec::new(), &[missing]).is_err());
    }

    #[test]
    fn cancelled_before_preparation_preserves_the_whole_selection() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("notes");
        fs::write(&file, b"keep").unwrap();
        let result = delete_paths(
            vec![
                file.to_string_lossy().into_owned(),
                temp.path().to_string_lossy().into_owned(),
            ],
            false,
            &AtomicBool::new(true),
            &|_, _, _| {},
        );
        assert!(result.cancelled);
        assert!(result.deleted_paths.is_empty());
        assert_eq!(fs::read(file).unwrap(), b"keep");
    }

    #[test]
    fn permanent_delete_removes_a_local_file() {
        let temp = tempfile::tempdir().unwrap();
        let file_path = temp.path().join("notes.txt");
        fs::write(&file_path, b"data").unwrap();

        let outcome = delete_paths(
            vec![file_path.to_string_lossy().to_string()],
            false,
            &AtomicBool::new(false),
            &|_, _, _| {},
        );

        assert!(!outcome.cancelled);
        assert_eq!(outcome.failed_count, 0);
        assert!(outcome.last_error.is_none());
        assert!(!file_path.exists());
    }

    fn delete_file_permanently(path: &Path) -> super::DeleteOutcome {
        delete_paths(
            vec![path.to_string_lossy().to_string()],
            false,
            &AtomicBool::new(false),
            &|_, _, _| {},
        )
    }

    #[test]
    fn permanent_delete_removes_a_broken_link() {
        let temp = tempfile::tempdir().unwrap();
        let target = temp.path().join("target");
        let link = temp.path().join("link");
        fs::create_dir(&target).unwrap();
        crate::permanent_delete::tests::link_folder(&target, &link);
        fs::remove_dir(&target).unwrap();

        let outcome = delete_file_permanently(&link);

        assert_eq!(outcome.error(), None);
        assert!(!crate::utils::path_entry_exists(&link));
    }

    #[cfg(unix)]
    #[test]
    fn permanent_delete_keeps_backslash_in_unix_file_name() {
        let temp = tempfile::tempdir().unwrap();
        let backslash_file = temp.path().join("back\\slash.txt");
        let nested_folder = temp.path().join("back");
        let nested_file = nested_folder.join("slash.txt");
        fs::write(&backslash_file, b"target").unwrap();
        fs::create_dir_all(&nested_folder).unwrap();
        fs::write(&nested_file, b"keep").unwrap();

        let outcome = delete_file_permanently(&backslash_file);

        assert_eq!(outcome.error(), None);
        assert!(!backslash_file.exists());
        assert_eq!(fs::read(&nested_file).unwrap(), b"keep");
    }

    #[test]
    fn trash_batches_shrink_when_they_are_slow() {
        use super::{next_trash_batch_size, MAX_TRASH_BATCH_SIZE};
        use std::time::Duration;

        assert_eq!(next_trash_batch_size(4, Duration::from_secs(5)), 2);
        assert_eq!(next_trash_batch_size(1, Duration::from_secs(5)), 1);
        assert_eq!(
            next_trash_batch_size(MAX_TRASH_BATCH_SIZE, Duration::ZERO),
            MAX_TRASH_BATCH_SIZE
        );
    }

    #[test]
    fn trash_of_a_missing_unc_path_leaves_nothing_deleted() {
        let unc_path = r"\\server\share\file.txt".to_string();

        let outcome = delete_paths(vec![unc_path], true, &AtomicBool::new(false), &|_, _, _| {});

        assert!(!outcome.cancelled);
        assert!(outcome.deleted_paths.is_empty());
        assert_eq!(outcome.failed_count, 1);
        assert!(outcome
            .last_error
            .as_deref()
            .unwrap_or("")
            .contains("does not exist"));
    }

    #[test]
    fn progress_is_limited_but_the_last_update_is_sent() {
        let (sender, mut receiver) = unbounded_channel();
        let reporter = ProgressReporter::new(sender);

        for processed_count in 1..=1000 {
            reporter.report(processed_count, 1000, Path::new("folder/file.txt"));
        }

        let mut updates = Vec::new();
        while let Ok(progress) = receiver.try_recv() {
            updates.push((progress.processed_count, progress.percent));
        }

        assert!(updates.len() < 100, "{} updates", updates.len());
        assert_eq!(updates.last(), Some(&(1000, 100)));
    }

    #[cfg(target_os = "macos")]
    fn trash(path: &Path) {
        assert_eq!(
            crate::recycle_bin::move_to_trash(&[path], &AtomicBool::new(false)),
            vec![Ok(true)]
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_trash_restore_puts_the_file_back() {
        let temp = tempfile::tempdir().unwrap();
        let file_path = temp.path().join("sfm-macos-restore-test.txt");
        fs::write(&file_path, b"restore-me").unwrap();
        trash(&file_path);
        assert!(!file_path.exists());

        super::restore_trashed_items_blocking(vec![file_path.to_string_lossy().into_owned()])
            .unwrap();

        assert_eq!(fs::read(&file_path).unwrap(), b"restore-me");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_trash_restore_keeps_similar_names_apart() {
        let temp = tempfile::tempdir().unwrap();
        let report = temp.path().join("sfm-restore-report.txt");
        let report_final = temp.path().join("sfm-restore-report final.txt");
        fs::write(&report, b"report").unwrap();
        fs::write(&report_final, b"report-final").unwrap();
        trash(&report);
        trash(&report_final);

        super::restore_trashed_items_blocking(vec![report.to_string_lossy().into_owned()]).unwrap();

        assert_eq!(fs::read(&report).unwrap(), b"report");
        assert!(!report_final.exists());
        super::restore_trashed_items_blocking(vec![report_final.to_string_lossy().into_owned()])
            .unwrap();
        assert_eq!(fs::read(&report_final).unwrap(), b"report-final");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_trash_restore_uses_the_original_folder() {
        let temp = tempfile::tempdir().unwrap();
        let first_dir = temp.path().join("one");
        let second_dir = temp.path().join("two");
        fs::create_dir_all(&first_dir).unwrap();
        fs::create_dir_all(&second_dir).unwrap();
        let first = first_dir.join("sfm-restore-same.txt");
        let second = second_dir.join("sfm-restore-same.txt");
        fs::write(&first, b"one").unwrap();
        fs::write(&second, b"two").unwrap();
        trash(&first);
        trash(&second);

        super::restore_trashed_items_blocking(vec![first.to_string_lossy().into_owned()]).unwrap();

        assert_eq!(fs::read(&first).unwrap(), b"one");
        assert!(!second.exists());
        super::restore_trashed_items_blocking(vec![second.to_string_lossy().into_owned()]).unwrap();
        assert_eq!(fs::read(&second).unwrap(), b"two");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_trash_restore_recreates_a_missing_folder() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("gone");
        fs::create_dir_all(&folder).unwrap();
        let file_path = folder.join("sfm-restore-missing-parent.txt");
        fs::write(&file_path, b"parent").unwrap();
        trash(&file_path);
        fs::remove_dir_all(&folder).unwrap();

        super::restore_trashed_items_blocking(vec![file_path.to_string_lossy().into_owned()])
            .unwrap();

        assert_eq!(fs::read(&file_path).unwrap(), b"parent");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_trash_restore_refuses_when_the_original_path_exists() {
        let temp = tempfile::tempdir().unwrap();
        let file_path = temp.path().join("sfm-restore-collision.txt");
        fs::write(&file_path, b"original").unwrap();
        trash(&file_path);
        fs::write(&file_path, b"replacement").unwrap();

        let error =
            super::restore_trashed_items_blocking(vec![file_path.to_string_lossy().into_owned()])
                .unwrap_err();

        assert!(error.contains("already exists"));
        assert_eq!(fs::read(&file_path).unwrap(), b"replacement");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_trash_restore_fails_when_the_recorded_item_is_gone() {
        let temp = tempfile::tempdir().unwrap();
        let file_path = temp.path().join("sfm-restore-gone.txt");
        fs::write(&file_path, b"gone").unwrap();
        trash(&file_path);
        let recorded = super::recorded_macos_trash_path(&file_path.to_string_lossy()).unwrap();
        fs::remove_file(&recorded).unwrap();

        let outcome =
            super::restore_trashed_items_blocking(vec![file_path.to_string_lossy().into_owned()])
                .unwrap();

        assert!(outcome.restored_paths.is_empty());
        assert!(outcome.error.unwrap().contains("Not found in the trash"));
        assert!(!file_path.exists());
    }
}
