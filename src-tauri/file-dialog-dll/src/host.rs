// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Facts about the process that loaded us and the folder Sigma File Manager put us in.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use sfm_file_dialog_common::LAUNCH_TARGET_FILE_NAME;
use windows::core::PCWSTR;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{
    GetModuleFileNameW, GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
    GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
};
use windows::Win32::System::SystemInformation::{GetSystemDirectoryW, GetWindowsDirectoryW};
use windows::Win32::System::Threading::GetCurrentProcessId;

fn module_path(module: Option<HMODULE>) -> Option<PathBuf> {
    let mut buffer = vec![0u16; 512];
    loop {
        let length = unsafe { GetModuleFileNameW(module, &mut buffer) } as usize;
        if length == 0 {
            return None;
        }
        if length < buffer.len() {
            return Some(PathBuf::from(OsString::from_wide(&buffer[..length])));
        }
        if buffer.len() >= 32 * 1024 {
            return None;
        }
        buffer.resize(buffer.len() * 2, 0);
    }
}

pub fn dll_directory() -> Option<&'static Path> {
    static DIRECTORY: OnceLock<Option<PathBuf>> = OnceLock::new();
    DIRECTORY
        .get_or_init(|| {
            static ADDRESS_IN_THIS_DLL: u8 = 0;
            let mut module = HMODULE::default();
            unsafe {
                GetModuleHandleExW(
                    GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS
                        | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
                    PCWSTR(&ADDRESS_IN_THIS_DLL as *const u8 as *const u16),
                    &mut module,
                )
            }
            .ok()?;
            module_path(Some(module))?.parent().map(Path::to_path_buf)
        })
        .as_deref()
}

/// The file name of the app's exe, for example `notepad.exe`.
pub fn executable_name() -> &'static str {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| {
        module_path(None)
            .and_then(|path| {
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            })
            .unwrap_or_default()
    })
}

pub fn process_id() -> u32 {
    unsafe { GetCurrentProcessId() }
}

/// The Sigma File Manager exe to start, from `launch-target.txt` next to this DLL.
pub fn launch_target() -> Option<PathBuf> {
    let text = std::fs::read_to_string(dll_directory()?.join(LAUNCH_TARGET_FILE_NAME)).ok()?;
    let line = text.trim_start_matches('\u{feff}').lines().next()?.trim();
    (!line.is_empty()).then(|| PathBuf::from(line))
}

fn directory_from(read: impl Fn(Option<&mut [u16]>) -> u32) -> Option<PathBuf> {
    let required = read(None) as usize;
    if required == 0 {
        return None;
    }
    let mut buffer = vec![0u16; required];
    let length = read(Some(&mut buffer)) as usize;
    (length > 0 && length < buffer.len())
        .then(|| PathBuf::from(OsString::from_wide(&buffer[..length])))
}

pub fn system_directory() -> Option<PathBuf> {
    directory_from(|buffer| unsafe { GetSystemDirectoryW(buffer) })
}

pub fn windows_directory() -> Option<PathBuf> {
    directory_from(|buffer| unsafe { GetWindowsDirectoryW(buffer) })
}

/// Paths of the same file as Windows reports them: case-insensitive, either slash, with or
/// without the `\\?\` prefix.
pub fn same_path(first: &Path, second: &Path) -> bool {
    fn normalized(path: &Path) -> String {
        let text = path.to_string_lossy().replace('/', "\\");
        text.strip_prefix(r"\\?\")
            .unwrap_or(&text)
            .trim_end_matches('\\')
            .to_lowercase()
    }
    normalized(first) == normalized(second)
}
