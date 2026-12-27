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

/// A process that the user allowed to run as administrator.
#[cfg(windows)]
pub struct ElevatedProcess(std::os::windows::io::OwnedHandle);

#[cfg(windows)]
impl ElevatedProcess {
    fn handle(&self) -> windows::Win32::Foundation::HANDLE {
        use std::os::windows::io::AsRawHandle;
        windows::Win32::Foundation::HANDLE(self.0.as_raw_handle())
    }

    pub fn process_id(&self) -> u32 {
        unsafe { windows::Win32::System::Threading::GetProcessId(self.handle()) }
    }

    fn has_exited_after(&self, milliseconds: u32) -> bool {
        use windows::Win32::Foundation::WAIT_OBJECT_0;
        use windows::Win32::System::Threading::WaitForSingleObject;
        unsafe { WaitForSingleObject(self.handle(), milliseconds) == WAIT_OBJECT_0 }
    }

    pub fn has_exited(&self) -> bool {
        self.has_exited_after(0)
    }

    fn wait(&self) -> Result<u32, ElevatedRunError> {
        use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE};

        if !self.has_exited_after(INFINITE) {
            return Err(ElevatedRunError::Failed(
                "Failed waiting for the elevated process".to_string(),
            ));
        }

        let mut exit_code = 1u32;
        unsafe { GetExitCodeProcess(self.handle(), &mut exit_code) }
            .map_err(|error| ElevatedRunError::Failed(error.message()))?;
        Ok(exit_code)
    }
}

#[cfg(windows)]
pub fn run_elevated_and_wait(
    program: &std::ffi::OsStr,
    parameters: &str,
    show_window: bool,
) -> Result<u32, ElevatedRunError> {
    start_elevated(program, parameters, show_window)?.wait()
}

/// Returns once the user answered the prompt.
#[cfg(windows)]
pub fn start_elevated(
    program: &std::ffi::OsStr,
    parameters: &str,
    show_window: bool,
) -> Result<ElevatedProcess, ElevatedRunError> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::io::{FromRawHandle, OwnedHandle};
    use windows::core::PCWSTR;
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

        Ok(ElevatedProcess(OwnedHandle::from_raw_handle(
            shell_execute_info.hProcess.0,
        )))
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
