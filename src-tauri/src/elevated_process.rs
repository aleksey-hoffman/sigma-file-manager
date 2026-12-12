// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

#[cfg(windows)]
pub enum ElevatedRunError {
    Cancelled,
    Failed(String),
}

#[cfg(windows)]
pub fn is_elevation_cancelled(error: &windows::core::Error) -> bool {
    let code = error.code().0;
    code == 1223 || code == 0x8007_04C7u32 as i32
}

#[cfg(windows)]
pub fn run_elevated_and_wait(
    program: &std::ffi::OsStr,
    parameters: &str,
    show_window: bool,
) -> Result<u32, ElevatedRunError> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE};
    use windows::Win32::UI::Shell::{
        ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};

    fn wide(value: &OsStr) -> Vec<u16> {
        value.encode_wide().chain(std::iter::once(0)).collect()
    }

    let verb_wide = wide(OsStr::new("runas"));
    let file_wide = wide(program);
    let parameters_wide = wide(OsStr::new(parameters));

    unsafe {
        let mut shell_execute_info: SHELLEXECUTEINFOW = std::mem::zeroed();
        shell_execute_info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        shell_execute_info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
        shell_execute_info.lpVerb = PCWSTR(verb_wide.as_ptr());
        shell_execute_info.lpFile = PCWSTR(file_wide.as_ptr());
        shell_execute_info.lpParameters = PCWSTR(parameters_wide.as_ptr());
        shell_execute_info.nShow = if show_window {
            SW_SHOWNORMAL.0
        } else {
            SW_HIDE.0
        };

        if let Err(error) = ShellExecuteExW(&mut shell_execute_info) {
            return Err(if is_elevation_cancelled(&error) {
                ElevatedRunError::Cancelled
            } else {
                ElevatedRunError::Failed(error.message())
            });
        }

        if shell_execute_info.hProcess.is_invalid() {
            return Err(ElevatedRunError::Failed(
                "The elevated process did not start".to_string(),
            ));
        }

        let wait_result = WaitForSingleObject(shell_execute_info.hProcess, INFINITE);

        if wait_result != WAIT_OBJECT_0 {
            _ = CloseHandle(shell_execute_info.hProcess);
            return Err(ElevatedRunError::Failed(
                "Failed waiting for the elevated process".to_string(),
            ));
        }

        let mut exit_code = 1u32;
        let exit_code_result = GetExitCodeProcess(shell_execute_info.hProcess, &mut exit_code);
        _ = CloseHandle(shell_execute_info.hProcess);
        exit_code_result.map_err(|error| ElevatedRunError::Failed(error.message()))?;

        Ok(exit_code)
    }
}

#[cfg(any(test, target_os = "macos"))]
pub fn osascript_was_cancelled(stderr: &[u8], stdout: &[u8]) -> bool {
    let details = format!(
        "{}{}",
        String::from_utf8_lossy(stderr),
        String::from_utf8_lossy(stdout)
    );
    details.contains("(-128)")
}
