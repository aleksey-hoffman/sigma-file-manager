// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! `Show`: ask Sigma File Manager to pick, and show Windows' dialog (already set up as the
//! app asked) whenever that can't be done.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::time::Duration;

use sfm_file_dialog_common::{DialogMode, DialogOutcome, DialogRequest, DialogResponse};
use windows::core::{Interface, Result, HRESULT, HSTRING};
use windows::Win32::Foundation::{ERROR_CANCELLED, E_UNEXPECTED, HWND, S_FALSE, S_OK};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, IsWindowEnabled};
use windows::Win32::UI::Shell::{
    IShellItem, FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_FORCESHOWHIDDEN, FOS_OVERWRITEPROMPT,
    FOS_PICKFOLDERS, FOS_STRICTFILETYPES,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, IsWindow, SetForegroundWindow,
};

use super::events::{self, AdvisedSink};
use super::recorded::{without_access_keys, ControlChange, Recorded};
use super::{DialogCore, Pick};
use crate::factory::DialogClass;
use crate::log::log;
use crate::pipe::{Connection, Failure};
use crate::shell::{file_system_path, item_from_path, item_to_create};
use crate::{host, pump};

const DIALOG_OFF_ENV: &str = "SIGMA_FILE_DIALOG_OFF";

/// Firefox refuses an OnFileOk that comes sooner than its input protection delay (500 ms by
/// default) after the dialog appeared. The picker has closed by then, so the same pick is
/// offered once more after this pause instead of waiting for a second click.
const FILE_OK_RETRY_DELAY: Duration = Duration::from_millis(700);

enum ShowPath {
    Finished(HRESULT),
    WindowsDialog(String),
}

fn cancelled() -> HRESULT {
    ERROR_CANCELLED.to_hresult()
}

fn is_window(window: HWND) -> bool {
    !window.is_invalid() && unsafe { IsWindow(Some(window)) }.as_bool()
}

/// The owner is disabled while the picker is open, as under a modal dialog.
struct DisabledOwner(Option<HWND>);

impl DisabledOwner {
    fn disable(owner: HWND) -> Self {
        let disabled =
            (is_window(owner) && unsafe { IsWindowEnabled(owner) }.as_bool()).then(|| unsafe {
                let _ = EnableWindow(owner, false);
                owner
            });
        Self(disabled)
    }
}

impl Drop for DisabledOwner {
    fn drop(&mut self) {
        if let Some(owner) = self.0.take() {
            unsafe {
                let _ = EnableWindow(owner, true);
            }
        }
    }
}

/// `IOleWindow::GetWindow` reports the owner while Sigma File Manager stands in for the dialog.
struct OwnerWindowScope<'core>(&'core DialogCore);

impl<'core> OwnerWindowScope<'core> {
    fn enter(core: &'core DialogCore, owner: HWND) -> Self {
        core.owner_window
            .set((!owner.is_invalid()).then_some(owner));
        Self(core)
    }
}

impl Drop for OwnerWindowScope<'_> {
    fn drop(&mut self) {
        self.0.owner_window.set(None);
    }
}

/// While the app is asked about its folder label, its setters only change the record, which is
/// put back afterwards, so a later fallback to Windows' dialog doesn't show the probe's file.
struct Probe<'core> {
    core: &'core DialogCore,
    saved: Recorded,
}

impl<'core> Probe<'core> {
    fn begin(core: &'core DialogCore) -> Self {
        let saved = core.recorded_copy();
        core.probing.set(true);
        Self { core, saved }
    }

    fn ok_label_while_selected(&self, item: IShellItem, sinks: &[AdvisedSink]) -> String {
        if let Ok(mut selection) = self.core.probe_selection.try_borrow_mut() {
            *selection = Some(item);
        }
        for sink in sinks {
            let _ = events::on_selection_change(&sink.events, self.core.outer.raw());
        }
        self.core.recorded_copy().ok_label
    }
}

impl Drop for Probe<'_> {
    fn drop(&mut self) {
        self.core.probing.set(false);
        if let Ok(mut selection) = self.core.probe_selection.try_borrow_mut() {
            *selection = None;
        }
        let saved = std::mem::take(&mut self.saved);
        self.core.record(|recorded| *recorded = saved);
    }
}

fn bring_to_front(owner: HWND) {
    if is_window(owner) {
        unsafe {
            let _ = SetForegroundWindow(owner);
        }
    }
}

fn ask_sigma_file_manager(
    owner: HWND,
    request: &DialogRequest,
) -> std::result::Result<DialogResponse, Failure> {
    let disabled_owner = DisabledOwner::disable(owner);
    let exchanged = (|| {
        let connection = Connection::open()?;
        unsafe {
            let _ = AllowSetForegroundWindow(connection.server_process_id());
        }
        connection.send(request)?;
        let response = connection.receive()?;
        Ok((response, connection))
    })();
    // Sigma File Manager hides the picker when the pipe closes; the app's window must be
    // enabled by then to take the activation.
    drop(disabled_owner);
    let response = exchanged.map(|(response, connection)| {
        drop(connection);
        response
    });
    if !matches!(response, Err(Failure::Unavailable(_))) {
        bring_to_front(owner);
    }
    response
}

impl DialogCore {
    pub(super) fn show(&self, owner: HWND) -> HRESULT {
        if self.showing.replace(true) {
            return E_UNEXPECTED;
        }
        self.set_pick(None);
        let path = catch_unwind(AssertUnwindSafe(|| self.show_in_sigma_file_manager(owner)))
            .unwrap_or_else(|payload| {
                self.set_pick(None);
                let message = payload
                    .downcast_ref::<&str>()
                    .map(|text| text.to_string())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_default();
                ShowPath::WindowsDialog(format!("panicked: {message}"))
            });
        let code = match path {
            ShowPath::Finished(code) => code,
            ShowPath::WindowsDialog(reason) => {
                log(format!("Show: Windows' dialog ({reason})"));
                self.show_windows_dialog(owner)
            }
        };
        self.showing.set(false);
        code
    }

    fn show_windows_dialog(&self, owner: HWND) -> HRESULT {
        let dialog = &self.windows_dialog;
        unsafe { (Interface::vtable(dialog).base__.Show)(Interface::as_raw(dialog), owner) }
    }

    fn show_in_sigma_file_manager(&self, owner: HWND) -> ShowPath {
        if std::env::var_os(DIALOG_OFF_ENV).is_some() {
            return ShowPath::WindowsDialog(format!("{DIALOG_OFF_ENV} is set"));
        }
        let recorded = self.recorded_copy();
        if recorded.controls.needs_windows_dialog() {
            return ShowPath::WindowsDialog(
                "the app added push buttons, menus or an Open drop-down".to_string(),
            );
        }
        let _owner_window = OwnerWindowScope::enter(self, owner);
        let mut request = match self.request(owner, &recorded) {
            Ok(request) => request,
            Err(error) => {
                return ShowPath::WindowsDialog(format!("the request can't be built: {error}"))
            }
        };
        request.folder_label = self.folder_label(&request);

        match ask_sigma_file_manager(owner, &request) {
            Err(Failure::Quit) => {
                log("Show: cancelled, WM_QUIT arrived");
                ShowPath::Finished(cancelled())
            }
            Err(Failure::Unavailable(reason)) => ShowPath::WindowsDialog(reason),
            Ok(response) => match response.outcome {
                DialogOutcome::Cancelled => {
                    log("Show: cancelled in Sigma File Manager");
                    ShowPath::Finished(cancelled())
                }
                DialogOutcome::UseWindowsDialog => {
                    ShowPath::WindowsDialog("the user asked for it".to_string())
                }
                DialogOutcome::Picked => self.accept(response, request.mode),
            },
        }
    }

    fn request(&self, owner: HWND, recorded: &Recorded) -> Result<DialogRequest> {
        let options = unsafe { self.windows_dialog.GetOptions() }?;
        let mode = if options.contains(FOS_PICKFOLDERS) {
            DialogMode::Folder
        } else if self.class == DialogClass::Save {
            DialogMode::Save
        } else {
            DialogMode::Open
        };

        Ok(DialogRequest {
            mode,
            allow_multiple: self.class == DialogClass::Open
                && options.contains(FOS_ALLOWMULTISELECT),
            title: recorded.title.clone(),
            ok_label: without_access_keys(&recorded.ok_label),
            file_name_label: without_access_keys(&recorded.file_name_label),
            folder: recorded.folder.as_ref().and_then(file_system_path),
            default_folder: recorded.default_folder.as_ref().and_then(file_system_path),
            file_name: recorded.file_name.clone(),
            filters: recorded.filters.clone(),
            filter_index: unsafe { self.windows_dialog.GetFileTypeIndex() }
                .unwrap_or(1)
                .max(1),
            default_extension: recorded
                .default_extension
                .trim_start_matches('.')
                .to_string(),
            overwrite_prompt: self.class == DialogClass::Save
                && options.contains(FOS_OVERWRITEPROMPT),
            file_must_exist: options.contains(FOS_FILEMUSTEXIST),
            strict_file_types: options.contains(FOS_STRICTFILETYPES),
            show_hidden: options.contains(FOS_FORCESHOWHIDDEN),
            app_executable: host::executable_name().to_string(),
            app_process_id: host::process_id(),
            owner_window: owner.0 as isize as i64,
            folder_label: String::new(),
            controls: recorded.controls.for_request(),
        })
    }

    /// Some apps (the JetBrains runtime) take a folder from a plain Open dialog and rename the
    /// OK button from OnSelectionChange while one is selected. The app is told about a selected
    /// folder and then a file, and the label it set for the folder is the picker's folder
    /// label. OnFolderChange is never sent here: after one, the JetBrains runtime treats a
    /// cancel as "use the folder that was open".
    fn folder_label(&self, request: &DialogRequest) -> String {
        if self.class != DialogClass::Open || request.mode != DialogMode::Open {
            return String::new();
        }
        let sinks = self.sinks_copy();
        if sinks.is_empty() {
            return String::new();
        }
        let Some(windows_directory) = host::windows_directory() else {
            return String::new();
        };
        let folder = item_from_path(&windows_directory.to_string_lossy());
        let file = item_from_path(&windows_directory.join("explorer.exe").to_string_lossy());
        let (Ok(folder), Ok(file)) = (folder, file) else {
            return String::new();
        };

        let probe = Probe::begin(self);
        let folder_label = probe.ok_label_while_selected(folder, &sinks);
        let file_label = probe.ok_label_while_selected(file, &sinks);
        drop(probe);

        if !folder_label.trim().is_empty() && folder_label != file_label {
            without_access_keys(&folder_label)
        } else {
            String::new()
        }
    }

    fn accept(&self, response: DialogResponse, mode: DialogMode) -> ShowPath {
        let items: Result<Vec<IShellItem>> = response
            .paths
            .iter()
            .map(|path| match mode {
                DialogMode::Save => item_to_create(path),
                DialogMode::Open | DialogMode::Folder => item_from_path(path),
            })
            .collect();
        let items = match items {
            Ok(items) => items,
            Err(error) => {
                return ShowPath::WindowsDialog(format!("the picked path can't be used: {error}"))
            }
        };
        let (Some(first_item), Some(first_path)) = (items.first(), response.paths.first()) else {
            log("Show: cancelled, Sigma File Manager picked nothing");
            return ShowPath::Finished(cancelled());
        };
        let file_name = Path::new(first_path)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| first_path.clone());
        let folder = unsafe { first_item.GetParent() }.ok();
        let item_count = items.len();
        self.set_pick(Some(Pick {
            items,
            file_name,
            folder,
            filter_index: response.filter_index.max(1),
        }));

        self.apply_control_values(&response);
        let sinks = self.sinks_copy();
        for sink in &sinks {
            let _ = events::on_folder_change(&sink.events, self.outer.raw());
        }

        if self.offer_file_ok() {
            log(format!("Show: picked {item_count} in Sigma File Manager"));
            return ShowPath::Finished(S_OK);
        }
        if !pump::pump_for(FILE_OK_RETRY_DELAY) {
            self.set_pick(None);
            log("Show: cancelled, WM_QUIT arrived");
            return ShowPath::Finished(cancelled());
        }
        if self.offer_file_ok() {
            log(format!(
                "Show: picked {item_count} in Sigma File Manager, accepted on the second offer"
            ));
            return ShowPath::Finished(S_OK);
        }
        self.set_pick(None);
        log("Show: cancelled, the app refused the pick twice in OnFileOk");
        ShowPath::Finished(cancelled())
    }

    /// True unless a sink refuses the pick (S_FALSE). Any other code accepts it.
    fn offer_file_ok(&self) -> bool {
        self.sinks_copy()
            .iter()
            .all(|sink| events::on_file_ok(&sink.events, self.outer.raw()) != S_FALSE)
    }

    /// Puts the values the user left in the custom controls into Windows' dialog (its getters
    /// answer the app) and tells the sinks about each change, as Windows' dialog would.
    fn apply_control_values(&self, response: &DialogResponse) {
        let changes = self.recorded_copy().controls.changes(&response.controls);
        if changes.is_empty() {
            return;
        }
        let customize = self.outer.customize();
        let customize_pointer = customize
            .as_ref()
            .map_or(std::ptr::null_mut(), Interface::as_raw);
        for change in changes {
            let sinks = self.sinks_copy();
            let control_sinks = sinks.iter().filter_map(|sink| sink.control_events.as_ref());
            match change {
                ControlChange::Selected { control, item } => {
                    let _ = unsafe { self.windows_customize.SetSelectedControlItem(control, item) };
                    self.record(|recorded| recorded.controls.set_selected_item(control, item));
                    for control_events in control_sinks {
                        let _ = events::on_item_selected(
                            control_events,
                            customize_pointer,
                            control,
                            item,
                        );
                    }
                }
                ControlChange::Checked { control, checked } => {
                    let _ = unsafe { self.windows_customize.SetCheckButtonState(control, checked) };
                    self.record(|recorded| recorded.controls.set_checked(control, checked));
                    for control_events in control_sinks {
                        let _ = events::on_check_button_toggled(
                            control_events,
                            customize_pointer,
                            control,
                            checked,
                        );
                    }
                }
                ControlChange::Text { control, text } => {
                    let _ = unsafe {
                        self.windows_customize
                            .SetEditBoxText(control, &HSTRING::from(text.as_str()))
                    };
                    self.record(|recorded| recorded.controls.set_text(control, text));
                }
            }
        }
    }
}
