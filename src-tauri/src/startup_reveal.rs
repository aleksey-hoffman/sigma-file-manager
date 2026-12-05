// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::main_window;

const FALLBACK_REVEAL_DELAY: Duration = Duration::from_secs(3);

/// The main window is shown by its page once the splash can render, so the user never sees
/// an empty frame. The fallback shows it anyway when the page never reports back.
#[derive(Clone, Default)]
pub struct StartupRevealState {
    pending: Arc<AtomicBool>,
}

impl StartupRevealState {
    fn take_pending(&self) -> bool {
        self.pending.swap(false, Ordering::SeqCst)
    }
}

pub fn reveal_when_page_painted(app: &AppHandle) {
    let state = app.state::<StartupRevealState>().inner().clone();
    state.pending.store(true, Ordering::SeqCst);
    let app = app.clone();

    std::thread::spawn(move || {
        std::thread::sleep(FALLBACK_REVEAL_DELAY);
        if !state.take_pending() {
            return;
        }
        log::warn!("The main window page did not report its splash; showing the window");
        let main_thread_app = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(window) = main_thread_app.get_webview_window(main_window::LABEL) {
                let _ = window.show();
            }
        });
    });
}

#[tauri::command]
pub fn reveal_main_window_with_splash(window: WebviewWindow, state: State<'_, StartupRevealState>) {
    if window.label() == main_window::LABEL && state.take_pending() {
        let _ = window.show();
    }
}
