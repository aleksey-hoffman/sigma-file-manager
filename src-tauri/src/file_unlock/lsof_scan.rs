// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::types::LockKind;

#[derive(Debug, PartialEq, Eq)]
pub struct LsofEntry {
    pub pid: u32,
    pub kind: LockKind,
    pub path: String,
}

fn kind_for_descriptor(descriptor: &str) -> LockKind {
    if !descriptor.is_empty() && descriptor.chars().all(|character| character.is_ascii_digit()) {
        return LockKind::Handle;
    }

    match descriptor {
        "cwd" => LockKind::WorkingDirectory,
        "txt" | "mem" => LockKind::Mapped,
        _ => LockKind::InUse,
    }
}

pub fn parse_lsof_fields(output: &str) -> Vec<LsofEntry> {
    let mut entries = Vec::new();
    let mut pid: Option<u32> = None;
    let mut descriptor = String::new();

    for line in output.lines() {
        let Some(field) = line.chars().next() else {
            continue;
        };
        let value = &line[field.len_utf8()..];

        match field {
            'p' => {
                pid = value.parse().ok();
                descriptor.clear();
            }
            'f' => {
                descriptor = value.to_string();
            }
            'n' => {
                let Some(pid) = pid else {
                    continue;
                };

                if value.starts_with('/') {
                    entries.push(LsofEntry {
                        pid,
                        kind: kind_for_descriptor(&descriptor),
                        path: value.to_string(),
                    });
                }
            }
            _ => {}
        }
    }

    entries
}

#[cfg(target_os = "macos")]
pub fn scan(targets: &[super::platform_unix::UnixTarget]) -> super::types::RawScan {
    use std::process::Command;
    use std::time::Duration;

    use super::paths::unix_path_matches;
    use super::types::{RawMatch, RawScan};

    let mut command = Command::new("/usr/sbin/lsof");
    command.args(["-n", "-P", "-w", "-F", "pfn"]);

    let output = match crate::process_runner::run_command_captured(
        command,
        None,
        Duration::from_secs(30),
    ) {
        Ok(output) => output,
        Err(error) => {
            log::warn!("[file-unlock] lsof failed: {}", error.describe("lsof"));
            return RawScan::default();
        }
    };

    let matches = parse_lsof_fields(&output.stdout)
        .into_iter()
        .filter(|entry| {
            targets
                .iter()
                .any(|target| unix_path_matches(&target.path, target.is_directory, &entry.path))
        })
        .map(|entry| RawMatch {
            pid: entry.pid,
            path: entry.path,
            kind: entry.kind,
        })
        .collect();

    RawScan {
        matches,
        is_complete: super::platform_unix::is_elevated(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lsof_fields_are_grouped_by_process_and_descriptor() {
        let output = "\
p412
fcwd
n/Users/ann/Projects
ftxt
n/Applications/Preview.app/Contents/MacOS/Preview
f12
n/Users/ann/Projects/report.pdf
f13
n->0x1234
p77
frtd
n/
f4
n/Users/ann/My File.txt
";

        assert_eq!(
            parse_lsof_fields(output),
            vec![
                LsofEntry {
                    pid: 412,
                    kind: LockKind::WorkingDirectory,
                    path: "/Users/ann/Projects".to_string(),
                },
                LsofEntry {
                    pid: 412,
                    kind: LockKind::Mapped,
                    path: "/Applications/Preview.app/Contents/MacOS/Preview".to_string(),
                },
                LsofEntry {
                    pid: 412,
                    kind: LockKind::Handle,
                    path: "/Users/ann/Projects/report.pdf".to_string(),
                },
                LsofEntry {
                    pid: 77,
                    kind: LockKind::InUse,
                    path: "/".to_string(),
                },
                LsofEntry {
                    pid: 77,
                    kind: LockKind::Handle,
                    path: "/Users/ann/My File.txt".to_string(),
                },
            ]
        );
    }

    #[test]
    fn lsof_names_without_a_process_are_ignored() {
        assert!(parse_lsof_fields("f3\nn/tmp/a\n").is_empty());
    }
}
