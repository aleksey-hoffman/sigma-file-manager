// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::cell::Cell;
use std::collections::HashSet;
use std::fs::{self, File, Metadata};
use std::io::{self, BufWriter, Read};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::CompressionMethod;
use zip::ZipWriter;

use crate::utils::{normalize_path, path_entry_exists};

use super::errors::{write_error, ARCHIVE_ERROR_DESTINATION_INSIDE_SELECTED_FOLDER};
use super::format::{format_from_name, split_archive_name, ArchiveFormat, Codec};
use super::jobs::ProgressSink;
use super::times::{local_date_time, to_file_time};

const SEVEN_ZIP_LEVEL: u32 = 5;
const ZIP64_THRESHOLD: u64 = u32::MAX as u64;

fn path_to_zip_entry_path(path: &Path) -> String {
    normalize_path(&path.to_string_lossy())
}

fn is_stored_as_link(path: &Path) -> bool {
    path.is_symlink() && !path.is_file()
}

fn build_archive_entries(sources: &[PathBuf]) -> Result<Vec<(PathBuf, String)>, String> {
    let mut result: Vec<(PathBuf, String)> = Vec::new();

    for source in sources {
        if source.is_file() {
            let name = source
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| "Invalid file name".to_string())?;
            let zip_path = path_to_zip_entry_path(Path::new(name));
            result.push((source.clone(), zip_path));
        } else if source.is_dir() {
            let root_name = source
                .file_name()
                .and_then(|value| value.to_str())
                .ok_or_else(|| "Invalid directory name".to_string())?;
            let root_zip = path_to_zip_entry_path(Path::new(root_name));

            for walk_entry in WalkDir::new(source).follow_links(false).into_iter() {
                let walk_entry = walk_entry.map_err(|error| error.to_string())?;
                let entry_path = walk_entry.path();
                let relative = entry_path
                    .strip_prefix(source)
                    .map_err(|error| error.to_string())?;

                let zip_path = if relative.as_os_str().is_empty() {
                    format!("{}/", root_zip)
                } else if walk_entry.file_type().is_dir() {
                    format!("{}/{}/", root_zip, path_to_zip_entry_path(relative))
                } else {
                    format!("{}/{}", root_zip, path_to_zip_entry_path(relative))
                };

                result.push((entry_path.to_path_buf(), zip_path));
            }
        }
    }

    let mut seen = HashSet::new();
    for (_, zip_path) in &result {
        if !seen.insert(zip_path.clone()) {
            return Err(format!("Duplicate entry name in archive: {}", zip_path));
        }
    }

    Ok(result)
}

/// Stops the reading when the job is cancelled and keeps track of the progress.
struct SourceReader<'a, R> {
    source: R,
    sink: Option<&'a ProgressSink>,
    progress: &'a CompressProgress<'a>,
}

struct CompressProgress<'a> {
    sink: Option<&'a ProgressSink>,
    total_bytes: u64,
    read_bytes: Cell<u64>,
    last_percent: Cell<Option<u32>>,
    name: std::cell::RefCell<String>,
}

impl CompressProgress<'_> {
    fn add(&self, read_bytes: u64) {
        let Some(sink) = self.sink else {
            return;
        };
        self.read_bytes.set(self.read_bytes.get() + read_bytes);
        // The last percent is for the end of the archive, which is written after the files.
        let percent = (self.read_bytes.get() as u128 * 99)
            .checked_div(self.total_bytes as u128)
            .unwrap_or(0)
            .min(99) as u32;

        if self.last_percent.get() != Some(percent) {
            self.last_percent.set(Some(percent));
            sink.report(percent, self.name.borrow().clone());
        }
    }
}

impl<R: Read> Read for SourceReader<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self
            .sink
            .is_some_and(|sink| sink.check_cancelled().is_err())
        {
            return Err(io::Error::other("cancelled"));
        }
        let read_count = self.source.read(buffer)?;
        self.progress.add(read_count as u64);
        Ok(read_count)
    }
}

enum ArchiveWriter {
    Zip(Box<ZipWriter<File>>),
    SevenZip(Box<zesven::Writer<BufWriter<File>>>),
    TarGz(Box<tar::Builder<flate2::write::GzEncoder<BufWriter<File>>>>),
}

fn seven_zip_error(error: zesven::Error) -> String {
    match error {
        zesven::Error::Io(error) => write_error(error),
        error => format!("Failed to add to the archive: {error}"),
    }
}

fn seven_zip_path(path: &str) -> Result<zesven::ArchivePath, String> {
    zesven::ArchivePath::new(path.trim_end_matches('/'))
        .map_err(|_| format!("This name can't be stored in a 7z archive: {path}"))
}

fn seven_zip_meta(metadata: &Metadata) -> zesven::write::EntryMeta {
    let mut meta = if metadata.is_dir() {
        zesven::write::EntryMeta::directory()
    } else {
        zesven::write::EntryMeta::file(metadata.len())
    };
    meta.modification_time = metadata.modified().ok().and_then(to_file_time);

    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        meta.attributes = Some(metadata.file_attributes());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        const DIRECTORY: u32 = 0x10;
        const ARCHIVE: u32 = 0x20;
        const HAS_UNIX_MODE: u32 = 0x8000;
        let kind = if metadata.is_dir() {
            DIRECTORY
        } else {
            ARCHIVE
        };
        meta.attributes = Some((metadata.mode() << 16) | HAS_UNIX_MODE | kind);
    }
    meta
}

fn tar_header(metadata: &Metadata, entry_type: tar::EntryType, size: u64) -> tar::Header {
    let mut header = tar::Header::new_gnu();
    header.set_metadata_in_mode(metadata, tar::HeaderMode::Complete);
    header.set_entry_type(entry_type);
    // Names and numbers of the accounts say nothing on another computer.
    header.set_uid(0);
    header.set_gid(0);
    header.set_size(size);
    header
}

impl ArchiveWriter {
    fn new(file: File, format: ArchiveFormat) -> Result<Self, String> {
        Ok(match format {
            ArchiveFormat::SevenZip => {
                let options = zesven::WriteOptions::new()
                    .level_clamped(SEVEN_ZIP_LEVEL)
                    .solid();
                Self::SevenZip(Box::new(
                    zesven::Writer::create(BufWriter::new(file))
                        .map_err(seven_zip_error)?
                        .options(options),
                ))
            }
            ArchiveFormat::Tar(_) => Self::TarGz(Box::new(tar::Builder::new(
                flate2::write::GzEncoder::new(BufWriter::new(file), flate2::Compression::default()),
            ))),
            _ => Self::Zip(Box::new(ZipWriter::new(file))),
        })
    }

    fn zip_options(metadata: Option<&Metadata>) -> SimpleFileOptions {
        let modified = metadata
            .and_then(|metadata| metadata.modified().ok())
            .map(local_date_time)
            .and_then(|time| {
                zip::DateTime::from_date_and_time(
                    u16::try_from(time.year).ok()?,
                    time.month as u8,
                    time.day as u8,
                    time.hour as u8,
                    time.minute as u8,
                    time.second as u8,
                )
                .ok()
            });
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        let options = match modified {
            Some(modified) => options.last_modified_time(modified),
            None => options,
        };
        options.large_file(metadata.is_some_and(|metadata| metadata.len() >= ZIP64_THRESHOLD))
    }

    fn add_folder(&mut self, entry_path: &str, metadata: &Metadata) -> Result<(), String> {
        match self {
            Self::Zip(writer) => writer
                .add_directory(entry_path, Self::zip_options(Some(metadata)))
                .map_err(|error| format!("Failed to add directory to zip: {}", error)),
            Self::SevenZip(writer) => writer
                .add_directory(seven_zip_path(entry_path)?, seven_zip_meta(metadata))
                .map_err(seven_zip_error),
            Self::TarGz(writer) => writer
                .append_data(
                    &mut tar_header(metadata, tar::EntryType::Directory, 0),
                    entry_path,
                    io::empty(),
                )
                .map_err(write_error),
        }
    }

    fn add_link(
        &mut self,
        entry_path: &str,
        target: &Path,
        metadata: &Metadata,
    ) -> Result<(), String> {
        let stored_target = path_to_zip_entry_path(target);

        match self {
            Self::Zip(writer) => writer
                .add_symlink(entry_path, stored_target, Self::zip_options(None))
                .map_err(|error| format!("Failed to add link to zip: {}", error)),
            Self::SevenZip(writer) => {
                let mut meta = zesven::write::EntryMeta::file(stored_target.len() as u64);
                meta.modification_time = metadata.modified().ok().and_then(to_file_time);
                meta.attributes = Some((0o120777 << 16) | 0x8000 | 0x20);
                writer
                    .add_stream(
                        seven_zip_path(entry_path)?,
                        &mut stored_target.as_bytes(),
                        meta,
                    )
                    .map_err(seven_zip_error)
            }
            Self::TarGz(writer) => writer
                .append_link(
                    &mut tar_header(metadata, tar::EntryType::Symlink, 0),
                    entry_path,
                    stored_target,
                )
                .map_err(write_error),
        }
    }

    fn add_file(
        &mut self,
        entry_path: &str,
        metadata: &Metadata,
        source: &mut dyn Read,
    ) -> Result<(), String> {
        match self {
            Self::Zip(writer) => {
                writer
                    .start_file(entry_path, Self::zip_options(Some(metadata)))
                    .map_err(|error| format!("Failed to start zip entry: {}", error))?;
                io::copy(source, writer).map_err(write_error)?;
                Ok(())
            }
            Self::SevenZip(writer) => writer
                .add_stream(
                    seven_zip_path(entry_path)?,
                    source,
                    seven_zip_meta(metadata),
                )
                .map_err(seven_zip_error),
            Self::TarGz(writer) => {
                // The size comes before the content, so a file that changes meanwhile must not
                // give more or less than that.
                let mut content = source.take(metadata.len());
                writer
                    .append_data(
                        &mut tar_header(metadata, tar::EntryType::Regular, metadata.len()),
                        entry_path,
                        &mut content,
                    )
                    .map_err(write_error)?;
                if content.limit() > 0 {
                    return Err(format!("{entry_path} changed while it was compressed"));
                }
                Ok(())
            }
        }
    }

    fn finish(self) -> Result<(), String> {
        match self {
            Self::Zip(writer) => writer
                .finish()
                .map(drop)
                .map_err(|error| format!("Failed to finalize zip: {}", error)),
            Self::SevenZip(writer) => {
                let (_, output) = writer.finish_into_inner().map_err(seven_zip_error)?;
                output
                    .into_inner()
                    .map(drop)
                    .map_err(|error| write_error(error.into_error()))
            }
            Self::TarGz(writer) => writer
                .into_inner()
                .and_then(flate2::write::GzEncoder::finish)
                .and_then(|output| output.into_inner().map_err(|error| error.into_error()))
                .map(drop)
                .map_err(write_error),
        }
    }
}

fn add_entry(
    writer: &mut ArchiveWriter,
    disk_path: &Path,
    entry_path: &str,
    progress: &CompressProgress<'_>,
) -> Result<(), String> {
    if is_stored_as_link(disk_path) {
        let target =
            fs::read_link(disk_path).map_err(|error| format!("Failed to read link: {}", error))?;
        let metadata = fs::symlink_metadata(disk_path).map_err(|error| error.to_string())?;
        return writer.add_link(entry_path.trim_end_matches('/'), &target, &metadata);
    }
    if entry_path.ends_with('/') {
        let metadata = fs::metadata(disk_path).map_err(|error| error.to_string())?;
        return writer.add_folder(entry_path, &metadata);
    }

    let source = File::open(disk_path).map_err(|error| error.to_string())?;
    let metadata = source.metadata().map_err(|error| error.to_string())?;
    writer.add_file(
        entry_path,
        &metadata,
        &mut SourceReader {
            source,
            sink: progress.sink,
            progress,
        },
    )
}

/// The format comes from the name of the destination. A name without a known one gives a zip.
fn output_format(destination: &Path) -> ArchiveFormat {
    let name = destination
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();

    match format_from_name(&name) {
        Some(ArchiveFormat::SevenZip) => ArchiveFormat::SevenZip,
        Some(ArchiveFormat::Tar(Some(Codec::Gzip))) => ArchiveFormat::Tar(Some(Codec::Gzip)),
        _ => ArchiveFormat::Zip,
    }
}

/// Returns the path of the archive. It gets another name if there is something at `destination`.
pub fn create_archive_from_sources(
    source_paths: &[PathBuf],
    destination: &Path,
    sink: Option<&ProgressSink>,
) -> Result<PathBuf, String> {
    if source_paths.is_empty() {
        return Err("No sources to compress".to_string());
    }

    let mut canonical_sources = Vec::new();
    for path in source_paths {
        let canonical = path
            .canonicalize()
            .map_err(|error| format!("Failed to resolve path: {}", error))?;
        if !canonical.exists() {
            return Err(format!("Path does not exist: {}", canonical.display()));
        }
        canonical_sources.push(canonical);
    }

    let dest_path = destination.to_path_buf();
    let parent = dest_path
        .parent()
        .ok_or_else(|| "Invalid destination path".to_string())?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;

    let parent_canonical = parent
        .canonicalize()
        .map_err(|error| format!("Failed to resolve destination folder: {}", error))?;
    let dest_canonical = parent_canonical.join(
        dest_path
            .file_name()
            .ok_or_else(|| "Invalid destination file name".to_string())?,
    );

    for source in &canonical_sources {
        if source == &dest_canonical {
            return Err("Cannot compress the archive into itself".to_string());
        }
        if source.is_dir() && dest_canonical.starts_with(source) {
            return Err(ARCHIVE_ERROR_DESTINATION_INSIDE_SELECTED_FOLDER.to_string());
        }
    }

    let entries = build_archive_entries(&canonical_sources)?;
    let progress = CompressProgress {
        sink,
        total_bytes: entries
            .iter()
            .filter(|(_, entry_path)| !entry_path.ends_with('/'))
            .filter_map(|(disk_path, _)| fs::metadata(disk_path).ok())
            .map(|metadata| metadata.len())
            .sum(),
        read_bytes: Cell::new(0),
        last_percent: Cell::new(None),
        name: Default::default(),
    };

    let (outfile, dest_path) =
        create_archive_file(&dest_path).map_err(|error| error.to_string())?;
    let result = (|| -> Result<(), String> {
        let mut writer = ArchiveWriter::new(outfile, output_format(&dest_path))?;

        for (disk_path, entry_path) in entries {
            if let Some(progress_sink) = sink {
                progress_sink.check_cancelled()?;
            }
            progress.name.replace(entry_path.clone());
            progress.add(0);
            add_entry(&mut writer, &disk_path, &entry_path, &progress)?;
        }

        writer.finish()
    })();

    if result.is_err() {
        let _ = fs::remove_file(&dest_path);
    }

    // A cancelled job stops the reading, which looks like a failed drive to the writer.
    if let (Err(_), Some(progress_sink)) = (&result, sink) {
        progress_sink.check_cancelled()?;
    }
    result.map(|()| dest_path)
}

/// Another job can take the name while the files are counted, so the next free one is used then.
fn create_archive_file(base: &Path) -> std::io::Result<(File, PathBuf)> {
    const MAX_ATTEMPTS: usize = 20;

    for _ in 0..MAX_ATTEMPTS {
        let path = unique_archive_destination(base);
        match File::options().write(true).create_new(true).open(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            result => return result.map(|file| (file, path)),
        }
    }
    Err(std::io::ErrorKind::AlreadyExists.into())
}

pub fn unique_archive_destination(base: &Path) -> PathBuf {
    if !path_entry_exists(base) {
        return base.to_path_buf();
    }

    let name = base.file_name().unwrap_or_default().to_string_lossy();
    let (stem, extension) = split_archive_name(&name);
    (1u32..)
        .map(|index| base.with_file_name(format!("{stem} ({index}){extension}")))
        .find(|candidate| !path_entry_exists(candidate))
        .unwrap_or_else(|| base.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[cfg(unix)]
    fn create_link(target: &Path, link: &Path, _is_dir: bool) -> std::io::Result<()> {
        std::os::unix::fs::symlink(target, link)
    }

    #[cfg(windows)]
    fn create_link(target: &Path, link: &Path, is_dir: bool) -> std::io::Result<()> {
        if is_dir {
            std::os::windows::fs::symlink_dir(target, link)
        } else {
            std::os::windows::fs::symlink_file(target, link)
        }
    }

    #[test]
    fn folder_with_broken_and_directory_links_is_compressed() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("project");
        fs::create_dir_all(source.join("real")).unwrap();
        fs::write(source.join("real").join("notes.txt"), b"notes").unwrap();

        let links_created = create_link(Path::new("missing.txt"), &source.join("broken"), false)
            .is_ok()
            && create_link(Path::new("real"), &source.join("linked"), true).is_ok()
            && create_link(
                &source.join("real").join("notes.txt"),
                &source.join("file-link"),
                false,
            )
            .is_ok();
        if !links_created {
            return;
        }

        let zip_path = temp.path().join("project.zip");
        create_archive_from_sources(std::slice::from_ref(&source), &zip_path, None).unwrap();

        let mut archive = zip::ZipArchive::new(fs::File::open(&zip_path).unwrap()).unwrap();
        for (name, expected_link, expected_content) in [
            ("project/broken", true, "missing.txt"),
            ("project/linked", true, "real"),
            ("project/file-link", false, "notes"),
            ("project/real/notes.txt", false, "notes"),
        ] {
            let mut entry = archive.by_name(name).unwrap();
            let mut content = String::new();
            entry.read_to_string(&mut content).unwrap();
            assert_eq!(entry.is_symlink(), expected_link, "{name}");
            assert_eq!(content, expected_content, "{name}");
        }
    }

    #[test]
    fn archives_that_are_made_together_never_take_each_others_name() {
        for _ in 0..20 {
            let temp = tempfile::tempdir().unwrap();
            let zip_path = temp.path().join("project.zip");
            let start = std::sync::Barrier::new(4);

            std::thread::scope(|scope| {
                for index in 0..4 {
                    let source = temp.path().join(format!("{index}.txt"));
                    fs::write(&source, index.to_string()).unwrap();
                    let (start, zip_path) = (&start, &zip_path);
                    scope.spawn(move || {
                        start.wait();
                        let path = create_archive_from_sources(&[source], zip_path, None).unwrap();
                        let mut archive =
                            zip::ZipArchive::new(fs::File::open(path).unwrap()).unwrap();
                        assert!(archive.by_name(&format!("{index}.txt")).is_ok());
                    });
                }
            });

            let archives = fs::read_dir(temp.path())
                .unwrap()
                .filter(|entry| {
                    let path = entry.as_ref().unwrap().path();
                    path.extension().is_some_and(|extension| extension == "zip")
                })
                .count();
            assert_eq!(archives, 4);
        }
    }

    #[cfg(unix)]
    #[test]
    fn failed_compression_leaves_no_archive() {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("project");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join("a.txt"), b"a").unwrap();
        let _socket = std::os::unix::net::UnixListener::bind(source.join("socket")).unwrap();

        let zip_path = temp.path().join("project.zip");
        assert!(create_archive_from_sources(&[source], &zip_path, None).is_err());
        assert!(!zip_path.exists());
    }
}
