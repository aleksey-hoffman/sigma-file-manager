// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::sync::{Mutex, PoisonError};

use tauri::{AppHandle, Manager, Runtime, WebviewWindow, WebviewWindowBuilder};

use crate::main_window_state;

pub const LABEL: &str = "main";

static CREATION: Mutex<()> = Mutex::new(());

/// Started only to answer a file dialog, SFM runs without its main window until the user opens it.
pub fn defer_creation<R: Runtime>(context: &mut tauri::Context<R>) {
    for window in &mut context.config_mut().app.windows {
        if window.label == LABEL {
            window.create = false;
        }
    }
}

/// Blocks until the window exists, so it must not run on the main thread: building a webview
/// from an event handler there deadlocks on Windows. `None` when the window already existed.
fn create(app: &AppHandle) -> Result<Option<WebviewWindow>, String> {
    let _creation = CREATION.lock().unwrap_or_else(PoisonError::into_inner);
    if app.get_webview_window(LABEL).is_some() {
        return Ok(None);
    }
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == LABEL)
        .ok_or("the main window is missing from the config")?;
    WebviewWindowBuilder::from_config(app, config)
        .and_then(|builder| builder.build())
        .map(Some)
        .map_err(|error| error.to_string())
}

/// Runs `then` with the main window, creating the window first when it isn't there yet.
pub fn with_main_window(app: &AppHandle, then: impl FnOnce(WebviewWindow) + Send + 'static) {
    if let Some(window) = app.get_webview_window(LABEL) {
        then(window);
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let created_window = match create(&app) {
            Ok(created_window) => created_window,
            Err(error) => {
                log::error!("Failed to open the main window: {error}");
                return;
            }
        };
        let main_thread_app = app.clone();
        // On the main thread, as at startup: restoring the saved frame from another thread
        // deadlocks with the window-state plugin, which handles the window's events there.
        let _ = app.run_on_main_thread(move || {
            if let Some(window) = created_window {
                main_window_state::restore_main_window_state(&window);
                #[cfg(windows)]
                crate::url_drop::setup(&main_thread_app);
            }
            if let Some(window) = main_thread_app.get_webview_window(LABEL) {
                then(window);
            }
        });
    });
}
