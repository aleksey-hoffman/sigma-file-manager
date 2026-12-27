// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use super::{copy_to_output, open_file, EntryOutput, MAX_DECODER_MEMORY};
use crate::archive::errors::read_error;
use crate::archive::format::{split_archive_name, ArchiveFormat, Codec};
use crate::archive::listing::{ArchiveEntry, ArchiveListing};

const ZSTD_WINDOW_LOG_MAX: u32 = 29;

struct CountedFile {
    file: File,
    read_bytes: Option<Arc<AtomicU64>>,
}

impl Read for CountedFile {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read_count = self.file.read(buffer)?;
        if let Some(read_bytes) = &self.read_bytes {
            read_bytes.fetch_add(read_count as u64, Ordering::Relaxed);
        }
        Ok(read_count)
    }
}

pub fn open_decoder(
    path: &Path,
    codec: Codec,
    read_bytes: Option<Arc<AtomicU64>>,
) -> Result<Box<dyn Read>, String> {
    let source = BufReader::with_capacity(
        128 * 1024,
        CountedFile {
            file: open_file(path)?,
            read_bytes,
        },
    );

    Ok(match codec {
        Codec::Gzip => Box::new(flate2::read::MultiGzDecoder::new(source)),
        Codec::Bzip2 => Box::new(bzip2::read::MultiBzDecoder::new(source)),
        Codec::Xz => {
            let stream = xz2::stream::Stream::new_stream_decoder(
                MAX_DECODER_MEMORY,
                xz2::stream::CONCATENATED,
            )
            .map_err(|error| read_error(error.into()))?;
            Box::new(xz2::read::XzDecoder::new_stream(source, stream))
        }
        Codec::Zstd => {
            let mut decoder =
                zstd::stream::read::Decoder::with_buffer(source).map_err(read_error)?;
            decoder
                .window_log_max(ZSTD_WINDOW_LOG_MAX)
                .map_err(read_error)?;
            Box::new(decoder)
        }
    })
}

pub fn list(path: &Path, codec: Codec) -> Result<ArchiveListing, String> {
    let file_name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let modified_ms = std::fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis() as u64);

    Ok(ArchiveListing {
        format: ArchiveFormat::Compressed(codec),
        entries: vec![ArchiveEntry {
            name: split_archive_name(&file_name).0.to_string(),
            modified_ms,
            ..Default::default()
        }],
        has_encrypted_names: false,
    })
}

pub fn extract(path: &Path, codec: Codec, output: &mut dyn EntryOutput) -> Result<(), String> {
    if !output.begin(0)? {
        return Ok(());
    }

    let total_bytes = std::fs::metadata(path).map_err(read_error)?.len();
    let read_bytes = Arc::new(AtomicU64::new(0));
    let mut decoder = open_decoder(path, codec, Some(read_bytes.clone()))?;

    loop {
        let copied = copy_to_output(
            &mut decoder,
            output,
            super::COPY_CHUNK_BYTES as u64,
            |_| {},
            read_error,
        )?;
        output.report_source(read_bytes.load(Ordering::Relaxed), total_bytes);
        if copied == 0 {
            break;
        }
    }

    output.finish()
}
