// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The COM server of Windows' FileOpenDialog and FileSaveDialog classes, registered per user
//! by Sigma File Manager. Every app that creates the common file dialog loads it and gets a
//! dialog object that wraps Windows' own one: `Show` asks Sigma File Manager over a pipe to
//! pick, and falls back to the wrapped dialog whenever that can't be done.

#![cfg(windows)]

mod dialog;
mod factory;
mod host;
mod launch;
mod log;
mod pipe;
mod pump;
mod shell;

use std::ffi::c_void;

use windows::core::{Interface, GUID, HRESULT};
use windows::Win32::Foundation::{CLASS_E_CLASSNOTAVAILABLE, E_POINTER, S_FALSE};
use windows::Win32::System::Com::IClassFactory;
use windows::Win32::UI::Shell::{FileOpenDialog, FileSaveDialog};

use factory::{DialogClass, DialogFactory};

/// # Safety
///
/// Called by COM with valid pointers to a CLSID, an IID and an out pointer.
#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    class_id: *const GUID,
    interface_id: *const GUID,
    object: *mut *mut c_void,
) -> HRESULT {
    if class_id.is_null() || interface_id.is_null() || object.is_null() {
        return E_POINTER;
    }
    unsafe {
        *object = std::ptr::null_mut();
        let class = if *class_id == FileOpenDialog {
            DialogClass::Open
        } else if *class_id == FileSaveDialog {
            DialogClass::Save
        } else {
            return CLASS_E_CLASSNOTAVAILABLE;
        };
        let factory: IClassFactory = DialogFactory::new(class).into();
        factory.query(interface_id, object)
    }
}

/// Apps may hold dialog objects and relays past their last call into us, so the DLL stays.
#[no_mangle]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    S_FALSE
}
