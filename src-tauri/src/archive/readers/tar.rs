// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::cell::Cell;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::rc::Rc;
use tar::{Archive, Entries, EntryType};

use super::compressed::open_decoder;
use super::{copy_to_output, open_file, EntryOutput};
use crate::archive::errors::{read_error, ARCHIVE_ERROR_CORRUPTED};
use crate::archive::format::{ArchiveFormat, Codec};
use crate::archive::listing::{ArchiveEntry, ArchiveListing};

/// Long names and other notes before an entry are read into memory. Real ones are tiny.
const MAX_HEADER_BYTES: u64 = 8 * 1024 * 1024;
const MAX_ENTRIES: usize = 5_000_000;

struct LimitedSource<R> {
    source: R,
    budget: Rc<Cell<u64>>,
}

impl<R: Read> Read for LimitedSource<R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let budget = self.budget.get();
        if budget == 0 && !buffer.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the header of a tar entry is too long",
            ));
        }
        let allowed = buffer
            .len()
            .min(usize::try_from(budget).unwrap_or(usize::MAX));
        let read_count = self.source.read(&mut buffer[..allowed])?;
        self.budget.set(budget - read_count as u64);
        Ok(read_count)
    }
}

impl<R: Seek> Seek for LimitedSource<R> {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.source.seek(position)
    }
}

/// Calls `visit` for every file, link and folder. It returns `false` to stop.
fn visit_entries<R: Read>(
    entries: Entries<'_, R>,
    budget: &Cell<u64>,
    mut visit: impl FnMut(usize, &mut tar::Entry<'_, R>) -> Result<bool, String>,
) -> Result<(), String> {
    let mut entries = entries;
    let mut index = 0;
    let mut unread_bytes = 0u64;

    loop {
        budget.set(unread_bytes.saturating_add(MAX_HEADER_BYTES));
        let Some(entry) = entries.next() else {
            return Ok(());
        };
        let mut entry = entry.map_err(read_error)?;
        unread_bytes = entry.header().entry_size().unwrap_or(0);

        if !matches!(
            entry.header().entry_type(),
            EntryType::Regular
                | EntryType::Continuous
                | EntryType::GNUSparse
                | EntryType::Directory
                | EntryType::Link
                | EntryType::Symlink
        ) {
            continue;
        }

        budget.set(u64::MAX);
        if !visit(index, &mut entry)? {
            return Ok(());
        }
        index += 1;
        if index > MAX_ENTRIES {
            return Err(ARCHIVE_ERROR_CORRUPTED.to_string());
        }
    }
}

fn with_entries(
    path: &Path,
    codec: Option<Codec>,
    reads_to_end: bool,
    visit: &mut dyn FnMut(usize, &mut dyn TarEntry) -> Result<bool, String>,
) -> Result<(), String> {
    let budget = Rc::new(Cell::new(MAX_HEADER_BYTES));

    match codec {
        Some(codec) => {
            let mut archive = Archive::new(LimitedSource {
                source: open_decoder(path, codec, None)?,
                budget: budget.clone(),
            });
            let entries = archive.entries().map_err(read_error)?;
            visit_entries(entries, &budget, |index, entry| visit(index, entry))?;

            // The checksum of the content is after it.
            if reads_to_end {
                budget.set(u64::MAX);
                io::copy(&mut archive.into_inner(), &mut io::sink()).map_err(read_error)?;
            }
            Ok(())
        }
        None => {
            let mut archive: Archive<LimitedSource<File>> = Archive::new(LimitedSource {
                source: open_file(path)?,
                budget: budget.clone(),
            });
            let entries = archive.entries_with_seek().map_err(read_error)?;
            visit_entries(entries, &budget, |index, entry| visit(index, entry))
        }
    }
}

trait TarEntry: Read {
    fn describe(&self) -> (ArchiveEntry, Option<Vec<u8>>);
    fn link_target(&self) -> Option<Vec<u8>>;
}

fn name_from_bytes(bytes: &[u8]) -> (String, Option<Vec<u8>>) {
    let name = String::from_utf8_lossy(bytes).into_owned();
    (name, (!bytes.is_ascii()).then(|| bytes.to_vec()))
}

impl<R: Read> TarEntry for tar::Entry<'_, R> {
    fn describe(&self) -> (ArchiveEntry, Option<Vec<u8>>) {
        let header = self.header();
        let entry_type = header.entry_type();
        let path_bytes = self.path_bytes().into_owned();
        let (name, raw_name) = name_from_bytes(&path_bytes);
        let is_symlink = entry_type == EntryType::Symlink;
        let entry = ArchiveEntry {
            is_dir: entry_type == EntryType::Directory
                || (entry_type == EntryType::Regular && path_bytes.ends_with(b"/")),
            name,
            raw_name,
            is_link: is_symlink,
            size: Some(if is_symlink {
                self.link_name_bytes().map_or(0, |target| target.len()) as u64
            } else {
                self.size()
            }),
            modified_ms: header.mtime().ok().and_then(|time| time.checked_mul(1000)),
            unix_mode: header.mode().ok(),
            is_encrypted: false,
            content_index: None,
            link_target: None,
        };
        let hard_link_target = (entry_type == EntryType::Link)
            .then(|| self.link_name_bytes().map(|target| target.into_owned()))
            .flatten();

        (entry, hard_link_target)
    }

    fn link_target(&self) -> Option<Vec<u8>> {
        (self.header().entry_type() == EntryType::Symlink)
            .then(|| self.link_name_bytes().map(|target| target.into_owned()))
            .flatten()
    }
}

fn without_leading_dots(name: &[u8]) -> &[u8] {
    let mut name = name;
    while let Some(rest) = name.strip_prefix(b"./").or_else(|| name.strip_prefix(b"/")) {
        name = rest;
    }
    name
}

pub fn list(path: &Path, codec: Option<Codec>) -> Result<ArchiveListing, String> {
    let mut entries: Vec<ArchiveEntry> = Vec::new();
    let mut files_by_name: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut hard_links = Vec::new();

    with_entries(path, codec, false, &mut |index, entry| {
        let (entry, hard_link_target) = entry.describe();
        let stored_name = entry
            .raw_name
            .clone()
            .unwrap_or_else(|| entry.name.clone().into_bytes());

        match hard_link_target {
            // A target is always stored before its links.
            Some(target) => {
                if let Some(target_index) = files_by_name.get(without_leading_dots(&target)) {
                    hard_links.push((index, *target_index));
                }
            }
            None if !entry.is_dir => {
                files_by_name.insert(without_leading_dots(&stored_name).to_vec(), index);
            }
            None => {}
        }
        entries.push(entry);
        Ok(true)
    })?;

    for (index, target_index) in hard_links {
        let target = &entries[target_index];
        let content_index = target.content_index.unwrap_or(target_index);
        let size = entries[content_index].size;
        entries[index].content_index = Some(content_index);
        entries[index].size = size;
    }

    Ok(ArchiveListing {
        format: ArchiveFormat::Tar(codec),
        entries,
        has_encrypted_names: false,
    })
}

pub fn extract(
    path: &Path,
    codec: Option<Codec>,
    listing: &ArchiveListing,
    wanted: &[usize],
    output: &mut dyn EntryOutput,
) -> Result<(), String> {
    let Some(last_wanted) = wanted.last().copied() else {
        return Ok(());
    };

    // Folders and hard links have no content, so they are never wanted, but they can come last.
    let reads_to_end = listing.entries[last_wanted + 1..]
        .iter()
        .all(|entry| entry.is_dir || entry.content_index.is_some());

    with_entries(path, codec, reads_to_end, &mut |index, entry| {
        output.check_cancelled()?;

        if wanted.binary_search(&index).is_ok() && output.begin(index)? {
            if let Some(target) = entry.link_target() {
                output.write(&target)?;
            } else {
                copy_to_output(entry, output, u64::MAX, |_| {}, read_error)?;
            }
            output.finish()?;
        }

        Ok(reads_to_end || index < last_wanted)
    })
}
