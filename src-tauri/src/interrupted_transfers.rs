// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Transfers that stopped in the middle because the app, the computer or a drive did.

use crate::copy_move_job::CopyMoveJobRequest;
use crate::file_operations::{list_saved, Journal, Resume, SavedTransfer};
use serde::Serialize;
use std::path::PathBuf;
use tauri::AppHandle;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InterruptedTransfer {
    pub id: String,
    /// Starts the transfer again, with the answers that the user gave.
    pub request: CopyMoveJobRequest,
    pub created_at: u64,
    pub has_started: bool,
    pub processed_bytes: u64,
    pub processed_count: u64,
    pub total_bytes: Option<u64>,
    pub total_count: Option<u64>,
    /// A folder that can't be reached now.
    pub missing_path: Option<String>,
}

impl InterruptedTransfer {
    fn new(id: String, saved: SavedTransfer) -> Self {
        let beat = saved.last_beat();
        Self {
            has_started: saved.has_started(),
            processed_bytes: beat.bytes,
            processed_count: beat.items,
            total_bytes: beat.total_bytes,
            total_count: beat.total_items,
            missing_path: saved.missing_path().map(str::to_owned),
            created_at: saved.header.created_at,
            request: CopyMoveJobRequest {
                resume_id: Some(id.clone()),
                ..saved.header.request
            },
            id,
        }
    }
}

pub(crate) fn folder(app: &AppHandle) -> Result<PathBuf, String> {
    crate::app_dirs::app_data_dir(app)
        .map(|folder| folder.join("transfers"))
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn list_interrupted_transfers(
    app: AppHandle,
) -> Result<Vec<InterruptedTransfer>, String> {
    let folder = folder(&app)?;
    tokio::task::spawn_blocking(move || {
        list_saved(&folder)
            .into_iter()
            .map(|(id, saved)| InterruptedTransfer::new(id, saved))
            .collect()
    })
    .await
    .map_err(|error| error.to_string())
}

/// Removes the unfinished files of the transfer. The finished ones stay.
#[tauri::command]
pub async fn discard_interrupted_transfer(app: AppHandle, id: String) -> Result<(), String> {
    let folder = folder(&app)?;
    tokio::task::spawn_blocking(move || match Journal::take(&folder, &id) {
        Ok((journal, saved)) => {
            if saved.has_started() {
                Resume::new(saved).discard();
            }
            journal.delete();
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.to_string()),
    })
    .await
    .map_err(|error| error.to_string())?
}
