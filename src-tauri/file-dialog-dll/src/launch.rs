// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Starting Sigma File Manager from inside the app when it isn't running yet. It must start as
//! the user's own program, not as a child that shares the app's job, token or environment.

use std::ffi::c_void;
use std::path::Path;

use sfm_file_dialog_common::LAUNCH_FLAG;
use windows::core::{w, HSTRING, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{
    GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation, IsTokenRestricted,
    TokenIntegrityLevel, TokenIsAppContainer, TOKEN_DUPLICATE, TOKEN_MANDATORY_LABEL, TOKEN_QUERY,
};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW, VS_FIXEDFILEINFO,
};
use windows::Win32::System::Environment::{CreateEnvironmentBlock, DestroyEnvironmentBlock};
use windows::Win32::System::SystemServices::SECURITY_MANDATORY_MEDIUM_RID;
use windows::Win32::System::Threading::{
    CreateProcessW, GetCurrentProcess, OpenProcessToken, CREATE_BREAKAWAY_FROM_JOB,
    CREATE_UNICODE_ENVIRONMENT, PROCESS_INFORMATION, STARTUPINFOW,
};

struct Token(HANDLE);

impl Drop for Token {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

impl Token {
    fn of_this_process() -> Result<Self, String> {
        let mut handle = HANDLE::default();
        unsafe {
            OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_QUERY | TOKEN_DUPLICATE,
                &mut handle,
            )
        }
        .map_err(|error| format!("could not open the app's token: {error}"))?;
        Ok(Self(handle))
    }

    fn integrity_level(&self) -> Option<u32> {
        let mut length = 0u32;
        unsafe {
            let _ = GetTokenInformation(self.0, TokenIntegrityLevel, None, 0, &mut length);
            let mut buffer = vec![0usize; (length as usize).div_ceil(size_of::<usize>())];
            GetTokenInformation(
                self.0,
                TokenIntegrityLevel,
                Some(buffer.as_mut_ptr() as *mut c_void),
                length,
                &mut length,
            )
            .ok()?;
            let label = &*(buffer.as_ptr() as *const TOKEN_MANDATORY_LABEL);
            let count = *GetSidSubAuthorityCount(label.Label.Sid);
            if count == 0 {
                return None;
            }
            Some(*GetSidSubAuthority(label.Label.Sid, u32::from(count) - 1))
        }
    }

    fn is_app_container(&self) -> bool {
        let mut is_app_container = 0u32;
        let mut length = 0u32;
        let queried = unsafe {
            GetTokenInformation(
                self.0,
                TokenIsAppContainer,
                Some(&mut is_app_container as *mut u32 as *mut c_void),
                size_of::<u32>() as u32,
                &mut length,
            )
        };
        queried.is_err() || is_app_container != 0
    }

    fn is_restricted(&self) -> bool {
        unsafe { IsTokenRestricted(self.0) }.is_ok()
    }
}

struct EnvironmentBlock(*mut c_void);

impl Drop for EnvironmentBlock {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyEnvironmentBlock(self.0);
        }
    }
}

fn parse_version(text: &str) -> Option<[u32; 3]> {
    let release = text.split(['-', '+']).next()?;
    let mut parts = release.split('.').map(|part| part.parse::<u32>().ok());
    Some([parts.next()??, parts.next()??, parts.next()??])
}

/// Major, minor and patch from the exe's version resource. None for an exe without one, such
/// as the Microsoft Store app execution alias.
fn executable_version(executable: &Path) -> Option<[u32; 3]> {
    let path = HSTRING::from(executable);
    unsafe {
        let size = GetFileVersionInfoSizeW(&path, None);
        if size == 0 {
            return None;
        }
        let mut block = vec![0u8; size as usize];
        GetFileVersionInfoW(&path, None, size, block.as_mut_ptr() as *mut c_void).ok()?;
        let mut info = std::ptr::null_mut();
        let mut length = 0u32;
        let found = VerQueryValueW(
            block.as_ptr() as *const c_void,
            w!("\\"),
            &mut info,
            &mut length,
        );
        if !found.as_bool() || info.is_null() || (length as usize) < size_of::<VS_FIXEDFILEINFO>() {
            return None;
        }
        let info = std::ptr::read_unaligned(info as *const VS_FIXEDFILEINFO);
        Some([
            info.dwFileVersionMS >> 16,
            info.dwFileVersionMS & 0xffff,
            info.dwFileVersionLS >> 16,
        ])
    }
}

/// An older Sigma File Manager left installed over the one that deployed this DLL doesn't know
/// the file dialog flag: it would open its main window and every dialog would wait for a pipe
/// that never comes.
fn ensure_not_older(executable: &Path) -> Result<(), String> {
    let (Some(installed), Some(deployed)) = (
        executable_version(executable),
        parse_version(env!("CARGO_PKG_VERSION")),
    ) else {
        return Ok(());
    };
    if installed < deployed {
        return Err(format!(
            "{} is version {}.{}.{}, older than this DLL ({})",
            executable.display(),
            installed[0],
            installed[1],
            installed[2],
            env!("CARGO_PKG_VERSION")
        ));
    }
    Ok(())
}

/// Starts `executable` with the file dialog flag, detached from the app. Refuses when the exe
/// is older than this DLL, when the app's token would make Sigma File Manager a crippled single
/// instance (low integrity, restricted, AppContainer), or when the app's job doesn't let it
/// break away.
pub fn start(executable: &Path) -> Result<(), String> {
    ensure_not_older(executable)?;
    let token = Token::of_this_process()?;
    match token.integrity_level() {
        Some(level) if level >= SECURITY_MANDATORY_MEDIUM_RID as u32 => {}
        Some(level) => return Err(format!("the app runs below medium integrity ({level:#x})")),
        None => return Err("could not read the app's integrity level".to_string()),
    }
    if token.is_restricted() {
        return Err("the app runs with a restricted token".to_string());
    }
    if token.is_app_container() {
        return Err("the app runs in an AppContainer".to_string());
    }

    let mut environment = std::ptr::null_mut();
    unsafe { CreateEnvironmentBlock(&mut environment, Some(token.0), false) }
        .map_err(|error| format!("could not build the user's environment: {error}"))?;
    let environment = EnvironmentBlock(environment);

    let working_directory = executable
        .parent()
        .ok_or_else(|| format!("{} has no folder", executable.display()))?;
    let mut command_line: Vec<u16> = format!("\"{}\" {LAUNCH_FLAG}", executable.display())
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let startup_info = STARTUPINFOW {
        cb: size_of::<STARTUPINFOW>() as u32,
        ..Default::default()
    };
    let mut process_info = PROCESS_INFORMATION::default();
    unsafe {
        CreateProcessW(
            &HSTRING::from(executable),
            Some(PWSTR(command_line.as_mut_ptr())),
            None,
            None,
            false,
            CREATE_UNICODE_ENVIRONMENT | CREATE_BREAKAWAY_FROM_JOB,
            Some(environment.0),
            &HSTRING::from(working_directory),
            &startup_info,
            &mut process_info,
        )
    }
    .map_err(|error| {
        format!(
            "could not start {} outside the app's job: {error}",
            executable.display()
        )
    })?;
    unsafe {
        let _ = CloseHandle(process_info.hThread);
        let _ = CloseHandle(process_info.hProcess);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_version_of_a_windows_exe() {
        let notepad = crate::host::system_directory()
            .expect("system directory")
            .join("notepad.exe");
        let version = executable_version(&notepad).expect("notepad has a version resource");
        assert!(version[2] >= 10240, "{version:?}");
        assert!(ensure_not_older(&notepad).is_ok());
    }

    #[test]
    fn launches_an_exe_without_a_version_resource() {
        let file = std::env::temp_dir().join("sfm-dialog-no-version-resource.exe");
        std::fs::write(&file, b"not an exe").expect("write the file");
        assert_eq!(executable_version(&file), None);
        assert!(ensure_not_older(&file).is_ok());
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn reads_release_and_prerelease_versions() {
        assert_eq!(parse_version("2.3.0"), Some([2, 3, 0]));
        assert_eq!(parse_version("2.4.0-beta.1"), Some([2, 4, 0]));
        assert_eq!(parse_version("2.4"), None);
    }
}
