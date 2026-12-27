// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Files in a 7z are joined into folders, and each folder is one compressed stream that goes
//! through a chain of coders. A folder is decoded once, from its start to the last wanted file.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::{Arc, Mutex};
use zesven::codec::{self, method};
use zesven::crypto::{Aes256Decoder, Password};
use zesven::format::parser::{read_archive_header_with_password, ArchiveHeader};
use zesven::format::streams::{Coder, Folder, ResourceLimits};

use super::{copy_to_output, open_file, skip_bytes, EntryOutput, MAX_DECODER_MEMORY};
use crate::archive::errors::{
    read_error, ARCHIVE_ERROR_CORRUPTED, ARCHIVE_ERROR_PASSWORD_REQUIRED,
    ARCHIVE_ERROR_UNSUPPORTED, ARCHIVE_ERROR_WRONG_PASSWORD,
};
use crate::archive::format::ArchiveFormat;
use crate::archive::listing::{ArchiveEntry, ArchiveListing};
use crate::archive::times::file_time_ms;

const SIGNATURE_HEADER_BYTES: u64 = 32;
const MAX_ENTRIES: usize = 5_000_000;
const MAX_HEADER_BYTES: u64 = 512 * 1024 * 1024;
const MAX_CODERS: usize = 32;
const DEFLATE64: &[u8] = &[0x04, 0x01, 0x09];

const HAS_UNIX_MODE: u32 = 0x8000;
const REPARSE_POINT: u32 = 0x400;
const UNIX_FILE_TYPE: u32 = 0o170000;
const UNIX_SYMLINK: u32 = 0o120000;

type Source = Box<dyn Read + Send>;

struct Archive {
    header: ArchiveHeader,
    file: Arc<Mutex<File>>,
    file_length: u64,
}

fn header_error(error: zesven::Error, has_password: bool) -> String {
    match error {
        zesven::Error::Io(error) if error.raw_os_error().is_some() => read_error(error),
        zesven::Error::PasswordRequired => ARCHIVE_ERROR_PASSWORD_REQUIRED.to_string(),
        zesven::Error::WrongPassword { .. } => ARCHIVE_ERROR_WRONG_PASSWORD.to_string(),
        zesven::Error::UnsupportedMethod { .. } | zesven::Error::UnsupportedFeature { .. }
            if !has_password =>
        {
            ARCHIVE_ERROR_UNSUPPORTED.to_string()
        }
        _ => ARCHIVE_ERROR_CORRUPTED.to_string(),
    }
}

fn to_password(password: Option<&[u8]>) -> Option<Password> {
    password.map(|password| Password::new(String::from_utf8_lossy(password).into_owned()))
}

fn open(path: &Path, password: Option<&[u8]>) -> Result<Archive, String> {
    let mut file = open_file(path)?;
    let limits = ResourceLimits::unlimited()
        .max_entries(MAX_ENTRIES)
        .max_header_bytes(MAX_HEADER_BYTES);
    let file_length = file.metadata().map_err(read_error)?.len();
    let mut reader = BufReader::new(&mut file);
    let parsed =
        read_archive_header_with_password(&mut reader, Some(limits.clone()), to_password(password));

    let header = match parsed {
        Ok((_, header)) => header,
        Err(error) => {
            // A header that only opens with a password looks damaged with the wrong one.
            let is_encrypted = password.is_some() && {
                reader.seek(SeekFrom::Start(0)).map_err(read_error)?;
                matches!(
                    read_archive_header_with_password(&mut reader, Some(limits), None),
                    Err(zesven::Error::PasswordRequired)
                )
            };
            return Err(if is_encrypted {
                ARCHIVE_ERROR_WRONG_PASSWORD.to_string()
            } else {
                header_error(error, password.is_some())
            });
        }
    };

    Ok(Archive {
        header,
        file: Arc::new(Mutex::new(file)),
        file_length,
    })
}

struct FolderFile {
    entry_index: usize,
    size: u64,
    crc: Option<u32>,
}

/// The files of each folder, in the order in which they are stored.
fn files_by_folder(header: &ArchiveHeader) -> Vec<Vec<FolderFile>> {
    let folders = header.folders();
    let stream_counts = header
        .substreams_info
        .as_ref()
        .map(|info| info.num_unpack_streams_in_folders.as_slice())
        .unwrap_or_default();
    let mut stored_files = header
        .entries()
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.has_stream);

    folders
        .iter()
        .enumerate()
        .map(|(folder_index, folder)| {
            let stream_count = stream_counts.get(folder_index).copied().unwrap_or(1) as usize;
            stored_files
                .by_ref()
                .take(stream_count)
                .map(|(entry_index, entry)| FolderFile {
                    entry_index,
                    size: entry.size,
                    crc: entry
                        .crc
                        .or(folder.unpack_crc.filter(|_| stream_count == 1)),
                })
                .collect()
        })
        .collect()
}

fn is_encrypted(folder: &Folder) -> bool {
    folder
        .coders
        .iter()
        .any(|coder| coder.method_id == method::AES)
}

pub fn list(path: &Path, password: Option<&[u8]>) -> Result<ArchiveListing, String> {
    let archive = open(path, password)?;
    let header = &archive.header;
    let mut encrypted_entries = vec![false; header.entries().len()];

    for (folder, files) in header.folders().iter().zip(files_by_folder(header)) {
        if is_encrypted(folder) {
            for file in files {
                encrypted_entries[file.entry_index] = true;
            }
        }
    }

    let entries = header
        .entries()
        .iter()
        .zip(encrypted_entries)
        .map(|(entry, is_encrypted)| {
            let attributes = entry.attributes.unwrap_or(0);
            let unix_mode = (attributes & HAS_UNIX_MODE != 0).then_some(attributes >> 16);

            ArchiveEntry {
                name: entry.name.clone(),
                raw_name: None,
                is_dir: entry.is_directory,
                is_link: unix_mode.is_some_and(|mode| mode & UNIX_FILE_TYPE == UNIX_SYMLINK)
                    || attributes & REPARSE_POINT != 0,
                size: Some(if entry.has_stream { entry.size } else { 0 }),
                modified_ms: entry.mtime.and_then(file_time_ms),
                unix_mode,
                is_encrypted,
                content_index: None,
                link_target: None,
            }
        })
        .collect();

    Ok(ArchiveListing {
        format: ArchiveFormat::SevenZip,
        entries,
        has_encrypted_names: header.header_encrypted,
    })
}

struct PackedStream {
    file: Arc<Mutex<File>>,
    position: u64,
    end: u64,
}

impl Read for PackedStream {
    /// Fills the buffer as far as the stream goes, because the decryption needs whole blocks.
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let wanted = (self.end - self.position).min(buffer.len() as u64) as usize;
        let mut file = self
            .file
            .lock()
            .map_err(|_| io::Error::other("the archive can't be read"))?;
        file.seek(SeekFrom::Start(self.position))?;
        let mut filled = 0;

        while filled < wanted {
            match file.read(&mut buffer[filled..wanted]) {
                Ok(0) => break,
                Ok(read_count) => filled += read_count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }

        self.position += filled as u64;
        Ok(filled)
    }
}

fn corrupted<T>() -> Result<T, String> {
    Err(ARCHIVE_ERROR_CORRUPTED.to_string())
}

fn codec_error(error: zesven::Error) -> String {
    header_error(error, false)
}

/// No match can reach further back than the start of the output, so a small file never needs the
/// big dictionary that its header may ask for.
fn needed_dictionary(declared: u64, unpacked_size: u64) -> Result<u32, String> {
    let needed = declared.min(unpacked_size.max(4096));

    if needed > MAX_DECODER_MEMORY {
        return Err(ARCHIVE_ERROR_UNSUPPORTED.to_string());
    }
    Ok(needed as u32)
}

struct FolderDecoder<'a> {
    folder: &'a Folder,
    packed_streams: Vec<(u64, u64)>,
    file: Arc<Mutex<File>>,
    password: Option<Password>,
}

impl FolderDecoder<'_> {
    fn open(&self) -> Result<Source, String> {
        let output_count = self
            .folder
            .coders
            .iter()
            .map(|coder| coder.num_out_streams)
            .sum::<u64>();
        let main_output = (0..output_count)
            .find(|output| {
                self.folder
                    .bind_pairs
                    .iter()
                    .all(|pair| pair.out_index != *output)
            })
            .ok_or_else(|| ARCHIVE_ERROR_CORRUPTED.to_string())?;

        if self.folder.coders.len() > MAX_CODERS {
            return corrupted();
        }
        self.open_output(main_output, 0)
    }

    fn open_output(&self, output: u64, depth: usize) -> Result<Source, String> {
        if depth > MAX_CODERS {
            return corrupted();
        }

        let mut first_input = 0u64;
        let mut first_output = 0u64;
        for coder in &self.folder.coders {
            if coder.num_out_streams != 1 || coder.num_in_streams > 4 {
                return Err(ARCHIVE_ERROR_UNSUPPORTED.to_string());
            }
            if first_output == output {
                let unpacked_size = *self
                    .folder
                    .unpack_sizes
                    .get(output as usize)
                    .ok_or_else(|| ARCHIVE_ERROR_CORRUPTED.to_string())?;
                let inputs = (first_input..first_input + coder.num_in_streams)
                    .map(|input| self.open_input(input, depth))
                    .collect::<Result<Vec<_>, _>>()?;
                let decoder = self.open_coder(coder, inputs, unpacked_size)?;
                return Ok(Box::new(decoder.take(unpacked_size)));
            }
            first_input += coder.num_in_streams;
            first_output += 1;
        }

        corrupted()
    }

    fn open_input(&self, input: u64, depth: usize) -> Result<Source, String> {
        if let Some(pair) = self
            .folder
            .bind_pairs
            .iter()
            .find(|pair| pair.in_index == input)
        {
            return self.open_output(pair.out_index, depth + 1);
        }

        let packed_index = self
            .folder
            .packed_streams
            .iter()
            .position(|stream| *stream == input)
            // An only packed stream isn't listed when the folder has a single input.
            .or((self.packed_streams.len() == 1).then_some(0));
        let (position, end) = *packed_index
            .and_then(|index| self.packed_streams.get(index))
            .ok_or_else(|| ARCHIVE_ERROR_CORRUPTED.to_string())?;

        Ok(Box::new(PackedStream {
            file: self.file.clone(),
            position,
            end,
        }))
    }

    fn open_coder(
        &self,
        coder: &Coder,
        mut inputs: Vec<Source>,
        unpacked_size: u64,
    ) -> Result<Source, String> {
        let properties = coder.properties.as_deref().unwrap_or_default();
        let method_id = coder.method_id.as_slice();

        if method_id == method::BCJ2 {
            let Ok([main, call, jump, range]) = <[Source; 4]>::try_from(inputs) else {
                return corrupted();
            };
            let buffered = |source| Box::new(BufReader::new(source)) as Source;
            let decoder = codec::bcj2::Bcj2Decoder::new(
                buffered(main),
                buffered(call),
                buffered(jump),
                buffered(range),
            )
            .map_err(codec_error)?;
            return Ok(Box::new(codec::bcj2::Bcj2DecoderWrapper::new(decoder)));
        }

        let (Some(input), true) = (inputs.pop(), inputs.is_empty()) else {
            return corrupted();
        };
        if method_id == method::AES {
            let Some(password) = &self.password else {
                return Err(ARCHIVE_ERROR_PASSWORD_REQUIRED.to_string());
            };
            return Ok(Box::new(
                Aes256Decoder::new(input, properties, password).map_err(codec_error)?,
            ));
        }

        let input = BufReader::with_capacity(64 * 1024, input);
        Ok(match method_id {
            method::COPY => Box::new(input),
            method::LZMA => {
                let Some(declared) = properties.get(1..5) else {
                    return corrupted();
                };
                let declared =
                    u32::from_le_bytes([declared[0], declared[1], declared[2], declared[3]]);
                let dictionary = needed_dictionary(declared as u64, unpacked_size)?;
                let mut properties = properties[..5].to_vec();
                properties[1..5].copy_from_slice(&dictionary.to_le_bytes());
                Box::new(
                    codec::lzma::LzmaDecoder::new(input, &properties, unpacked_size)
                        .map_err(codec_error)?,
                )
            }
            method::LZMA2 => {
                let Some(declared) = properties.first() else {
                    return corrupted();
                };
                let declared =
                    codec::lzma::decode_lzma2_dict_size(*declared).map_err(codec_error)?;
                let dictionary = needed_dictionary(declared as u64, unpacked_size)?;
                // Rounds up, which can only go past the declared size by less than its half.
                let property = codec::lzma::encode_lzma2_dict_size(dictionary);
                Box::new(codec::lzma::Lzma2Decoder::new(input, &[property]).map_err(codec_error)?)
            }
            method::PPMD => {
                let memory = properties
                    .get(1..5)
                    .and_then(|bytes| bytes.try_into().ok())
                    .map(u32::from_le_bytes);
                if memory.is_none_or(|memory| memory as u64 > MAX_DECODER_MEMORY) {
                    return Err(ARCHIVE_ERROR_UNSUPPORTED.to_string());
                }
                Box::new(
                    codec::ppmd::SizedPpmdDecoder::new(input, properties, unpacked_size)
                        .map_err(codec_error)?,
                )
            }
            method::DEFLATE => Box::new(flate2::read::DeflateDecoder::new(input)),
            DEFLATE64 => Box::new(deflate64::Deflate64Decoder::with_buffer(input)),
            method::BZIP2 => Box::new(bzip2::read::MultiBzDecoder::new(input)),
            method::ZSTD => {
                Box::new(zstd::stream::read::Decoder::with_buffer(input).map_err(read_error)?)
            }
            method::BCJ_X86 => Box::new(codec::filters::BcjX86Decoder::new(input)),
            method::BCJ_ARM => Box::new(codec::filters::BcjArmDecoder::new(input)),
            method::BCJ_ARM64 => Box::new(codec::filters::BcjArm64Decoder::new(input)),
            method::BCJ_ARM_THUMB => Box::new(codec::filters::BcjArmThumbDecoder::new(input)),
            method::BCJ_PPC => Box::new(codec::filters::BcjPpcDecoder::new(input)),
            method::BCJ_SPARC => Box::new(codec::filters::BcjSparcDecoder::new(input)),
            method::BCJ_IA64 => Box::new(codec::filters::BcjIa64Decoder::new(input)),
            method::BCJ_RISCV => Box::new(codec::filters::BcjRiscvDecoder::new(input)),
            method::DELTA => Box::new(codec::filters::DeltaDecoder::new(input, properties)),
            _ => return Err(ARCHIVE_ERROR_UNSUPPORTED.to_string()),
        })
    }
}

/// The part of the file that each packed stream takes.
fn packed_ranges(archive: &Archive) -> Result<Vec<(u64, u64)>, String> {
    let Some(pack_info) = &archive.header.pack_info else {
        return Ok(Vec::new());
    };
    let mut position = SIGNATURE_HEADER_BYTES.checked_add(pack_info.pack_pos);

    pack_info
        .pack_sizes
        .iter()
        .map(|size| {
            let start = position?;
            let end = start.checked_add(*size)?;
            position = Some(end);
            (end <= archive.file_length).then_some((start, end))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| ARCHIVE_ERROR_CORRUPTED.to_string())
}

pub fn extract(
    path: &Path,
    wanted: &[usize],
    password: Option<&[u8]>,
    output: &mut dyn EntryOutput,
) -> Result<(), String> {
    let archive = open(path, password)?;
    let password = to_password(password);
    let packed_ranges = packed_ranges(&archive)?;
    let is_wanted = |index: usize| wanted.binary_search(&index).is_ok();
    let mut first_packed_stream = 0;

    for index in wanted {
        let is_empty = archive
            .header
            .entries()
            .get(*index)
            .is_some_and(|entry| !entry.has_stream);
        if is_empty && output.begin(*index)? {
            output.finish()?;
        }
    }

    for (folder, files) in archive
        .header
        .folders()
        .iter()
        .zip(files_by_folder(&archive.header))
    {
        let packed_count = folder.packed_streams.len().max(1);
        let packed_streams = packed_ranges
            .get(first_packed_stream..first_packed_stream + packed_count)
            .map(<[_]>::to_vec);
        first_packed_stream += packed_count;

        let Some(last_wanted) = files.iter().rposition(|file| is_wanted(file.entry_index)) else {
            continue;
        };
        let is_encrypted = is_encrypted(folder);
        let data_error = |error: io::Error| {
            if is_encrypted && error.raw_os_error().is_none() {
                ARCHIVE_ERROR_WRONG_PASSWORD.to_string()
            } else {
                read_error(error)
            }
        };
        let mismatch = || data_error(io::ErrorKind::InvalidData.into());
        let mut source = FolderDecoder {
            folder,
            packed_streams: packed_streams.ok_or_else(|| ARCHIVE_ERROR_CORRUPTED.to_string())?,
            file: archive.file.clone(),
            password: password.clone(),
        }
        .open()
        .map_err(|message| {
            if is_encrypted && password.is_some() && message == ARCHIVE_ERROR_CORRUPTED {
                ARCHIVE_ERROR_WRONG_PASSWORD.to_string()
            } else {
                message
            }
        })?;

        for file in &files[..=last_wanted] {
            let is_begun = is_wanted(file.entry_index) && output.begin(file.entry_index)?;
            let mut hasher = crc32fast::Hasher::new();
            let copied = if is_begun {
                copy_to_output(
                    &mut source,
                    output,
                    file.size,
                    |data| hasher.update(data),
                    data_error,
                )?
            } else {
                skip_bytes(&mut source, file.size, output, data_error)?
            };

            if copied != file.size {
                return Err(mismatch());
            }
            if is_begun {
                if file.crc.is_some_and(|crc| crc != hasher.finalize()) {
                    return Err(mismatch());
                }
                output.finish()?;
            }
        }
    }

    Ok(())
}
