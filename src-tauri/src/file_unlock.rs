// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

mod commands;
mod elevation;
#[cfg(any(test, target_os = "macos"))]
mod lsof_scan;
mod paths;
#[cfg(unix)]
mod platform_unix;
#[cfg(windows)]
mod platform_windows;
#[cfg(any(test, target_os = "linux"))]
mod proc_scan;
mod processes;
mod types;

#[cfg(unix)]
use platform_unix as platform;
#[cfg(windows)]
use platform_windows as platform;

pub use commands::*;
pub use elevation::is_available as can_elevate;
#[cfg(windows)]
pub use elevation::run_helper_if_requested;

#[cfg(test)]
mod tests {
    use super::platform;
    use super::processes::build_scan_result;
    use super::types::LockKind;

    fn held_matches(scan: &super::types::RawScan, path_suffix: &str) -> Vec<LockKind> {
        scan.matches
            .iter()
            .filter(|found| {
                found.pid == std::process::id()
                    && crate::utils::normalize_path(&found.path).ends_with(path_suffix)
            })
            .map(|found| found.kind)
            .collect()
    }

    #[test]
    fn scan_finds_a_file_this_process_holds_open() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("held.txt");
        std::fs::write(&path, b"data").unwrap();
        let held = std::fs::File::open(&path).unwrap();

        let scan = platform::scan(&[path.to_string_lossy().into_owned()]);

        assert!(held_matches(&scan, "/held.txt").contains(&LockKind::Handle));
        drop(held);
    }

    #[test]
    fn scan_of_a_folder_finds_files_held_open_deep_inside_it() {
        let directory = tempfile::tempdir().unwrap();
        let nested = directory.path().join("a").join("b");
        std::fs::create_dir_all(&nested).unwrap();
        let path = nested.join("deep.txt");
        std::fs::write(&path, b"data").unwrap();
        let held = std::fs::File::open(&path).unwrap();

        let scan = platform::scan(&[directory.path().to_string_lossy().into_owned()]);

        assert!(held_matches(&scan, "/a/b/deep.txt").contains(&LockKind::Handle));
        drop(held);
    }

    #[test]
    fn this_app_is_reported_but_cannot_be_ended() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("own.txt");
        std::fs::write(&path, b"data").unwrap();
        let held = std::fs::File::open(&path).unwrap();

        let result = build_scan_result(platform::scan(&[path.to_string_lossy().into_owned()]));
        let own = result
            .processes
            .iter()
            .find(|process| process.pid == std::process::id())
            .expect("the test process holds the file");

        assert!(own.is_current_app);
        assert!(!own.can_end);
        assert!(!own.can_close_handles);
        drop(held);
    }
}
