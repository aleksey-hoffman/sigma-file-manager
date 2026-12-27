// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Most RAR archives are read right here. Encrypted ones and a few old and rare kinds need the
//! code of RAR itself, which has a licence that this application can't include, so those go to
//! 7-Zip or UnRAR when one of them is installed.

use rar_reader::{Archive, EntryKind, Error, HostOs, LimitKind, Limits, Method, Unsupported};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use super::{external_rar, EntryOutput, OutputWriter, MAX_DECODER_MEMORY};
use crate::archive::errors::{
    read_error, ARCHIVE_ERROR_CORRUPTED, ARCHIVE_ERROR_MISSING_VOLUME,
    ARCHIVE_ERROR_PASSWORD_REQUIRED, ARCHIVE_ERROR_RAR_NEEDS_PROGRAM, ARCHIVE_ERROR_UNSUPPORTED,
};
use crate::archive::format::ArchiveFormat;
use crate::archive::listing::{ArchiveEntry, ArchiveListing};
use crate::archive::times::{local_time_ms, LocalTime};

const MAX_ENTRIES: u32 = 5_000_000;
const OLDEST_READABLE_METHOD: u8 = 29;

fn limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_memory = MAX_DECODER_MEMORY;
    // The destination checks the sizes against the free space of the drive.
    limits.max_entry_size = u64::MAX;
    limits.max_total_size = u64::MAX;
    limits.max_ratio = u64::MAX;
    limits.max_entries = MAX_ENTRIES;
    limits
}

fn open(path: &Path) -> Result<Archive<BufReader<File>>, Error> {
    Archive::open_path(path, limits())
}

fn rar_error(error: Error) -> String {
    match error {
        Error::Io(error) => read_error(error),
        Error::Unsupported(_) | Error::Limit(LimitKind::Memory) => {
            ARCHIVE_ERROR_RAR_NEEDS_PROGRAM.to_string()
        }
        Error::Limit(_) => ARCHIVE_ERROR_UNSUPPORTED.to_string(),
        Error::MissingVolume(_) | Error::WrongVolume { .. } | Error::NotFirstVolume => {
            ARCHIVE_ERROR_MISSING_VOLUME.to_string()
        }
        _ => ARCHIVE_ERROR_CORRUPTED.to_string(),
    }
}

pub fn list(path: &Path, password: Option<&[u8]>) -> Result<ArchiveListing, String> {
    let archive = match open(path) {
        Ok(archive) => archive,
        Err(Error::Unsupported(Unsupported::EncryptedHeaders)) => {
            let password = password.ok_or_else(|| ARCHIVE_ERROR_PASSWORD_REQUIRED.to_string())?;
            return external_rar::list(path, password);
        }
        Err(error) => return Err(rar_error(error)),
    };
    let entries = archive
        .entries()
        .iter()
        .map(|entry| {
            let modified_ms = entry.modified.as_ref().and_then(|time| {
                if time.utc {
                    u64::try_from(time.unix_seconds()).ok()?.checked_mul(1000)
                } else {
                    local_time_ms(LocalTime {
                        year: time.year,
                        month: time.month as u32,
                        day: time.day as u32,
                        hour: time.hour as u32,
                        minute: time.minute as u32,
                        second: time.second as u32,
                    })
                }
            });

            ArchiveEntry {
                name: entry.name.clone(),
                raw_name: None,
                is_dir: entry.is_dir(),
                is_link: entry.is_link(),
                size: Some(
                    link_target(&entry.kind).map_or(entry.size, |target| target.len() as u64),
                ),
                modified_ms,
                unix_mode: (entry.host_os == HostOs::Unix).then_some(entry.attributes),
                is_encrypted: entry.encrypted,
                content_index: None,
                link_target: link_target(&entry.kind).map(<[u8]>::to_vec),
            }
        })
        .collect::<Vec<_>>();

    Ok(ArchiveListing {
        format: ArchiveFormat::Rar,
        entries: with_shared_content(entries, &archive),
        has_encrypted_names: false,
    })
}

/// Hard links and copies name another file of the archive that holds their data.
fn with_shared_content(
    mut entries: Vec<ArchiveEntry>,
    archive: &Archive<BufReader<File>>,
) -> Vec<ArchiveEntry> {
    let mut files_by_name = std::collections::HashMap::new();

    for (index, entry) in archive.entries().iter().enumerate() {
        match &entry.kind {
            EntryKind::File => {
                files_by_name.insert(entry.name.as_bytes().to_vec(), index);
            }
            EntryKind::Hardlink { target } | EntryKind::FileCopy { target } => {
                let target: Vec<u8> = target
                    .iter()
                    .map(|byte| if *byte == b'\\' { b'/' } else { *byte })
                    .collect();
                if let Some(content_index) = files_by_name.get(&target).copied() {
                    entries[index].size = entries[content_index].size;
                    entries[index].is_encrypted = entries[content_index].is_encrypted;
                    entries[index].is_link = false;
                    entries[index].content_index = Some(content_index);
                }
            }
            _ => {}
        }
    }
    entries
}

fn link_target(kind: &EntryKind) -> Option<&[u8]> {
    match kind {
        EntryKind::Symlink { target, .. }
        | EntryKind::Hardlink { target }
        | EntryKind::Junction { target }
        | EntryKind::FileCopy { target } => Some(target),
        _ => None,
    }
}

pub fn extract(
    path: &Path,
    listing: &ArchiveListing,
    wanted: &[usize],
    password: Option<&[u8]>,
    output: &mut dyn EntryOutput,
) -> Result<(), String> {
    if listing.has_encrypted_names {
        return external_rar::extract(path, listing, wanted, password, None, output);
    }

    let mut archive = open(path).map_err(rar_error)?;

    for (position, index) in wanted.iter().enumerate() {
        output.check_cancelled()?;
        let Some(entry) = archive
            .entries()
            .get(*index)
            .filter(|_| *index < listing.entries.len())
        else {
            return Err(ARCHIVE_ERROR_CORRUPTED.to_string());
        };

        if entry.encrypted && password.is_none() {
            return Err(ARCHIVE_ERROR_PASSWORD_REQUIRED.to_string());
        }
        // The other program reads the archive from its start, so it gets all that is left at once.
        let needs_program = entry.encrypted
            || (entry.unpack_version < OLDEST_READABLE_METHOD && entry.method != Method::Store);
        if needs_program {
            return external_rar::extract(
                path,
                listing,
                &wanted[position..],
                password,
                None,
                output,
            );
        }

        if let Some(target) = &listing.entries[*index].link_target {
            if output.begin(*index)? {
                output.write(target)?;
                output.finish()?;
            }
            continue;
        }
        if !output.begin(*index)? {
            continue;
        }

        let mut writer = OutputWriter {
            output: &mut *output,
            failure: None,
        };
        let result = archive.extract(*index, &mut writer);
        let failure = writer.failure.take();

        match (failure, result) {
            (Some(message), _) => return Err(message),
            (None, Ok(_)) => output.finish()?,
            (None, Err(Error::Unsupported(_) | Error::Limit(LimitKind::Memory))) => {
                output.restart()?;
                return external_rar::extract(
                    path,
                    listing,
                    &wanted[position..],
                    password,
                    Some(*index),
                    output,
                );
            }
            (None, Err(error)) => return Err(rar_error(error)),
        }
    }

    Ok(())
}
