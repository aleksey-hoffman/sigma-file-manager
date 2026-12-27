// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::drives;
use super::mount;
use super::mountable;
use super::network_shares;
use super::outdated_files::{self, ListedFile, ListedFileDetails};
use super::path_helpers;
use super::read::{self, DirItemCountOptions, ReadDirOptions};
use super::types::{
    DirContents, DirEntryItemCount, DirEntryLinkMetadata, DriveInfo, ExistingTransferTarget,
    MountableDevice, NetworkShareParams,
};
use crate::utils::normalize_path;

#[tauri::command]
pub async fn list_server_shares(host: String) -> Result<Vec<String>, String> {
    #[cfg(windows)]
    {
        super::server_shares::list(host).await
    }
    #[cfg(not(windows))]
    {
        let _ = host;
        Err("Browsing UNC servers is only supported on Windows".into())
    }
}

#[tauri::command]
pub async fn read_dir(
    path: String,
    options: Option<ReadDirOptions>,
) -> Result<DirContents, String> {
    tauri::async_runtime::spawn_blocking(move || read::read_dir(path, options))
        .await
        .map_err(|join_error| format!("Failed to read directory: {join_error}"))?
}

#[tauri::command]
pub async fn read_dir_with_timeout(
    path: String,
    timeout_ms: Option<u64>,
    options: Option<ReadDirOptions>,
) -> Result<DirContents, String> {
    read::read_dir_with_timeout(path, timeout_ms.unwrap_or(5000), options).await
}

#[tauri::command]
pub async fn get_dir_entry_with_timeout(
    path: String,
    timeout_ms: Option<u64>,
) -> Result<super::types::DirEntry, String> {
    read::get_dir_entry_with_timeout(path, timeout_ms.unwrap_or(2500)).await
}

#[tauri::command]
pub async fn get_link_metadata_batch(
    paths: Vec<String>,
    options: Option<ReadDirOptions>,
) -> Result<Vec<DirEntryLinkMetadata>, String> {
    tauri::async_runtime::spawn_blocking(move || read::get_link_metadata_batch(paths, options))
        .await
        .map_err(|join_error| format!("Failed to read link metadata: {join_error}"))
}

#[tauri::command]
pub async fn get_outdated_file_details(
    files: Vec<ListedFile>,
) -> Result<Vec<ListedFileDetails>, String> {
    tauri::async_runtime::spawn_blocking(move || outdated_files::get_outdated_file_details(files))
        .await
        .map_err(|join_error| format!("Failed to read file details: {join_error}"))
}

#[tauri::command]
pub async fn get_dir_item_counts_batch(
    paths: Vec<String>,
    options: Option<DirItemCountOptions>,
) -> Result<Vec<DirEntryItemCount>, String> {
    tauri::async_runtime::spawn_blocking(move || read::get_dir_item_counts_batch(paths, options))
        .await
        .map_err(|join_error| format!("Failed to read directory item counts: {join_error}"))
}

#[tauri::command]
pub fn resolve_windows_directory_shortcut(path: String) -> Result<Option<String>, String> {
    read::resolve_windows_directory_shortcut(path)
}

#[tauri::command]
pub async fn get_system_drives() -> Result<Vec<DriveInfo>, String> {
    tauri::async_runtime::spawn_blocking(drives::get_system_drives)
        .await
        .map_err(|join_error| format!("Failed to enumerate system drives: {join_error}"))?
}

#[tauri::command]
pub async fn get_mountable_devices() -> Result<Vec<MountableDevice>, String> {
    tauri::async_runtime::spawn_blocking(mountable::get_mountable_devices)
        .await
        .map_err(|join_error| format!("Failed to list mountable devices: {join_error}"))?
}

#[tauri::command]
pub async fn mount_drive(device_path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || mount::mount_drive(device_path))
        .await
        .map_err(|join_error| format!("Failed to mount the device: {join_error}"))?
}

#[tauri::command]
pub async fn disconnect_drive(
    device_path: String,
    mount_point: String,
    drive_type: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        mount::disconnect_drive(device_path, mount_point, drive_type)
    })
    .await
    .map_err(|join_error| format!("Failed to disconnect the drive: {join_error}"))?
}

#[tauri::command]
pub async fn mount_network_share(params: NetworkShareParams) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || network_shares::mount_network_share(params))
        .await
        .map_err(|join_error| format!("Failed to connect: {join_error}"))?
}

#[tauri::command]
pub fn get_parent_dir(path: String) -> Option<String> {
    path_helpers::get_parent_dir(path)
}

#[tauri::command]
pub async fn directory_is_accessible(path: String) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        std::fs::read_dir(&path).is_ok()
            || crate::archive::is_archive_dir_accessible(std::path::Path::new(&path))
    })
    .await
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn existing_transfer_targets(
    sources: Vec<String>,
    destination: String,
) -> Result<Vec<ExistingTransferTarget>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let destination = std::path::Path::new(&destination);
        let mut existing = Vec::new();

        for source_path in sources {
            let source = std::path::Path::new(&source_path);
            let Some(name) = crate::recycle_bin::transfer_name(source) else {
                continue;
            };
            let target = destination.join(&name);
            crate::file_operations::check_copy_destination(source, &target)?;

            match std::fs::symlink_metadata(&target) {
                Ok(_) => existing.push(ExistingTransferTarget {
                    source_path,
                    destination_path: normalize_path(&target.to_string_lossy()),
                    name,
                }),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(format!("{}: {error}", target.display())),
            }
        }

        Ok(existing)
    })
    .await
    .map_err(|error| error.to_string())?
}

/// Off the main thread: an unreachable network path takes many seconds to answer.
#[tauri::command]
pub async fn path_exists(path: String) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || path_helpers::path_exists(path))
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn path_is_regular_file(path: String) -> bool {
    path_helpers::path_is_regular_file(path)
}

#[tauri::command]
pub async fn path_exists_with_timeout(path: String, timeout_ms: Option<u64>) -> Option<bool> {
    path_helpers::path_exists_with_timeout(path, timeout_ms.unwrap_or(2500)).await
}

#[tauri::command]
pub async fn paths_are_directories(paths: Vec<String>) -> Result<Vec<bool>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        paths
            .into_iter()
            .map(|path| {
                std::path::Path::new(&path)
                    .symlink_metadata()
                    .map(|meta| meta.is_dir())
                    .unwrap_or(false)
            })
            .collect()
    })
    .await
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn path_volume_is_case_sensitive(path: String) -> Result<bool, String> {
    super::path_volume::resolve_path_volume_case_sensitive(&path)
}

#[tauri::command]
pub fn path_comparison_volume_roots() -> Result<Vec<String>, String> {
    super::path_volume::resolve_path_comparison_volume_roots()
}
