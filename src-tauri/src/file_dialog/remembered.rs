// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! What the dialog remembers between uses: the folders each app last picked in, and the size
//! the dialog was left at.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use sfm_file_dialog_common::DialogRequest;
use tauri::WebviewWindow;

use super::integration::data_directory;

const STATE_FILE_NAME: &str = "state.json";
pub const DEFAULT_WINDOW_WIDTH: f64 = 1080.0;
pub const DEFAULT_WINDOW_HEIGHT: f64 = 690.0;
const MAX_RECENT_FOLDERS: usize = 5;

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
struct RememberedState {
    /// The latest folder comes first.
    recent_folders_by_app: HashMap<String, Vec<String>>,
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
    let remembered_folder = || existing_directory(recent_folders(&request.app_executable).first());
    existing_directory(request.folder.as_ref())
        .or_else(remembered_folder)
        .or_else(|| existing_directory(request.default_folder.as_ref()))
}

/// Not checked here: a folder on an unreachable network drive would hold the dialog back.
pub fn recent_folders(app_executable: &str) -> Vec<String> {
    read_state()
        .recent_folders_by_app
        .remove(&app_key(app_executable))
        .unwrap_or_default()
}

fn add_recent_folder(folders: &mut Vec<String>, folder: String) {
    folders.retain(|recent_folder| recent_folder.to_lowercase() != folder.to_lowercase());
    folders.insert(0, folder);
    folders.truncate(MAX_RECENT_FOLDERS);
}

pub fn remember_folder(app_executable: &str, folder: &str) {
    let key = app_key(app_executable);
    if key.is_empty() {
        return;
    }
    let folder = folder.to_string();
    update_state(move |state| {
        add_recent_folder(state.recent_folders_by_app.entry(key).or_default(), folder);
    });
}

/// A side that is only shorter because the screen is small keeps its remembered length for
/// larger screens.
fn side_to_remember(current: f64, fitted: f64, remembered: f64) -> f64 {
    if (current - fitted).abs() < 1.0 {
        remembered
    } else {
        current
    }
}

pub fn remember_window_size(window: &WebviewWindow) {
    let (Ok(size), Ok(scale_factor)) = (window.inner_size(), window.scale_factor()) else {
        return;
    };
    if window.is_maximized().unwrap_or(false) {
        return;
    }
    let current = size.to_logical::<f64>(scale_factor);
    let fitted = super::window::fitted_size(window);
    let (width, height) = window_size();
    update_state(move |state| {
        state.window_width = Some(side_to_remember(current.width, fitted.width, width));
        state.window_height = Some(side_to_remember(current.height, fitted.height, height));
    });
}

pub fn window_size() -> (f64, f64) {
    let state = read_state();
    (
        state.window_width.unwrap_or(DEFAULT_WINDOW_WIDTH),
        state.window_height.unwrap_or(DEFAULT_WINDOW_HEIGHT),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking_in_a_known_folder_moves_it_to_the_front() {
        let mut folders = vec!["C:/Work".to_string(), "D:/Photos".to_string()];
        add_recent_folder(&mut folders, "d:/photos".to_string());
        assert_eq!(folders, ["d:/photos", "C:/Work"]);
    }

    #[test]
    fn a_small_screen_does_not_shrink_the_remembered_size() {
        assert_eq!(side_to_remember(1024.0, 1024.0, 1080.0), 1080.0);
        assert_eq!(side_to_remember(900.0, 1024.0, 1080.0), 900.0);
    }

    #[test]
    fn the_oldest_folder_is_dropped_first() {
        let mut folders = Vec::new();
        for index in 0..=MAX_RECENT_FOLDERS {
            add_recent_folder(&mut folders, format!("C:/{index}"));
        }
        assert_eq!(folders.len(), MAX_RECENT_FOLDERS);
        assert_eq!(folders[0], format!("C:/{MAX_RECENT_FOLDERS}"));
        assert!(!folders.contains(&"C:/0".to_string()));
    }
}
