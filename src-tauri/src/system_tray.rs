// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, Runtime,
};

use crate::main_window;
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(windows)]
const FILE_DIALOG_POLL_INTERVAL: std::time::Duration = std::time::Duration::from_millis(500);

fn build_tray_menu<R: Runtime>(
    app: &AppHandle<R>,
    shortcut_hint: Option<&str>,
) -> tauri::Result<Menu<R>> {
    let app_version = app.package_info().version.to_string();
    let app_name = app.package_info().name.to_string();
    let main_title_text = format!("{} – v{}", app_name, app_version);

    let show_text = match shortcut_hint {
        Some(hint) => format!("Open window ({})", hint),
        None => "Open window".to_string(),
    };
    let title_item = MenuItem::with_id(app, "title", &main_title_text, false, None::<&str>)?;
    let show_item = MenuItem::with_id(app, "show_main_window", &show_text, true, None::<&str>)?;
    let reload_item = MenuItem::with_id(
        app,
        "reload_main_window",
        "Reload window",
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    Menu::with_items(
        app,
        &[
            &title_item,
            &PredefinedMenuItem::separator(app)?,
            &show_item,
            &reload_item,
            &PredefinedMenuItem::separator(app)?,
            &quit_item,
        ],
    )
}

pub fn setup_system_tray(app: &AppHandle) -> tauri::Result<()> {
    let app_version = app.package_info().version.to_string();
    let app_name = app.package_info().name.to_string();
    let tooltip_text = format!("{} – v{}", app_name, app_version);

    let menu = build_tray_menu(app, None)?;

    let _tray = TrayIconBuilder::with_id("main")
        .tooltip(&tooltip_text)
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            on_system_tray_event(tray.app_handle(), event);
        })
        .build(app)?;

    Ok(())
}

pub fn on_system_tray_event(app: &AppHandle, event: TrayIconEvent) {
    match event {
        TrayIconEvent::Click {
            button: tauri::tray::MouseButton::Left,
            button_state: tauri::tray::MouseButtonState::Up,
            ..
        } => {
            focus_main_window(app);
        }
        TrayIconEvent::Click {
            button: tauri::tray::MouseButton::Right,
            button_state: tauri::tray::MouseButtonState::Up,
            ..
        } => {
            // Right click handled by context menu
        }
        TrayIconEvent::Enter { .. } => {
            // Mouse entered tray icon area
        }
        TrayIconEvent::Leave { .. } => {
            // Mouse left tray icon area
        }
        _ => {}
    }
}

pub fn handle_menu_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    match event.id.as_ref() {
        "show_main_window" => show_main_window(app),
        "reload_main_window" => reload_main_window(app),
        "quit" => request_quit(app),
        _ => {}
    }
}

pub fn show_main_window(app: &AppHandle) {
    main_window::with_main_window(app, |window| {
        let _ = window.show();
        let _ = window.set_focus();
    });
}

pub fn focus_main_window(app: &AppHandle) {
    main_window::with_main_window(app, |window| {
        if window.is_minimized().unwrap_or(false) {
            let _ = window.unminimize();
        } else if window.is_focused().unwrap_or(false) {
            return;
        }
        let _ = window.show();
        let _ = window.set_focus();
    });
}

pub fn reload_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(main_window::LABEL) {
        if let Err(error) = window.reload() {
            eprintln!("Failed to reload window: {:?}", error);
        }
    } else {
        eprintln!("Main window not found");
    }
}

#[tauri::command]
pub fn reload_webview(app: tauri::AppHandle) {
    reload_main_window(&app);
}

#[tauri::command]
pub fn update_tray_shortcut(app: tauri::AppHandle, shortcut: String) {
    if let Some(tray) = app.tray_by_id("main") {
        let shortcut_hint = if shortcut.is_empty() {
            None
        } else {
            Some(shortcut.as_str())
        };
        if let Ok(menu) = build_tray_menu(&app, shortcut_hint) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

/// Called once the page has saved its state. An app whose file dialog SFM is showing keeps
/// waiting for the answer, and the user can open the main window again in the meantime.
#[tauri::command]
pub async fn quit_after_main_window_closed(app: AppHandle) {
    #[cfg(windows)]
    while crate::file_dialog::has_open_sessions(&app) {
        tokio::time::sleep(FILE_DIALOG_POLL_INTERVAL).await;
    }

    let is_main_window_open = app
        .get_webview_window(main_window::LABEL)
        .is_some_and(|window| window.is_visible().unwrap_or(false));
    if !is_main_window_open {
        quit_app(&app);
    }
}

/// Set while the window asks what to do with the file operations that still run.
static IS_ASKING_TO_QUIT: AtomicBool = AtomicBool::new(false);

fn has_running_file_operations() -> bool {
    crate::transfer_queue::has_unpaused_jobs()
        || crate::archive::jobs::has_running_jobs()
        || crate::delete_job::has_running_jobs()
}

/// Asks before file operations are cut off. Choosing it again quits, in case the window can't
/// answer.
fn request_quit(app: &AppHandle) {
    let can_ask = app.get_webview_window(main_window::LABEL).is_some()
        && has_running_file_operations()
        && !IS_ASKING_TO_QUIT.swap(true, Ordering::Relaxed);

    if can_ask {
        show_main_window(app);
        let _ = app.emit_to(main_window::LABEL, "quit-requested", ());
    } else {
        quit_app(app);
    }
}

#[tauri::command]
pub fn quit_now(app: AppHandle) {
    quit_app(&app);
}

/// The answer to "quit-requested" when the app does not quit right away.
#[tauri::command]
pub fn keep_running() {
    IS_ASKING_TO_QUIT.store(false, Ordering::Relaxed);
}

pub fn quit_app<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    app.exit(0);
}
