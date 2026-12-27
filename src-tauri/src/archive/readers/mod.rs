// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! One reader for each format. A reader lists the entries and hands over their content. It never
//! creates a file and never decides where anything goes: `extract` does that for all of them.

pub mod compressed;
mod external_rar;
mod rar;
mod seven_zip;
mod tar;
mod zip;

use std::io::{self, Read, Write};
use std::path::Path;

use super::errors::read_error;
use super::format::{detect_format, ArchiveFormat};
use super::listing::ArchiveListing;

const COPY_CHUNK_BYTES: usize = 256 * 1024;

/// The most memory that a dictionary named in an archive may take.
const MAX_DECODER_MEMORY: u64 = 1 << 30;

pub trait EntryOutput {
    /// Returns `false` when nobody needs the content of this entry.
    fn begin(&mut self, index: usize) -> Result<bool, String>;
    fn write(&mut self, data: &[u8]) -> Result<(), String>;
    /// Forgets what was written since `begin`.
    fn restart(&mut self) -> Result<(), String>;
    fn finish(&mut self) -> Result<(), String>;
    fn check_cancelled(&self) -> Result<(), String>;
    /// How far the archive file was read. Used when the size of the content isn't known.
    fn report_source(&mut self, read_bytes: u64, total_bytes: u64);
}

/// Copies up to `limit` bytes and returns how many there were. `on_data` sees them first.
fn copy_to_output(
    reader: &mut dyn Read,
    output: &mut dyn EntryOutput,
    limit: u64,
    mut on_data: impl FnMut(&[u8]),
    on_error: impl Fn(io::Error) -> String,
) -> Result<u64, String> {
    let mut buffer = vec![0u8; COPY_CHUNK_BYTES];
    let mut copied = 0u64;

    while copied < limit {
        output.check_cancelled()?;
        let wanted = (limit - copied).min(buffer.len() as u64) as usize;
        let read_count = match reader.read(&mut buffer[..wanted]) {
            Ok(0) => break,
            Ok(read_count) => read_count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(on_error(error)),
        };
        on_data(&buffer[..read_count]);
        output.write(&buffer[..read_count])?;
        copied += read_count as u64;
    }

    Ok(copied)
}

fn skip_bytes(
    mut source: &mut dyn Read,
    size: u64,
    output: &dyn EntryOutput,
    on_error: impl Fn(io::Error) -> String,
) -> Result<u64, String> {
    let mut skipped = 0;

    while skipped < size {
        output.check_cancelled()?;
        let part = (size - skipped).min(COPY_CHUNK_BYTES as u64);
        let read_count =
            io::copy(&mut (&mut source).take(part), &mut io::sink()).map_err(&on_error)?;
        if read_count == 0 {
            break;
        }
        skipped += read_count;
    }
    Ok(skipped)
}

/// Lets a decoder that wants a `Write` fill the output, and keeps the reason when that fails.
struct OutputWriter<'a> {
    output: &'a mut dyn EntryOutput,
    failure: Option<String>,
}

impl Write for OutputWriter<'_> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        match self
            .output
            .check_cancelled()
            .and_then(|()| self.output.write(data))
        {
            Ok(()) => Ok(data.len()),
            Err(message) => {
                self.failure = Some(message);
                Err(io::Error::other("the output stopped"))
            }
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn list(path: &Path, password: Option<&[u8]>) -> Result<ArchiveListing, String> {
    let format = detect_format(path)?;

    match format {
        ArchiveFormat::Zip => zip::list(path),
        ArchiveFormat::SevenZip => seven_zip::list(path, password),
        ArchiveFormat::Rar => rar::list(path, password),
        ArchiveFormat::Tar(codec) => tar::list(path, codec),
        ArchiveFormat::Compressed(codec) => compressed::list(path, codec),
    }
}

/// Hands over the content of the wanted entries, given by index in ascending order. Folders have
/// no content and must not be among them.
pub fn extract(
    path: &Path,
    listing: &ArchiveListing,
    wanted: &[usize],
    password: Option<&[u8]>,
    output: &mut dyn EntryOutput,
) -> Result<(), String> {
    if wanted.is_empty() {
        return Ok(());
    }

    match listing.format {
        ArchiveFormat::Zip => zip::extract(path, wanted, password, output),
        ArchiveFormat::SevenZip => seven_zip::extract(path, wanted, password, output),
        ArchiveFormat::Rar => rar::extract(path, listing, wanted, password, output),
        ArchiveFormat::Tar(codec) => tar::extract(path, codec, listing, wanted, output),
        ArchiveFormat::Compressed(codec) => compressed::extract(path, codec, output),
    }
}

fn open_file(path: &Path) -> Result<std::fs::File, String> {
    std::fs::File::open(path).map_err(read_error)
}
