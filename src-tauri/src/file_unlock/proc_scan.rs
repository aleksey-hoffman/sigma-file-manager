// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::collections::BTreeSet;

pub fn map_line_path(line: &str) -> Option<&str> {
    let mut rest = line;

    for _ in 0..5 {
        rest = rest.trim_start();
        let field_end = rest.find(char::is_whitespace)?;
        rest = &rest[field_end..];
    }

    let path = rest.trim();
    path.starts_with('/').then_some(path)
}

pub fn mapped_paths(maps: &str) -> BTreeSet<&str> {
    maps.lines().filter_map(map_line_path).collect()
}

#[cfg(target_os = "linux")]
pub fn scan(targets: &[super::platform_unix::UnixTarget]) -> super::types::RawScan {
    use std::fs;
    use std::io::ErrorKind;
    use std::path::Path;

    use super::paths::unix_path_matches;
    use super::types::{LockKind, RawMatch, RawScan};

    fn record(
        targets: &[super::platform_unix::UnixTarget],
        matches: &mut Vec<RawMatch>,
        pid: u32,
        candidate: &str,
        kind: LockKind,
    ) {
        let matched = targets
            .iter()
            .any(|target| unix_path_matches(&target.path, target.is_directory, candidate));

        if matched {
            matches.push(RawMatch {
                pid,
                path: candidate
                    .strip_suffix(" (deleted)")
                    .unwrap_or(candidate)
                    .to_string(),
                kind,
            });
        }
    }

    fn link_target(path: &Path) -> Option<String> {
        fs::read_link(path)
            .ok()
            .map(|target| target.to_string_lossy().into_owned())
    }

    let mut matches = Vec::new();
    let mut is_complete = true;

    let Ok(process_entries) = fs::read_dir("/proc") else {
        return RawScan {
            matches,
            is_complete: false,
        };
    };

    for process_entry in process_entries.flatten() {
        let Some(pid) = process_entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse::<u32>().ok())
        else {
            continue;
        };
        let process_dir = process_entry.path();

        if let Some(cwd) = link_target(&process_dir.join("cwd")) {
            record(targets, &mut matches, pid, &cwd, LockKind::WorkingDirectory);
        }

        if let Some(executable) = link_target(&process_dir.join("exe")) {
            record(targets, &mut matches, pid, &executable, LockKind::Mapped);
        }

        match fs::read_dir(process_dir.join("fd")) {
            Ok(descriptors) => {
                for descriptor in descriptors.flatten() {
                    if let Some(target) = link_target(&descriptor.path()) {
                        if target.starts_with('/') {
                            record(targets, &mut matches, pid, &target, LockKind::Handle);
                        }
                    }
                }
            }
            Err(error) if error.kind() == ErrorKind::PermissionDenied => is_complete = false,
            Err(_) => {}
        }

        if let Ok(maps) = fs::read_to_string(process_dir.join("maps")) {
            for path in mapped_paths(&maps) {
                record(targets, &mut matches, pid, path, LockKind::Mapped);
            }
        }
    }

    RawScan {
        matches,
        is_complete,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_lines_give_file_paths_including_spaces() {
        let maps = "\
55d0c0a00000-55d0c0a28000 r--p 00000000 08:01 1835023                    /usr/bin/bash
7f2c4c000000-7f2c4c021000 rw-p 00000000 00:00 0
7ffd1b3f1000-7ffd1b412000 rw-p 00000000 00:00 0                          [stack]
7f2c4c3e1000-7f2c4c3e3000 r--s 00000000 08:01 42                         /home/ann/My Data/cache.db
7f2c4c3e3000-7f2c4c3e5000 r--p 00000000 08:01 43                         /tmp/old.so (deleted)
55d0c0a28000-55d0c0aff000 r-xp 00028000 08:01 1835023                    /usr/bin/bash
";

        let paths: Vec<&str> = mapped_paths(maps).into_iter().collect();

        assert_eq!(
            paths,
            vec![
                "/home/ann/My Data/cache.db",
                "/tmp/old.so (deleted)",
                "/usr/bin/bash",
            ]
        );
    }

    #[test]
    fn truncated_maps_lines_are_ignored() {
        assert_eq!(map_line_path("7f2c4c000000-7f2c4c021000 rw-p"), None);
        assert_eq!(map_line_path(""), None);
    }
}
