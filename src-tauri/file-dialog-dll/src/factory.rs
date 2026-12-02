// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The class factory COM asks for a dialog object. It hands out the wrapper, or Windows' own
//! dialog untouched where a wrapper can't work.

use std::ffi::c_void;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::OnceLock;

use windows::core::{
    implement, s, Error, IUnknown, Interface, Ref, Result, BOOL, GUID, HRESULT, HSTRING,
};
use windows::Win32::Foundation::{CLASS_E_NOAGGREGATION, E_POINTER, E_UNEXPECTED};
use windows::Win32::System::Com::{IClassFactory, IClassFactory_Impl};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_FLAGS};
use windows::Win32::UI::Shell::{FileOpenDialog, FileSaveDialog, IFileDialog};

use crate::dialog;
use crate::host;
use crate::log::log;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogClass {
    Open,
    Save,
}

impl DialogClass {
    fn class_id(self) -> GUID {
        match self {
            Self::Open => FileOpenDialog,
            Self::Save => FileSaveDialog,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Save => "Save",
        }
    }
}

/// PickerHost.exe shows the pickers of packaged apps and drives the dialog through a private
/// interface a wrapper can't pass on. SolidWorks "Save as PDF" breaks with any wrapper.
const PLAIN_DIALOG_HOSTS: [&str; 2] = ["PickerHost.exe", "SLDWORKS.exe"];

type GetClassObject =
    unsafe extern "system" fn(*const GUID, *const GUID, *mut *mut c_void) -> HRESULT;

/// comdlg32's own class object entry. `CoCreateInstance` would come back to this DLL.
fn comdlg32_get_class_object() -> Option<GetClassObject> {
    static ENTRY: OnceLock<Option<usize>> = OnceLock::new();
    let address = (*ENTRY.get_or_init(|| {
        let path = host::system_directory()?.join("comdlg32.dll");
        unsafe {
            let module =
                LoadLibraryExW(&HSTRING::from(path.as_path()), None, LOAD_LIBRARY_FLAGS(0)).ok()?;
            GetProcAddress(module, s!("DllGetClassObject")).map(|entry| entry as usize)
        }
    }))?;
    Some(unsafe { std::mem::transmute::<usize, GetClassObject>(address) })
}

pub fn windows_dialog(class: DialogClass) -> Result<IFileDialog> {
    let get_class_object =
        comdlg32_get_class_object().ok_or_else(|| Error::from_hresult(E_UNEXPECTED))?;
    let mut factory: Option<IClassFactory> = None;
    unsafe {
        get_class_object(
            &class.class_id(),
            &IClassFactory::IID,
            &mut factory as *mut Option<IClassFactory> as *mut *mut c_void,
        )
        .ok()?;
        factory
            .ok_or_else(|| Error::from_hresult(E_UNEXPECTED))?
            .CreateInstance(None)
    }
}

/// Why this app gets Windows' dialog without the wrapper, if it does.
fn plain_dialog_reason() -> Option<String> {
    let executable = host::executable_name();
    if PLAIN_DIALOG_HOSTS
        .iter()
        .any(|host_name| host_name.eq_ignore_ascii_case(executable))
    {
        return Some(format!("{executable} can't use a wrapped dialog"));
    }
    let Some(launch_target) = host::launch_target() else {
        return Some("launch-target.txt can't be read".to_string());
    };
    let is_sigma_file_manager = launch_target
        .file_name()
        .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case(executable));
    is_sigma_file_manager.then(|| "the app is Sigma File Manager itself".to_string())
}

fn create_dialog(class: DialogClass) -> Result<IUnknown> {
    let windows_dialog = windows_dialog(class)?;
    if let Some(reason) = plain_dialog_reason() {
        log(format!("{} dialog created plain: {reason}", class.name()));
        return windows_dialog.cast();
    }
    log(format!("{} dialog created wrapped", class.name()));
    dialog::wrap(class, windows_dialog)
}

#[implement(IClassFactory)]
pub struct DialogFactory {
    class: DialogClass,
}

impl DialogFactory {
    pub fn new(class: DialogClass) -> Self {
        Self { class }
    }
}

impl IClassFactory_Impl for DialogFactory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        interface_id: *const GUID,
        object: *mut *mut c_void,
    ) -> Result<()> {
        if interface_id.is_null() || object.is_null() {
            return Err(E_POINTER.into());
        }
        unsafe { *object = std::ptr::null_mut() };
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        let class = self.class;
        let created =
            catch_unwind(AssertUnwindSafe(|| create_dialog(class))).unwrap_or_else(|_| {
                log(format!(
                    "{} dialog creation panicked, created plain",
                    class.name()
                ));
                windows_dialog(class).and_then(|dialog| dialog.cast())
            });
        unsafe { created?.query(interface_id, object).ok() }
    }

    fn LockServer(&self, _lock: BOOL) -> Result<()> {
        Ok(())
    }
}
