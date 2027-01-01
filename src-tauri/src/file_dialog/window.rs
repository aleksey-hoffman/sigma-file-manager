// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::ffi::c_void;
use std::sync::{Mutex, PoisonError};

use sfm_file_dialog_common::DialogRequest;
use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, IsWindow, SetWindowLongPtrW, GWLP_HWNDPARENT,
};

use super::remembered;

const MIN_WIDTH: f64 = 560.0;
const MIN_HEIGHT: f64 = 380.0;
const DEFAULT_TITLE: &str = "Sigma File Manager";

static CREATION: Mutex<()> = Mutex::new(());

/// Created hidden: the page shows it once it has drawn the dialog (`present`). The prelaunch and
/// a dialog that arrives at the same moment can both ask for the reused window.
pub fn create(app: &AppHandle, label: &str) -> Result<(), String> {
    let _creation = CREATION.lock().unwrap_or_else(PoisonError::into_inner);
    if app.get_webview_window(label).is_some() {
        return Ok(());
    }
    let (width, height) = remembered::window_size();
    WebviewWindowBuilder::new(app, label, WebviewUrl::App("file-dialog".into()))
        .title(DEFAULT_TITLE)
        .inner_size(width, height)
        .min_inner_size(MIN_WIDTH, MIN_HEIGHT)
        .decorations(false)
        .transparent(true)
        .shadow(true)
        .visible(false)
        .build()
        .map(|_| ())
        .map_err(|error| format!("Failed to open the file dialog window: {error}"))
}

fn native_handle(window: &WebviewWindow) -> Result<HWND, String> {
    window
        .hwnd()
        .map(|handle| HWND(handle.0))
        .map_err(|error| error.to_string())
}

fn owner_window(request: &DialogRequest) -> Option<HWND> {
    let owner = HWND(request.owner_window as isize as *mut c_void);
    (request.owner_window != 0 && unsafe { IsWindow(owner) }.as_bool()).then_some(owner)
}

fn work_area_around(handle: HWND) -> Option<RECT> {
    let monitor = unsafe { MonitorFromWindow(handle, MONITOR_DEFAULTTONEAREST) };
    let mut monitor_info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetMonitorInfoW(monitor, &mut monitor_info) }
        .as_bool()
        .then_some(monitor_info.rcWork)
}

/// The remembered size, or less where the screen the window is on has no room for it.
pub fn fitted_size(window: &WebviewWindow) -> LogicalSize<f64> {
    let (width, height) = remembered::window_size();
    let remembered_size = LogicalSize::new(width, height);
    let (Ok(handle), Ok(inner_size), Ok(outer_size), Ok(scale_factor)) = (
        native_handle(window),
        window.inner_size(),
        window.outer_size(),
        window.scale_factor(),
    ) else {
        return remembered_size;
    };
    let Some(work_area) = work_area_around(handle) else {
        return remembered_size;
    };
    let frame_width = outer_size.width.saturating_sub(inner_size.width) as i32;
    let frame_height = outer_size.height.saturating_sub(inner_size.height) as i32;
    let available = PhysicalSize::new(
        work_area.right - work_area.left - frame_width,
        work_area.bottom - work_area.top - frame_height,
    )
    .to_logical::<f64>(scale_factor);
    LogicalSize::new(width.min(available.width), height.min(available.height))
}

/// Centered on the app's window, or on the screen when there is none, inside the work area.
fn place_over(window: &WebviewWindow, anchor: HWND) {
    let Some(work_area) = work_area_around(anchor) else {
        let _ = window.set_size(fitted_size(window));
        let _ = window.center();
        return;
    };
    // The size depends on the scale of the monitor, so the window goes to that monitor first.
    let _ = window.set_position(PhysicalPosition::new(work_area.left, work_area.top));
    let _ = window.set_size(fitted_size(window));
    let Ok(size) = window.outer_size() else {
        return;
    };
    let mut anchor_rect = RECT::default();
    let is_own_window = native_handle(window).is_ok_and(|handle| handle == anchor);
    if is_own_window || unsafe { GetWindowRect(anchor, &mut anchor_rect) }.is_err() {
        anchor_rect = work_area;
    }
    let width = size.width as i32;
    let height = size.height as i32;
    let center_x = (anchor_rect.left + anchor_rect.right) / 2;
    let center_y = (anchor_rect.top + anchor_rect.bottom) / 2;
    let x = (center_x - width / 2).clamp(
        work_area.left,
        (work_area.right - width).max(work_area.left),
    );
    let y = (center_y - height / 2).clamp(
        work_area.top,
        (work_area.bottom - height).max(work_area.top),
    );
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

/// The picker is owned by the app's window, as Windows' dialog is: it stays above that window,
/// minimizes with it and has no taskbar button of its own.
pub fn present(window: &WebviewWindow, request: &DialogRequest) -> Result<(), String> {
    let handle = native_handle(window)?;
    let owner = owner_window(request);
    let title = if request.title.trim().is_empty() {
        DEFAULT_TITLE
    } else {
        request.title.trim()
    };
    let _ = window.set_title(title);

    unsafe {
        SetWindowLongPtrW(
            handle,
            GWLP_HWNDPARENT,
            owner.map_or(0, |owner| owner.0 as isize),
        );
    }
    place_over(window, owner.unwrap_or(handle));
    let _ = window.set_skip_taskbar(owner.is_some());
    window.show().map_err(|error| error.to_string())?;
    let _ = window.unminimize();
    let _ = window.set_focus();
    Ok(())
}

/// Hidden for the next dialog and let go of the app's window: an owned window is destroyed
/// together with its owner.
pub fn release(window: &WebviewWindow) {
    let _ = window.hide();
    if let Ok(handle) = native_handle(window) {
        unsafe {
            SetWindowLongPtrW(handle, GWLP_HWNDPARENT, 0);
        }
    }
}
