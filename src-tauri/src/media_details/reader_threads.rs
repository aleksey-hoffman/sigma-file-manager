// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Reads many files with a few threads. A drive that stopped responding can hold a thread forever,
//! so every drive has its own limit and a request gives up when nothing moves anymore.

use std::collections::{HashMap, VecDeque};
use std::path::{Component, Path};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use once_cell::sync::Lazy;

use super::MediaDetailsResult;

const MAX_THREADS_PER_DRIVE: usize = 4;
const MAX_BACKGROUND_THREADS_PER_DRIVE: usize = 3;
const NO_PROGRESS_TIME_LIMIT: Duration = Duration::from_secs(8);
const THREAD_RETRY_INTERVAL: Duration = Duration::from_millis(50);

pub type ReadFile = fn(&Path, &Arc<AtomicBool>) -> MediaDetailsResult;
type FileQueue = Arc<Mutex<VecDeque<(usize, String)>>>;

static RUNNING_THREADS: Lazy<Mutex<HashMap<String, usize>>> = Lazy::new(Mutex::default);

/// Counts a running thread until it ends, also when the request that started it is long gone.
struct RunningThread(String);

impl RunningThread {
    fn start(drive: &str, limit: usize) -> Option<Self> {
        let mut running = RUNNING_THREADS
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let count = running.entry(drive.to_string()).or_default();

        if *count >= limit {
            return None;
        }

        *count += 1;
        Some(Self(drive.to_string()))
    }
}

impl Drop for RunningThread {
    fn drop(&mut self) {
        let mut running = RUNNING_THREADS
            .lock()
            .unwrap_or_else(PoisonError::into_inner);

        if let Some(count) = running.get_mut(&self.0) {
            *count -= 1;

            if *count == 0 {
                running.remove(&self.0);
            }
        }
    }
}

/// A name for the drive of a path that needs no answer from the drive itself.
fn drive_of(path: &str) -> String {
    let normalized = path.replace('\\', "/");

    if let Some(network_path) = normalized.strip_prefix("//") {
        return network_path
            .split('/')
            .take(2)
            .collect::<Vec<_>>()
            .join("/")
            .to_lowercase();
    }

    if normalized.as_bytes().get(1) == Some(&b':') {
        return normalized[..1].to_lowercase();
    }

    let folders: Vec<_> = Path::new(&normalized)
        .parent()
        .into_iter()
        .flat_map(Path::components)
        .filter_map(|component| match component {
            Component::Normal(name) => name.to_str(),
            _ => None,
        })
        .collect();
    let mount_depth = match folders.first() {
        Some(&("mnt" | "net" | "Volumes")) => 2,
        Some(&"media") => 3,
        Some(&"run") => 5,
        _ => 0,
    };

    format!("/{}", folders[..folders.len().min(mount_depth)].join("/"))
}

fn spawn_reader(
    thread: RunningThread,
    queue: FileQueue,
    is_cancelled: Arc<AtomicBool>,
    results: Sender<(usize, MediaDetailsResult)>,
    read_file: ReadFile,
) {
    let _ = std::thread::Builder::new()
        .name("media-details".to_string())
        .spawn(move || {
            let _thread = thread;

            while !is_cancelled.load(Ordering::Relaxed) {
                let next = queue
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .pop_front();
                let Some((index, path)) = next else {
                    break;
                };

                if results
                    .send((index, read_file(Path::new(&path), &is_cancelled)))
                    .is_err()
                {
                    break;
                }
            }
        });
}

pub fn read_all(
    paths: Vec<String>,
    is_background: bool,
    is_cancelled: &Arc<AtomicBool>,
    read_file: ReadFile,
) -> Vec<MediaDetailsResult> {
    read_all_within(
        paths,
        is_background,
        is_cancelled,
        read_file,
        NO_PROGRESS_TIME_LIMIT,
    )
}

fn read_all_within(
    paths: Vec<String>,
    is_background: bool,
    is_cancelled: &Arc<AtomicBool>,
    read_file: ReadFile,
    time_limit: Duration,
) -> Vec<MediaDetailsResult> {
    let thread_limit = if is_background {
        MAX_BACKGROUND_THREADS_PER_DRIVE
    } else {
        MAX_THREADS_PER_DRIVE
    };
    let mut all_results = vec![MediaDetailsResult::UNREAD; paths.len()];
    let mut remaining = paths.len();
    let mut queues: HashMap<String, FileQueue> = HashMap::new();

    for (index, path) in paths.into_iter().enumerate() {
        queues
            .entry(drive_of(&path))
            .or_default()
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back((index, path));
    }

    let (sender, receiver) = channel();
    let mut last_progress = Instant::now();

    while remaining > 0
        && !is_cancelled.load(Ordering::Relaxed)
        && last_progress.elapsed() < time_limit
    {
        for (drive, queue) in &queues {
            let waiting = queue.lock().unwrap_or_else(PoisonError::into_inner).len();

            for _ in 0..waiting.min(thread_limit) {
                let Some(thread) = RunningThread::start(drive, thread_limit) else {
                    break;
                };
                spawn_reader(
                    thread,
                    Arc::clone(queue),
                    Arc::clone(is_cancelled),
                    sender.clone(),
                    read_file,
                );
            }
        }

        match receiver.recv_timeout(THREAD_RETRY_INTERVAL) {
            Ok((index, result)) => {
                all_results[index] = result;
                remaining -= 1;
                last_progress = Instant::now();

                while let Ok((index, result)) = receiver.try_recv() {
                    all_results[index] = result;
                    remaining -= 1;
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    // Threads that come back from a slow drive later find nothing more to do.
    is_cancelled.store(true, Ordering::Relaxed);
    all_results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media_details::MediaDetails;

    fn read_named(path: &Path, _is_cancelled: &Arc<AtomicBool>) -> MediaDetailsResult {
        if path.to_string_lossy().contains("stuck") {
            std::thread::sleep(Duration::from_secs(3));
        }

        MediaDetailsResult {
            is_read: true,
            details: Some(MediaDetails {
                title: path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned()),
                ..Default::default()
            }),
        }
    }

    #[test]
    fn answers_in_the_order_of_the_paths() {
        let paths: Vec<String> = (0..500)
            .map(|index| format!("/mnt/order/{index}"))
            .collect();
        let results = read_all(paths, true, &Arc::default(), read_named);

        for (index, result) in results.iter().enumerate() {
            let title = result.details.as_ref().unwrap().title.as_deref();
            assert_eq!(title, Some(index.to_string().as_str()));
        }
    }

    #[test]
    fn a_stuck_drive_does_not_hold_up_the_others() {
        let mut paths = vec!["/mnt/one/file".to_string()];
        paths.extend((0..20).map(|index| format!("/mnt/stuck/{index}")));
        let started_at = Instant::now();
        let limit = Duration::from_millis(400);
        let results = read_all_within(paths, false, &Arc::default(), read_named, limit);

        assert!(started_at.elapsed() < Duration::from_secs(2));
        assert!(results[0].is_read);
        assert!(results[1..].iter().all(|result| !result.is_read));
        let running = RUNNING_THREADS
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        assert_eq!(running.get("/mnt/stuck"), Some(&MAX_THREADS_PER_DRIVE));
    }

    #[test]
    fn a_cancelled_request_returns_at_once() {
        let is_cancelled = Arc::new(AtomicBool::new(true));
        let results = read_all(
            vec!["/mnt/stuck-too/a".to_string()],
            false,
            &is_cancelled,
            read_named,
        );
        assert_eq!(results, [MediaDetailsResult::UNREAD]);
    }

    #[test]
    fn tells_drives_apart_without_asking_them() {
        assert_eq!(drive_of("C:/Users/a.jpg"), "c");
        assert_eq!(drive_of(r"c:\a.jpg"), "c");
        assert_eq!(drive_of("//NAS/Photos/2024/a.jpg"), "nas/photos");
        assert_eq!(drive_of("/home/me/a.jpg"), "/");
        assert_eq!(
            drive_of("/mnt/nas/2024/a.jpg"),
            drive_of("/mnt/nas/2024/b.jpg")
        );
        assert_ne!(drive_of("/mnt/nas/a.jpg"), drive_of("/home/a.jpg"));
    }
}
