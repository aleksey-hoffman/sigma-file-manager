// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Reads a RAR with 7-Zip or UnRAR when one is installed. The program only sends the content of
//! the files through a pipe, one after another. It creates nothing on the disk, so names and links
//! in the archive can't lead it anywhere, and all the checks stay in this application.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use super::{copy_to_output, skip_bytes, EntryOutput};
use crate::archive::errors::{
    read_error, ARCHIVE_ERROR_CORRUPTED, ARCHIVE_ERROR_PASSWORD_REQUIRED,
    ARCHIVE_ERROR_RAR_NEEDS_PROGRAM, ARCHIVE_ERROR_WRONG_PASSWORD,
};
use crate::archive::format::ArchiveFormat;
use crate::archive::listing::{ArchiveEntry, ArchiveListing};
use crate::archive::times::{local_time_ms, LocalTime};

const MAX_LIST_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProgramKind {
    SevenZip,
    UnRar,
}

struct Program {
    kind: ProgramKind,
    path: PathBuf,
}

#[cfg(windows)]
fn program_candidates() -> Vec<Program> {
    ["ProgramFiles", "ProgramW6432", "ProgramFiles(x86)"]
        .iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .flat_map(|folder| {
            [
                Program {
                    kind: ProgramKind::UnRar,
                    path: folder.join("WinRAR").join("UnRAR.exe"),
                },
                Program {
                    kind: ProgramKind::SevenZip,
                    path: folder.join("7-Zip").join("7z.exe"),
                },
            ]
        })
        .collect()
}

#[cfg(unix)]
fn program_candidates() -> Vec<Program> {
    // An application that starts from the Dock doesn't get the folders of Homebrew in its PATH.
    let folders: Vec<PathBuf> = std::env::var_os("PATH")
        .iter()
        .flat_map(std::env::split_paths)
        .filter(|folder| folder.is_absolute())
        .chain(["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"].map(PathBuf::from))
        .collect();

    [
        ("unrar", ProgramKind::UnRar),
        ("7zz", ProgramKind::SevenZip),
        ("7z", ProgramKind::SevenZip),
    ]
    .iter()
    .flat_map(|(name, kind)| {
        folders.iter().map(move |folder| Program {
            kind: *kind,
            path: folder.join(name),
        })
    })
    .collect()
}

fn new_command(program: &Path) -> Command {
    let mut command = Command::new(program);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    // Without its own session the program would ask for the password in the terminal that this
    // application was started from.
    #[cfg(unix)]
    unsafe {
        use std::os::unix::process::CommandExt;
        // UnRAR writes names in the encoding of the locale, whatever its options say.
        command.env(
            "LC_ALL",
            if cfg!(target_os = "macos") {
                "en_US.UTF-8"
            } else {
                "C.UTF-8"
            },
        );
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }

    command
}

/// The free `unrar` and some builds of 7-Zip have the same names and can't read these archives.
fn can_read_rar(program: &Program) -> bool {
    let mut command = new_command(&program.path);
    if program.kind == ProgramKind::SevenZip {
        command.arg("i");
    }
    let Ok(output) = command.stdin(Stdio::null()).stderr(Stdio::null()).output() else {
        return false;
    };
    let text = String::from_utf8_lossy(&output.stdout);

    match program.kind {
        ProgramKind::SevenZip => text.lines().any(|line| {
            let mut words = line.split_whitespace().rev();
            words.next() == Some("Rar5") && words.next() == Some("40305")
        }),
        ProgramKind::UnRar => text.contains("Alexander Roshal"),
    }
}

fn find_program() -> Result<Program, String> {
    program_candidates()
        .into_iter()
        .find(|program| program.path.is_file() && can_read_rar(program))
        .ok_or_else(|| ARCHIVE_ERROR_RAR_NEEDS_PROGRAM.to_string())
}

/// Stops the program when the reading ends early.
struct RunningProgram {
    child: Child,
}

impl Drop for RunningProgram {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl RunningProgram {
    /// The password goes through the standard input, because every program on the computer can see
    /// the command line.
    fn start(
        program: &Program,
        arguments: &[&str],
        archive: &Path,
        only_file: Option<&str>,
        password: Option<&[u8]>,
    ) -> Result<(Self, impl Read), String> {
        // A name that starts with a dash or @ would be read as an option.
        let archive = std::path::absolute(archive).map_err(read_error)?;
        let mut child = new_command(&program.path)
            .args(arguments)
            .arg("--")
            .arg(archive)
            .args(only_file)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| format!("Failed to run {}: {error}", program.path.display()))?;

        if let (Some(mut stdin), Some(password)) = (child.stdin.take(), password) {
            let _ = stdin.write_all(password);
            let _ = stdin.write_all(b"\n");
        }
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Failed to read the output of the program".to_string())?;

        Ok((Self { child }, stdout))
    }

    fn is_finished_well(&mut self) -> bool {
        self.child.wait().is_ok_and(|status| status.success())
    }
}

fn failure(password: Option<&[u8]>) -> String {
    if password.is_some() {
        ARCHIVE_ERROR_WRONG_PASSWORD.to_string()
    } else {
        ARCHIVE_ERROR_CORRUPTED.to_string()
    }
}

/// `2024-03-22 12:34:56`, with an optional fraction.
fn parse_time(text: &str) -> Option<u64> {
    let numbers: Vec<u32> = text
        .split(|character: char| !character.is_ascii_digit())
        .take(6)
        .map(|number| number.parse().ok())
        .collect::<Option<_>>()?;
    let [year, month, day, hour, minute, second] = numbers[..] else {
        return None;
    };

    local_time_ms(LocalTime {
        year: year as i32,
        month,
        day,
        hour,
        minute,
        second,
    })
}

fn parse_unix_mode(attributes: &str) -> Option<u32> {
    let permissions = attributes.split_whitespace().last()?.as_bytes();
    if permissions.len() != 10 || !matches!(permissions[0], b'-' | b'd' | b'l') {
        return None;
    }
    Some(
        permissions[1..]
            .iter()
            .fold(0, |mode, letter| (mode << 1) | u32::from(*letter != b'-')),
    )
}

fn parse_unrar_list(text: &str) -> Vec<ArchiveEntry> {
    let mut entries: Vec<ArchiveEntry> = Vec::new();

    for line in text.lines() {
        let Some((key, value)) = line.trim_start().split_once(": ") else {
            continue;
        };
        if key == "Name" {
            entries.push(ArchiveEntry {
                name: value.to_string(),
                size: Some(0),
                is_encrypted: true,
                ..Default::default()
            });
            continue;
        }
        let Some(entry) = entries.last_mut() else {
            continue;
        };
        match key {
            "Type" => {
                entry.is_dir = value == "Directory";
                entry.is_link = !entry.is_dir && value != "File";
            }
            "Target" => entry.link_target = Some(value.as_bytes().to_vec()),
            "Size" => entry.size = value.trim().parse().ok(),
            "mtime" => entry.modified_ms = parse_time(value),
            "Attributes" => entry.unix_mode = parse_unix_mode(value),
            _ => {}
        }
    }

    entries
}

fn parse_seven_zip_list(text: &str) -> Vec<ArchiveEntry> {
    let mut entries: Vec<ArchiveEntry> = Vec::new();
    let entry_lines = text
        .lines()
        .skip_while(|line| !line.starts_with("----------"))
        .skip(1);

    for line in entry_lines {
        let Some((key, value)) = line.split_once(" = ") else {
            continue;
        };
        if key == "Path" {
            entries.push(ArchiveEntry {
                name: value.to_string(),
                size: Some(0),
                is_encrypted: true,
                ..Default::default()
            });
            continue;
        }
        let Some(entry) = entries.last_mut() else {
            continue;
        };
        match key {
            "Folder" => entry.is_dir = value == "+",
            "Size" => entry.size = value.parse().ok(),
            "Modified" => entry.modified_ms = parse_time(value),
            "Attributes" => entry.unix_mode = parse_unix_mode(value),
            "Symbolic Link" | "Hard Link" | "Copy Link" if !value.is_empty() => {
                entry.is_link = true;
                entry.link_target = Some(value.as_bytes().to_vec());
            }
            _ => {}
        }
    }

    entries
}

pub fn list(path: &Path, password: &[u8]) -> Result<ArchiveListing, String> {
    let program = find_program()?;
    let arguments: &[&str] = match program.kind {
        ProgramKind::SevenZip => &["l", "-slt", "-sccUTF-8"],
        ProgramKind::UnRar => &["lt", "-scfr"],
    };
    let (mut running, mut stdout) =
        RunningProgram::start(&program, arguments, path, None, Some(password))?;
    let mut output = Vec::new();
    stdout
        .by_ref()
        .take(MAX_LIST_BYTES)
        .read_to_end(&mut output)
        .map_err(read_error)?;

    if !running.is_finished_well() {
        return Err(failure(Some(password)));
    }

    let text = String::from_utf8_lossy(&output);
    let mut entries = match program.kind {
        ProgramKind::SevenZip => parse_seven_zip_list(&text),
        ProgramKind::UnRar => parse_unrar_list(&text),
    };
    for entry in &mut entries {
        if let Some(target) = &entry.link_target {
            entry.size = Some(target.len() as u64);
        }
    }

    Ok(ArchiveListing {
        format: ArchiveFormat::Rar,
        entries,
        has_encrypted_names: true,
    })
}

/// Both programs take a name with other signs for a pattern or for a list of names.
fn is_plain_argument(name: &str) -> bool {
    !name.starts_with(['@', '-']) && !name.contains(['*', '?', '[', ']', '\n'])
}

/// `begun` is the entry that the output already waits for.
pub fn extract(
    path: &Path,
    listing: &ArchiveListing,
    wanted: &[usize],
    password: Option<&[u8]>,
    begun: Option<usize>,
    output: &mut dyn EntryOutput,
) -> Result<(), String> {
    let is_encrypted = listing.is_encrypted();
    if is_encrypted && password.is_none() {
        return Err(ARCHIVE_ERROR_PASSWORD_REQUIRED.to_string());
    }

    let program = find_program()?;
    let arguments: &[&str] = match program.kind {
        ProgramKind::SevenZip => &["x", "-so", "-y", "-spd"],
        // Without -y it asks for every file if the password is still the same.
        ProgramKind::UnRar => &["p", "-inul", "-y"],
    };
    let password = password.filter(|_| is_encrypted);
    let last_wanted = wanted.last().copied().unwrap_or(0);
    // One file out of thousands comes much faster when the program knows which one.
    let only_file = match wanted {
        [index] => listing.entries.get(*index),
        _ => None,
    }
    .filter(|entry| entry.link_target.is_none() && is_plain_argument(&entry.name))
    .map(|entry| entry.name.as_str());
    let (mut running, mut stdout) =
        RunningProgram::start(&program, arguments, path, only_file, password)?;

    for (index, entry) in listing.entries.iter().enumerate().take(last_wanted + 1) {
        if only_file.is_some() && index != last_wanted {
            continue;
        }
        let is_wanted = wanted.binary_search(&index).is_ok();
        // Only files come through the pipe.
        if entry.is_dir || entry.link_target.is_some() || entry.content_index.is_some() {
            if let (true, Some(target)) = (is_wanted, &entry.link_target) {
                if output.begin(index)? {
                    output.write(target)?;
                    output.finish()?;
                }
            }
            continue;
        }

        let size = entry.size.unwrap_or(0);
        let is_begun = begun == Some(index) || (is_wanted && output.begin(index)?);
        let copied = if is_begun {
            copy_to_output(&mut stdout, output, size, |_| {}, read_error)?
        } else {
            skip_bytes(&mut stdout, size, output, read_error)?
        };

        if copied != size {
            return Err(failure(password));
        }
        if is_begun {
            output.finish()?;
        }
    }

    // The checksums are only checked by the program, and it tells about them when it ends.
    let rest = std::io::copy(&mut stdout, &mut std::io::sink()).map_err(read_error)?;
    let is_all_read = only_file.is_some() || last_wanted + 1 == listing.entries.len();
    if !running.is_finished_well() || (rest > 0 && is_all_read) {
        return Err(failure(password));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_of_both_programs_give_the_same_entries() {
        let unrar = "\nArchive: a.rar\nDetails: RAR 5, encrypted headers\n\n\
            \x20       Name: docs/a: b.txt\n        Type: File\n        Size: 18\n\
            \x20      mtime: 2024-03-22 10:59:30,167609659\n  Attributes: -rw-r--r--\n\n\
            \x20       Name: link\n        Type: Unix symbolic link\n      Target: ../a.txt\n\
            \x20       Size: 8\n\n        Name: docs\n        Type: Directory\n";
        let seven_zip = "Path = a.rar\nType = Rar5\n\n----------\n\
            Path = docs/a: b.txt\nFolder = -\nSize = 18\nModified = 2024-03-22 10:59:30.1676\n\
            Attributes =  -rw-r--r--\nSymbolic Link = \n\nPath = link\nFolder = -\nSize = 8\n\
            Symbolic Link = ../a.txt\n\nPath = docs\nFolder = +\nSize = 0\n";

        for entries in [parse_unrar_list(unrar), parse_seven_zip_list(seven_zip)] {
            let summary: Vec<_> = entries
                .iter()
                .map(|entry| {
                    (
                        entry.name.as_str(),
                        entry.is_dir,
                        entry.is_link,
                        entry.size,
                        entry.link_target.as_deref(),
                    )
                })
                .collect();
            assert_eq!(
                summary,
                [
                    ("docs/a: b.txt", false, false, Some(18), None),
                    ("link", false, true, Some(8), Some(&b"../a.txt"[..])),
                    ("docs", true, false, Some(0), None),
                ]
            );
            assert_eq!(entries[0].unix_mode, Some(0o644));
            assert!(entries[0].modified_ms.is_some());
        }
    }
}
