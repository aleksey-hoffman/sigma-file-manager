// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! What Windows' own dialog remembers between uses: the folder each app last picked in, and
//! the size the dialog was left at.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use sfm_file_dialog_common::DialogRequest;
use tauri::WebviewWindow;

use super::integration::data_directory;

const STATE_FILE_NAME: &str = "state.json";
pub const DEFAULT_WINDOW_WIDTH: f64 = 960.0;
pub const DEFAULT_WINDOW_HEIGHT: f64 = 640.0;

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
struct RememberedState {
    last_folder_by_app: HashMap<String, String>,
    window_width: Option<f64>,
    window_height: Option<f64>,
}

static STATE_LOCK: Mutex<()> = Mutex::new(());

fn state_path() -> Option<PathBuf> {
    data_directory().map(|directory| directory.join(STATE_FILE_NAME))
}

fn read_state() -> RememberedState {
    state_path()
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn update_state(change: impl FnOnce(&mut RememberedState)) {
    let _guard = STATE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(path) = state_path() else {
        return;
    };
    let mut state = read_state();
    change(&mut state);
    let Ok(bytes) = serde_json::to_vec_pretty(&state) else {
        return;
    };
    if let Some(directory) = path.parent() {
        let _ = std::fs::create_dir_all(directory);
    }
    if let Err(error) = crate::utils::write_file_atomically(&path, &bytes) {
        log::warn!("Failed to save the file dialog state: {error}");
    }
}

fn app_key(app_executable: &str) -> String {
    app_executable.trim().to_lowercase()
}

fn existing_directory(path: Option<&String>) -> Option<String> {
    path.filter(|path| Path::new(path).is_dir()).cloned()
}

/// The folder the app asks for wins (as SetFolder does in Windows' dialog), then the one the app
/// last picked in, then the app's default.
pub fn start_folder(request: &DialogRequest) -> Option<String> {
    let remembered_folder = || {
        let key = app_key(&request.app_executable);
        if key.is_empty() {
            return None;
        }
        existing_directory(read_state().last_folder_by_app.get(&key))
    };
    existing_directory(request.folder.as_ref())
        .or_else(remembered_folder)
        .or_else(|| existing_directory(request.default_folder.as_ref()))
}

pub fn remember_folder(app_executable: &str, folder: &str) {
    let key = app_key(app_executable);
    if key.is_empty() {
        return;
    }
    let folder = folder.to_string();
    update_state(move |state| {
        state.last_folder_by_app.insert(key, folder);
    });
}

pub fn remember_window_size(window: &WebviewWindow) {
    let (Ok(size), Ok(scale_factor)) = (window.inner_size(), window.scale_factor()) else {
        return;
    };
    if window.is_maximized().unwrap_or(false) {
        return;
    }
    let logical = size.to_logical::<f64>(scale_factor);
    update_state(move |state| {
        state.window_width = Some(logical.width);
        state.window_height = Some(logical.height);
    });
}

pub fn window_size() -> (f64, f64) {
    let state = read_state();
    (
        state.window_width.unwrap_or(DEFAULT_WINDOW_WIDTH),
        state.window_height.unwrap_or(DEFAULT_WINDOW_HEIGHT),
    )
}
