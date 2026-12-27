// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use zip::result::ZipError;
use zip::ZipArchive;

use super::{copy_to_output, open_file, EntryOutput};
use crate::archive::errors::{
    read_error, ARCHIVE_ERROR_CORRUPTED, ARCHIVE_ERROR_PASSWORD_REQUIRED,
    ARCHIVE_ERROR_UNSUPPORTED, ARCHIVE_ERROR_WRONG_PASSWORD,
};
use crate::archive::format::ArchiveFormat;
use crate::archive::listing::{ArchiveEntry, ArchiveListing};
use crate::archive::times::{local_time_ms, LocalTime};

fn zip_error(error: ZipError) -> String {
    match error {
        ZipError::Io(error) => read_error(error),
        ZipError::InvalidPassword => ARCHIVE_ERROR_WRONG_PASSWORD.to_string(),
        ZipError::UnsupportedArchive(ZipError::PASSWORD_REQUIRED) => {
            ARCHIVE_ERROR_PASSWORD_REQUIRED.to_string()
        }
        ZipError::UnsupportedArchive(_) => ARCHIVE_ERROR_UNSUPPORTED.to_string(),
        _ => ARCHIVE_ERROR_CORRUPTED.to_string(),
    }
}

fn open(path: &Path) -> Result<ZipArchive<BufReader<File>>, String> {
    ZipArchive::new(BufReader::new(open_file(path)?)).map_err(zip_error)
}

/// The path of an entry inside the archive, or `None` for one that leads out of it. Names that only
/// Windows can't store are kept, because the extraction changes them.
fn path_inside(name: &str) -> Option<String> {
    let mut names = Vec::new();
    for (index, component) in name.split(['/', '\\']).enumerate() {
        let is_drive = index == 0
            && matches!(component.as_bytes(), [letter, b':'] if letter.is_ascii_alphabetic());
        match component {
            "" | "." => {}
            ".." => {
                names.pop()?;
            }
            _ if is_drive => {}
            _ => names.push(component),
        }
    }
    Some(names.join("/"))
}

pub fn list(path: &Path) -> Result<ArchiveListing, String> {
    let archive = open(path)?;
    let mut entries = Vec::with_capacity(archive.len());

    for index in 0..archive.len() {
        let file = archive.by_index_data(index).map_err(zip_error)?;
        let raw_name = file.name_raw();
        // Names that lead out of the archive keep their `..`, so the extraction refuses them.
        let name = match file.name().ok().and_then(|name| path_inside(&name)) {
            Some(name) => name,
            None => format!("../{}", String::from_utf8_lossy(raw_name)),
        };
        let modified_ms = file.last_modified().and_then(|time| {
            local_time_ms(LocalTime {
                year: time.year() as i32,
                month: time.month() as u32,
                day: time.day() as u32,
                hour: time.hour() as u32,
                minute: time.minute() as u32,
                second: time.second() as u32,
            })
        });

        entries.push(ArchiveEntry {
            name,
            raw_name: (!raw_name.is_ascii()).then(|| raw_name.to_vec()),
            is_dir: file.is_dir(),
            is_link: file.is_symlink(),
            size: Some(file.size()),
            modified_ms,
            unix_mode: file.unix_mode(),
            is_encrypted: file.encrypted(),
            content_index: None,
            link_target: None,
        });
    }

    Ok(ArchiveListing {
        format: ArchiveFormat::Zip,
        entries,
        has_encrypted_names: false,
    })
}

pub fn extract(
    path: &Path,
    wanted: &[usize],
    password: Option<&[u8]>,
    output: &mut dyn EntryOutput,
) -> Result<(), String> {
    let mut archive = open(path)?;

    for index in wanted {
        output.check_cancelled()?;
        if !output.begin(*index)? {
            continue;
        }

        let mut file = match password {
            Some(password) => archive.by_index_decrypt(*index, password),
            None => archive.by_index(*index),
        }
        .map_err(zip_error)?;
        let is_encrypted = file.encrypted();
        copy_to_output(
            &mut file,
            output,
            u64::MAX,
            |_| {},
            |error| {
                if is_encrypted && error.raw_os_error().is_none() {
                    ARCHIVE_ERROR_WRONG_PASSWORD.to_string()
                } else {
                    read_error(error)
                }
            },
        )?;
        output.finish()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::path_inside;

    #[test]
    fn only_names_that_lead_out_of_the_archive_are_refused() {
        for (name, expected) in [
            ("a/b.txt", "a/b.txt"),
            ("a\\b.txt", "a/b.txt"),
            ("./a//b/", "a/b"),
            ("a/../b.txt", "b.txt"),
            ("/etc/file", "etc/file"),
            ("C:\\folder\\a.txt", "folder/a.txt"),
            ("10:30 notes.txt", "10:30 notes.txt"),
            ("what?.txt", "what?.txt"),
            ("CON", "CON"),
            ("a/c:b", "a/c:b"),
        ] {
            assert_eq!(path_inside(name).as_deref(), Some(expected), "{name}");
        }

        for name in [
            "../a",
            "a/../../b",
            "..\\a",
            "/../a",
            "C:/../a",
            "C:\\..\\a",
        ] {
            assert_eq!(path_inside(name), None, "{name}");
        }
    }
}
