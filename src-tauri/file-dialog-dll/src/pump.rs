// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Waiting on the app's UI thread. Windows' dialog runs a modal message loop, so the app keeps
//! painting and STA calls keep arriving; every wait here pumps messages the same way.

use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::System::Threading::INFINITE;
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, MsgWaitForMultipleObjectsEx, PeekMessageW, PostQuitMessage, TranslateMessage,
    MSG, MWMO_INPUTAVAILABLE, PM_REMOVE, QS_ALLINPUT, WM_QUIT,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wake {
    Signaled,
    TimedOut,
    /// WM_QUIT arrived. It is posted again for the app's own loop.
    Quit,
    Failed,
}

/// False when WM_QUIT came out of the queue.
fn dispatch_pending_messages() -> bool {
    let mut message = MSG::default();
    unsafe {
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            if message.message == WM_QUIT {
                PostQuitMessage(message.wParam.0 as i32);
                return false;
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
    true
}

fn milliseconds_until(deadline: Option<Instant>) -> Option<u32> {
    let Some(deadline) = deadline else {
        return Some(INFINITE);
    };
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return None;
    }
    Some(
        remaining
            .as_micros()
            .div_ceil(1000)
            .min(u128::from(INFINITE - 1)) as u32,
    )
}

/// Waits until `handle` is signaled (or only for the deadline when there is none).
pub fn wait(handle: Option<HANDLE>, deadline: Option<Instant>) -> Wake {
    let handles: Vec<HANDLE> = handle.into_iter().collect();
    loop {
        if !dispatch_pending_messages() {
            return Wake::Quit;
        }
        let Some(timeout) = milliseconds_until(deadline) else {
            return Wake::TimedOut;
        };
        let woken = unsafe {
            MsgWaitForMultipleObjectsEx(
                (!handles.is_empty()).then_some(handles.as_slice()),
                timeout,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            )
        };
        if woken == WAIT_TIMEOUT {
            continue;
        }
        let Some(index) = woken.0.checked_sub(WAIT_OBJECT_0.0) else {
            return Wake::Failed;
        };
        match (index as usize).cmp(&handles.len()) {
            std::cmp::Ordering::Less => return Wake::Signaled,
            std::cmp::Ordering::Equal => continue,
            std::cmp::Ordering::Greater => return Wake::Failed,
        }
    }
}

/// Keeps the app responsive for `duration`. False when WM_QUIT arrived.
pub fn pump_for(duration: Duration) -> bool {
    wait(None, Some(Instant::now() + duration)) != Wake::Quit
}
