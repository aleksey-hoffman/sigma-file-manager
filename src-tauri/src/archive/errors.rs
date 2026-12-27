// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Codes that the interface replaces with a translated message.

pub const ARCHIVE_JOB_CANCELLED: &str = "__ARCHIVE_JOB_CANCELLED__";
pub const ARCHIVE_ERROR_DESTINATION_INSIDE_SELECTED_FOLDER: &str =
    "__ARCHIVE_DESTINATION_INSIDE_SELECTED_FOLDER__";
pub const ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS: &str = "__ARCHIVE_OUTPUT_ALREADY_EXISTS__";
pub const ARCHIVE_ERROR_WRONG_PASSWORD: &str = "__ARCHIVE_WRONG_PASSWORD__";
pub const ARCHIVE_ERROR_PASSWORD_REQUIRED: &str = "__ARCHIVE_PASSWORD_REQUIRED__";
pub const ARCHIVE_ERROR_CORRUPTED: &str = "__ARCHIVE_CORRUPTED__";
pub const ARCHIVE_ERROR_UNSAFE_PATH: &str = "__ARCHIVE_UNSAFE_PATH__";
pub const ARCHIVE_ERROR_UNSUPPORTED: &str = "__ARCHIVE_UNSUPPORTED__";
pub const ARCHIVE_ERROR_RAR_NEEDS_PROGRAM: &str = "__ARCHIVE_RAR_NEEDS_PROGRAM__";
pub const ARCHIVE_ERROR_MISSING_VOLUME: &str = "__ARCHIVE_MISSING_VOLUME__";
pub const ARCHIVE_ERROR_NOT_ENOUGH_SPACE: &str = "__ARCHIVE_NOT_ENOUGH_SPACE__";
pub const ARCHIVE_ERROR_ENTRY_NOT_FOUND: &str = "__ARCHIVE_ENTRY_NOT_FOUND__";

/// What went wrong while the archive itself was read. Damaged data gets the code, a failed drive
/// or a missing permission keeps the message of the system.
pub fn read_error(error: std::io::Error) -> String {
    use std::io::ErrorKind;

    match error.kind() {
        ErrorKind::PermissionDenied | ErrorKind::NotFound => {
            format!("Failed to read the archive: {error}")
        }
        _ if error.raw_os_error().is_some() => format!("Failed to read the archive: {error}"),
        _ => ARCHIVE_ERROR_CORRUPTED.to_string(),
    }
}

pub fn write_error(error: std::io::Error) -> String {
    if error.kind() == std::io::ErrorKind::StorageFull {
        ARCHIVE_ERROR_NOT_ENOUGH_SPACE.to_string()
    } else {
        format!("Failed to write data: {error}")
    }
}
