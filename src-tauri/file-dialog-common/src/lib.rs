// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! What Sigma File Manager and its dialog DLL (loaded into other apps) say to each other over
//! the file dialog pipe. Each message is a 4-byte little-endian length and that many bytes of
//! UTF-8 JSON. Every struct takes defaults for missing fields, so an older or newer peer still
//! understands the message.

use std::io::{self, Read, Write};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub const FILE_OPEN_DIALOG_CLSID: &str = "{DC1C5A9C-E88A-4dde-A5A1-60F82A20AEF7}";
pub const FILE_SAVE_DIALOG_CLSID: &str = "{C0B4E2F3-BA21-4773-8DBA-335EC946EB8B}";
pub const DIALOG_CLSIDS: [&str; 2] = [FILE_OPEN_DIALOG_CLSID, FILE_SAVE_DIALOG_CLSID];

pub const FILE_DIALOG_DIR_NAME: &str = "file-dialog";
pub const DLL_FILE_NAME_PREFIX: &str = "sigma-file-manager-dialog-";
pub const DLL_FILE_EXTENSION: &str = ".dll";
pub const LAUNCH_TARGET_FILE_NAME: &str = "launch-target.txt";
pub const LOG_FILE_NAME: &str = "dialog.log";
pub const LAUNCH_FLAG: &str = "--sigma-file-dialog";
pub const E2E_PIPE_NAME_ENV: &str = "SFM_E2E_FILE_DIALOG_PIPE";

pub const MAX_MESSAGE_LENGTH: usize = 16 * 1024 * 1024;

const PIPE_NAME_PREFIX: &str = r"\\.\pipe\";

/// Debug builds only: lets tests point an isolated instance and the DLL at a private pipe.
pub fn e2e_pipe_name() -> Option<String> {
    if !cfg!(debug_assertions) {
        return None;
    }
    std::env::var(E2E_PIPE_NAME_ENV)
        .ok()
        .filter(|name| name.starts_with(PIPE_NAME_PREFIX))
}

/// One pipe per user and session, so a second user or a remote session gets its own.
pub fn pipe_name(session_id: u32, user_sid: &str) -> String {
    format!("{PIPE_NAME_PREFIX}com.sigma-file-manager.file-dialog-{session_id}-{user_sid}")
}

#[cfg(windows)]
pub use current_process::{current_pipe_name, current_user_sid};

#[cfg(windows)]
mod current_process {
    use std::ffi::c_void;
    use std::io;

    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    use windows::Win32::System::Threading::{
        GetCurrentProcess, GetCurrentProcessId, OpenProcessToken,
    };

    /// The pipe of this process's user and session (or the e2e override). The user comes from
    /// the process token, not from the environment, which the app that starts us may change.
    pub fn current_pipe_name() -> io::Result<String> {
        if let Some(name) = super::e2e_pipe_name() {
            return Ok(name);
        }
        let mut session_id = 0u32;
        unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session_id) }?;
        Ok(super::pipe_name(session_id, &current_user_sid()?))
    }

    /// The SID string (S-1-5-21-...) of the user this process runs as.
    pub fn current_user_sid() -> io::Result<String> {
        unsafe {
            let mut token = HANDLE::default();
            OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
            let mut length = 0u32;
            let _ = GetTokenInformation(token, TokenUser, None, 0, &mut length);
            let mut buffer = vec![0usize; (length as usize).div_ceil(size_of::<usize>())];
            let queried = GetTokenInformation(
                token,
                TokenUser,
                Some(buffer.as_mut_ptr() as *mut c_void),
                length,
                &mut length,
            );
            let _ = CloseHandle(token);
            queried?;
            let token_user = &*(buffer.as_ptr() as *const TOKEN_USER);
            let mut sid_text = PWSTR::null();
            ConvertSidToStringSidW(token_user.User.Sid, &mut sid_text)?;
            let sid = sid_text.to_string();
            LocalFree(Some(HLOCAL(sid_text.0 as *mut c_void)));
            sid.map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DialogMode {
    #[default]
    Open,
    Save,
    Folder,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FileTypeFilter {
    pub name: String,
    pub spec: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DialogControlKind {
    #[default]
    Text,
    ComboBox,
    RadioButtonList,
    CheckButton,
    EditBox,
    Separator,
    VisualGroup,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DialogControlItem {
    pub id: u32,
    pub label: String,
    pub enabled: bool,
    pub visible: bool,
}

impl Default for DialogControlItem {
    fn default() -> Self {
        Self {
            id: 0,
            label: String::new(),
            enabled: true,
            visible: true,
        }
    }
}

/// A custom control the app added to the dialog (`IFileDialogCustomize`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DialogControl {
    pub id: u32,
    pub kind: DialogControlKind,
    pub label: String,
    pub items: Vec<DialogControlItem>,
    pub selected_item: Option<u32>,
    pub checked: bool,
    pub text: String,
    pub enabled: bool,
    pub visible: bool,
    /// The visual group this control was added in.
    pub group_id: Option<u32>,
}

impl Default for DialogControl {
    fn default() -> Self {
        Self {
            id: 0,
            kind: DialogControlKind::default(),
            label: String::new(),
            items: Vec::new(),
            selected_item: None,
            checked: false,
            text: String::new(),
            enabled: true,
            visible: true,
            group_id: None,
        }
    }
}

/// What the user left in a custom control.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DialogControlValue {
    pub id: u32,
    pub selected_item: Option<u32>,
    pub checked: bool,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DialogRequest {
    pub mode: DialogMode,
    pub allow_multiple: bool,
    pub title: String,
    pub ok_label: String,
    pub file_name_label: String,
    pub folder: Option<String>,
    pub default_folder: Option<String>,
    pub file_name: String,
    pub filters: Vec<FileTypeFilter>,
    /// 1-based, as in `IFileDialog::SetFileTypeIndex`.
    pub filter_index: u32,
    /// Without the leading dot.
    pub default_extension: String,
    pub overwrite_prompt: bool,
    pub file_must_exist: bool,
    pub strict_file_types: bool,
    pub show_hidden: bool,
    pub app_executable: String,
    pub app_process_id: u32,
    /// The app's owner window (HWND), 0 when the dialog has none.
    pub owner_window: i64,
    /// The OK button label while a folder is selected, for apps that accept a folder from an
    /// Open dialog. Empty when the app takes files only.
    pub folder_label: String,
    pub controls: Vec<DialogControl>,
}

impl Default for DialogRequest {
    fn default() -> Self {
        Self {
            mode: DialogMode::default(),
            allow_multiple: false,
            title: String::new(),
            ok_label: String::new(),
            file_name_label: String::new(),
            folder: None,
            default_folder: None,
            file_name: String::new(),
            filters: Vec::new(),
            filter_index: 1,
            default_extension: String::new(),
            overwrite_prompt: false,
            file_must_exist: false,
            strict_file_types: false,
            show_hidden: false,
            app_executable: String::new(),
            app_process_id: 0,
            owner_window: 0,
            folder_label: String::new(),
            controls: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DialogOutcome {
    Picked,
    #[default]
    Cancelled,
    UseWindowsDialog,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DialogResponse {
    pub outcome: DialogOutcome,
    pub paths: Vec<String>,
    pub filter_index: u32,
    pub controls: Vec<DialogControlValue>,
}

impl Default for DialogResponse {
    fn default() -> Self {
        Self::cancelled(1)
    }
}

impl DialogResponse {
    pub fn cancelled(filter_index: u32) -> Self {
        Self {
            outcome: DialogOutcome::Cancelled,
            paths: Vec::new(),
            filter_index,
            controls: Vec::new(),
        }
    }
}

fn invalid_data(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub fn encode_message<T: Serialize>(message: &T) -> io::Result<Vec<u8>> {
    let body = serde_json::to_vec(message)?;
    if body.len() > MAX_MESSAGE_LENGTH {
        return Err(invalid_data(format!(
            "The file dialog message is too long ({} bytes)",
            body.len()
        )));
    }
    let mut bytes = Vec::with_capacity(4 + body.len());
    bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&body);
    Ok(bytes)
}

/// The body length a message header announces. Checked before anything is allocated for it.
pub fn message_length(length_bytes: [u8; 4]) -> io::Result<usize> {
    let length = u32::from_le_bytes(length_bytes) as usize;
    if length > MAX_MESSAGE_LENGTH {
        return Err(invalid_data(format!(
            "The file dialog message is too long ({length} bytes)"
        )));
    }
    Ok(length)
}

pub fn decode_message_body<T: DeserializeOwned>(body: &[u8]) -> io::Result<T> {
    serde_json::from_slice(body).map_err(io::Error::from)
}

pub fn read_message<T: DeserializeOwned>(reader: &mut impl Read) -> io::Result<T> {
    let mut length_bytes = [0u8; 4];
    reader.read_exact(&mut length_bytes)?;
    let mut body = vec![0u8; message_length(length_bytes)?];
    reader.read_exact(&mut body)?;
    decode_message_body(&body)
}

pub fn write_message<T: Serialize>(writer: &mut impl Write, message: &T) -> io::Result<()> {
    writer.write_all(&encode_message(message)?)?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_request() -> DialogRequest {
        DialogRequest {
            mode: DialogMode::Save,
            title: "Export drawing".to_string(),
            folder: Some(r"D:\Работа\exports".to_string()),
            file_name: "plan.svg".to_string(),
            filters: vec![FileTypeFilter {
                name: "Vector images".to_string(),
                spec: "*.svg;*.svgz".to_string(),
            }],
            filter_index: 1,
            default_extension: "svg".to_string(),
            owner_window: 0x0004_0a2e,
            controls: vec![DialogControl {
                id: 7,
                kind: DialogControlKind::CheckButton,
                label: "Embed fonts".to_string(),
                checked: true,
                group_id: Some(3),
                ..DialogControl::default()
            }],
            ..DialogRequest::default()
        }
    }

    #[test]
    fn message_survives_a_round_trip_through_a_stream() {
        let request = sample_request();
        let mut stream = Vec::new();
        write_message(&mut stream, &request).unwrap();
        write_message(&mut stream, &DialogResponse::cancelled(2)).unwrap();

        let mut reader = stream.as_slice();
        let decoded_request: DialogRequest = read_message(&mut reader).unwrap();
        let decoded_response: DialogResponse = read_message(&mut reader).unwrap();
        assert_eq!(decoded_request, request);
        assert_eq!(decoded_response, DialogResponse::cancelled(2));
        assert!(reader.is_empty());
    }

    #[test]
    fn oversized_length_is_rejected_before_reading_the_body() {
        let announced = (MAX_MESSAGE_LENGTH as u32 + 1).to_le_bytes();
        assert!(message_length(announced).is_err());
        assert_eq!(
            message_length((MAX_MESSAGE_LENGTH as u32).to_le_bytes()).unwrap(),
            MAX_MESSAGE_LENGTH
        );

        let mut stream = u32::MAX.to_le_bytes().to_vec();
        stream.extend_from_slice(b"{}");
        let decoded: io::Result<DialogResponse> = read_message(&mut stream.as_slice());
        assert_eq!(decoded.unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn truncated_message_is_an_error() {
        let encoded = encode_message(&sample_request()).unwrap();
        for cut in [2, 4, encoded.len() / 2, encoded.len() - 1] {
            let decoded: io::Result<DialogRequest> = read_message(&mut &encoded[..cut]);
            assert!(decoded.is_err(), "a message cut at {cut} bytes decoded");
        }
    }

    #[test]
    fn message_from_another_version_decodes() {
        let body = br#"{
            "outcome": "picked",
            "paths": ["C:\\notes.txt"],
            "controls": [{ "id": 4, "checked": true, "colour": "blue" }],
            "addedLater": { "nested": [1, 2] }
        }"#;
        let response: DialogResponse = decode_message_body(body).unwrap();
        assert_eq!(response.outcome, DialogOutcome::Picked);
        assert_eq!(response.paths, vec![r"C:\notes.txt".to_string()]);
        assert_eq!(response.filter_index, 1);
        assert_eq!(
            response.controls,
            vec![DialogControlValue {
                id: 4,
                selected_item: None,
                checked: true,
                text: String::new(),
            }]
        );

        let request: DialogRequest = decode_message_body(
            br#"{"mode":"folder","controls":[{"id":2,"kind":"comboBox","items":[{"id":1}]}]}"#,
        )
        .unwrap();
        assert_eq!(request.mode, DialogMode::Folder);
        assert_eq!(request.filter_index, 1);
        assert!(request.controls[0].enabled && request.controls[0].visible);
        assert!(request.controls[0].items[0].enabled && request.controls[0].items[0].visible);
        assert_eq!(request.controls[0].kind, DialogControlKind::ComboBox);
    }

    #[test]
    fn request_uses_the_field_names_of_the_picker() {
        let json = serde_json::to_value(sample_request()).unwrap();
        assert_eq!(json["mode"], "save");
        assert_eq!(json["defaultExtension"], "svg");
        assert_eq!(json["ownerWindow"], 0x0004_0a2e);
        assert_eq!(json["controls"][0]["kind"], "checkButton");
        assert_eq!(json["controls"][0]["groupId"], 3);
        let outcome = serde_json::to_value(DialogOutcome::UseWindowsDialog).unwrap();
        assert_eq!(outcome, "useWindowsDialog");
    }

    #[test]
    fn pipe_name_names_the_session_and_the_user() {
        assert_eq!(
            pipe_name(2, "S-1-5-21-1004336348-1177238915-682003330-1001"),
            r"\\.\pipe\com.sigma-file-manager.file-dialog-2-S-1-5-21-1004336348-1177238915-682003330-1001"
        );
    }

    #[cfg(windows)]
    #[test]
    fn current_pipe_name_uses_the_token_user() {
        if e2e_pipe_name().is_some() {
            return;
        }
        let name = current_pipe_name().unwrap();
        let user_sid = current_user_sid().unwrap();
        assert!(user_sid.starts_with("S-1-"));
        assert!(name.starts_with(r"\\.\pipe\com.sigma-file-manager.file-dialog-"));
        assert!(name.ends_with(&format!("-{user_sid}")));
    }
}
