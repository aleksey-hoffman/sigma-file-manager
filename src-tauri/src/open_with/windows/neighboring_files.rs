// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Opens a picture so that a packaged viewer can go to the next one in the folder. Such an app
//! only gets to know the file it was started with, unless the caller also names the files next to
//! it. Desktop apps look into the folder themselves.

use crate::open_with::types::NeighborOrder;
use crate::utils::path_extension_lowercase;
use std::path::Path;
use std::sync::mpsc::channel;
use std::time::Duration;
use windows::core::{AgileReference, HSTRING, PCWSTR, PWSTR};
use windows::Foundation::{AsyncOperationCompletedHandler, IAsyncOperation};
use windows::Storage::Search::{FolderDepth, IndexerOption, QueryOptions, SortEntry};
use windows::Storage::{StorageFile, StorageFolder};
use windows::System::{Launcher, LauncherOptions};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::Common::{PERCEIVED, PERCEIVED_TYPE_IMAGE};
use windows::Win32::UI::Shell::{
    AssocGetPerceivedType, AssocQueryStringW, ShellExecuteExW, ASSOCF, ASSOCF_IS_PROTOCOL,
    ASSOCF_NONE, ASSOCSTR_APPID, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const PREPARATION_TIME_LIMIT: Duration = Duration::from_secs(2);
const LAUNCH_TIME_LIMIT: Duration = Duration::from_secs(10);
const PHOTOS_APP_ID_PREFIX: &str = "Microsoft.Windows.Photos_8wekyb3d8bbwe!";
const PHOTOS_PROTOCOL: &str = "ms-photos";

fn default_app_id(association: &str, flags: ASSOCF) -> Option<String> {
    let mut buffer = [0u16; 256];
    let mut length = buffer.len() as u32;

    unsafe {
        AssocQueryStringW(
            flags,
            ASSOCSTR_APPID,
            &HSTRING::from(association),
            PCWSTR::null(),
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
    }
    .is_ok()
    .then(|| String::from_utf16_lossy(&buffer[..(length as usize).saturating_sub(1)]))
}

fn is_picture(extension: &str) -> bool {
    let mut perceived_type = PERCEIVED::default();
    let mut flags = 0;

    unsafe {
        AssocGetPerceivedType(
            &HSTRING::from(extension),
            &mut perceived_type,
            &mut flags,
            None,
        )
    }
    .is_ok()
        && perceived_type == PERCEIVED_TYPE_IMAGE
}

fn is_photos_app(app_id: &str) -> bool {
    app_id
        .get(..PHOTOS_APP_ID_PREFIX.len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(PHOTOS_APP_ID_PREFIX))
}

fn photos_viewer_uri(file_path: &str) -> String {
    let mut uri = format!("{PHOTOS_PROTOCOL}:viewer?fileName=");

    for byte in file_path.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~:\\".contains(&byte) {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }

    uri
}

/// Recent versions of Photos ignore the files passed to them, but list the folder themselves when
/// they are started through their own protocol.
fn open_in_photos(file_path: &str) -> windows::core::Result<()> {
    let uri = HSTRING::from(photos_viewer_uri(file_path));
    let mut execute_info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(uri.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };

    unsafe {
        let needs_uninit = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = ShellExecuteExW(&mut execute_info);

        if needs_uninit {
            CoUninitialize();
        }

        result
    }
}

fn wait_for<T: windows::core::RuntimeType + 'static>(
    operation: &IAsyncOperation<T>,
    time_limit: Duration,
) -> Result<T, String> {
    let (sender, receiver) = channel();
    operation
        .SetCompleted(&AsyncOperationCompletedHandler::new(move |_, _| {
            let _ = sender.send(());
            Ok(())
        }))
        .map_err(|error| error.to_string())?;

    if receiver.recv_timeout(time_limit).is_err() {
        let _ = operation.Cancel();
        return Err("Windows did not answer in time".to_string());
    }

    operation.GetResults().map_err(|error| error.to_string())
}

fn neighboring_files_options(
    folder: &StorageFolder,
    order: &NeighborOrder,
) -> windows::core::Result<LauncherOptions> {
    let query_options = QueryOptions::new()?;
    query_options.SetFolderDepth(FolderDepth::Shallow)?;
    query_options.SetIndexerOption(IndexerOption::DoNotUseIndexer)?;
    query_options.SetApplicationSearchFilter(&HSTRING::from("kind:picture"))?;

    let sort_order = query_options.SortOrder()?;
    sort_order.Clear()?;
    sort_order.Append(&SortEntry {
        PropertyName: HSTRING::from(order.column.property_name()),
        AscendingOrder: order.is_ascending,
    })?;

    let launcher_options = LauncherOptions::new()?;
    launcher_options
        .SetNeighboringFilesQuery(&folder.CreateFileQueryWithOptions(&query_options)?)?;
    Ok(launcher_options)
}

/// `run_on_main_thread` is needed because Windows only launches files from a thread with a user
/// interface.
fn launch_with_neighboring_files(
    file_path: &str,
    order: &NeighborOrder,
    run_on_main_thread: impl FnOnce(Box<dyn FnOnce() + Send>) -> Result<(), String>,
) -> Result<(), String> {
    let folder_path = Path::new(file_path)
        .parent()
        .ok_or_else(|| "The file has no folder".to_string())?;
    let file = wait_for(
        &StorageFile::GetFileFromPathAsync(&HSTRING::from(file_path))
            .map_err(|error| error.to_string())?,
        PREPARATION_TIME_LIMIT,
    )?;
    let folder = wait_for(
        &StorageFolder::GetFolderFromPathAsync(&HSTRING::from(folder_path.as_os_str()))
            .map_err(|error| error.to_string())?,
        PREPARATION_TIME_LIMIT,
    )?;
    let file = AgileReference::new(&file).map_err(|error| error.to_string())?;
    let folder = AgileReference::new(&folder).map_err(|error| error.to_string())?;
    let order = *order;
    let (sender, receiver) = channel();

    run_on_main_thread(Box::new(move || {
        let launch = file.resolve().and_then(|file| {
            let options = neighboring_files_options(&folder.resolve()?, &order)?;
            Launcher::LaunchFileWithOptionsAsync(&file, &options)
        });
        let _ = sender.send(launch);
    }))?;

    let launch = receiver
        .recv_timeout(LAUNCH_TIME_LIMIT)
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;

    if wait_for(&launch, LAUNCH_TIME_LIMIT)? {
        Ok(())
    } else {
        Err("Windows refused to launch the file".to_string())
    }
}

/// Returns `false` if the picture was not opened and has to be opened the normal way.
pub fn open_picture_with_neighbors_impl(
    file_path: &str,
    order: &NeighborOrder,
    run_on_main_thread: impl FnOnce(Box<dyn FnOnce() + Send>) -> Result<(), String>,
) -> bool {
    let Some(extension) =
        path_extension_lowercase(Path::new(file_path)).map(|extension| format!(".{extension}"))
    else {
        return false;
    };
    let Some(app_id) =
        default_app_id(&extension, ASSOCF_NONE).filter(|app_id| app_id.contains('!'))
    else {
        return false;
    };
    let native_path = file_path.replace('/', "\\");

    if !is_picture(&extension)
        || native_path.starts_with("\\\\?\\")
        || !Path::new(&native_path).is_file()
    {
        return false;
    }

    let result = if is_photos_app(&app_id) {
        if !default_app_id(PHOTOS_PROTOCOL, ASSOCF_IS_PROTOCOL)
            .is_some_and(|protocol_app_id| is_photos_app(&protocol_app_id))
        {
            return false;
        }

        open_in_photos(&native_path).map_err(|error| error.to_string())
    } else {
        launch_with_neighboring_files(&native_path, order, run_on_main_thread)
    };

    if let Err(error) = &result {
        log::warn!("Opening the picture without its neighbors: {error}");
    }

    result.is_ok()
}

#[cfg(test)]
mod tests {
    use super::photos_viewer_uri;

    #[test]
    fn a_name_with_uri_characters_stays_one_parameter() {
        assert_eq!(
            photos_viewer_uri(r"C:\My photos\50% & #1+ü.jpg"),
            r"ms-photos:viewer?fileName=C:\My%20photos\50%25%20%26%20%231%2B%C3%BC.jpg"
        );
    }
}
