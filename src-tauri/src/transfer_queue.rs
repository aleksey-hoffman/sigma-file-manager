// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Decides which transfers run. Those that use the same drive go one after another, because
//! together they would take longer than that. Others run at the same time.

use crate::disk_space::{is_same_volume, physical_drives};
use crate::file_operations::TransferControl;
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::sync::oneshot;

pub(crate) const UNDO: &str = "undo";
pub(crate) const RENAME: &str = "rename";
/// The administrator helper can be cancelled but not paused.
pub(crate) const ADMINISTRATOR_RETRY: &str = "administratorRetry";
/// A transfer up to this size is done in a moment and never waits.
const QUICK_BYTES: u64 = 64 * 1024 * 1024;
const QUICK_ITEMS: u64 = 200;
/// A folder that takes longer to look through is not a quick one.
const QUICK_CHECK_TIME: Duration = Duration::from_millis(150);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum JobState {
    Waiting,
    /// Paused before its turn, so it does not start when the drive gets free.
    Held,
    Running,
    Paused,
}

/// What the window needs to show a job it did not start itself, after a reload.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobInfo {
    pub kind: String,
    pub source_paths: Vec<String>,
    pub destination_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobStatus {
    pub job_id: String,
    pub state: JobState,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueStatus {
    /// Events can overtake each other, and only the newest counts.
    pub version: u64,
    pub jobs: Vec<JobStatus>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveJob {
    pub job_id: String,
    pub state: JobState,
    #[serde(flatten)]
    pub info: JobInfo,
}

pub(crate) struct NewJob {
    pub id: String,
    pub control: TransferControl,
    pub info: JobInfo,
    /// The job already had its turn and only stopped for a question.
    pub goes_first: bool,
}

struct Job {
    id: String,
    control: TransferControl,
    info: JobInfo,
    /// `None` until they are looked up. The job can't start before that.
    drives: Option<BTreeSet<String>>,
    is_quick: bool,
    state: JobState,
    turn: Option<oneshot::Sender<()>>,
}

impl Job {
    fn has_started(&self) -> bool {
        matches!(self.state, JobState::Running | JobState::Paused)
    }

    fn keeps_busy(&self, drives: &BTreeSet<String>) -> bool {
        self.state == JobState::Running
            && !self.is_quick
            && self
                .drives
                .as_ref()
                .is_some_and(|own| !own.is_disjoint(drives))
    }

    fn start(&mut self) {
        self.state = JobState::Running;
        if let Some(turn) = self.turn.take() {
            let _ = turn.send(());
        }
    }
}

struct TransferQueue {
    jobs: Vec<Job>,
    is_enabled: bool,
    version: u64,
    last_status: Vec<JobStatus>,
}

static QUEUE: LazyLock<Mutex<TransferQueue>> = LazyLock::new(|| Mutex::new(TransferQueue::new()));

impl TransferQueue {
    fn new() -> Self {
        Self {
            jobs: Vec::new(),
            is_enabled: true,
            version: 0,
            last_status: Vec::new(),
        }
    }

    fn is_busy(&self, drives: &BTreeSet<String>) -> bool {
        self.is_enabled && self.jobs.iter().any(|job| job.keeps_busy(drives))
    }

    fn job(&mut self, job_id: &str) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|job| job.id == job_id)
    }

    fn add(&mut self, new_job: NewJob) {
        let job = Job {
            id: new_job.id,
            control: new_job.control,
            info: new_job.info,
            drives: None,
            is_quick: false,
            state: JobState::Waiting,
            turn: None,
        };
        let position = if new_job.goes_first {
            self.jobs.iter().position(|other| !other.has_started())
        } else {
            None
        };
        self.jobs.insert(position.unwrap_or(self.jobs.len()), job);
    }

    /// Returns `None` when the job can run right away.
    fn line_up(
        &mut self,
        job_id: &str,
        drives: BTreeSet<String>,
        is_quick: bool,
    ) -> Option<oneshot::Receiver<()>> {
        let (turn, wait_for_turn) = oneshot::channel();
        let job = self.job(job_id)?;
        job.drives = Some(drives);
        // A cancelled job only has to end.
        job.is_quick = is_quick || job.control.is_cancelled();
        job.turn = Some(turn);
        self.start_ready();
        let has_started = self.job(job_id).is_none_or(|job| job.has_started());
        (!has_started).then_some(wait_for_turn)
    }

    fn start_ready(&mut self) {
        for index in 0..self.jobs.len() {
            let job = &self.jobs[index];
            let can_start = job.state == JobState::Waiting
                && job
                    .drives
                    .as_ref()
                    .is_some_and(|drives| job.is_quick || !self.is_busy(drives));

            if can_start {
                self.jobs[index].start();
            }
        }
    }

    fn set_paused(&mut self, job_id: &str, is_paused: bool) {
        let Some(job) = self
            .job(job_id)
            .filter(|job| job.info.kind != ADMINISTRATOR_RETRY)
        else {
            return;
        };
        job.state = match (job.state, is_paused) {
            (JobState::Running, true) => JobState::Paused,
            (JobState::Paused, false) => JobState::Running,
            (JobState::Waiting, true) => JobState::Held,
            (JobState::Held, false) => JobState::Waiting,
            (state, _) => state,
        };
        job.control.pause.set_paused(job.state == JobState::Paused);
    }

    /// Moves a waiting job by one place, past the jobs that already run.
    fn move_job(&mut self, job_id: &str, is_up: bool) {
        let waiting: Vec<usize> = (0..self.jobs.len())
            .filter(|index| !self.jobs[*index].has_started())
            .collect();
        let Some(place) = waiting
            .iter()
            .position(|index| self.jobs[*index].id == job_id)
        else {
            return;
        };
        let neighbor = if is_up {
            place.checked_sub(1)
        } else {
            Some(place + 1)
        };

        if let Some(neighbor) = neighbor.and_then(|neighbor| waiting.get(neighbor)) {
            self.jobs.swap(waiting[place], *neighbor);
        }
    }

    /// `None` when nothing changed that the window has to know.
    fn new_status(&mut self) -> Option<QueueStatus> {
        let jobs: Vec<JobStatus> = self
            .jobs
            .iter()
            .filter(|job| job.drives.is_some())
            .map(|job| JobStatus {
                job_id: job.id.clone(),
                state: job.state,
            })
            .collect();

        if jobs == self.last_status {
            return None;
        }

        self.last_status.clone_from(&jobs);
        self.version += 1;
        Some(QueueStatus {
            version: self.version,
            jobs,
        })
    }
}

fn with_queue<T>(action: impl FnOnce(&mut TransferQueue) -> T) -> T {
    action(&mut QUEUE.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Changes the queue, starts the jobs whose turn has come and tells the windows.
fn change_queue<T>(app: &AppHandle, action: impl FnOnce(&mut TransferQueue) -> T) -> T {
    let (result, status) = with_queue(|queue| {
        let result = action(queue);
        queue.start_ready();
        (result, queue.new_status())
    });

    if let Some(status) = status {
        let _ = app.emit("copy-move-queue-changed", &status);
    }
    result
}

pub(crate) fn add_job(job: NewJob) {
    with_queue(|queue| queue.add(job));
}

/// Gives a job its place among those that use the same drives. Returns `None` when it can run
/// right away.
pub(crate) fn line_up(
    app: &AppHandle,
    job_id: &str,
    drives: BTreeSet<String>,
    is_quick: bool,
) -> Option<oneshot::Receiver<()>> {
    change_queue(app, |queue| queue.line_up(job_id, drives, is_quick))
}

pub(crate) fn remove_job(app: &AppHandle, job_id: &str) {
    change_queue(app, |queue| queue.jobs.retain(|job| job.id != job_id));
}

/// Whether a job with these drives would have to wait now.
pub(crate) fn is_busy(drives: &BTreeSet<String>) -> bool {
    with_queue(|queue| queue.is_busy(drives))
}

/// A waiting job gets its turn, so it can end the same way as the others.
pub(crate) fn cancel_job(app: &AppHandle, job_id: &str) -> bool {
    change_queue(app, |queue| {
        let Some(job) = queue.job(job_id) else {
            return false;
        };
        job.control.cancel();
        if job.turn.is_some() && !job.has_started() {
            job.is_quick = true;
            job.start();
        }
        true
    })
}

/// A paused transfer can go on after the next start, so it does not keep the app from quitting.
pub(crate) fn has_unpaused_jobs() -> bool {
    with_queue(|queue| {
        queue.jobs.iter().any(|job| {
            matches!(job.state, JobState::Waiting | JobState::Running)
                || matches!(job.info.kind.as_str(), UNDO | RENAME)
        })
    })
}

pub(crate) fn drives_of(source_paths: &[String], destination_path: &str) -> BTreeSet<String> {
    let folders: BTreeSet<&Path> = source_paths
        .iter()
        .filter_map(|path| Path::new(path).parent())
        .chain([Path::new(destination_path)])
        .collect();
    folders.into_iter().flat_map(physical_drives).collect()
}

/// Whether the transfer is so small that waiting would take longer than the work.
pub(crate) fn is_quick(source_paths: &[String], destination_path: &str, is_move: bool) -> bool {
    let destination = Path::new(destination_path);
    let deadline = Instant::now() + QUICK_CHECK_TIME;
    let (mut bytes, mut items) = (0u64, 0u64);
    let mut pending: Vec<PathBuf> = Vec::new();

    for source_path in source_paths {
        let source = Path::new(source_path);
        let is_rename = is_move
            && source
                .parent()
                .is_some_and(|folder| is_same_volume(folder, destination));
        if !is_rename {
            pending.push(source.to_owned());
        }
        if pending.len() as u64 > QUICK_ITEMS || Instant::now() > deadline {
            return false;
        }
    }

    while let Some(path) = pending.pop() {
        let Ok(metadata) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        items += 1;
        if metadata.is_file() {
            bytes = bytes.saturating_add(metadata.len());
        }
        if bytes > QUICK_BYTES || items > QUICK_ITEMS || Instant::now() > deadline {
            return false;
        }
        if metadata.is_dir() {
            let entries = std::fs::read_dir(&path).into_iter().flatten().flatten();
            pending.extend(
                entries
                    .take(QUICK_ITEMS as usize + 1)
                    .map(|entry| entry.path()),
            );
        }
    }

    true
}

/// What is there and in which state, for a window that was just loaded.
#[tauri::command]
pub fn list_copy_move_jobs() -> Vec<ActiveJob> {
    with_queue(|queue| {
        queue
            .jobs
            .iter()
            // The window that asked for it is the only one that gets its result.
            .filter(|job| job.info.kind != ADMINISTRATOR_RETRY)
            .map(|job| ActiveJob {
                job_id: job.id.clone(),
                state: job.state,
                info: job.info.clone(),
            })
            .collect()
    })
}

#[tauri::command]
pub fn set_copy_move_jobs_paused(app: AppHandle, job_ids: Vec<String>, is_paused: bool) {
    change_queue(&app, |queue| {
        for job_id in &job_ids {
            queue.set_paused(job_id, is_paused);
        }
    });
}

#[tauri::command]
pub fn move_queued_copy_move_job(app: AppHandle, job_id: String, is_up: bool) {
    change_queue(&app, |queue| queue.move_job(&job_id, is_up));
}

#[tauri::command]
pub fn start_queued_copy_move_job(app: AppHandle, job_id: String) {
    change_queue(&app, |queue| {
        if let Some(job) = queue.job(&job_id).filter(|job| job.turn.is_some()) {
            job.start();
        }
    });
}

#[tauri::command]
pub fn configure_transfers(
    app: AppHandle,
    is_queue_enabled: bool,
    speed_limit_bytes_per_second: u64,
) {
    crate::file_operations::set_speed_limit(speed_limit_bytes_per_second);
    change_queue(&app, |queue| queue.is_enabled = is_queue_enabled);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(id: &str, goes_first: bool) -> NewJob {
        NewJob {
            id: id.to_string(),
            control: TransferControl::default(),
            info: JobInfo {
                kind: "copy".to_string(),
                source_paths: Vec::new(),
                destination_path: String::new(),
            },
            goes_first,
        }
    }

    fn add(queue: &mut TransferQueue, id: &str, drives: &[&str]) -> Option<oneshot::Receiver<()>> {
        queue.add(job(id, false));
        let drives = drives.iter().map(|drive| drive.to_string()).collect();
        queue.line_up(id, drives, false)
    }

    fn states(queue: &TransferQueue) -> Vec<(&str, JobState)> {
        queue
            .jobs
            .iter()
            .map(|job| (job.id.as_str(), job.state))
            .collect()
    }

    fn finish(queue: &mut TransferQueue, id: &str) {
        queue.jobs.retain(|job| job.id != id);
        queue.start_ready();
    }

    #[test]
    fn transfers_of_one_drive_take_turns() {
        use JobState::*;
        let mut queue = TransferQueue::new();
        assert!(add(&mut queue, "a", &["1", "2"]).is_none());
        let mut turn = add(&mut queue, "b", &["2", "3"]).unwrap();
        add(&mut queue, "c", &["2"]);
        assert!(add(&mut queue, "other drive", &["4"]).is_none());
        assert_eq!(
            states(&queue),
            [
                ("a", Running),
                ("b", Waiting),
                ("c", Waiting),
                ("other drive", Running)
            ]
        );
        assert!(turn.try_recv().is_err());

        finish(&mut queue, "a");
        assert!(turn.try_recv().is_ok());
        assert_eq!(
            states(&queue),
            [("b", Running), ("c", Waiting), ("other drive", Running)]
        );
    }

    #[test]
    fn a_quick_transfer_neither_waits_nor_holds_up_others() {
        let mut queue = TransferQueue::new();
        add(&mut queue, "big", &["1"]);
        queue.add(job("quick", false));
        let drives = BTreeSet::from(["1".to_string(), "2".to_string()]);
        assert!(queue.line_up("quick", drives, true).is_none());
        assert!(add(&mut queue, "next", &["2"]).is_none());
    }

    #[test]
    fn a_paused_transfer_lets_the_next_one_go() {
        use JobState::*;
        let mut queue = TransferQueue::new();
        add(&mut queue, "a", &["1"]);
        add(&mut queue, "b", &["1"]);
        add(&mut queue, "c", &["1"]);

        // Pausing all of them must not start any.
        for id in ["a", "b", "c"] {
            queue.set_paused(id, true);
        }
        queue.start_ready();
        assert_eq!(states(&queue), [("a", Paused), ("b", Held), ("c", Held)]);

        queue.set_paused("b", false);
        queue.start_ready();
        assert_eq!(states(&queue), [("a", Paused), ("b", Running), ("c", Held)]);

        queue.set_paused("a", false);
        assert!(!queue.jobs[0].control.pause.is_paused());
        assert_eq!(states(&queue)[0], ("a", Running));
    }

    #[test]
    fn waiting_transfers_can_be_reordered_and_started() {
        use JobState::*;
        let mut queue = TransferQueue::new();
        add(&mut queue, "a", &["1"]);
        add(&mut queue, "b", &["1"]);
        add(&mut queue, "elsewhere", &["2"]);
        add(&mut queue, "c", &["1"]);

        queue.move_job("c", true);
        queue.move_job("c", true);
        assert_eq!(
            states(&queue),
            [
                ("a", Running),
                ("c", Waiting),
                ("elsewhere", Running),
                ("b", Waiting)
            ]
        );
        queue.move_job("b", false);

        queue.add(job("answered", true));
        assert_eq!(queue.jobs[1].id, "answered");
        // Its drives are not known yet, so it can't start, whatever is free.
        assert!(queue.new_status().unwrap().jobs.len() == 4);
        let drives = BTreeSet::from(["1".to_string()]);
        assert!(queue.line_up("answered", drives, false).is_some());

        queue.is_enabled = false;
        queue.start_ready();
        assert!(states(&queue).iter().all(|(_, state)| *state == Running));
    }

    #[test]
    fn only_small_transfers_are_quick() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("source");
        std::fs::create_dir(&source).unwrap();
        for index in 0..150 {
            std::fs::write(source.join(index.to_string()), b"small").unwrap();
        }
        let sources = [source.to_string_lossy().into_owned()];
        let destination = temp.path().to_string_lossy();
        assert!(is_quick(&sources, &destination, false));

        for index in 150..250 {
            std::fs::write(source.join(index.to_string()), b"small").unwrap();
        }
        assert!(!is_quick(&sources, &destination, false));
        // Inside a volume a move is only a rename.
        assert!(is_quick(&sources, &destination, true));

        std::fs::remove_dir_all(&source).unwrap();
        let big_file = std::fs::File::create(&source).unwrap();
        big_file.set_len(QUICK_BYTES + 1).unwrap();
        assert!(!is_quick(&sources, &destination, false));
    }
}
