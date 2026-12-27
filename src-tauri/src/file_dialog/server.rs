// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The pipe the dialog DLL connects to from inside other apps. One connection is one dialog:
//! the request comes in, the answer goes out once the user picked. If the app goes away while
//! the picker is open (it crashed, it was closed), the pipe breaks and the picker closes.

use std::ffi::c_void;
use std::os::windows::io::AsRawHandle;
use std::time::Duration;

use sfm_file_dialog_common::{
    current_pipe_name, current_user_sid, decode_message_body, encode_message, message_length,
    DialogRequest, DialogResponse,
};
use tauri::AppHandle;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
use windows::core::HSTRING;
use windows::Win32::Foundation::{LocalFree, HANDLE, HLOCAL};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows::Win32::System::Pipes::GetNamedPipeClientProcessId;
use windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
/// The DLL closes the pipe once its app window is enabled again. Hiding the picker before that
/// would hand the activation to some other window, not to the app.
const CLIENT_CLOSE_TIMEOUT: Duration = Duration::from_millis(500);

/// Who may connect: this user, the system, and administrators if they are named.
pub struct PipeSecurity {
    descriptor: PSECURITY_DESCRIPTOR,
}

unsafe impl Send for PipeSecurity {}
unsafe impl Sync for PipeSecurity {}

impl PipeSecurity {
    fn for_current_user() -> Result<Self, String> {
        Self::for_current_user_and("")
    }

    /// Another user's name and password can be entered in the administrator prompt.
    pub fn for_current_user_and_administrators() -> Result<Self, String> {
        Self::for_current_user_and("(A;;GA;;;BA)")
    }

    fn for_current_user_and(other_entries: &str) -> Result<Self, String> {
        let user_sid = current_user_sid()
            .map_err(|error| format!("Failed to read the process user: {error}"))?;
        let sddl = HSTRING::from(format!("D:P(A;;GA;;;{user_sid})(A;;GA;;;SY){other_entries}"));
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                &sddl,
                SDDL_REVISION_1,
                &mut descriptor,
                None,
            )
        }
        .map_err(|error| format!("Failed to build the pipe security: {error}"))?;
        Ok(Self { descriptor })
    }

    fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: self.descriptor.0,
            bInheritHandle: false.into(),
        }
    }
}

impl Drop for PipeSecurity {
    fn drop(&mut self) {
        unsafe {
            let _ = LocalFree(HLOCAL(self.descriptor.0));
        }
    }
}

pub fn create_instance(
    name: &str,
    security: &PipeSecurity,
    first: bool,
) -> std::io::Result<NamedPipeServer> {
    let mut attributes = security.attributes();
    unsafe {
        ServerOptions::new()
            .first_pipe_instance(first)
            .reject_remote_clients(true)
            .create_with_security_attributes_raw(
                name,
                &mut attributes as *mut SECURITY_ATTRIBUTES as *mut c_void,
            )
    }
}

pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        if let Err(error) = serve(app).await {
            log::warn!("The file dialog pipe stopped: {error}");
        }
    });
}

async fn serve(app: AppHandle) -> Result<(), String> {
    let name = current_pipe_name()
        .map_err(|error| format!("Failed to name the file dialog pipe: {error}"))?;
    let security = PipeSecurity::for_current_user()?;
    let mut server = create_instance(&name, &security, true).map_err(|error| {
        format!("Another Sigma File Manager already answers file dialogs ({error})")
    })?;
    loop {
        server
            .connect()
            .await
            .map_err(|error| format!("Failed to accept a file dialog: {error}"))?;
        let next_server = create_instance(&name, &security, false)
            .map_err(|error| format!("Failed to reopen the file dialog pipe: {error}"))?;
        let connected = std::mem::replace(&mut server, next_server);
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            handle_client(app, connected).await;
        });
    }
}

fn client_process_id(pipe: &NamedPipeServer) -> u32 {
    let mut process_id = 0u32;
    unsafe {
        let _ = GetNamedPipeClientProcessId(HANDLE(pipe.as_raw_handle()), &mut process_id);
    }
    process_id
}

async fn read_request(pipe: &mut NamedPipeServer) -> std::io::Result<DialogRequest> {
    let mut length_bytes = [0u8; 4];
    pipe.read_exact(&mut length_bytes).await?;
    let mut body = vec![0u8; message_length(length_bytes)?];
    pipe.read_exact(&mut body).await?;
    decode_message_body(&body)
}

/// The DLL sends nothing after its request, so a read only ends when the pipe closes.
async fn wait_for_disconnect(pipe: &mut NamedPipeServer) {
    let mut byte = [0u8; 1];
    loop {
        match pipe.read(&mut byte).await {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
    }
}

async fn handle_client(app: AppHandle, mut pipe: NamedPipeServer) {
    let app_process_id = client_process_id(&pipe);
    let mut request = match tokio::time::timeout(REQUEST_TIMEOUT, read_request(&mut pipe)).await {
        Ok(Ok(request)) => request,
        Ok(Err(error)) => {
            log::warn!("Unreadable file dialog request: {error}");
            return;
        }
        Err(_) => {
            log::warn!("The file dialog request did not arrive in time");
            return;
        }
    };
    request.app_process_id = app_process_id;

    let (session_id, answer) = match super::open_session(&app, request) {
        Ok(opened) => opened,
        Err(error) => {
            log::warn!("Failed to open the file dialog: {error}");
            return;
        }
    };

    let response = tokio::select! {
        answer = answer => answer.unwrap_or_default(),
        () = wait_for_disconnect(&mut pipe) => {
            super::close_session(&app, session_id);
            return;
        }
    };

    if app_process_id != 0 {
        unsafe {
            let _ = AllowSetForegroundWindow(app_process_id);
        }
    }
    let written = match encode_message::<DialogResponse>(&response) {
        Ok(bytes) => pipe.write_all(&bytes).await.and(pipe.flush().await),
        Err(error) => Err(error),
    };
    if let Err(error) = written {
        log::warn!("Failed to answer the file dialog: {error}");
    } else {
        let _ = tokio::time::timeout(CLIENT_CLOSE_TIMEOUT, wait_for_disconnect(&mut pipe)).await;
    }
    super::close_session(&app, session_id);
}
