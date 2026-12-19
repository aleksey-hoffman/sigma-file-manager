// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::types::{
    GlobalSearchQueryOptions, GlobalSearchResultEntry, GlobalSearchSettings, GlobalSearchStatus,
};

#[tauri::command]
pub async fn global_search_init(app: tauri::AppHandle) -> Result<GlobalSearchStatus, String> {
    tauri::async_runtime::spawn_blocking(move || super::scan::global_search_init(app))
        .await
        .map_err(|join_error| format!("Global search init task failed: {join_error}"))?
}

#[tauri::command]
pub fn global_search_get_status() -> Result<GlobalSearchStatus, String> {
    super::scan::global_search_get_status()
}

#[tauri::command]
pub fn global_search_cancel_scan() -> Result<(), String> {
    super::scan::global_search_cancel_scan()
}

#[tauri::command]
pub async fn global_search_start_scan(
    app: tauri::AppHandle,
    settings: GlobalSearchSettings,
) -> Result<(), String> {
    super::scan::global_search_start_scan(app, settings).await
}

#[tauri::command]
pub async fn global_search_watch_folders(folders: Vec<String>) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || super::watch::global_search_watch_folders(folders))
        .await
        .map_err(|join_error| format!("Search folder watch task failed: {join_error}"))?
}

#[tauri::command]
pub async fn global_search_query(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    query: String,
    options: GlobalSearchQueryOptions,
) -> Result<Vec<GlobalSearchResultEntry>, String> {
    super::query::global_search_query(window.label(), app, query, options).await
}

#[tauri::command]
pub async fn global_search_query_paths(
    window: tauri::WebviewWindow,
    paths: Vec<String>,
    query: String,
    options: GlobalSearchQueryOptions,
) -> Result<Vec<GlobalSearchResultEntry>, String> {
    super::query::global_search_query_paths(window.label(), paths, query, options).await
}
