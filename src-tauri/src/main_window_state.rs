// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use tauri::plugin::{Builder as PluginBuilder, TauriPlugin};
use tauri::{
    LogicalSize, Manager, PhysicalPosition, PhysicalSize, RunEvent, Runtime, WebviewWindow, Window,
};
use tauri_plugin_window_state::{StateFlags, WindowExt};

pub const QUICK_VIEW_WINDOW_LABEL: &str = "quick-view";

const FALLBACK_WINDOW_WIDTH: f64 = 1280.0;
const FALLBACK_WINDOW_HEIGHT: f64 = 720.0;

pub fn state_flags() -> StateFlags {
    StateFlags::all() & !StateFlags::VISIBLE
}

pub fn restore_main_window_state<R: Runtime>(window: &WebviewWindow<R>) {
    let flags = state_flags();
    let frame_flags = StateFlags::DECORATIONS | StateFlags::POSITION | StateFlags::SIZE;

    if let Err(error) = window.restore_state(flags & frame_flags) {
        eprintln!("Failed to restore main window frame: {error}");
    }

    if let Err(error) = fit_restored_frame_to_work_area(&window.as_ref().window()) {
        eprintln!("Failed to fit main window into the work area: {error}");
    }

    if let Err(error) = window.restore_state(flags & !frame_flags) {
        eprintln!("Failed to restore main window state: {error}");
    }
}

/// Quick View is created hidden, so only its size and position are restored: maximizing a hidden
/// window or making it full screen can show it. Register this after the window-state plugin,
/// which has to start tracking the window first.
pub fn quick_view_frame_plugin<R: Runtime>() -> TauriPlugin<R> {
    PluginBuilder::new("quick-view-frame")
        .on_window_ready(|window| {
            if window.label() != QUICK_VIEW_WINDOW_LABEL {
                return;
            }

            if let Err(error) = window.restore_state(StateFlags::POSITION | StateFlags::SIZE) {
                eprintln!("Failed to restore Quick View window frame: {error}");
            }

            if let Err(error) = fit_restored_frame_to_work_area(&window) {
                eprintln!("Failed to fit Quick View window into the work area: {error}");
            }
        })
        .on_event(|app, event| {
            // The window-state plugin saves the current size on exit, also in full screen.
            if let RunEvent::ExitRequested { .. } = event {
                if let Some(window) = app.get_webview_window(QUICK_VIEW_WINDOW_LABEL) {
                    if window.is_fullscreen().unwrap_or(false) {
                        let _ = window.set_fullscreen(false);
                    }
                }
            }
        })
        .build()
}

fn fit_restored_frame_to_work_area<R: Runtime>(window: &Window<R>) -> tauri::Result<()> {
    let monitor = match window.current_monitor()? {
        Some(monitor) => monitor,
        None => match window.primary_monitor()? {
            Some(monitor) => monitor,
            None => return Ok(()),
        },
    };
    let work_area = monitor.work_area();
    let inner_size = window.inner_size()?;

    if !frame_exceeds_work_area(inner_size, work_area.size) {
        return Ok(());
    }

    let configured_size: PhysicalSize<u32> =
        configured_window_size(window).to_physical(monitor.scale_factor());

    window.set_size(PhysicalSize::new(
        configured_size.width.min(work_area.size.width),
        configured_size.height.min(work_area.size.height),
    ))?;

    let outer_size = window.outer_size()?;

    window.set_position(PhysicalPosition::new(
        centered_offset(work_area.position.x, work_area.size.width, outer_size.width),
        centered_offset(
            work_area.position.y,
            work_area.size.height,
            outer_size.height,
        ),
    ))?;

    Ok(())
}

fn frame_exceeds_work_area(
    inner_size: PhysicalSize<u32>,
    work_area_size: PhysicalSize<u32>,
) -> bool {
    inner_size.width > work_area_size.width || inner_size.height > work_area_size.height
}

fn centered_offset(work_area_start: i32, work_area_length: u32, window_length: u32) -> i32 {
    work_area_start + (i64::from(work_area_length) - i64::from(window_length)).max(0) as i32 / 2
}

fn configured_window_size<R: Runtime>(window: &Window<R>) -> LogicalSize<f64> {
    window
        .config()
        .app
        .windows
        .iter()
        .find(|window_config| window_config.label == window.label())
        .map(|window_config| LogicalSize::new(window_config.width, window_config.height))
        .unwrap_or(LogicalSize::new(
            FALLBACK_WINDOW_WIDTH,
            FALLBACK_WINDOW_HEIGHT,
        ))
}

#[cfg(test)]
mod tests {
    use super::{centered_offset, frame_exceeds_work_area};
    use tauri::PhysicalSize;

    #[test]
    fn frame_that_fits_the_work_area_is_kept() {
        assert!(!frame_exceeds_work_area(
            PhysicalSize::new(1280, 720),
            PhysicalSize::new(3440, 1354),
        ));
        assert!(!frame_exceeds_work_area(
            PhysicalSize::new(3440, 1354),
            PhysicalSize::new(3440, 1354),
        ));
    }

    #[test]
    fn fullscreen_sized_frame_exceeds_the_work_area() {
        assert!(frame_exceeds_work_area(
            PhysicalSize::new(3440, 1440),
            PhysicalSize::new(3440, 1354),
        ));
        assert!(frame_exceeds_work_area(
            PhysicalSize::new(3441, 1000),
            PhysicalSize::new(3440, 1354),
        ));
    }

    #[test]
    fn window_is_centered_inside_the_work_area() {
        assert_eq!(centered_offset(38, 1354, 736), 347);
        assert_eq!(centered_offset(-1920, 1920, 1296), -1608);
        assert_eq!(centered_offset(0, 800, 1000), 0);
    }
}
