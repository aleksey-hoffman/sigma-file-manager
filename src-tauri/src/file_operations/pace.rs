// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Holds transfers back: one of them while it is paused, all of them to keep the speed limit.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// How long a waiting thread sleeps at most before it checks for itself.
const LONGEST_SLEEP: Duration = Duration::from_millis(200);
/// What can be copied at once after a break, so a drive that answers unevenly is not slowed down.
const BURST: Duration = Duration::from_millis(50);
#[cfg(not(windows))]
const LARGEST_STEP_BYTES: u64 = 4 * 1024 * 1024;
#[cfg(not(windows))]
const SMALLEST_STEP_BYTES: u64 = 64 * 1024;

pub(super) static SPEED_LIMITER: LazyLock<SpeedLimiter> = LazyLock::new(SpeedLimiter::default);

/// Zero means no limit.
pub(crate) fn set_speed_limit(bytes_per_second: u64) {
    SPEED_LIMITER.set_limit(bytes_per_second);
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
pub(crate) struct PauseGate {
    is_paused: AtomicBool,
    sleeping: Mutex<()>,
    changed: Condvar,
}

impl PauseGate {
    pub(crate) fn is_paused(&self) -> bool {
        self.is_paused.load(Ordering::Relaxed)
    }

    pub(crate) fn set_paused(&self, is_paused: bool) {
        let _sleeping = lock(&self.sleeping);
        self.is_paused.store(is_paused, Ordering::Relaxed);
        self.changed.notify_all();
    }

    pub(super) fn wait_while_paused(&self, is_over: impl Fn() -> bool) {
        if !self.is_paused() {
            return;
        }

        let mut sleeping = lock(&self.sleeping);
        while self.is_paused() && !is_over() {
            sleeping = self
                .changed
                .wait_timeout(sleeping, LONGEST_SLEEP)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

/// What the window can do to a transfer that is on its way.
#[derive(Clone, Default)]
pub(crate) struct TransferControl {
    pub cancel: Arc<AtomicBool>,
    pub pause: Arc<PauseGate>,
}

impl From<Arc<AtomicBool>> for TransferControl {
    fn from(cancel: Arc<AtomicBool>) -> Self {
        Self {
            cancel,
            ..Self::default()
        }
    }
}

impl TransferControl {
    pub(crate) fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    pub(crate) fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
        let _sleeping = lock(&self.pause.sleeping);
        self.pause.changed.notify_all();
        SPEED_LIMITER.wake_all();
    }
}

struct Budget {
    granted: f64,
    taken: f64,
    refilled_at: Instant,
}

/// One limit for all threads of all transfers. Everyone takes what they copied from the same
/// budget and waits until it has grown by that much.
pub(super) struct SpeedLimiter {
    bytes_per_second: AtomicU64,
    budget: Mutex<Budget>,
    changed: Condvar,
}

impl Default for SpeedLimiter {
    fn default() -> Self {
        Self {
            bytes_per_second: AtomicU64::new(0),
            budget: Mutex::new(Budget {
                granted: 0.0,
                taken: 0.0,
                refilled_at: Instant::now(),
            }),
            changed: Condvar::new(),
        }
    }
}

impl SpeedLimiter {
    fn limit(&self) -> u64 {
        self.bytes_per_second.load(Ordering::Relaxed)
    }

    pub(super) fn set_limit(&self, bytes_per_second: u64) {
        let mut budget = lock(&self.budget);
        self.refill(&mut budget);
        self.bytes_per_second
            .store(bytes_per_second, Ordering::Relaxed);
        self.changed.notify_all();
    }

    fn wake_all(&self) {
        let _budget = lock(&self.budget);
        self.changed.notify_all();
    }

    /// How much to copy before the next report, so a pause or a limit shows its effect soon.
    #[cfg(not(windows))]
    pub(super) fn step_bytes(&self) -> u64 {
        match self.limit() {
            0 => LARGEST_STEP_BYTES,
            limit => {
                (limit / 10).clamp(SMALLEST_STEP_BYTES, LARGEST_STEP_BYTES) / SMALLEST_STEP_BYTES
                    * SMALLEST_STEP_BYTES
            }
        }
    }

    fn refill(&self, budget: &mut Budget) {
        let now = Instant::now();
        let limit = self.limit() as f64;
        let earned = limit * (now - budget.refilled_at).as_secs_f64();
        let most = budget.taken + limit * BURST.as_secs_f64();
        budget.granted = (budget.granted + earned).min(most);
        budget.refilled_at = now;
    }

    /// Takes the bytes and waits for them, unless `is_over` or the limit is lifted.
    pub(super) fn take(&self, bytes: u64, is_over: impl Fn() -> bool) {
        if self.limit() == 0 || bytes == 0 {
            return;
        }

        let mut budget = lock(&self.budget);
        self.refill(&mut budget);
        budget.taken += bytes as f64;
        let wanted = budget.taken;

        loop {
            let limit = self.limit();
            if limit == 0 {
                budget.granted = budget.taken;
                return;
            }

            self.refill(&mut budget);
            let missing = wanted - budget.granted;
            if missing <= 0.0 || is_over() {
                return;
            }

            let sleep = Duration::from_secs_f64(missing / limit as f64).min(LONGEST_SLEEP);
            budget = self
                .changed
                .wait_timeout(budget, sleep)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 1024 * 1024;

    #[test]
    fn threads_share_one_limit() {
        let limiter = SpeedLimiter::default();
        limiter.set_limit(40 * MIB);
        let started = Instant::now();

        std::thread::scope(|scope| {
            for _ in 0..8 {
                scope.spawn(|| {
                    for _ in 0..20 {
                        limiter.take(MIB / 8, || false);
                    }
                });
            }
        });

        let seconds = started.elapsed().as_secs_f64();
        assert!((0.4..0.8).contains(&seconds), "{seconds}");
    }

    #[test]
    fn a_new_limit_reaches_a_thread_that_already_waits() {
        let limiter = SpeedLimiter::default();
        limiter.set_limit(MIB);
        let started = Instant::now();

        std::thread::scope(|scope| {
            scope.spawn(|| limiter.take(100 * MIB, || false));
            std::thread::sleep(Duration::from_millis(50));
            limiter.set_limit(0);
        });
        assert!(started.elapsed() < Duration::from_millis(500));

        // The debt from before must not slow down the next limit.
        limiter.set_limit(100 * MIB);
        let started = Instant::now();
        limiter.take(MIB, || false);
        assert!(started.elapsed() < Duration::from_millis(200));
    }

    #[test]
    fn a_break_does_not_save_up_speed() {
        let limiter = SpeedLimiter::default();
        limiter.set_limit(10 * MIB);
        limiter.take(MIB, || false);
        std::thread::sleep(Duration::from_millis(400));
        let started = Instant::now();
        limiter.take(2 * MIB, || false);
        assert!(started.elapsed() > Duration::from_millis(100));
    }

    #[test]
    fn a_cancel_ends_the_pause() {
        let control = TransferControl::default();
        control.pause.set_paused(true);

        std::thread::scope(|scope| {
            let waiting = scope.spawn(|| {
                control.pause.wait_while_paused(|| control.is_cancelled());
                Instant::now()
            });
            std::thread::sleep(Duration::from_millis(50));
            assert!(!waiting.is_finished());
            let cancelled_at = Instant::now();
            control.cancel();
            assert!(waiting.join().unwrap() - cancelled_at < Duration::from_millis(100));
        });
    }
}
