// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::{RemovalEvent, Volume};
use std::ffi::{c_void, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::sync::Weak;
use std::time::Duration;
use windows::core::PCWSTR;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    CM_Register_Notification, CM_Unregister_Notification, CM_NOTIFY_ACTION,
    CM_NOTIFY_ACTION_DEVICECUSTOMEVENT, CM_NOTIFY_ACTION_DEVICEQUERYREMOVE,
    CM_NOTIFY_ACTION_DEVICEQUERYREMOVEFAILED, CM_NOTIFY_ACTION_DEVICEREMOVECOMPLETE,
    CM_NOTIFY_ACTION_DEVICEREMOVEPENDING, CM_NOTIFY_EVENT_DATA, CM_NOTIFY_FILTER,
    CM_NOTIFY_FILTER_TYPE_DEVICEHANDLE, CR_SUCCESS, HCMNOTIFICATION,
};
use windows::Win32::Foundation::{CloseHandle, ERROR_SUCCESS};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, GetDriveTypeW, GetVolumePathNameW, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GUID_IO_VOLUME_DISMOUNT, GUID_IO_VOLUME_DISMOUNT_FAILED, GUID_IO_VOLUME_LOCK,
    GUID_IO_VOLUME_LOCK_FAILED, GUID_IO_VOLUME_UNLOCK,
};

const DRIVE_REMOVABLE: u32 = 2;
/// USB hard drives and SSDs report this type too.
const DRIVE_FIXED: u32 = 3;
const DRIVE_CDROM: u32 = 5;
/// Scans notice the removal only between two folder entries.
const SCAN_STOP_TIME: Duration = Duration::from_millis(100);

fn encode_wide(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// The root of the drive the folder is on, which can also be a folder another drive is mounted in.
pub fn removable_volume_root(folder: &Path) -> Option<PathBuf> {
    let folder = PathBuf::from(folder.to_string_lossy().replace('/', "\\"));
    let folder = encode_wide(&folder);
    let mut root = vec![0u16; folder.len() + 2];

    let drive_type = unsafe {
        GetVolumePathNameW(PCWSTR(folder.as_ptr()), &mut root).ok()?;
        GetDriveTypeW(PCWSTR(root.as_ptr()))
    };

    if ![DRIVE_REMOVABLE, DRIVE_FIXED, DRIVE_CDROM].contains(&drive_type) {
        return None;
    }

    let length = root.iter().position(|character| *character == 0)?;
    let root = PathBuf::from(OsString::from_wide(&root[..length]));
    let normalized_root = crate::utils::normalize_path(&root.to_string_lossy()).to_lowercase();

    (normalized_root != crate::dir_reader::windows_system_drive_root()).then_some(root)
}

struct CallbackContext {
    volume: Weak<Volume>,
}

pub struct Registration {
    notification: isize,
    context: *mut CallbackContext,
}

// The context is only read, and is freed after the last callback has returned.
unsafe impl Send for Registration {}

impl Registration {
    pub fn new(volume_root: &Path, volume: Weak<Volume>) -> Result<Self, String> {
        let path = encode_wide(volume_root);

        unsafe {
            let root_folder = CreateFileW(
                PCWSTR(path.as_ptr()),
                FILE_READ_ATTRIBUTES.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS,
                None,
            )
            .map_err(|error| error.to_string())?;

            let mut filter = CM_NOTIFY_FILTER {
                cbSize: std::mem::size_of::<CM_NOTIFY_FILTER>() as u32,
                FilterType: CM_NOTIFY_FILTER_TYPE_DEVICEHANDLE,
                ..Default::default()
            };
            filter.u.DeviceHandle.hTarget = root_folder;

            let context = Box::into_raw(Box::new(CallbackContext { volume }));
            let mut notification = HCMNOTIFICATION::default();
            let result = CM_Register_Notification(
                &filter,
                Some(context as *const c_void),
                Some(handle_notification),
                &mut notification,
            );
            // The registration stays valid without the handle, and an open handle would itself
            // block the removal.
            let _ = CloseHandle(root_folder);

            if result != CR_SUCCESS {
                drop(Box::from_raw(context));
                return Err(format!("Configuration manager error {}", result.0));
            }

            Ok(Self {
                notification: notification.0 as isize,
                context,
            })
        }
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        let notification = self.notification;
        let context = self.context as usize;

        // This waits for running callbacks, so it would never return inside of one.
        std::thread::spawn(move || unsafe {
            if CM_Unregister_Notification(HCMNOTIFICATION(notification as _)) == CR_SUCCESS {
                drop(Box::from_raw(context as *mut CallbackContext));
            }
        });
    }
}

unsafe fn removal_event(
    action: CM_NOTIFY_ACTION,
    event_data: *const CM_NOTIFY_EVENT_DATA,
) -> Option<RemovalEvent> {
    match action {
        CM_NOTIFY_ACTION_DEVICEQUERYREMOVE | CM_NOTIFY_ACTION_DEVICEREMOVEPENDING => {
            Some(RemovalEvent::Requested)
        }
        CM_NOTIFY_ACTION_DEVICEQUERYREMOVEFAILED => Some(RemovalEvent::Failed),
        CM_NOTIFY_ACTION_DEVICEREMOVECOMPLETE => Some(RemovalEvent::Removed),
        // Ejecting a card or a disc, or formatting, locks the volume without removing the device.
        CM_NOTIFY_ACTION_DEVICECUSTOMEVENT if !event_data.is_null() => {
            let event_id =
                std::ptr::addr_of!((*event_data).u.DeviceHandle.EventGuid).read_unaligned();

            if event_id == GUID_IO_VOLUME_LOCK || event_id == GUID_IO_VOLUME_DISMOUNT {
                Some(RemovalEvent::Requested)
            } else if event_id == GUID_IO_VOLUME_LOCK_FAILED
                || event_id == GUID_IO_VOLUME_DISMOUNT_FAILED
                || event_id == GUID_IO_VOLUME_UNLOCK
            {
                Some(RemovalEvent::Failed)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Windows waits for this to return before it checks whether something is still open.
unsafe extern "system" fn handle_notification(
    _notification: HCMNOTIFICATION,
    context: *const c_void,
    action: CM_NOTIFY_ACTION,
    event_data: *const CM_NOTIFY_EVENT_DATA,
    _event_data_size: u32,
) -> u32 {
    let _ = std::panic::catch_unwind(|| {
        let context = &*(context as *const CallbackContext);

        if let (Some(volume), Some(event)) =
            (context.volume.upgrade(), removal_event(action, event_data))
        {
            log::info!("Drive {}: {event:?}", volume.root);
            volume.handle_event(event);

            if event == RemovalEvent::Requested {
                std::thread::sleep(SCAN_STOP_TIME);
            }
        }
    });

    ERROR_SUCCESS.0
}
