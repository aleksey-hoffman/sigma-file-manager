// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::blocking_timeout::{with_blocking_timeout, BlockingTimeoutError};
use tokio::sync::Semaphore;
use windows::core::PCWSTR;
use windows::Win32::NetworkManagement::NetManagement::NetApiBufferFree;
use windows::Win32::Storage::FileSystem::{
    NetShareEnum, SHARE_INFO_1, SHARE_TYPE, STYPE_DISKTREE, STYPE_MASK, STYPE_SPECIAL,
};

fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && host.encode_utf16().count() <= 255
        && !host.eq_ignore_ascii_case("wsl.localhost")
        && host.split('.').all(|label| {
            !label.is_empty()
                && label
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
        })
}

fn visible_disk_share(kind: SHARE_TYPE, name: &str) -> bool {
    kind.0 & (STYPE_MASK.0 | STYPE_SPECIAL.0) == STYPE_DISKTREE.0
        && !name.is_empty()
        && !name.ends_with(['$', '.', ' '])
        && !name.contains(['/', '\\', ':'])
}

fn enumerate(host: &str) -> Result<Vec<String>, String> {
    let server: Vec<u16> = format!(r"\\{host}").encode_utf16().chain([0]).collect();
    let mut buffer = std::ptr::null_mut();
    let mut count = 0;
    let mut total = 0;
    let mut names = Vec::new();

    // Level 1 provides names and types without requesting paths or permissions.
    // MAX_PREFERRED_LENGTH asks Windows for the complete list in one buffer.
    unsafe {
        let status = NetShareEnum(
            PCWSTR(server.as_ptr()),
            1,
            &mut buffer,
            u32::MAX,
            &mut count,
            &mut total,
            None,
        );
        if !buffer.is_null() {
            if status == 0 {
                let shares =
                    std::slice::from_raw_parts(buffer.cast::<SHARE_INFO_1>(), count as usize);
                for share in shares {
                    if !share.shi1_netname.is_null() {
                        if let Ok(name) = share.shi1_netname.to_string() {
                            if visible_disk_share(share.shi1_type, &name) {
                                names.push(name);
                            }
                        }
                    }
                }
            }
            NetApiBufferFree(Some(buffer.cast()));
        }
        if status != 0 {
            return Err(std::io::Error::from_raw_os_error(status as i32).to_string());
        }
    }
    Ok(names)
}

pub async fn list(host: String) -> Result<Vec<String>, String> {
    if !valid_host(&host) {
        return Err("Invalid server name".into());
    }
    // A timeout cannot stop a blocking Windows call. Hold its slot until it returns.
    static SLOTS: Semaphore = Semaphore::const_new(4);
    let permit = SLOTS
        .try_acquire()
        .map_err(|_| "Too many pending server requests")?;
    with_blocking_timeout(10_000, move || {
        let _permit = permit;
        enumerate(&host)
    })
    .await
    .map_err(|error| match error {
        BlockingTimeoutError::JoinError(message) => message,
        BlockingTimeoutError::TimedOut(ms) => format!("Server did not respond within {ms} ms"),
    })?
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Storage::FileSystem::{STYPE_PRINTQ, STYPE_TEMPORARY};

    #[test]
    fn only_accepts_a_server_name() {
        for host in ["files-1.example.org", "192.168.1.1", "localhost"] {
            assert!(valid_host(host));
        }
        for host in [
            "",
            ".",
            "..",
            "?",
            "host\0other",
            "host@443",
            "WSL.localhost",
            "host/share",
            r"host\share",
        ] {
            assert!(!valid_host(host));
        }
    }

    #[test]
    fn keeps_only_visible_disk_shares_with_a_single_path_component() {
        assert!(visible_disk_share(STYPE_DISKTREE, "Team Files"));
        assert!(visible_disk_share(STYPE_TEMPORARY, "Temporary"));
        assert!(!visible_disk_share(STYPE_PRINTQ, "Printer"));
        assert!(!visible_disk_share(STYPE_SPECIAL, "System"));
        for name in [
            "C$",
            "hidden$",
            "",
            "..",
            "../other",
            r"sub\folder",
            "foo:bar",
        ] {
            assert!(!visible_disk_share(STYPE_DISKTREE, name));
        }
    }
}
