// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Runs a copy or a move and reports how far it is.

use super::scan::TransferScan;
use super::tracker::{TransferTotals, TransferTracker};
use crate::keep_awake::KeepAwake;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

const PROGRESS_INTERVAL: Duration = Duration::from_millis(200);
/// How often the journal notes how far the transfer is.
const BEAT_INTERVAL: Duration = Duration::from_secs(2);
/// How long a transfer waits for the count, so that most of them check the space before they
/// write anything. A bigger one starts, and the check follows when the count is done.
const SCAN_WAIT: Duration = Duration::from_millis(300);
/// Creating a file takes about as long as writing this much, so a lot of small files does not
/// look faster or slower than one big file.
const ITEM_WEIGHT_BYTES: u64 = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferProgress {
    /// Missing until the items are counted.
    pub percent: Option<u32>,
    pub current_item: String,
    pub is_removing_sources: bool,
    pub is_paused: bool,
    pub processed_count: u64,
    pub total_count: Option<u64>,
    pub processed_bytes: u64,
    pub total_bytes: Option<u64>,
    pub bytes_per_second: Option<u64>,
    pub remaining_seconds: Option<u64>,
}

/// An average of the recent speed. Older samples fade out over `memory`.
#[derive(Default)]
struct SmoothedRate {
    average: f64,
    weight: f64,
    previous: u64,
}

impl SmoothedRate {
    fn add(&mut self, value: u64, elapsed: Duration, memory: Duration) {
        let rate = value.saturating_sub(self.previous) as f64 / elapsed.as_secs_f64().max(0.001);
        let kept = (-elapsed.as_secs_f64() / memory.as_secs_f64()).exp();
        self.average = self.average * kept + rate * (1.0 - kept);
        self.weight = self.weight * kept + (1.0 - kept);
        self.previous = value;
    }

    fn per_second(&self) -> f64 {
        if self.weight > 0.0 {
            self.average / self.weight
        } else {
            0.0
        }
    }
}

#[derive(Default)]
struct RateEstimator {
    bytes: SmoothedRate,
    work: SmoothedRate,
    elapsed: Duration,
}

fn work_units(bytes: u64, items: u64) -> u64 {
    bytes.saturating_add(items.saturating_mul(ITEM_WEIGHT_BYTES))
}

impl RateEstimator {
    const SPEED_MEMORY: Duration = Duration::from_secs(3);
    const FIRST_ESTIMATE_AFTER: Duration = Duration::from_secs(2);

    fn add(&mut self, bytes: u64, items: u64, elapsed: Duration) {
        self.elapsed += elapsed;
        self.bytes.add(bytes, elapsed, Self::SPEED_MEMORY);
        // The longer it runs, the less a short pause should change the estimate.
        let memory = (self.elapsed / 4).clamp(Duration::from_secs(5), Duration::from_secs(60));
        self.work.add(work_units(bytes, items), elapsed, memory);
    }

    fn bytes_per_second(&self) -> Option<u64> {
        let rate = self.bytes.per_second() as u64;
        (rate > 0).then_some(rate)
    }

    fn remaining_seconds(&self, remaining_work: u64) -> Option<u64> {
        let rate = self.work.per_second();
        (self.elapsed >= Self::FIRST_ESTIMATE_AFTER && rate >= 1.0)
            .then(|| (remaining_work as f64 / rate).ceil() as u64)
    }
}

fn percent_done(bytes: u64, items: u64, totals: TransferTotals) -> u32 {
    let total = work_units(totals.bytes, totals.items).max(1);
    let percent = u128::from(work_units(bytes, items)) * 100 / u128::from(total);
    // Checking and removing the sources is still ahead when the last byte is copied.
    percent.min(99) as u32
}

fn read_progress(tracker: &TransferTracker, estimator: &RateEstimator) -> TransferProgress {
    let totals = tracker.totals();
    // Files can grow while they are copied, and "11 of 10" would look broken.
    let within = |value: u64, total: Option<u64>| total.map_or(value, |total| value.min(total));
    let bytes = within(tracker.copied_bytes(), totals.map(|totals| totals.bytes));
    let items = within(tracker.finished_items(), totals.map(|totals| totals.items));
    let is_removing_sources = tracker.is_removing_sources();
    let is_paused = tracker.is_paused();
    let has_speed = !is_removing_sources && !is_paused;

    TransferProgress {
        percent: totals.map(|totals| percent_done(bytes, items, totals)),
        current_item: tracker.current_item(),
        is_removing_sources,
        is_paused,
        processed_count: items,
        total_count: totals.map(|totals| totals.items),
        processed_bytes: bytes,
        total_bytes: totals.map(|totals| totals.bytes),
        bytes_per_second: estimator.bytes_per_second().filter(|_| has_speed),
        remaining_seconds: totals.filter(|_| has_speed).and_then(|totals| {
            let remaining = work_units(totals.bytes, totals.items) - work_units(bytes, items);
            estimator.remaining_seconds(remaining)
        }),
    }
}

/// Reports at a fixed pace no matter how many threads copy or how often they update the tracker.
fn report_until_done(
    tracker: &TransferTracker,
    done: &Receiver<()>,
    on_progress: impl Fn(TransferProgress),
) {
    let mut estimator = RateEstimator::default();
    let mut last_sample = Instant::now();
    let mut last_progress = None;
    let mut keep_awake = Some(KeepAwake::hold());
    let mut last_beat = last_sample;

    while done.recv_timeout(PROGRESS_INTERVAL) == Err(RecvTimeoutError::Timeout) {
        let now = Instant::now();
        if tracker.is_paused() {
            keep_awake = None;
        } else {
            keep_awake.get_or_insert_with(KeepAwake::hold);
            estimator.add(tracker.new_bytes(), tracker.new_items(), now - last_sample);
        }
        last_sample = now;
        if now - last_beat >= BEAT_INTERVAL {
            tracker.beat();
            last_beat = now;
        }
        let progress = read_progress(tracker, &estimator);

        if last_progress.as_ref() != Some(&progress) {
            on_progress(progress.clone());
            last_progress = Some(progress);
        }
    }
}

/// Runs the transfer on this thread, with the count and the progress next to it. All of them end
/// with the transfer, also when it panics.
pub(crate) fn run_transfer<T>(
    tracker: &TransferTracker,
    scan: Option<&TransferScan>,
    on_progress: impl Fn(TransferProgress) + Send,
    transfer: impl FnOnce() -> T,
) -> T {
    struct SetOnDrop<'flag>(&'flag AtomicBool);

    impl Drop for SetOnDrop<'_> {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }

    let is_over = AtomicBool::new(false);

    std::thread::scope(|scope| {
        let _over_guard = SetOnDrop(&is_over);
        let (_done_guard, done) = channel::<()>();
        scope.spawn(move || report_until_done(tracker, &done, on_progress));

        if let Some(scan) = scan {
            let (scanned_guard, scanned) = channel::<()>();
            let is_over = &is_over;
            let wait_until = Instant::now() + SCAN_WAIT;
            scope.spawn(move || {
                scan.run(tracker, is_over, wait_until);
                drop(scanned_guard);
            });
            let _ = scanned.recv_timeout(SCAN_WAIT + SCAN_WAIT / 10);
        }

        transfer()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    const TICK: Duration = Duration::from_millis(200);

    /// A busy computer can hold the reporting thread back, so a test can't count on a fixed time.
    fn wait_for_report(
        reports: &Mutex<Vec<TransferProgress>>,
        is_expected: impl Fn(&TransferProgress) -> bool,
    ) {
        let started = Instant::now();
        while !reports.lock().unwrap().last().is_some_and(&is_expected) {
            assert!(started.elapsed() < Duration::from_secs(30), "no report");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_short_pause_does_not_ruin_the_estimate() {
        let mut estimator = RateEstimator::default();
        let megabytes_per_tick = 20 * 1024 * 1024;
        let mut copied = 0;

        for _ in 0..600 {
            copied += megabytes_per_tick;
            estimator.add(copied, 0, TICK);
        }

        let remaining = 5 * 60 * 5 * megabytes_per_tick;
        let steady = estimator.remaining_seconds(remaining).unwrap();
        assert!((299..=301).contains(&steady), "{steady}");

        for _ in 0..5 {
            estimator.add(copied, 0, TICK);
        }
        let paused = estimator.remaining_seconds(remaining).unwrap();
        assert!((301..=320).contains(&paused), "{paused}");
    }

    #[test]
    fn the_first_estimate_is_not_thrown_off_by_the_start() {
        let mut estimator = RateEstimator::default();
        estimator.add(1000, 0, TICK);
        assert_eq!(estimator.remaining_seconds(1000), None);
        for tick in 2..=15 {
            estimator.add(tick * 1000, 0, TICK);
        }
        assert_eq!(estimator.bytes_per_second(), Some(5000));
        assert_eq!(estimator.remaining_seconds(50_000), Some(10));
    }

    #[test]
    fn small_files_move_the_bar_too() {
        let totals = TransferTotals {
            bytes: 1000,
            items: 1000,
        };
        assert_eq!(percent_done(500, 500, totals), 50);
        assert_eq!(percent_done(1000, 1000, totals), 99);
        assert_eq!(percent_done(0, 0, TransferTotals { bytes: 0, items: 0 }), 0);
    }

    #[test]
    fn progress_is_reported_while_one_call_is_busy() {
        let tracker = TransferTracker::default();
        let reports = Mutex::new(Vec::new());
        tracker.set_totals(TransferTotals {
            bytes: 100 << 20,
            items: 1,
        });

        let started = Instant::now();
        run_transfer(
            &tracker,
            None,
            |progress| reports.lock().unwrap().push(progress),
            || {
                let file = tracker.start_file(std::path::Path::new("huge.bin"), 100 << 20);
                for step in 1..=4 {
                    file.set_copied(step * (10 << 20));
                    wait_for_report(&reports, |report| {
                        report.processed_bytes == step * (10 << 20)
                    });
                }
            },
        );

        let most_reports = started.elapsed().as_millis() / PROGRESS_INTERVAL.as_millis();
        let reports = reports.into_inner().unwrap();
        assert!(reports.len() as u128 <= most_reports, "{}", reports.len());
        let last = reports.last().unwrap();
        assert_eq!(last.current_item, "huge.bin");
        assert_eq!(last.percent, Some(39));
        assert!(last.bytes_per_second.is_some());
    }

    #[test]
    fn a_pause_is_left_out_of_the_speed() {
        let control = crate::file_operations::TransferControl::default();
        let tracker = TransferTracker::new(control.clone());
        let reports = Mutex::new(Vec::new());
        let size = 100 << 20;
        tracker.set_totals(TransferTotals {
            bytes: size,
            items: 1,
        });

        run_transfer(
            &tracker,
            None,
            |progress| reports.lock().unwrap().push(progress),
            || {
                let file = tracker.start_file(std::path::Path::new("huge.bin"), size);
                file.set_copied(size / 4);
                std::thread::sleep(Duration::from_millis(500));
                control.pause.set_paused(true);
                std::thread::scope(|scope| {
                    scope.spawn(|| file.advance_to(size / 2));
                    std::thread::sleep(Duration::from_millis(1500));
                    wait_for_report(&reports, |report| report.is_paused);
                    control.pause.set_paused(false);
                });
                std::thread::sleep(Duration::from_millis(500));
                wait_for_report(&reports, |report| !report.is_paused);
            },
        );

        let reports = reports.into_inner().unwrap();
        let paused = reports.iter().find(|report| report.is_paused).unwrap();
        assert_eq!(paused.bytes_per_second, None);
        let last = reports.last().unwrap();
        assert!(!last.is_paused);
        assert!(last.bytes_per_second.unwrap() > size / 4, "{last:?}");
    }

    #[test]
    fn a_panic_does_not_leave_the_threads_waiting() {
        let tracker = TransferTracker::default();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_transfer(&tracker, None, |_| {}, || panic!("copy failed"))
        }));
        assert!(result.is_err());
    }
}
