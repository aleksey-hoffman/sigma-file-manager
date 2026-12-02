// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Shell items and strings as the dialog interfaces hand them around.

use windows::core::{Result, HSTRING, PCWSTR, PWSTR};
use windows::Win32::System::Com::{CoTaskMemFree, CreateBindCtx, BIND_OPTS, STGM_CREATE};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    ILFree, IShellItem, IShellItemArray, SHCreateItemFromParsingName,
    SHCreateShellItemArrayFromIDLists, SHGetIDListFromObject, SHStrDupW, SIGDN_FILESYSPATH,
};

/// The text of a string the app passed in; empty for a null pointer.
pub fn wide_text(text: &PCWSTR) -> String {
    if text.is_null() {
        return String::new();
    }
    String::from_utf16_lossy(unsafe { text.as_wide() })
}

/// A string the caller frees with `CoTaskMemFree`, as `GetFileName` returns it.
pub fn co_task_string(text: &str) -> Result<PWSTR> {
    unsafe { SHStrDupW(&HSTRING::from(text)) }
}

pub fn file_system_path(item: &IShellItem) -> Option<String> {
    unsafe {
        let name = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = name.to_string().ok();
        CoTaskMemFree(Some(name.0 as *const _));
        path.filter(|path| !path.is_empty())
    }
}

pub fn item_from_path(path: &str) -> Result<IShellItem> {
    unsafe { SHCreateItemFromParsingName(&HSTRING::from(path), None) }
}

/// A save target usually doesn't exist yet. Windows' Save dialog parses it in create mode,
/// which still gives a file system item; print drivers ("Microsoft Print to PDF") check for
/// one and show their own prompt otherwise.
pub fn item_to_create(path: &str) -> Result<IShellItem> {
    unsafe {
        let bind_context = CreateBindCtx(0)?;
        let options = BIND_OPTS {
            cbStruct: size_of::<BIND_OPTS>() as u32,
            grfFlags: 0,
            grfMode: STGM_CREATE.0,
            dwTickCountDeadline: 0,
        };
        bind_context.SetBindOptions(&options)?;
        SHCreateItemFromParsingName(&HSTRING::from(path), &bind_context)
    }
}

pub fn item_array(items: &[IShellItem]) -> Result<IShellItemArray> {
    struct IdLists(Vec<*mut ITEMIDLIST>);
    impl Drop for IdLists {
        fn drop(&mut self) {
            for id_list in &self.0 {
                unsafe { ILFree(Some(*id_list)) };
            }
        }
    }

    let mut id_lists = IdLists(Vec::with_capacity(items.len()));
    for item in items {
        id_lists.0.push(unsafe { SHGetIDListFromObject(item) }?);
    }
    let borrowed: Vec<*const ITEMIDLIST> = id_lists
        .0
        .iter()
        .map(|id_list| *id_list as *const _)
        .collect();
    unsafe { SHCreateShellItemArrayFromIDLists(&borrowed) }
}
