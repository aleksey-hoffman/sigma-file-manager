// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The dialog object apps get: Windows' own dialog, wrapped. Every call goes on to Windows'
//! dialog, setters are also recorded for the request, and after a pick in Sigma File Manager
//! the result getters answer from that pick.
//!
//! Everything runs on the app's STA thread, and apps call back into the dialog from event
//! handlers, so no `RefCell` borrow is ever held across a call into the app or Windows.

mod events;
mod recorded;
mod show;

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::path::Path;
use std::rc::Rc;

use sfm_file_dialog_common::{DialogControlKind, FileTypeFilter};
use windows::core::{
    implement, ComObject, Error, IUnknown, Interface, Ref, Result, BOOL, GUID, HRESULT, PCWSTR,
    PWSTR,
};
use windows::Win32::Foundation::{E_INVALIDARG, E_UNEXPECTED, HWND, S_OK};
use windows::Win32::System::Ole::{
    IObjectWithSite, IObjectWithSite_Impl, IOleWindow, IOleWindow_Impl,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::PropertiesSystem::{
    IPropertyDescriptionList, IPropertyStore, PSCreateMemoryPropertyStore,
};
use windows::Win32::UI::Shell::{
    IFileDialog, IFileDialog2, IFileDialog2_Impl, IFileDialogControlEvents, IFileDialogCustomize,
    IFileDialogCustomize_Impl, IFileDialogEvents, IFileDialog_Impl, IFileOpenDialog,
    IFileOpenDialog_Impl, IFileOperationProgressSink, IFileSaveDialog, IFileSaveDialog_Impl,
    IModalWindow_Impl, IShellItem, IShellItemArray, IShellItemFilter, CDCONTROLSTATEF, FDAP,
    FILEOPENDIALOGOPTIONS,
};

use crate::factory::DialogClass;
use crate::shell::{co_task_string, file_system_path, item_array, wide_text};
use events::{AdvisedSink, EventRelay, OuterDialog};
use recorded::{ControlKind, Recorded};

/// What the user picked in Sigma File Manager. The result getters answer from it.
struct Pick {
    items: Vec<IShellItem>,
    file_name: String,
    folder: Option<IShellItem>,
    filter_index: u32,
}

fn result_from(code: HRESULT) -> Result<()> {
    if code == S_OK {
        Ok(())
    } else {
        Err(Error::from_hresult(code))
    }
}

pub struct DialogCore {
    class: DialogClass,
    windows_dialog: IFileDialog,
    windows_customize: IFileDialogCustomize,
    outer: Rc<OuterDialog>,
    recorded: RefCell<Recorded>,
    sinks: RefCell<Vec<AdvisedSink>>,
    pick: RefCell<Option<Pick>>,
    /// While the app is asked for its folder label, the selection it is told about.
    probe_selection: RefCell<Option<IShellItem>>,
    /// While probing, the app's setters are recorded but kept from Windows' dialog, and the
    /// record is restored afterwards.
    probing: Cell<bool>,
    /// The app's owner window while Sigma File Manager shows the picker. WPF asks for it in
    /// OnFileOk, as the parent of its overwrite prompt.
    owner_window: Cell<Option<HWND>>,
    showing: Cell<bool>,
}

impl Drop for DialogCore {
    fn drop(&mut self) {
        self.outer.set(None);
    }
}

impl DialogCore {
    fn new(class: DialogClass, windows_dialog: IFileDialog) -> Result<Self> {
        Ok(Self {
            class,
            windows_customize: windows_dialog.cast()?,
            windows_dialog,
            outer: Rc::new(OuterDialog::default()),
            recorded: RefCell::new(Recorded::default()),
            sinks: RefCell::new(Vec::new()),
            pick: RefCell::new(None),
            probe_selection: RefCell::new(None),
            probing: Cell::new(false),
            owner_window: Cell::new(None),
            showing: Cell::new(false),
        })
    }

    /// Passes a setter on to Windows' dialog, except while probing.
    fn forward(&self, call: impl FnOnce() -> Result<()>) -> Result<()> {
        if self.probing.get() {
            return Ok(());
        }
        call()
    }

    fn record(&self, update: impl FnOnce(&mut Recorded)) {
        if let Ok(mut recorded) = self.recorded.try_borrow_mut() {
            update(&mut recorded);
        }
    }

    fn recorded_copy(&self) -> Recorded {
        self.recorded
            .try_borrow()
            .map(|recorded| recorded.clone())
            .unwrap_or_default()
    }

    fn sinks_copy(&self) -> Vec<AdvisedSink> {
        self.sinks
            .try_borrow()
            .map(|sinks| sinks.clone())
            .unwrap_or_default()
    }

    fn picked<T>(&self, read: impl FnOnce(&Pick) -> Option<T>) -> Option<T> {
        self.pick.try_borrow().ok()?.as_ref().and_then(read)
    }

    fn set_pick(&self, pick: Option<Pick>) {
        if let Ok(mut current) = self.pick.try_borrow_mut() {
            *current = pick;
        }
    }

    fn set_customize(
        &self,
        call: impl FnOnce(&IFileDialogCustomize) -> Result<()>,
        update: impl FnOnce(&mut recorded::CustomControls),
    ) -> Result<()> {
        self.forward(|| call(&self.windows_customize))?;
        self.record(|recorded| update(&mut recorded.controls));
        Ok(())
    }

    fn advise(&self, sink: Ref<IFileDialogEvents>) -> Result<u32> {
        let events = sink.ok()?.clone();
        let mut sink = AdvisedSink {
            cookie: 0,
            control_events: events.cast::<IFileDialogControlEvents>().ok(),
            events,
        };
        let relay: IFileDialogEvents = EventRelay::new(sink.clone(), self.outer.clone()).into();
        sink.cookie = unsafe { self.windows_dialog.Advise(&relay) }?;
        let cookie = sink.cookie;
        if let Ok(mut sinks) = self.sinks.try_borrow_mut() {
            sinks.push(sink);
        }
        Ok(cookie)
    }

    fn unadvise(&self, cookie: u32) -> Result<()> {
        unsafe { self.windows_dialog.Unadvise(cookie) }?;
        if let Ok(mut sinks) = self.sinks.try_borrow_mut() {
            sinks.retain(|sink| sink.cookie != cookie);
        }
        Ok(())
    }

    fn windows_open_dialog(&self) -> Result<IFileOpenDialog> {
        self.windows_dialog.cast()
    }

    fn windows_save_dialog(&self) -> Result<IFileSaveDialog> {
        self.windows_dialog.cast()
    }

    fn picked_items(&self) -> Option<Result<IShellItemArray>> {
        self.picked(|pick| Some(item_array(&pick.items)))
    }

    fn properties_after_pick(&self) -> Result<IPropertyStore> {
        if let Some(store) = self.recorded_copy().properties {
            return Ok(store);
        }
        let mut store: Option<IPropertyStore> = None;
        unsafe {
            PSCreateMemoryPropertyStore(
                &IPropertyStore::IID,
                &mut store as *mut Option<IPropertyStore> as *mut *mut c_void,
            )
        }?;
        store.ok_or_else(|| Error::from_hresult(E_UNEXPECTED))
    }
}

pub fn wrap(class: DialogClass, windows_dialog: IFileDialog) -> Result<IUnknown> {
    let core = DialogCore::new(class, windows_dialog)?;
    let outer = core.outer.clone();
    let (unknown, dialog): (IUnknown, IFileDialog) = match class {
        DialogClass::Open => {
            let object = ComObject::new(OpenDialog { core });
            (
                object.to_interface(),
                object.to_interface::<IFileOpenDialog>().into(),
            )
        }
        DialogClass::Save => {
            let object = ComObject::new(SaveDialog { core });
            (
                object.to_interface(),
                object.to_interface::<IFileSaveDialog>().into(),
            )
        }
    };
    outer.set(Some(&dialog));
    Ok(unknown)
}

/// `IFileOpenDialog` comes first: a QueryInterface for `IFileDialog` then returns the same
/// pointer the app holds, as Windows' dialog does. Not agile, like Windows' dialog: COM
/// marshals calls from other apartments to the app's STA thread.
#[implement(
    IFileOpenDialog,
    IFileDialog2,
    IFileDialogCustomize,
    IObjectWithSite,
    IOleWindow,
    Agile = false
)]
pub struct OpenDialog {
    core: DialogCore,
}

#[implement(
    IFileSaveDialog,
    IFileDialog2,
    IFileDialogCustomize,
    IObjectWithSite,
    IOleWindow,
    Agile = false
)]
pub struct SaveDialog {
    core: DialogCore,
}

macro_rules! shared_dialog_interfaces {
    ($implementation:ty) => {
        impl IModalWindow_Impl for $implementation {
            fn Show(&self, owner: HWND) -> Result<()> {
                result_from(self.core.show(owner))
            }
        }

        impl IFileDialog_Impl for $implementation {
            fn SetFileTypes(&self, count: u32, specs: *const COMDLG_FILTERSPEC) -> Result<()> {
                if count > 0 && specs.is_null() {
                    return Err(E_INVALIDARG.into());
                }
                let specs = if count == 0 {
                    &[][..]
                } else {
                    unsafe { std::slice::from_raw_parts(specs, count as usize) }
                };
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetFileTypes(specs) })?;
                let filters = specs
                    .iter()
                    .map(|spec| FileTypeFilter {
                        name: wide_text(&spec.pszName),
                        spec: wide_text(&spec.pszSpec),
                    })
                    .collect();
                core.record(|recorded| recorded.filters = filters);
                Ok(())
            }

            fn SetFileTypeIndex(&self, index: u32) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetFileTypeIndex(index) })
            }

            fn GetFileTypeIndex(&self) -> Result<u32> {
                if let Some(index) = self.core.picked(|pick| Some(pick.filter_index)) {
                    return Ok(index);
                }
                unsafe { self.core.windows_dialog.GetFileTypeIndex() }
            }

            fn Advise(&self, sink: Ref<IFileDialogEvents>) -> Result<u32> {
                self.core.advise(sink)
            }

            fn Unadvise(&self, cookie: u32) -> Result<()> {
                self.core.unadvise(cookie)
            }

            fn SetOptions(&self, options: FILEOPENDIALOGOPTIONS) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetOptions(options) })
            }

            fn GetOptions(&self) -> Result<FILEOPENDIALOGOPTIONS> {
                unsafe { self.core.windows_dialog.GetOptions() }
            }

            fn SetDefaultFolder(&self, folder: Ref<IShellItem>) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetDefaultFolder(folder.as_ref()) })?;
                core.record(|recorded| recorded.default_folder = folder.cloned());
                Ok(())
            }

            fn SetFolder(&self, folder: Ref<IShellItem>) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetFolder(folder.as_ref()) })?;
                core.record(|recorded| recorded.folder = folder.cloned());
                Ok(())
            }

            fn GetFolder(&self) -> Result<IShellItem> {
                if let Some(folder) = self.core.picked(|pick| pick.folder.clone()) {
                    return Ok(folder);
                }
                unsafe { self.core.windows_dialog.GetFolder() }
            }

            fn GetCurrentSelection(&self) -> Result<IShellItem> {
                let core = &self.core;
                if let Some(item) = core.picked(|pick| pick.items.first().cloned()) {
                    return Ok(item);
                }
                let probed = core
                    .probe_selection
                    .try_borrow()
                    .ok()
                    .and_then(|selection| selection.clone());
                if let Some(item) = probed {
                    return Ok(item);
                }
                unsafe { core.windows_dialog.GetCurrentSelection() }
            }

            fn SetFileName(&self, name: &PCWSTR) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetFileName(*name) })?;
                core.record(|recorded| recorded.file_name = wide_text(name));
                Ok(())
            }

            fn GetFileName(&self) -> Result<PWSTR> {
                if let Some(name) = self.core.picked(|pick| Some(pick.file_name.clone())) {
                    return co_task_string(&name);
                }
                unsafe { self.core.windows_dialog.GetFileName() }
            }

            fn SetTitle(&self, title: &PCWSTR) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetTitle(*title) })?;
                core.record(|recorded| recorded.title = wide_text(title));
                Ok(())
            }

            fn SetOkButtonLabel(&self, label: &PCWSTR) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetOkButtonLabel(*label) })?;
                core.record(|recorded| recorded.ok_label = wide_text(label));
                Ok(())
            }

            fn SetFileNameLabel(&self, label: &PCWSTR) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetFileNameLabel(*label) })?;
                core.record(|recorded| recorded.file_name_label = wide_text(label));
                Ok(())
            }

            fn GetResult(&self) -> Result<IShellItem> {
                if let Some(item) = self.core.picked(|pick| pick.items.first().cloned()) {
                    return Ok(item);
                }
                unsafe { self.core.windows_dialog.GetResult() }
            }

            fn AddPlace(&self, place: Ref<IShellItem>, position: FDAP) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.AddPlace(place.as_ref(), position) })
            }

            fn SetDefaultExtension(&self, extension: &PCWSTR) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetDefaultExtension(*extension) })?;
                core.record(|recorded| recorded.default_extension = wide_text(extension));
                Ok(())
            }

            fn Close(&self, code: HRESULT) -> Result<()> {
                unsafe { self.core.windows_dialog.Close(code) }
            }

            fn SetClientGuid(&self, guid: *const GUID) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetClientGuid(guid) })
            }

            fn ClearClientData(&self) -> Result<()> {
                unsafe { self.core.windows_dialog.ClearClientData() }
            }

            fn SetFilter(&self, filter: Ref<IShellItemFilter>) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_dialog.SetFilter(filter.as_ref()) })
            }
        }

        impl IFileDialog2_Impl for $implementation {
            fn SetCancelButtonLabel(&self, label: &PCWSTR) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe {
                    core.windows_dialog
                        .cast::<IFileDialog2>()?
                        .SetCancelButtonLabel(*label)
                })
            }

            fn SetNavigationRoot(&self, root: Ref<IShellItem>) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe {
                    core.windows_dialog
                        .cast::<IFileDialog2>()?
                        .SetNavigationRoot(root.as_ref())
                })
            }
        }

        impl IFileDialogCustomize_Impl for $implementation {
            fn EnableOpenDropDown(&self, control: u32) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.EnableOpenDropDown(control) },
                    |controls| controls.add(control, ControlKind::OpenDropDown, String::new()),
                )
            }

            fn AddMenu(&self, control: u32, label: &PCWSTR) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.AddMenu(control, *label) },
                    |controls| controls.add(control, ControlKind::Menu, wide_text(label)),
                )
            }

            fn AddPushButton(&self, control: u32, label: &PCWSTR) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.AddPushButton(control, *label) },
                    |controls| controls.add(control, ControlKind::PushButton, wide_text(label)),
                )
            }

            fn AddComboBox(&self, control: u32) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.AddComboBox(control) },
                    |controls| {
                        controls.add(
                            control,
                            ControlKind::Shown(DialogControlKind::ComboBox),
                            String::new(),
                        )
                    },
                )
            }

            fn AddRadioButtonList(&self, control: u32) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.AddRadioButtonList(control) },
                    |controls| {
                        controls.add(
                            control,
                            ControlKind::Shown(DialogControlKind::RadioButtonList),
                            String::new(),
                        )
                    },
                )
            }

            fn AddCheckButton(&self, control: u32, label: &PCWSTR, checked: BOOL) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe {
                        customize.AddCheckButton(control, *label, checked.as_bool())
                    },
                    |controls| {
                        controls.add(
                            control,
                            ControlKind::Shown(DialogControlKind::CheckButton),
                            wide_text(label),
                        );
                        controls.set_checked(control, checked.as_bool());
                    },
                )
            }

            fn AddEditBox(&self, control: u32, text: &PCWSTR) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.AddEditBox(control, *text) },
                    |controls| {
                        controls.add(
                            control,
                            ControlKind::Shown(DialogControlKind::EditBox),
                            String::new(),
                        );
                        controls.set_text(control, wide_text(text));
                    },
                )
            }

            fn AddSeparator(&self, control: u32) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.AddSeparator(control) },
                    |controls| {
                        controls.add(
                            control,
                            ControlKind::Shown(DialogControlKind::Separator),
                            String::new(),
                        )
                    },
                )
            }

            fn AddText(&self, control: u32, text: &PCWSTR) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.AddText(control, *text) },
                    |controls| {
                        controls.add(
                            control,
                            ControlKind::Shown(DialogControlKind::Text),
                            wide_text(text),
                        )
                    },
                )
            }

            fn SetControlLabel(&self, control: u32, label: &PCWSTR) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.SetControlLabel(control, *label) },
                    |controls| controls.set_label(control, wide_text(label)),
                )
            }

            fn GetControlState(&self, control: u32) -> Result<CDCONTROLSTATEF> {
                unsafe { self.core.windows_customize.GetControlState(control) }
            }

            fn SetControlState(&self, control: u32, state: CDCONTROLSTATEF) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.SetControlState(control, state) },
                    |controls| controls.set_state(control, state),
                )
            }

            fn GetEditBoxText(&self, control: u32) -> Result<*mut u16> {
                unsafe { self.core.windows_customize.GetEditBoxText(control) }
            }

            fn SetEditBoxText(&self, control: u32, text: &PCWSTR) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.SetEditBoxText(control, *text) },
                    |controls| controls.set_text(control, wide_text(text)),
                )
            }

            fn GetCheckButtonState(&self, control: u32) -> Result<BOOL> {
                unsafe { self.core.windows_customize.GetCheckButtonState(control) }
            }

            fn SetCheckButtonState(&self, control: u32, checked: BOOL) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe {
                        customize.SetCheckButtonState(control, checked.as_bool())
                    },
                    |controls| controls.set_checked(control, checked.as_bool()),
                )
            }

            fn AddControlItem(&self, control: u32, item: u32, label: &PCWSTR) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.AddControlItem(control, item, *label) },
                    |controls| controls.add_item(control, item, wide_text(label)),
                )
            }

            fn RemoveControlItem(&self, control: u32, item: u32) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.RemoveControlItem(control, item) },
                    |controls| controls.remove_item(control, item),
                )
            }

            fn RemoveAllControlItems(&self, control: u32) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.RemoveAllControlItems(control) },
                    |controls| controls.remove_all_items(control),
                )
            }

            fn GetControlItemState(&self, control: u32, item: u32) -> Result<CDCONTROLSTATEF> {
                unsafe {
                    self.core
                        .windows_customize
                        .GetControlItemState(control, item)
                }
            }

            fn SetControlItemState(
                &self,
                control: u32,
                item: u32,
                state: CDCONTROLSTATEF,
            ) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.SetControlItemState(control, item, state) },
                    |controls| controls.set_item_state(control, item, state),
                )
            }

            fn GetSelectedControlItem(&self, control: u32) -> Result<u32> {
                unsafe { self.core.windows_customize.GetSelectedControlItem(control) }
            }

            fn SetSelectedControlItem(&self, control: u32, item: u32) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.SetSelectedControlItem(control, item) },
                    |controls| controls.set_selected_item(control, item),
                )
            }

            fn StartVisualGroup(&self, control: u32, label: &PCWSTR) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.StartVisualGroup(control, *label) },
                    |controls| controls.start_group(control, wide_text(label)),
                )
            }

            fn EndVisualGroup(&self) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.EndVisualGroup() },
                    |controls| controls.end_group(),
                )
            }

            fn MakeProminent(&self, control: u32) -> Result<()> {
                let core = &self.core;
                core.forward(|| unsafe { core.windows_customize.MakeProminent(control) })
            }

            fn SetControlItemText(&self, control: u32, item: u32, label: &PCWSTR) -> Result<()> {
                self.core.set_customize(
                    |customize| unsafe { customize.SetControlItemText(control, item, *label) },
                    |controls| controls.set_item_label(control, item, wide_text(label)),
                )
            }
        }

        impl IObjectWithSite_Impl for $implementation {
            fn SetSite(&self, site: Ref<IUnknown>) -> Result<()> {
                unsafe {
                    self.core
                        .windows_dialog
                        .cast::<IObjectWithSite>()?
                        .SetSite(site.as_ref())
                }
            }

            fn GetSite(&self, interface_id: *const GUID, site: *mut *mut c_void) -> Result<()> {
                let with_site: IObjectWithSite = self.core.windows_dialog.cast()?;
                unsafe {
                    (Interface::vtable(&with_site).GetSite)(
                        Interface::as_raw(&with_site),
                        interface_id,
                        site,
                    )
                    .ok()
                }
            }
        }

        impl IOleWindow_Impl for $implementation {
            fn GetWindow(&self) -> Result<HWND> {
                if let Some(owner) = self.core.owner_window.get() {
                    return Ok(owner);
                }
                unsafe { self.core.windows_dialog.cast::<IOleWindow>()?.GetWindow() }
            }

            fn ContextSensitiveHelp(&self, enter_mode: BOOL) -> Result<()> {
                unsafe {
                    self.core
                        .windows_dialog
                        .cast::<IOleWindow>()?
                        .ContextSensitiveHelp(enter_mode.as_bool())
                }
            }
        }
    };
}

shared_dialog_interfaces!(OpenDialog_Impl);
shared_dialog_interfaces!(SaveDialog_Impl);

impl IFileOpenDialog_Impl for OpenDialog_Impl {
    fn GetResults(&self) -> Result<IShellItemArray> {
        if let Some(items) = self.core.picked_items() {
            return items;
        }
        unsafe { self.core.windows_open_dialog()?.GetResults() }
    }

    fn GetSelectedItems(&self) -> Result<IShellItemArray> {
        if let Some(items) = self.core.picked_items() {
            return items;
        }
        unsafe { self.core.windows_open_dialog()?.GetSelectedItems() }
    }
}

impl IFileSaveDialog_Impl for SaveDialog_Impl {
    fn SetSaveAsItem(&self, item: Ref<IShellItem>) -> Result<()> {
        let core = &self.core;
        core.forward(|| unsafe { core.windows_save_dialog()?.SetSaveAsItem(item.as_ref()) })?;
        let parent = item
            .as_ref()
            .and_then(|item| unsafe { item.GetParent() }.ok());
        let name = item.as_ref().and_then(file_system_path).and_then(|path| {
            Path::new(&path)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
        });
        if let (Some(parent), Some(name)) = (parent, name) {
            core.record(|recorded| {
                recorded.folder = Some(parent);
                recorded.file_name = name;
            });
        }
        Ok(())
    }

    fn SetProperties(&self, store: Ref<IPropertyStore>) -> Result<()> {
        let core = &self.core;
        core.forward(|| unsafe { core.windows_save_dialog()?.SetProperties(store.as_ref()) })?;
        core.record(|recorded| recorded.properties = store.cloned());
        Ok(())
    }

    fn SetCollectedProperties(
        &self,
        list: Ref<IPropertyDescriptionList>,
        append_default: BOOL,
    ) -> Result<()> {
        let core = &self.core;
        core.forward(|| unsafe {
            core.windows_save_dialog()?
                .SetCollectedProperties(list.as_ref(), append_default.as_bool())
        })
    }

    /// Windows' dialog was never shown after a pick here, so it has no properties.
    /// "Microsoft Print to PDF" asks for them and falls back to its own prompt on failure.
    fn GetProperties(&self) -> Result<IPropertyStore> {
        if self.core.picked(|_| Some(())).is_some() {
            return self.core.properties_after_pick();
        }
        unsafe { self.core.windows_save_dialog()?.GetProperties() }
    }

    fn ApplyProperties(
        &self,
        item: Ref<IShellItem>,
        store: Ref<IPropertyStore>,
        window: HWND,
        progress: Ref<IFileOperationProgressSink>,
    ) -> Result<()> {
        unsafe {
            self.core.windows_save_dialog()?.ApplyProperties(
                item.as_ref(),
                store.as_ref(),
                window,
                progress.as_ref(),
            )
        }
    }
}
