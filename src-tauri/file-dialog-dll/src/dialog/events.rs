// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The app's event sinks. Apps compare the dialog pointer an event names with the one they
//! hold, or keep state per dialog, so every event must name the wrapper, never Windows'
//! dialog. Each app sink gets a relay of its own advised on Windows' dialog; the relay passes
//! each event on with the wrapper in place of Windows' dialog and returns the sink's code.
//!
//! Sinks are called through their vtables: the return codes carry meaning (S_FALSE from
//! OnFileOk refuses the file) and the generated wrappers would turn S_FALSE into success.

use std::cell::Cell;
use std::ffi::c_void;
use std::rc::Rc;

use windows::core::{implement, Error, Interface, Ref, Result, BOOL, HRESULT};
use windows::Win32::Foundation::E_NOTIMPL;

use super::result_from;
use windows::Win32::UI::Shell::{
    IFileDialog, IFileDialogControlEvents, IFileDialogControlEvents_Impl, IFileDialogCustomize,
    IFileDialogEvents, IFileDialogEvents_Impl, IShellItem, FDE_OVERWRITE_RESPONSE,
    FDE_SHAREVIOLATION_RESPONSE,
};

/// The wrapper's own `IFileDialog`, not owned: the relays live inside Windows' dialog, which
/// the wrapper owns, so a strong reference here would keep the wrapper alive forever.
#[derive(Default)]
pub struct OuterDialog {
    pointer: Cell<*mut c_void>,
}

impl OuterDialog {
    pub fn set(&self, dialog: Option<&IFileDialog>) {
        self.pointer
            .set(dialog.map_or(std::ptr::null_mut(), Interface::as_raw));
    }

    pub fn raw(&self) -> *mut c_void {
        self.pointer.get()
    }

    pub fn customize(&self) -> Option<IFileDialogCustomize> {
        let pointer = self.pointer.get();
        unsafe { IFileDialog::from_raw_borrowed(&pointer) }?
            .cast()
            .ok()
    }
}

#[derive(Clone)]
pub struct AdvisedSink {
    pub cookie: u32,
    pub events: IFileDialogEvents,
    pub control_events: Option<IFileDialogControlEvents>,
}

fn raw<T: Interface>(interface: Option<&T>) -> *mut c_void {
    interface.map_or(std::ptr::null_mut(), Interface::as_raw)
}

pub fn on_file_ok(events: &IFileDialogEvents, dialog: *mut c_void) -> HRESULT {
    unsafe { (Interface::vtable(events).OnFileOk)(Interface::as_raw(events), dialog) }
}

pub fn on_folder_change(events: &IFileDialogEvents, dialog: *mut c_void) -> HRESULT {
    unsafe { (Interface::vtable(events).OnFolderChange)(Interface::as_raw(events), dialog) }
}

pub fn on_selection_change(events: &IFileDialogEvents, dialog: *mut c_void) -> HRESULT {
    unsafe { (Interface::vtable(events).OnSelectionChange)(Interface::as_raw(events), dialog) }
}

pub fn on_item_selected(
    events: &IFileDialogControlEvents,
    customize: *mut c_void,
    control: u32,
    item: u32,
) -> HRESULT {
    unsafe {
        (Interface::vtable(events).OnItemSelected)(
            Interface::as_raw(events),
            customize,
            control,
            item,
        )
    }
}

pub fn on_check_button_toggled(
    events: &IFileDialogControlEvents,
    customize: *mut c_void,
    control: u32,
    checked: bool,
) -> HRESULT {
    unsafe {
        (Interface::vtable(events).OnCheckButtonToggled)(
            Interface::as_raw(events),
            customize,
            control,
            BOOL::from(checked),
        )
    }
}

#[implement(IFileDialogEvents, IFileDialogControlEvents, Agile = false)]
pub struct EventRelay {
    sink: AdvisedSink,
    outer: Rc<OuterDialog>,
}

impl EventRelay {
    pub fn new(sink: AdvisedSink, outer: Rc<OuterDialog>) -> Self {
        Self { sink, outer }
    }

    fn dialog(&self, windows_dialog: &Ref<IFileDialog>) -> *mut c_void {
        let outer = self.outer.raw();
        if outer.is_null() {
            raw(windows_dialog.as_ref())
        } else {
            outer
        }
    }

    /// The wrapper's `IFileDialogCustomize` for control events, plus the sink to call.
    fn control_target(
        &self,
        windows_customize: &Ref<IFileDialogCustomize>,
    ) -> Result<(&IFileDialogControlEvents, Option<IFileDialogCustomize>)> {
        let control_events = self
            .sink
            .control_events
            .as_ref()
            .ok_or_else(|| Error::from_hresult(E_NOTIMPL))?;
        let customize = self
            .outer
            .customize()
            .or_else(|| windows_customize.as_ref().cloned());
        Ok((control_events, customize))
    }
}

impl IFileDialogEvents_Impl for EventRelay_Impl {
    fn OnFileOk(&self, dialog: Ref<IFileDialog>) -> Result<()> {
        result_from(on_file_ok(&self.sink.events, self.dialog(&dialog)))
    }

    fn OnFolderChanging(&self, dialog: Ref<IFileDialog>, folder: Ref<IShellItem>) -> Result<()> {
        let events = &self.sink.events;
        result_from(unsafe {
            (Interface::vtable(events).OnFolderChanging)(
                Interface::as_raw(events),
                self.dialog(&dialog),
                raw(folder.as_ref()),
            )
        })
    }

    fn OnFolderChange(&self, dialog: Ref<IFileDialog>) -> Result<()> {
        result_from(on_folder_change(&self.sink.events, self.dialog(&dialog)))
    }

    fn OnSelectionChange(&self, dialog: Ref<IFileDialog>) -> Result<()> {
        result_from(on_selection_change(&self.sink.events, self.dialog(&dialog)))
    }

    fn OnShareViolation(
        &self,
        dialog: Ref<IFileDialog>,
        item: Ref<IShellItem>,
    ) -> Result<FDE_SHAREVIOLATION_RESPONSE> {
        let events = &self.sink.events;
        let mut response = FDE_SHAREVIOLATION_RESPONSE::default();
        let code = unsafe {
            (Interface::vtable(events).OnShareViolation)(
                Interface::as_raw(events),
                self.dialog(&dialog),
                raw(item.as_ref()),
                &mut response,
            )
        };
        result_from(code).map(|()| response)
    }

    fn OnTypeChange(&self, dialog: Ref<IFileDialog>) -> Result<()> {
        let events = &self.sink.events;
        result_from(unsafe {
            (Interface::vtable(events).OnTypeChange)(
                Interface::as_raw(events),
                self.dialog(&dialog),
            )
        })
    }

    fn OnOverwrite(
        &self,
        dialog: Ref<IFileDialog>,
        item: Ref<IShellItem>,
    ) -> Result<FDE_OVERWRITE_RESPONSE> {
        let events = &self.sink.events;
        let mut response = FDE_OVERWRITE_RESPONSE::default();
        let code = unsafe {
            (Interface::vtable(events).OnOverwrite)(
                Interface::as_raw(events),
                self.dialog(&dialog),
                raw(item.as_ref()),
                &mut response,
            )
        };
        result_from(code).map(|()| response)
    }
}

impl IFileDialogControlEvents_Impl for EventRelay_Impl {
    fn OnItemSelected(
        &self,
        customize: Ref<IFileDialogCustomize>,
        control: u32,
        item: u32,
    ) -> Result<()> {
        let (events, customize) = self.control_target(&customize)?;
        result_from(on_item_selected(
            events,
            raw(customize.as_ref()),
            control,
            item,
        ))
    }

    fn OnButtonClicked(&self, customize: Ref<IFileDialogCustomize>, control: u32) -> Result<()> {
        let (events, customize) = self.control_target(&customize)?;
        result_from(unsafe {
            (Interface::vtable(events).OnButtonClicked)(
                Interface::as_raw(events),
                raw(customize.as_ref()),
                control,
            )
        })
    }

    fn OnCheckButtonToggled(
        &self,
        customize: Ref<IFileDialogCustomize>,
        control: u32,
        checked: BOOL,
    ) -> Result<()> {
        let (events, customize) = self.control_target(&customize)?;
        result_from(on_check_button_toggled(
            events,
            raw(customize.as_ref()),
            control,
            checked.as_bool(),
        ))
    }

    fn OnControlActivating(
        &self,
        customize: Ref<IFileDialogCustomize>,
        control: u32,
    ) -> Result<()> {
        let (events, customize) = self.control_target(&customize)?;
        result_from(unsafe {
            (Interface::vtable(events).OnControlActivating)(
                Interface::as_raw(events),
                raw(customize.as_ref()),
                control,
            )
        })
    }
}
