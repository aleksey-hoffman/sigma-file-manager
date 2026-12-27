// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Sigma File Manager as the Open / Save dialog of other apps (Windows). The dialog DLL
//! (file-dialog-dll) runs inside the app and asks over a pipe (`server`); each request gets a
//! picker window here, and the user's choice goes back the same way.

#[cfg(windows)]
mod integration;
#[cfg(windows)]
mod remembered;
#[cfg(windows)]
mod server;
#[cfg(windows)]
mod window;

use serde::Serialize;

#[cfg(windows)]
pub use server::{create_instance as create_pipe, PipeSecurity};
#[cfg(windows)]
pub use sfm_file_dialog_common::LAUNCH_FLAG;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UnavailableReason {
    #[cfg(not(windows))]
    UnsupportedPlatform,
    MicrosoftStore,
    Portable,
    Isolated,
    Architecture,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationStatus {
    pub unavailable_reason: Option<UnavailableReason>,
    pub enabled: bool,
    /// Another program already replaces the dialogs (its DLL path).
    pub conflicting_dialog_path: Option<String>,
}

#[cfg(windows)]
pub use windows_sessions::*;

#[cfg(windows)]
mod windows_sessions {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Mutex;
    use std::time::Duration;

    use serde::Serialize;
    use sfm_file_dialog_common::{DialogMode, DialogOutcome, DialogRequest, DialogResponse};
    use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
    use tokio::sync::oneshot;

    use super::{integration, remembered, server, window};

    pub const WINDOW_LABEL_PREFIX: &str = "file-dialog";
    const SESSION_EVENT: &str = "file-dialog:session";
    const SESSION_ENDED_EVENT: &str = "file-dialog:session-ended";
    /// The app's window stays disabled while its dialog waits. A cold start shows the picker in
    /// a few seconds; past this, its page is taken to have failed and Windows' dialog opens.
    const PICKER_SHOW_TIMEOUT: Duration = Duration::from_secs(30);

    struct Session {
        id: u64,
        request: DialogRequest,
        start_folder: Option<String>,
        window_label: String,
        answer: Option<oneshot::Sender<DialogResponse>>,
        is_shown: bool,
    }

    #[derive(Default)]
    pub struct FileDialogState {
        sessions: Mutex<Vec<Session>>,
        next_id: AtomicU64,
    }

    #[derive(Clone, Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct SessionView {
        id: u64,
        request: DialogRequest,
        start_folder: Option<String>,
        recent_folders: Vec<String>,
        app_path: Option<String>,
    }

    fn with_sessions<T>(app: &AppHandle, action: impl FnOnce(&mut Vec<Session>) -> T) -> T {
        let state = app.state::<FileDialogState>();
        let mut sessions = state
            .sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        action(&mut sessions)
    }

    pub fn is_file_dialog_window(label: &str) -> bool {
        label == WINDOW_LABEL_PREFIX || label.starts_with(&format!("{WINDOW_LABEL_PREFIX}-"))
    }

    pub fn setup(app: &AppHandle) {
        app.manage(FileDialogState::default());
        match integration::unavailable_reason() {
            None => {
                std::thread::spawn(integration::refresh_on_startup);
                server::start(app.clone());
            }
            Some(super::UnavailableReason::Isolated)
                if sfm_file_dialog_common::e2e_pipe_name().is_some() =>
            {
                server::start(app.clone());
            }
            Some(_) => {}
        }
    }

    /// The first dialog gets the window that is kept for reuse. A second dialog at the same
    /// time (another app) gets a window of its own, closed afterwards.
    pub(super) fn open_session(
        app: &AppHandle,
        request: DialogRequest,
    ) -> Result<(u64, oneshot::Receiver<DialogResponse>), String> {
        let state = app.state::<FileDialogState>();
        let id = state.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let start_folder = remembered::start_folder(&request);
        let (sender, receiver) = oneshot::channel();
        let window_label = with_sessions(app, |sessions| {
            let label = if sessions
                .iter()
                .any(|session| session.window_label == WINDOW_LABEL_PREFIX)
            {
                format!("{WINDOW_LABEL_PREFIX}-{id}")
            } else {
                WINDOW_LABEL_PREFIX.to_string()
            };
            sessions.push(Session {
                id,
                request,
                start_folder,
                window_label: label.clone(),
                answer: Some(sender),
                is_shown: false,
            });
            label
        });

        match app.get_webview_window(&window_label) {
            Some(existing_window) => {
                let _ = existing_window.emit_to(window_label.as_str(), SESSION_EVENT, id);
            }
            None => {
                if let Err(error) = window::create(app, &window_label) {
                    with_sessions(app, |sessions| sessions.retain(|session| session.id != id));
                    return Err(error);
                }
            }
        }
        hand_back_if_never_shown(app.clone(), id);
        Ok((id, receiver))
    }

    fn hand_back_if_never_shown(app: AppHandle, id: u64) {
        tauri::async_runtime::spawn(async move {
            tokio::time::sleep(PICKER_SHOW_TIMEOUT).await;
            let unanswered = with_sessions(&app, |sessions| {
                let session = sessions
                    .iter_mut()
                    .find(|session| session.id == id && !session.is_shown)?;
                let filter_index = session.request.filter_index;
                session.answer.take().map(|sender| (sender, filter_index))
            });
            if let Some((sender, filter_index)) = unanswered {
                log::warn!("The file dialog picker did not show up, Windows' dialog takes over");
                let _ = sender.send(DialogResponse {
                    outcome: DialogOutcome::UseWindowsDialog,
                    ..DialogResponse::cancelled(filter_index)
                });
            }
        });
    }

    pub(super) fn close_session(app: &AppHandle, id: u64) {
        let Some(session) = with_sessions(app, |sessions| {
            let index = sessions.iter().position(|session| session.id == id)?;
            Some(sessions.remove(index))
        }) else {
            return;
        };
        let Some(picker_window) = app.get_webview_window(&session.window_label) else {
            return;
        };
        window::release(&picker_window);
        if session.window_label == WINDOW_LABEL_PREFIX {
            let _ = picker_window.emit_to(session.window_label.as_str(), SESSION_ENDED_EVENT, id);
        } else {
            let _ = picker_window.destroy();
        }
    }

    pub fn has_open_sessions(app: &AppHandle) -> bool {
        with_sessions(app, |sessions| !sessions.is_empty())
    }

    pub fn session_for_window(app: &AppHandle, label: &str) -> Option<SessionView> {
        let (id, request, start_folder) = with_sessions(app, |sessions| {
            sessions
                .iter()
                .find(|session| session.window_label == label)
                .map(|session| {
                    (
                        session.id,
                        session.request.clone(),
                        session.start_folder.clone(),
                    )
                })
        })?;
        Some(SessionView {
            id,
            start_folder,
            recent_folders: remembered::recent_folders(&request.app_executable),
            app_path: crate::clipboard_source::windows_process_image_path(request.app_process_id),
            request,
        })
    }

    pub fn show_window(picker_window: &WebviewWindow) -> Result<(), String> {
        let app = picker_window.app_handle();
        let request = with_sessions(app, |sessions| {
            let session = sessions
                .iter_mut()
                .find(|session| session.window_label == picker_window.label())?;
            session.is_shown = true;
            Some(session.request.clone())
        })
        .ok_or_else(|| "No file dialog is waiting for this window".to_string())?;
        window::present(picker_window, &request)
    }

    /// Each dialog is answered once; later answers for it, and answers meant for an earlier
    /// dialog of the same window, are ignored.
    pub fn answer(
        picker_window: &WebviewWindow,
        session_id: u64,
        response: DialogResponse,
    ) -> Result<(), String> {
        let app = picker_window.app_handle();
        let taken = with_sessions(app, |sessions| {
            sessions
                .iter_mut()
                .find(|session| {
                    session.id == session_id && session.window_label == picker_window.label()
                })
                .and_then(|session| {
                    session
                        .answer
                        .take()
                        .map(|sender| (sender, session.request.clone()))
                })
        });
        let Some((sender, request)) = taken else {
            return Ok(());
        };

        match response.outcome {
            DialogOutcome::Picked => {
                if let Some(first_path) = response.paths.first() {
                    let folder = if request.mode == DialogMode::Folder {
                        Some(first_path.clone())
                    } else {
                        std::path::Path::new(first_path)
                            .parent()
                            .map(|parent| parent.to_string_lossy().into_owned())
                    };
                    if let Some(folder) = folder {
                        remembered::remember_folder(&request.app_executable, &folder);
                    }
                }
            }
            DialogOutcome::UseWindowsDialog | DialogOutcome::Cancelled => {}
        }
        remembered::remember_window_size(picker_window);
        let _ = sender.send(response);
        Ok(())
    }

    /// The window's own close button cancels the dialog.
    pub fn handle_close_requested(picker_window: &tauri::Window, api: &tauri::CloseRequestApi) {
        api.prevent_close();
        let app = picker_window.app_handle();
        let Some(webview_window) = app.get_webview_window(picker_window.label()) else {
            return;
        };
        let waiting_session = with_sessions(app, |sessions| {
            sessions
                .iter()
                .find(|session| session.window_label == picker_window.label())
                .map(|session| (session.id, session.request.filter_index))
        });
        match waiting_session {
            Some((session_id, filter_index)) => {
                let _ = answer(
                    &webview_window,
                    session_id,
                    DialogResponse::cancelled(filter_index),
                );
            }
            None => {
                window::release(&webview_window);
            }
        }
    }

    /// Loads the picker ahead of the first dialog, hidden, so that dialog opens at once. Only
    /// while Sigma File Manager answers the dialogs: it costs a WebView of its own.
    pub fn prelaunch(app: &AppHandle) -> Result<(), String> {
        let answers_dialogs = match integration::unavailable_reason() {
            None => integration::is_enabled(),
            Some(super::UnavailableReason::Isolated) => {
                sfm_file_dialog_common::e2e_pipe_name().is_some()
            }
            Some(_) => false,
        };
        if !answers_dialogs || app.get_webview_window(WINDOW_LABEL_PREFIX).is_some() {
            return Ok(());
        }
        window::create(app, WINDOW_LABEL_PREFIX)
    }

    pub fn status() -> super::IntegrationStatus {
        integration::status()
    }

    pub fn set_enabled(enabled: bool) -> Result<super::IntegrationStatus, String> {
        integration::set_enabled(enabled)
    }
}

#[tauri::command]
pub fn file_dialog_integration_status() -> IntegrationStatus {
    #[cfg(windows)]
    {
        status()
    }

    #[cfg(not(windows))]
    {
        IntegrationStatus {
            unavailable_reason: Some(UnavailableReason::UnsupportedPlatform),
            enabled: false,
            conflicting_dialog_path: None,
        }
    }
}

#[tauri::command]
pub fn set_file_dialog_integration(enabled: bool) -> Result<IntegrationStatus, String> {
    #[cfg(windows)]
    {
        set_enabled(enabled)
    }

    #[cfg(not(windows))]
    {
        let _ = enabled;
        Err("Replacing the file dialogs is only available on Windows".to_string())
    }
}

/// Async: creating a window from a synchronous command deadlocks on Windows.
#[tauri::command]
pub async fn file_dialog_prelaunch(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        prelaunch(&app)
    }

    #[cfg(not(windows))]
    {
        let _ = app;
        Ok(())
    }
}

#[cfg(windows)]
#[tauri::command]
pub fn file_dialog_get_session(window: tauri::WebviewWindow) -> Option<SessionView> {
    use tauri::Manager;
    session_for_window(window.app_handle(), window.label())
}

#[cfg(windows)]
#[tauri::command]
pub fn file_dialog_show_window(window: tauri::WebviewWindow) -> Result<(), String> {
    show_window(&window)
}

#[cfg(windows)]
#[tauri::command]
pub fn file_dialog_answer(
    window: tauri::WebviewWindow,
    session_id: u64,
    response: sfm_file_dialog_common::DialogResponse,
) -> Result<(), String> {
    answer(&window, session_id, response)
}

/// A free name next to a file that is already there: "photo (2).png" for "photo.png".
#[tauri::command]
pub async fn file_dialog_free_path(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::utils::unique_path_with_index(std::path::Path::new(&path), 2, "file", None, None)
            .to_string_lossy()
            .into_owned()
    })
    .await
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn file_dialog_open_in_main_window(app: tauri::AppHandle, path: String) {
    crate::open_path_in_main_window(&app, path);
}

#[cfg(not(windows))]
#[tauri::command]
pub fn file_dialog_get_session() -> Option<()> {
    None
}

#[cfg(not(windows))]
#[tauri::command]
pub fn file_dialog_show_window() -> Result<(), String> {
    Err("Replacing the file dialogs is only available on Windows".to_string())
}

#[cfg(not(windows))]
#[tauri::command]
pub fn file_dialog_answer() -> Result<(), String> {
    Err("Replacing the file dialogs is only available on Windows".to_string())
}
