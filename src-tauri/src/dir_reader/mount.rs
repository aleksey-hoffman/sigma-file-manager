// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

#[cfg(unix)]
use crate::process_runner::{run_command_captured, CapturedOutput, ProcessRunError};
#[cfg(unix)]
use std::process::Command;
#[cfg(unix)]
use std::time::Duration;

#[cfg(target_os = "linux")]
const DEVICE_MOUNT_TIMEOUT: Duration = Duration::from_secs(120);
#[cfg(unix)]
const UNMOUNT_TIMEOUT: Duration = Duration::from_secs(60);

#[cfg(unix)]
fn run_program(
    program: &str,
    args: &[&str],
    timeout: Duration,
) -> Result<CapturedOutput, ProcessRunError> {
    let mut command = Command::new(program);
    command.args(args);
    run_command_captured(command, None, timeout)
}

#[cfg(unix)]
fn run_tool(program: &str, args: &[&str], timeout: Duration) -> Result<CapturedOutput, String> {
    run_program(program, args, timeout).map_err(|run_error| run_error.describe(program))
}

#[cfg(target_os = "linux")]
fn clean_dbus_error(error_text: &str) -> String {
    let trimmed = error_text.trim();

    trimmed
        .find("GDBus.Error:")
        .and_then(|error_start| {
            trimmed[error_start..]
                .split_once(": ")
                .map(|(_, message)| message.trim().to_string())
        })
        .filter(|message| !message.is_empty())
        .unwrap_or_else(|| trimmed.to_string())
}

#[cfg(target_os = "linux")]
fn parse_udisks_mount_point(stdout: &str) -> Option<String> {
    stdout
        .lines()
        .find_map(|line| {
            line.trim()
                .split_once(" at ")
                .map(|(_, mount_point)| mount_point)
        })
        .map(|mount_point| mount_point.trim().trim_end_matches('.').to_string())
        .filter(|mount_point| mount_point.starts_with('/'))
}

#[cfg(target_os = "linux")]
pub(crate) fn unescape_mount_field(field: &str) -> String {
    let bytes = field.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        let octal_digits = bytes.get(index + 1..index + 4);
        let octal_value = octal_digits
            .filter(|digits| {
                bytes[index] == b'\\' && digits.iter().all(|digit| (b'0'..=b'7').contains(digit))
            })
            .and_then(|digits| u8::from_str_radix(std::str::from_utf8(digits).ok()?, 8).ok());

        match octal_value {
            Some(value) => {
                decoded.push(value);
                index += 4;
            }
            None => {
                decoded.push(bytes[index]);
                index += 1;
            }
        }
    }

    String::from_utf8_lossy(&decoded).to_string()
}

#[cfg(target_os = "linux")]
fn find_mount_point_for_device(device_path: &str) -> Option<String> {
    let canonical_device = std::fs::canonicalize(device_path).ok()?;
    let mounts = std::fs::read_to_string("/proc/mounts").ok()?;

    mounts.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        let source = fields.next()?;
        let mount_point = fields.next()?;
        let canonical_source = std::fs::canonicalize(unescape_mount_field(source)).ok()?;

        (canonical_source == canonical_device).then(|| unescape_mount_field(mount_point))
    })
}

#[cfg(target_os = "linux")]
fn linux_mount_device(device_path: &str) -> Result<String, String> {
    let missing_mount_point =
        || format!("{} was mounted, but its folder was not found", device_path);

    match run_program(
        "udisksctl",
        &["mount", "-b", device_path],
        DEVICE_MOUNT_TIMEOUT,
    ) {
        Ok(output) if output.is_success() => {
            return parse_udisks_mount_point(&output.stdout)
                .or_else(|| find_mount_point_for_device(device_path))
                .ok_or_else(missing_mount_point);
        }
        Ok(output) => {
            if let Some(mount_point) = find_mount_point_for_device(device_path) {
                return Ok(mount_point);
            }

            return Err(clean_dbus_error(&output.error_text()));
        }
        Err(run_error) if !run_error.is_missing_program() => {
            return Err(run_error.describe("udisksctl"))
        }
        Err(_) => {}
    }

    match run_program("gio", &["mount", "-d", device_path], DEVICE_MOUNT_TIMEOUT) {
        Ok(output) if output.is_success() => {
            find_mount_point_for_device(device_path).ok_or_else(missing_mount_point)
        }
        Ok(output) => Err(clean_dbus_error(&output.error_text())),
        Err(_) => Err(
            "Mounting devices needs udisks2. Install the udisks2 package, then try again"
                .to_string(),
        ),
    }
}

#[cfg(any(target_os = "macos", test))]
fn parse_diskutil_mount_point(info: &str) -> Option<String> {
    info.lines()
        .find_map(|line| line.trim().strip_prefix("Mount Point:"))
        .map(|mount_point| mount_point.trim().to_string())
        .filter(|mount_point| mount_point.starts_with('/'))
}

pub fn mount_drive(device_path: String) -> Result<String, String> {
    #[cfg(target_os = "linux")]
    {
        if !device_path.starts_with("/dev/") {
            return Err(format!("{} is not a device", device_path));
        }

        linux_mount_device(&device_path)
    }

    #[cfg(target_os = "macos")]
    {
        let output = run_tool("diskutil", &["mount", &device_path], UNMOUNT_TIMEOUT)?;

        if !output.is_success() {
            return Err(output.error_text());
        }

        let info = run_tool("diskutil", &["info", &device_path], UNMOUNT_TIMEOUT)?;

        Ok(parse_diskutil_mount_point(&info.stdout).unwrap_or_default())
    }

    #[cfg(windows)]
    {
        let _ = device_path;
        Err("Windows mounts devices automatically".to_string())
    }
}

pub fn disconnect_drive(
    device_path: String,
    mount_point: String,
    drive_type: String,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        let _ = device_path;

        if drive_type != "Network" {
            return Err("Disconnect is not supported for this drive on Windows".to_string());
        }

        let drive_letter = parse_windows_drive_letter(&mount_point)
            .ok_or_else(|| format!("Invalid network drive mount point: {}", mount_point.trim()))?;

        super::network_shares::disconnect_network_drive(&drive_letter)
    }

    #[cfg(unix)]
    {
        let _ = drive_type;
        unmount_drive(&device_path, &mount_point)?;
        super::network_shares::remove_managed_mount_dir(&mount_point);
        Ok(())
    }
}

#[cfg(windows)]
fn parse_windows_drive_letter(mount_point: &str) -> Option<String> {
    let trimmed = mount_point.trim().trim_end_matches(['\\', '/']);

    if trimmed.len() < 2 {
        return None;
    }

    let mut characters = trimmed.chars();
    let drive_letter = characters.next()?;
    let colon = characters.next()?;

    if colon != ':' || !drive_letter.is_ascii_alphabetic() {
        return None;
    }

    Some(format!("{}:", drive_letter.to_ascii_uppercase()))
}

#[cfg(target_os = "macos")]
fn unmount_drive(device_path: &str, mount_point: &str) -> Result<(), String> {
    let target = if mount_point.is_empty() {
        device_path
    } else {
        mount_point
    };
    let output = run_tool("diskutil", &["unmount", target], UNMOUNT_TIMEOUT)?;

    if output.is_success() {
        Ok(())
    } else {
        Err(output.error_text())
    }
}

#[cfg(target_os = "linux")]
fn unmount_drive(device_path: &str, mount_point: &str) -> Result<(), String> {
    if super::drives_platform::is_linux_gvfs_path(mount_point) {
        let output = run_tool("gio", &["mount", "-u", mount_point], UNMOUNT_TIMEOUT)?;

        return if output.is_success() {
            Ok(())
        } else {
            Err(output.error_text())
        };
    }

    let mut first_error: Option<String> = None;

    if device_path.starts_with("/dev/") {
        match run_tool(
            "udisksctl",
            &["unmount", "-b", device_path],
            UNMOUNT_TIMEOUT,
        ) {
            Ok(output) if output.is_success() => return Ok(()),
            Ok(output) => first_error = Some(clean_dbus_error(&output.error_text())),
            Err(run_error) => first_error = Some(run_error),
        }
    }

    if !mount_point.is_empty() {
        for (program, args) in [
            ("fusermount3", vec!["-u", mount_point]),
            ("fusermount", vec!["-u", mount_point]),
            ("umount", vec![mount_point]),
        ] {
            match run_tool(program, &args, UNMOUNT_TIMEOUT) {
                Ok(output) if output.is_success() => return Ok(()),
                Ok(output) if program == "umount" => {
                    first_error.get_or_insert_with(|| output.error_text());
                }
                _ => {}
            }
        }
    }

    Err(first_error.unwrap_or_else(|| format!("Could not unmount {}", mount_point)))
}

#[cfg(test)]
mod tests {
    #[cfg(windows)]
    #[test]
    fn parse_windows_drive_letter_accepts_common_mount_points() {
        use super::parse_windows_drive_letter;

        assert_eq!(parse_windows_drive_letter("Z:\\"), Some("Z:".to_string()));
        assert_eq!(parse_windows_drive_letter("z:/"), Some("Z:".to_string()));
        assert_eq!(parse_windows_drive_letter("Apps"), None);
    }

    #[test]
    fn diskutil_info_gives_the_mount_point() {
        use super::parse_diskutil_mount_point;

        let info = "   Device Identifier:         disk4s1\n   Mount Point:               /Volumes/My Stick\n   Mounted:                   Yes\n";
        assert_eq!(
            parse_diskutil_mount_point(info),
            Some("/Volumes/My Stick".to_string())
        );
        assert_eq!(
            parse_diskutil_mount_point(
                "   Mount Point:               Not applicable (no file system)\n"
            ),
            None
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn udisks_mount_output_gives_the_mount_point() {
        use super::parse_udisks_mount_point;

        assert_eq!(
            parse_udisks_mount_point("Mounted /dev/sdb1 at /media/alex/My Stick\n"),
            Some("/media/alex/My Stick".to_string())
        );
        assert_eq!(
            parse_udisks_mount_point("Mounted /dev/sdb1 at /media/alex/USB.\n"),
            Some("/media/alex/USB".to_string())
        );
        assert_eq!(parse_udisks_mount_point(""), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn dbus_error_prefix_is_removed() {
        use super::clean_dbus_error;

        assert_eq!(
            clean_dbus_error(
                "Error mounting /dev/sda: GDBus.Error:org.freedesktop.UDisks2.Error.NotAuthorizedCanObtain: Not authorized to perform operation\n"
            ),
            "Not authorized to perform operation"
        );
        assert_eq!(clean_dbus_error("plain failure"), "plain failure");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn mount_table_escapes_are_decoded() {
        use super::unescape_mount_field;

        assert_eq!(
            unescape_mount_field("/media/alex/My\\040Stick"),
            "/media/alex/My Stick"
        );
        assert_eq!(
            unescape_mount_field("/media/tab\\011name"),
            "/media/tab\tname"
        );
        assert_eq!(unescape_mount_field("C:\\folder"), "C:\\folder");
    }
}
