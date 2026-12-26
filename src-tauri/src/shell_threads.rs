// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{SHCreateThreadRef, SHSetThreadRef};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MsgWaitForMultipleObjects, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
    QS_ALLINPUT,
};

const COMMAND_SLOT_TIME_LIMIT: Duration = Duration::from_secs(1);
/// Some extensions post messages to the calling thread without holding a reference to it.
const MINIMUM_COMMAND_THREAD_TIME: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellCallError {
    /// Every thread is still busy, most likely with calls that never return.
    NoFreeThread,
    TimedOut,
    Panicked,
}

impl std::fmt::Display for ShellCallError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::NoFreeThread => "Earlier shell calls have not finished yet",
            Self::TimedOut => "The shell call took too long",
            Self::Panicked => "The shell call failed",
        })
    }
}

/// Runs calls that load third-party shell extensions, each on a COM thread of its own.
///
/// An extension can hang forever, and a thread that is stuck in one cannot be stopped safely. Such
/// a thread is left behind and keeps its slot, so at most `max_threads` of them can pile up.
pub struct ShellThreads {
    name: &'static str,
    max_threads: usize,
    running: Mutex<usize>,
    thread_finished: Condvar,
}

struct RunningThread(&'static ShellThreads);

impl Drop for RunningThread {
    fn drop(&mut self) {
        *self.0.lock_running() -= 1;
        self.0.thread_finished.notify_one();
    }
}

impl ShellThreads {
    pub const fn new(name: &'static str, max_threads: usize) -> Self {
        Self {
            name,
            max_threads,
            running: Mutex::new(0),
            thread_finished: Condvar::new(),
        }
    }

    fn lock_running(&self) -> MutexGuard<'_, usize> {
        self.running.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait_for_slot(&'static self, time_limit: Duration) -> Result<RunningThread, ShellCallError> {
        let (mut running, _) = self
            .thread_finished
            .wait_timeout_while(self.lock_running(), time_limit, |running| {
                *running >= self.max_threads
            })
            .unwrap_or_else(PoisonError::into_inner);

        if *running >= self.max_threads {
            return Err(ShellCallError::NoFreeThread);
        }

        *running += 1;
        Ok(RunningThread(self))
    }

    fn spawn<T: Send + 'static>(
        &'static self,
        slot_time_limit: Duration,
        call: impl FnOnce() -> T + Send + 'static,
        after_call: impl FnOnce() + Send + 'static,
    ) -> Result<Receiver<T>, ShellCallError> {
        let running_thread = self.wait_for_slot(slot_time_limit)?;
        let (result_sender, result_receiver) = channel();

        std::thread::Builder::new()
            .name(self.name.to_string())
            .spawn(move || {
                let _running_thread = running_thread;
                let needs_uninit =
                    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();

                if let Ok(result) = catch_unwind(AssertUnwindSafe(call)) {
                    let _ = result_sender.send(result);
                }

                drop(result_sender);
                after_call();

                if needs_uninit {
                    unsafe { CoUninitialize() };
                }
            })
            .map_err(|_| ShellCallError::NoFreeThread)?;

        Ok(result_receiver)
    }

    /// Blocks until the call returns or the time is up.
    pub fn run<T: Send + 'static>(
        &'static self,
        time_limit: Duration,
        call: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, ShellCallError> {
        let deadline = Instant::now() + time_limit;

        self.spawn(time_limit, call, || {})?
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            .map_err(|error| match error {
                RecvTimeoutError::Timeout => ShellCallError::TimedOut,
                RecvTimeoutError::Disconnected => ShellCallError::Panicked,
            })
    }

    /// Runs a menu command. It has no time limit, because a command may show a dialog and wait for
    /// the user. The thread stays alive until the windows and transfers the command started are done.
    pub fn run_command<T: Send + 'static>(
        &'static self,
        command: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, ShellCallError> {
        self.spawn(
            COMMAND_SLOT_TIME_LIMIT,
            move || with_thread_reference(command),
            process_thread_messages_until_released,
        )?
        .recv()
        .map_err(|_| ShellCallError::Panicked)
    }
}

thread_local! {
    static THREAD_REFERENCES: Cell<*mut i32> = const { Cell::new(std::ptr::null_mut()) };
}

/// Lets the shell and its extensions hold the thread open, the way Explorer's own threads do.
fn with_thread_reference<T>(command: impl FnOnce() -> T) -> T {
    let reference_count = Box::into_raw(Box::new(0));
    let mut thread_reference = None;

    unsafe {
        if SHCreateThreadRef(reference_count, &mut thread_reference).is_ok() {
            let _ = SHSetThreadRef(thread_reference.as_ref());
            THREAD_REFERENCES.set(reference_count);
        }
    }

    command()
}

fn process_thread_messages_until_released() {
    let reference_count = THREAD_REFERENCES.get();

    if reference_count.is_null() {
        return;
    }

    unsafe {
        let _ = SHSetThreadRef(None);
        let mut message = MSG::default();
        let minimum_end = Instant::now() + MINIMUM_COMMAND_THREAD_TIME;

        while AtomicI32::from_ptr(reference_count).load(Ordering::Acquire) > 0
            || Instant::now() < minimum_end
        {
            MsgWaitForMultipleObjects(None, false, 100, QS_ALLINPUT);

            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }

        drop(Box::from_raw(reference_count));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stuck_call_times_out_and_keeps_its_slot_until_it_returns() {
        static THREADS: ShellThreads = ShellThreads::new("test-shell-threads", 1);
        let (release, wait_for_release) = channel::<()>();

        let stuck = THREADS.run(Duration::from_millis(30), move || {
            let _ = wait_for_release.recv();
        });
        assert_eq!(stuck, Err(ShellCallError::TimedOut));
        assert_eq!(
            THREADS.run(Duration::from_millis(30), || 1),
            Err(ShellCallError::NoFreeThread)
        );

        release.send(()).unwrap();
        assert_eq!(THREADS.run(Duration::from_secs(5), || 1), Ok(1));
    }

    #[test]
    fn a_panic_does_not_use_up_the_slot() {
        static THREADS: ShellThreads = ShellThreads::new("test-shell-threads", 1);

        let panicked: Result<(), _> = THREADS.run(Duration::from_secs(5), || panic!("expected"));
        assert_eq!(panicked, Err(ShellCallError::Panicked));
        assert_eq!(THREADS.run(Duration::from_secs(5), || 1), Ok(1));
    }
}
