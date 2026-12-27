// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use super::errors::ARCHIVE_ERROR_CORRUPTED;
use super::readers::compressed::open_decoder;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Codec {
    Gzip,
    Bzip2,
    Xz,
    Zstd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchiveFormat {
    Zip,
    SevenZip,
    Rar,
    Tar(Option<Codec>),
    /// One compressed file without an archive around it, like `notes.txt.gz`.
    Compressed(Codec),
}

/// Longer extensions come first, so `photos.tar.gz` isn't taken for a compressed `photos.tar`.
const EXTENSIONS: &[(&str, ArchiveFormat)] = &[
    ("tar.gz", ArchiveFormat::Tar(Some(Codec::Gzip))),
    ("tar.bz2", ArchiveFormat::Tar(Some(Codec::Bzip2))),
    ("tar.xz", ArchiveFormat::Tar(Some(Codec::Xz))),
    ("tar.zst", ArchiveFormat::Tar(Some(Codec::Zstd))),
    ("tgz", ArchiveFormat::Tar(Some(Codec::Gzip))),
    ("tbz2", ArchiveFormat::Tar(Some(Codec::Bzip2))),
    ("tbz", ArchiveFormat::Tar(Some(Codec::Bzip2))),
    ("txz", ArchiveFormat::Tar(Some(Codec::Xz))),
    ("tzst", ArchiveFormat::Tar(Some(Codec::Zstd))),
    ("tar", ArchiveFormat::Tar(None)),
    ("zip", ArchiveFormat::Zip),
    ("7z", ArchiveFormat::SevenZip),
    ("rar", ArchiveFormat::Rar),
    ("gz", ArchiveFormat::Compressed(Codec::Gzip)),
    ("bz2", ArchiveFormat::Compressed(Codec::Bzip2)),
    ("xz", ArchiveFormat::Compressed(Codec::Xz)),
    ("zst", ArchiveFormat::Compressed(Codec::Zstd)),
];

fn find_extension(name: &str) -> Option<(usize, ArchiveFormat)> {
    EXTENSIONS.iter().find_map(|(extension, format)| {
        let stem_length = name.len().checked_sub(extension.len() + 1)?;
        let suffix = name.as_bytes().get(stem_length..)?;

        (stem_length > 0
            && suffix[0] == b'.'
            && suffix[1..].eq_ignore_ascii_case(extension.as_bytes()))
        .then_some((stem_length, *format))
    })
}

pub fn format_from_name(name: &str) -> Option<ArchiveFormat> {
    find_extension(name).map(|(_, format)| format)
}

/// `photos.tar.gz` gives `photos` and `.tar.gz`.
pub fn split_archive_name(name: &str) -> (&str, &str) {
    match find_extension(name) {
        Some((stem_length, _)) => name.split_at(stem_length),
        None => match name.rfind('.') {
            Some(dot) if dot > 0 => name.split_at(dot),
            _ => (name, ""),
        },
    }
}

/// Documents like docx, jar or epub are zip files too, but they have a program of their own, so
/// the name decides here and not the content.
pub fn is_archive_file_name(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| format_from_name(&name.to_string_lossy()).is_some())
}

fn codec_from_signature(header: &[u8]) -> Option<Codec> {
    [
        (&b"\x1F\x8B"[..], Codec::Gzip),
        (b"BZh", Codec::Bzip2),
        (b"\xFD7zXZ\0", Codec::Xz),
        (b"\x28\xB5\x2F\xFD", Codec::Zstd),
    ]
    .into_iter()
    .find_map(|(signature, codec)| header.starts_with(signature).then_some(codec))
}

fn is_tar_header(block: &[u8]) -> bool {
    let Some(block) = block.first_chunk::<512>() else {
        return false;
    };
    let checksum_field = &block[148..156];
    let digits: String = checksum_field
        .iter()
        .map(|byte| *byte as char)
        .skip_while(|character| *character == ' ')
        .take_while(|character| character.is_digit(8))
        .collect();
    let Ok(stored) = u32::from_str_radix(&digits, 8) else {
        return false;
    };
    let actual: u32 = block
        .iter()
        .enumerate()
        .map(|(position, byte)| {
            if (148..156).contains(&position) {
                b' ' as u32
            } else {
                *byte as u32
            }
        })
        .sum();

    stored == actual
}

fn read_block(reader: &mut dyn Read) -> Vec<u8> {
    let mut block = Vec::with_capacity(512);
    let _ = reader.take(512).read_to_end(&mut block);
    block
}

/// The content decides, because files are often renamed. The name helps only where the content
/// says nothing, like in an empty or damaged archive.
pub fn detect_format(path: &Path) -> Result<ArchiveFormat, String> {
    let mut file =
        File::open(path).map_err(|error| format!("Failed to open the archive: {error}"))?;
    let header = read_block(&mut file);
    let named = path
        .file_name()
        .and_then(|name| format_from_name(&name.to_string_lossy()));

    if header.starts_with(b"PK\x03\x04") || header.starts_with(b"PK\x05\x06") {
        return Ok(ArchiveFormat::Zip);
    }
    if header.starts_with(b"7z\xBC\xAF\x27\x1C") {
        return Ok(ArchiveFormat::SevenZip);
    }
    if header.starts_with(b"Rar!\x1A\x07") {
        return Ok(ArchiveFormat::Rar);
    }
    if let Some(codec) = codec_from_signature(&header) {
        let is_tar = open_decoder(path, codec, None)
            .map(|mut decoder| is_tar_header(&read_block(&mut decoder)))
            .unwrap_or(false)
            || matches!(named, Some(ArchiveFormat::Tar(_)));

        return Ok(if is_tar {
            ArchiveFormat::Tar(Some(codec))
        } else {
            ArchiveFormat::Compressed(codec)
        });
    }
    if is_tar_header(&header) {
        return Ok(ArchiveFormat::Tar(None));
    }

    match named {
        // Both can start with a program that unpacks them.
        Some(format @ (ArchiveFormat::Zip | ArchiveFormat::Rar)) => Ok(format),
        Some(ArchiveFormat::Tar(None)) if header.iter().all(|byte| *byte == 0) => {
            Ok(ArchiveFormat::Tar(None))
        }
        _ => Err(ARCHIVE_ERROR_CORRUPTED.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_with_two_extensions_are_split_as_one() {
        for (name, stem, extension) in [
            ("photos.tar.gz", "photos", ".tar.gz"),
            ("photos.2024.TAR.XZ", "photos.2024", ".TAR.XZ"),
            ("photos.tgz", "photos", ".tgz"),
            ("photos.zip", "photos", ".zip"),
            ("notes.txt.gz", "notes.txt", ".gz"),
            (".tar.gz", ".tar", ".gz"),
            ("tar", "tar", ""),
            ("фото.7z", "фото", ".7z"),
        ] {
            assert_eq!(split_archive_name(name), (stem, extension), "{name}");
        }
    }

    #[test]
    fn documents_are_not_archives_by_name() {
        for name in [
            "report.docx",
            "app.jar",
            "app.apk",
            "book.epub",
            "zip",
            ".zip",
        ] {
            assert!(!is_archive_file_name(Path::new(name)), "{name}");
        }
        assert!(is_archive_file_name(Path::new("/a/b.TAR.ZST")));
    }
}
