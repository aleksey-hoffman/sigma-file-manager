// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{Read, Seek, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant, UNIX_EPOCH};

use crate::disk_space;
use crate::file_operations::ConflictItem;
use crate::web_mark::WebMark;

use super::errors::{
    write_error, ARCHIVE_ERROR_CORRUPTED, ARCHIVE_ERROR_NOT_ENOUGH_SPACE,
    ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS, ARCHIVE_ERROR_PASSWORD_REQUIRED,
    ARCHIVE_ERROR_UNSAFE_PATH, ARCHIVE_ERROR_UNSUPPORTED,
};
use super::extract_output::{
    find_output_conflicts, ConflictResolutions, ExtractionRollback, OutputResolver, PlannedEntry,
};
use super::jobs::ProgressSink;
use super::listing::{guard_decoder, read_listing, ArchiveListing};
use super::readers::{self, EntryOutput};

const IO_COPY_CHUNK_BYTES: usize = 256 * 1024;
const SPACE_CHECK_INTERVAL_BYTES: u64 = 64 * 1024 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

pub fn is_safe_archive_relative_path(path: &Path) -> bool {
    path.components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
}

/// Returns the one top-level folder that holds every entry, or `None` if there is no such folder.
pub fn shared_root_directory<I>(entries: I) -> Option<PathBuf>
where
    I: IntoIterator<Item = (PathBuf, bool)>,
{
    let mut root_dir: Option<PathBuf> = None;
    let mut has_nested_entry = false;

    for (entry_path, entry_is_dir) in entries {
        let mut components = entry_path.components();
        let Some(first_component) = components.next() else {
            continue;
        };
        let entry_is_nested = components.next().is_some();

        if !entry_is_nested && !entry_is_dir {
            return None;
        }

        let first_component_path = Path::new(first_component.as_os_str());
        match &root_dir {
            Some(existing_root) if existing_root.as_path() != first_component_path => return None,
            Some(_) => {}
            None => root_dir = Some(first_component_path.to_path_buf()),
        }

        has_nested_entry |= entry_is_nested;
    }

    root_dir.filter(|_| has_nested_entry)
}

/// Keeps only the rwx permission bits of an archive entry, so setuid, setgid and sticky bits
/// from an archive are never applied to extracted files.
#[cfg(unix)]
pub fn safe_unix_mode(mode: u32) -> u32 {
    mode & 0o777
}

pub fn copy_with_periodic_cancel<R: Read + ?Sized, W: Write + ?Sized>(
    reader: &mut R,
    writer: &mut W,
    sink: Option<&ProgressSink>,
) -> Result<(), String> {
    let mut buffer = vec![0u8; IO_COPY_CHUNK_BYTES];
    loop {
        if let Some(progress_sink) = sink {
            progress_sink.check_cancelled()?;
        }
        let read_count = reader
            .read(&mut buffer)
            .map_err(|error| format!("Failed to read data: {}", error))?;
        if read_count == 0 {
            break;
        }
        writer
            .write_all(&buffer[..read_count])
            .map_err(write_error)?;
    }
    Ok(())
}

/// For extensions, which read the error as it is.
pub fn extract_zip_to_directory(
    zip_path: &Path,
    dest_dir: &Path,
    password: Option<&[u8]>,
    encoding: Option<&str>,
) -> Result<(), String> {
    extract_archive(
        zip_path,
        dest_dir,
        ExtractOptions {
            password,
            encoding,
            root_folder: RootFolder::Strip,
            keeps_times: false,
            selection: None,
            conflict_resolutions: None,
            sink: None,
        },
    )
    .map_err(|message| match message.as_str() {
        ARCHIVE_ERROR_UNSAFE_PATH => "Zip contains unsafe path entry".to_string(),
        ARCHIVE_ERROR_CORRUPTED => "Failed to read zip archive: it is damaged".to_string(),
        ARCHIVE_ERROR_PASSWORD_REQUIRED => {
            "Failed to read zip entry: a password is needed".to_string()
        }
        ARCHIVE_ERROR_UNSUPPORTED => {
            "Failed to read zip archive: it uses an unsupported feature".to_string()
        }
        ARCHIVE_ERROR_NOT_ENOUGH_SPACE => "Not enough space on the drive".to_string(),
        _ => message,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RootFolder {
    Keep,
    Strip,
}

/// Files and folders inside of the archive, picked by the user. They all are in `base`, and that
/// part of their path is left out in the destination.
pub struct Selection {
    pub base: PathBuf,
    pub paths: HashSet<PathBuf>,
}

impl Selection {
    fn output_path(&self, path: &Path) -> Option<PathBuf> {
        path.ancestors()
            .any(|ancestor| self.paths.contains(ancestor))
            .then(|| path.strip_prefix(&self.base).ok().map(Path::to_path_buf))
            .flatten()
    }
}

pub struct ExtractOptions<'a> {
    pub password: Option<&'a [u8]>,
    pub encoding: Option<&'a str>,
    pub root_folder: RootFolder,
    pub keeps_times: bool,
    pub selection: Option<&'a Selection>,
    pub conflict_resolutions: Option<&'a ConflictResolutions>,
    pub sink: Option<&'a ProgressSink>,
}

/// Windows takes some signs in a name for something else: a colon starts a hidden stream, and a
/// dot at the end disappears.
fn windows_file_name(name: &str) -> String {
    const RESERVED: [&str; 6] = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"];

    let mut safe_name: String = name
        .chars()
        .map(|character| match character {
            '<' | '>' | ':' | '"' | '|' | '?' | '*' | '/' | '\\' => '_',
            character if character.is_control() => '_',
            character => character,
        })
        .collect();
    if safe_name.ends_with(['.', ' ']) {
        safe_name.pop();
        safe_name.push('_');
    }

    let stem = safe_name
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end()
        .to_ascii_uppercase();
    let is_numbered_device = ["COM", "LPT"]
        .iter()
        .filter_map(|device| stem.strip_prefix(device))
        .any(|number| {
            matches!(number.as_bytes(), [b'0'..=b'9']) || matches!(number, "¹" | "²" | "³")
        });
    if RESERVED.contains(&stem.as_str()) || is_numbered_device {
        safe_name.insert(0, '_');
    }
    safe_name
}

fn windows_path(path: &Path) -> PathBuf {
    path.iter()
        .map(|name| windows_file_name(&name.to_string_lossy()))
        .collect()
}

pub fn writable_path(path: PathBuf) -> PathBuf {
    if cfg!(windows) {
        windows_path(&path)
    } else {
        path
    }
}

fn plan_entries(
    listing: &ArchiveListing,
    encoding: Option<&str>,
    root_folder: RootFolder,
    selection: Option<&Selection>,
) -> Result<Vec<PlannedEntry>, String> {
    let mut entries = Vec::with_capacity(listing.entries.len());

    for (archive_index, entry) in listing.entries.iter().enumerate() {
        let relative_path = match selection {
            // The user can't have picked an unsafe entry, so it doesn't spoil the others.
            Some(selection) => match entry
                .relative_path(encoding)
                .ok()
                .and_then(|path| selection.output_path(&path))
            {
                Some(path) => path,
                None => continue,
            },
            None => entry.relative_path(encoding)?,
        };
        entries.push(PlannedEntry {
            relative_path,
            is_dir: entry.is_dir,
            size: entry.size.unwrap_or(0),
            archive_index,
        });
    }

    if root_folder == RootFolder::Strip {
        let entry_paths: Vec<_> = entries
            .iter()
            .map(|entry| (entry.relative_path.clone(), entry.is_dir))
            .collect();
        if let Some(root) = shared_root_directory(entry_paths) {
            for entry in &mut entries {
                if let Ok(relative_path) = entry.relative_path.strip_prefix(&root) {
                    entry.relative_path = relative_path.to_path_buf();
                }
            }
        }
    }

    entries.retain(|entry| !entry.relative_path.as_os_str().is_empty());
    keep_newest_duplicates(&mut entries, listing);
    if cfg!(windows) {
        use_windows_names(&mut entries);
    }
    Ok(entries)
}

/// Different names can become the same one, like `a?` and `a*`. No file may take the place of
/// another then, so the later one gets a number.
fn use_windows_names(entries: &mut [PlannedEntry]) {
    let mut taken = HashSet::with_capacity(entries.len());
    let mut changed_files = Vec::new();
    for (position, entry) in entries.iter_mut().enumerate() {
        let path = windows_path(&entry.relative_path);
        if path != entry.relative_path && !entry.is_dir {
            changed_files.push(position);
        } else {
            taken.insert(path.clone());
        }
        entry.relative_path = path;
    }

    for position in changed_files {
        let path = &mut entries[position].relative_path;
        let original = path.clone();
        let mut number = 2;
        while !taken.insert(path.clone()) {
            *path = numbered_path(&original, number);
            number += 1;
        }
    }
}

fn numbered_path(path: &Path, number: usize) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let extension = path
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();
    path.with_file_name(format!("{stem} ({number}){extension}"))
}

/// A tar that was added to can hold a file several times. The last one is the current one.
fn keep_newest_duplicates(entries: &mut Vec<PlannedEntry>, listing: &ArchiveListing) {
    // On Windows, `c:d` already has the path `c_d` here, but it's not the same file as `c_d`.
    let key = |entry: &PlannedEntry| {
        let has_colon = listing.entries[entry.archive_index].name.contains(':');
        (entry.relative_path.clone(), entry.is_dir, has_colon)
    };
    let mut last_positions = HashMap::with_capacity(entries.len());
    for (position, entry) in entries.iter().enumerate() {
        last_positions.insert(key(entry), position);
    }
    if last_positions.len() == entries.len() {
        return;
    }

    let mut position = 0;
    entries.retain(|entry| {
        let is_last = last_positions[&key(entry)] == position;
        position += 1;
        is_last
    });
}

pub fn list_extract_conflicts(
    archive_path: &Path,
    dest_dir: &Path,
    options: &ExtractOptions<'_>,
) -> Result<Vec<ConflictItem>, String> {
    let archive = read_listing(archive_path, options.password)?;
    let entries = plan_entries(
        &archive.listing,
        options.encoding,
        options.root_folder,
        options.selection,
    )?;

    Ok(find_output_conflicts(&entries, dest_dir)
        .into_iter()
        .map(|conflict| {
            ConflictItem::for_archive_entry(
                archive_path,
                &conflict.relative_path,
                conflict.source_is_dir,
                conflict.source_size,
                &dest_dir.join(&conflict.relative_path),
            )
        })
        .collect())
}

struct OpenOutput {
    file: fs::File,
    path: PathBuf,
    position: usize,
    written: u64,
}

/// Writes the entries that a reader hands over.
struct Extraction<'a> {
    listing: &'a ArchiveListing,
    entries: &'a [PlannedEntry],
    /// Entries by the one that holds their content. Hard links share it.
    entries_by_content: HashMap<usize, Vec<usize>>,
    resolver: OutputResolver<'a>,
    // Dropped before the rollback, because Windows can't remove the folder of an open file.
    current: Option<OpenOutput>,
    rollback: ExtractionRollback,
    dest_dir: &'a Path,
    web_mark: Option<WebMark>,
    keeps_times: bool,
    sink: Option<&'a ProgressSink>,
    waiting: Vec<usize>,
    total_bytes: Option<u64>,
    written_bytes: u64,
    unchecked_bytes: u64,
    last_report: Option<(u32, Instant)>,
}

impl Extraction<'_> {
    fn report(&mut self, percent: u32) {
        let Some(sink) = self.sink else {
            return;
        };
        let is_due = self.last_report.is_none_or(|(last_percent, reported_at)| {
            last_percent != percent || reported_at.elapsed() >= PROGRESS_INTERVAL
        });

        if is_due {
            let name = self
                .current
                .as_ref()
                .map(|output| &self.entries[output.position].relative_path);
            sink.report(
                percent,
                name.map(|path| path.display().to_string())
                    .unwrap_or_default(),
            );
            self.last_report = Some((percent, Instant::now()));
        }
    }

    fn report_written(&mut self) {
        if let Some(total_bytes) = self.total_bytes {
            let percent = (self.written_bytes as u128 * 100)
                .checked_div(total_bytes as u128)
                .unwrap_or(100)
                .min(100);
            self.report(percent as u32);
        }
    }

    fn create_file(&mut self, position: usize) -> Result<Option<OpenOutput>, String> {
        let relative_path = &self.entries[position].relative_path;
        let Some(path) = self
            .resolver
            .resolve_file(relative_path, &mut self.rollback)?
        else {
            return Ok(None);
        };
        let file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|error| {
                if error.kind() == std::io::ErrorKind::AlreadyExists {
                    ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS.to_string()
                } else {
                    format!("Failed to create file: {}", error)
                }
            })?;
        self.rollback.track_file(&path);

        if let Some(mark) = &self.web_mark {
            mark.write_to(&path)
                .map_err(|error| format!("Failed to mark a downloaded file: {}", error))?;
        }

        Ok(Some(OpenOutput {
            file,
            path,
            position,
            written: 0,
        }))
    }

    fn apply_metadata(&self, output: &OpenOutput) -> Result<(), String> {
        let entry = &self.listing.entries[self.entries[output.position].archive_index];

        if self.keeps_times {
            if let Some(modified_ms) = entry.modified_ms {
                // Some drives can't keep every date. The content matters more.
                let _ = output
                    .file
                    .set_modified(UNIX_EPOCH + Duration::from_millis(modified_ms));
            }
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            // Links are written as regular files holding the link target, so an archive can never
            // place a link that points outside the destination.
            if let Some(mode) = entry.unix_mode.filter(|_| !entry.is_link) {
                output
                    .file
                    .set_permissions(fs::Permissions::from_mode(safe_unix_mode(mode)))
                    .map_err(|error| format!("Failed to set file permissions: {}", error))?;
            }
        }

        Ok(())
    }

    /// Only for content of an unknown size. Everything else is compared with the free space before
    /// the first file is written.
    fn check_free_space(&mut self, written_bytes: u64) -> Result<(), String> {
        if self.total_bytes.is_some() {
            return Ok(());
        }
        self.unchecked_bytes += written_bytes;
        if self.unchecked_bytes < SPACE_CHECK_INTERVAL_BYTES {
            return Ok(());
        }
        self.unchecked_bytes = 0;

        if disk_space::available_bytes(self.dest_dir)
            .is_some_and(|available| available < SPACE_CHECK_INTERVAL_BYTES * 2)
        {
            return Err(ARCHIVE_ERROR_NOT_ENOUGH_SPACE.to_string());
        }
        Ok(())
    }
}

impl EntryOutput for Extraction<'_> {
    fn begin(&mut self, index: usize) -> Result<bool, String> {
        let mut positions = self
            .entries_by_content
            .remove(&index)
            .unwrap_or_default()
            .into_iter();

        for position in positions.by_ref() {
            if let Some(output) = self.create_file(position)? {
                self.current = Some(output);
                self.waiting = positions.collect();
                self.report_written();
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn write(&mut self, data: &[u8]) -> Result<(), String> {
        let Some(output) = &mut self.current else {
            return Ok(());
        };
        let entry = &self.listing.entries[self.entries[output.position].archive_index];
        output.written += data.len() as u64;

        if entry.size.is_some_and(|size| output.written > size) {
            return Err(ARCHIVE_ERROR_CORRUPTED.to_string());
        }
        output.file.write_all(data).map_err(write_error)?;
        self.written_bytes += data.len() as u64;
        self.check_free_space(data.len() as u64)?;
        self.report_written();
        Ok(())
    }

    fn restart(&mut self) -> Result<(), String> {
        if let Some(output) = &mut self.current {
            self.written_bytes -= output.written;
            output.written = 0;
            output.file.set_len(0).map_err(write_error)?;
            output.file.rewind().map_err(write_error)?;
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<(), String> {
        let Some(output) = self.current.take() else {
            return Ok(());
        };
        let entry = &self.listing.entries[self.entries[output.position].archive_index];
        if entry.size.is_some_and(|size| output.written != size) {
            return Err(ARCHIVE_ERROR_CORRUPTED.to_string());
        }
        self.apply_metadata(&output)?;

        for position in std::mem::take(&mut self.waiting) {
            let Some(mut copy) = self.create_file(position)? else {
                continue;
            };
            let mut source = fs::File::open(&output.path)
                .map_err(|error| format!("Failed to read data: {}", error))?;
            copy_with_periodic_cancel(&mut source, &mut copy.file, self.sink)?;
            self.written_bytes += output.written;
            self.apply_metadata(&copy)?;
        }
        Ok(())
    }

    fn check_cancelled(&self) -> Result<(), String> {
        self.sink.map_or(Ok(()), ProgressSink::check_cancelled)
    }

    fn report_source(&mut self, read_bytes: u64, total_bytes: u64) {
        if self.total_bytes.is_none() {
            let percent = (read_bytes * 100)
                .checked_div(total_bytes)
                .unwrap_or(100)
                .min(100);
            self.report(percent as u32);
        }
    }
}

fn check_total_size(dest_dir: &Path, total_bytes: Option<u64>) -> Result<(), String> {
    let existing_folder = dest_dir
        .ancestors()
        .find(|folder| folder.is_dir())
        .unwrap_or(dest_dir);
    let is_too_big = total_bytes.is_some_and(|total_bytes| {
        disk_space::available_bytes(existing_folder)
            .is_some_and(|available| total_bytes > available)
    });

    if is_too_big {
        Err(ARCHIVE_ERROR_NOT_ENOUGH_SPACE.to_string())
    } else {
        Ok(())
    }
}

/// Any supported archive. Nothing is left in the destination when it fails or is cancelled.
pub fn extract_archive(
    archive_path: &Path,
    dest_dir: &Path,
    options: ExtractOptions<'_>,
) -> Result<(), String> {
    let web_mark = WebMark::read(archive_path)
        .map_err(|error| format!("Failed to check where the archive came from: {}", error))?;
    let archive = read_listing(archive_path, options.password)?;
    let listing = &archive.listing;
    let entries = plan_entries(
        listing,
        options.encoding,
        options.root_folder,
        options.selection,
    )?;

    if options.conflict_resolutions.is_none()
        && !find_output_conflicts(&entries, dest_dir).is_empty()
    {
        return Err(ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS.to_string());
    }

    let total_bytes = entries
        .iter()
        .filter(|entry| !entry.is_dir)
        .map(|entry| listing.entries[entry.archive_index].size)
        .try_fold(0u64, |total, size| Some(total.saturating_add(size?)));
    check_total_size(dest_dir, total_bytes)?;

    let mut rollback = ExtractionRollback::default();
    rollback.create_directory(dest_dir)?;
    let canonical_dest_dir = dest_dir
        .canonicalize()
        .map_err(|error| format!("Failed to resolve destination: {}", error))?;
    let mut resolver = OutputResolver::new(
        archive_path,
        dest_dir,
        &canonical_dest_dir,
        options.conflict_resolutions,
    );
    let mut entries_by_content: HashMap<usize, Vec<usize>> = HashMap::new();

    for (position, entry) in entries.iter().enumerate() {
        if entry.is_dir {
            if let Some(progress_sink) = options.sink {
                progress_sink.check_cancelled()?;
            }
            resolver.resolve_directory(&entry.relative_path, &mut rollback)?;
        } else {
            let content_index = listing.entries[entry.archive_index]
                .content_index
                .unwrap_or(entry.archive_index);
            entries_by_content
                .entry(content_index)
                .or_default()
                .push(position);
        }
    }

    let mut wanted: Vec<usize> = entries_by_content.keys().copied().collect();
    wanted.sort_unstable();

    let mut extraction = Extraction {
        listing,
        entries: &entries,
        entries_by_content,
        resolver,
        rollback,
        dest_dir,
        web_mark: web_mark.filter(|_| WebMark::fits(dest_dir)),
        keeps_times: options.keeps_times,
        sink: options.sink,
        current: None,
        waiting: Vec::new(),
        total_bytes,
        written_bytes: 0,
        unchecked_bytes: 0,
        last_report: None,
    };
    guard_decoder(|| {
        readers::extract(
            archive_path,
            listing,
            &wanted,
            options.password,
            &mut extraction,
        )
    })?;

    // Every wanted entry has to come, or the archive isn't what its list said.
    if !extraction.entries_by_content.is_empty() {
        return Err(ARCHIVE_ERROR_CORRUPTED.to_string());
    }
    extraction.rollback.commit();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::errors::ARCHIVE_ERROR_WRONG_PASSWORD;
    use super::super::listing::ArchiveEntry;
    use super::*;
    use std::io::Write;
    use zip::unstable::write::FileOptionsExt;
    use zip::write::SimpleFileOptions;
    use zip::{ZipArchive, ZipWriter};

    fn options(password: Option<&[u8]>) -> ExtractOptions<'_> {
        ExtractOptions {
            password,
            encoding: None,
            root_folder: RootFolder::Keep,
            keeps_times: true,
            selection: None,
            conflict_resolutions: None,
            sink: None,
        }
    }

    fn zip_file_options() -> SimpleFileOptions {
        SimpleFileOptions::default()
    }

    #[test]
    fn rejects_zip_slip_path_components() {
        assert!(!is_safe_archive_relative_path(Path::new("../etc/passwd")));
        assert!(!is_safe_archive_relative_path(Path::new("a/../b")));
    }

    #[test]
    fn accepts_simple_relative_paths() {
        assert!(is_safe_archive_relative_path(Path::new("a/b")));
        assert!(is_safe_archive_relative_path(Path::new("./a")));
    }

    #[test]
    fn names_that_windows_does_not_allow_are_changed_without_losing_a_file() {
        let mut entries: Vec<_> = [
            ("10:30 notes.txt", false),
            ("what?.txt", false),
            ("what*.txt", false),
            ("what_.txt", false),
            ("CON", false),
            ("com¹.log", false),
            ("dots./end.", false),
            ("plain/a.txt", false),
            ("a:b", true),
            ("a:b/c.txt", false),
        ]
        .into_iter()
        .enumerate()
        .map(|(archive_index, (path, is_dir))| PlannedEntry {
            relative_path: ArchiveEntry {
                name: path.to_string(),
                ..ArchiveEntry::default()
            }
            .relative_path(None)
            .unwrap(),
            is_dir,
            size: 0,
            archive_index,
        })
        .collect();

        use_windows_names(&mut entries);

        let paths: Vec<_> = entries
            .iter()
            .map(|entry| entry.relative_path.to_string_lossy().replace('\\', "/"))
            .collect();
        assert_eq!(
            paths,
            [
                "10_30 notes.txt",
                "what_ (2).txt",
                "what_ (3).txt",
                "what_.txt",
                "_CON",
                "_com¹.log",
                "dots_/end_",
                "plain/a.txt",
                "a_b",
                "a_b/c.txt",
            ]
        );
    }

    #[cfg(windows)]
    #[test]
    fn a_zip_with_names_that_windows_does_not_allow_is_extracted() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("notes.zip");
        write_zip_with_files(
            &zip_path,
            &[
                "10:30 notes.txt",
                "what?.txt",
                "CON",
                "folder/c:d.txt",
                "folder/c_d.txt",
                "a:b/e.txt",
                "good.txt",
            ],
        );

        let extract_dir = temp.path().join("out");
        extract_zip_to_directory(&zip_path, &extract_dir, None, None).unwrap();

        for (file, content) in [
            ("10_30 notes.txt", "10:30 notes.txt"),
            ("what_.txt", "what?.txt"),
            ("_CON", "CON"),
            ("folder/c_d.txt", "folder/c:d.txt"),
            ("a_b/e.txt", "a:b/e.txt"),
            ("good.txt", "good.txt"),
        ] {
            assert_eq!(
                fs::read_to_string(extract_dir.join(file)).unwrap(),
                content,
                "{file}"
            );
        }
        assert_eq!(fs::read_dir(extract_dir.join("folder")).unwrap().count(), 2);
    }

    #[cfg(windows)]
    #[test]
    fn extracted_files_keep_the_internet_mark_of_the_archive() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("download.zip");
        let mark = "[ZoneTransfer]\r\nZoneId=3\r\nHostUrl=https://example.com/download.zip\r\n";
        let mark_of = |file: &str| {
            let mut stream = temp.path().join(file).into_os_string();
            stream.push(":Zone.Identifier");
            fs::read_to_string(stream)
        };
        write_zip_with_files(&zip_path, &["setup.exe", "docs/readme.txt"]);

        extract_zip_to_directory(&zip_path, &temp.path().join("local"), None, None).unwrap();
        assert!(mark_of("local/setup.exe").is_err());

        let mut zip_stream = zip_path.clone().into_os_string();
        zip_stream.push(":Zone.Identifier");
        fs::write(zip_stream, mark).unwrap();
        extract_zip_to_directory(&zip_path, &temp.path().join("marked"), None, None).unwrap();

        assert_eq!(mark_of("marked/setup.exe").unwrap(), mark);
        assert_eq!(mark_of("marked/docs/readme.txt").unwrap(), mark);
    }

    #[test]
    fn round_trip_zip_create_and_extract() {
        let temp = tempfile::tempdir().unwrap();
        let source_file = temp.path().join("hello.txt");
        fs::write(&source_file, b"content").unwrap();

        let zip_path = temp.path().join("out.zip");
        super::super::compress::create_archive_from_sources(
            std::slice::from_ref(&source_file),
            &zip_path,
            None,
        )
        .unwrap();

        let extract_dir = temp.path().join("extracted");
        fs::create_dir_all(&extract_dir).unwrap();
        extract_zip_to_directory(&zip_path, &extract_dir, None, None).unwrap();

        let extracted = extract_dir.join("hello.txt");
        assert_eq!(fs::read(&extracted).unwrap(), b"content");
    }

    fn write_zip_with_files(zip_path: &Path, entry_names: &[&str]) {
        let mut zip_writer = ZipWriter::new(fs::File::create(zip_path).unwrap());
        for entry_name in entry_names {
            zip_writer
                .start_file(*entry_name, zip_file_options())
                .unwrap();
            zip_writer.write_all(entry_name.as_bytes()).unwrap();
        }
        zip_writer.finish().unwrap();
    }

    #[test]
    fn extraction_keeps_folders_when_archive_has_several_top_level_items() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("project.zip");
        write_zip_with_files(&zip_path, &["README.md", "src/main.rs", "docs/guide.md"]);

        let extract_dir = temp.path().join("extract");
        extract_zip_to_directory(&zip_path, &extract_dir, None, None).unwrap();

        assert!(extract_dir.join("README.md").is_file());
        assert!(extract_dir.join("src").join("main.rs").is_file());
        assert!(extract_dir.join("docs").join("guide.md").is_file());
        assert!(!extract_dir.join("main.rs").exists());
    }

    #[test]
    fn extraction_keeps_folders_when_top_level_folders_differ() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("project.zip");
        write_zip_with_files(&zip_path, &["src/main.rs", "lib/util.rs"]);

        let extract_dir = temp.path().join("extract");
        extract_zip_to_directory(&zip_path, &extract_dir, None, None).unwrap();

        assert!(extract_dir.join("src").join("main.rs").is_file());
        assert!(extract_dir.join("lib").join("util.rs").is_file());
    }

    #[test]
    fn extraction_can_keep_single_shared_root_folder() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("project.zip");
        write_zip_with_files(&zip_path, &["project/README.md", "project/src/main.rs"]);

        let extract_dir = temp.path().join("extract");
        extract_archive(
            &zip_path,
            &extract_dir,
            ExtractOptions {
                password: None,
                encoding: None,
                root_folder: RootFolder::Keep,
                keeps_times: false,
                selection: None,
                conflict_resolutions: None,
                sink: None,
            },
        )
        .unwrap();

        assert!(extract_dir.join("project").join("README.md").is_file());
        assert!(!extract_dir.join("README.md").exists());
    }

    #[test]
    fn extraction_strips_single_shared_root_folder() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("project.zip");
        write_zip_with_files(&zip_path, &["project/README.md", "project/src/main.rs"]);

        let extract_dir = temp.path().join("extract");
        extract_zip_to_directory(&zip_path, &extract_dir, None, None).unwrap();

        assert!(extract_dir.join("README.md").is_file());
        assert!(extract_dir.join("src").join("main.rs").is_file());
        assert!(!extract_dir.join("project").exists());
    }

    #[test]
    fn malicious_zip_does_not_escape() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("evil.zip");
        let mut zip_writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = zip_file_options();
        zip_writer.start_file("../escape.txt", options).unwrap();
        zip_writer.write_all(b"x").unwrap();
        zip_writer.finish().unwrap();

        let extract_dir = temp.path().join("safe");
        fs::create_dir_all(&extract_dir).unwrap();
        let result = extract_zip_to_directory(&zip_path, &extract_dir, None, None);
        assert!(result.is_err());
    }

    #[test]
    fn extraction_rejects_existing_output_file() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("archive.zip");
        let mut zip_writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = zip_file_options();
        zip_writer.start_file("hello.txt", options).unwrap();
        zip_writer.write_all(b"new").unwrap();
        zip_writer.finish().unwrap();

        let extract_dir = temp.path().join("extract");
        fs::create_dir_all(&extract_dir).unwrap();
        fs::write(extract_dir.join("hello.txt"), b"existing").unwrap();

        let result = extract_zip_to_directory(&zip_path, &extract_dir, None, None);
        assert_eq!(result.unwrap_err(), ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS);
    }

    fn list_files(directory: &Path) -> Vec<(String, String)> {
        let mut files: Vec<(String, String)> = walkdir::WalkDir::new(directory)
            .into_iter()
            .flatten()
            .filter(|entry| entry.path() != directory)
            .map(|entry| {
                let relative_path = entry.path().strip_prefix(directory).unwrap();
                (
                    relative_path.to_string_lossy().replace('\\', "/"),
                    fs::read_to_string(entry.path()).unwrap_or_else(|_| "<folder>".to_string()),
                )
            })
            .collect();
        files.sort();
        files
    }

    fn owned(files: &[(&str, &str)]) -> Vec<(String, String)> {
        files
            .iter()
            .map(|(name, content)| (name.to_string(), content.to_string()))
            .collect()
    }

    fn extract_with_resolutions(
        zip_path: &Path,
        extract_dir: &Path,
        resolutions: &[(&str, &str)],
    ) -> Result<(), String> {
        let resolutions = resolutions
            .iter()
            .map(
                |(relative_path, resolution)| crate::file_operations::PathResolution {
                    destination_version: None,
                    destination_path: extract_dir
                        .join(relative_path)
                        .to_string_lossy()
                        .to_string(),
                    resolution: resolution.to_string(),
                },
            )
            .collect();
        extract_archive(
            zip_path,
            extract_dir,
            ExtractOptions {
                password: None,
                encoding: None,
                root_folder: RootFolder::Keep,
                keeps_times: false,
                selection: None,
                conflict_resolutions: Some(&crate::file_operations::path_resolution_from_entries(
                    resolutions,
                )),
                sink: None,
            },
        )
    }

    #[test]
    fn extraction_with_conflicts_touches_nothing_without_a_decision() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("archive.zip");
        write_zip_with_files(&zip_path, &["a.txt", "b/c.txt", "d.txt"]);
        let extract_dir = temp.path().join("extract");
        fs::create_dir_all(&extract_dir).unwrap();
        fs::write(extract_dir.join("d.txt"), b"existing").unwrap();

        let result = extract_zip_to_directory(&zip_path, &extract_dir, None, None);

        assert_eq!(result.unwrap_err(), ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS);
        assert_eq!(list_files(&extract_dir), owned(&[("d.txt", "existing")]));
    }

    #[test]
    fn extraction_applies_conflict_decisions() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("archive.zip");
        write_zip_with_files(
            &zip_path,
            &[
                "keep.txt",
                "replace.txt",
                "skip.txt",
                "folder/x.txt",
                "skipped/y.txt",
                "taken/z.txt",
            ],
        );
        let extract_dir = temp.path().join("extract");
        fs::create_dir_all(extract_dir.join("folder")).unwrap();
        for name in [
            "keep.txt",
            "replace.txt",
            "skip.txt",
            "skipped",
            "taken",
            "folder/other.txt",
        ] {
            fs::write(extract_dir.join(name), b"old").unwrap();
        }

        let conflicts = list_extract_conflicts(&zip_path, &extract_dir, &options(None)).unwrap();
        let conflict_names: Vec<&str> = conflicts
            .iter()
            .map(|conflict| conflict.relative_path.as_str())
            .collect();
        assert_eq!(
            conflict_names,
            ["keep.txt", "replace.txt", "skip.txt", "skipped", "taken"]
        );

        extract_with_resolutions(
            &zip_path,
            &extract_dir,
            &[
                ("keep.txt", "auto-rename"),
                ("replace.txt", "replace"),
                ("skip.txt", "skip"),
                ("skipped", "skip"),
                ("taken", "replace"),
            ],
        )
        .unwrap();

        assert_eq!(
            list_files(&extract_dir),
            owned(&[
                ("folder", "<folder>"),
                ("folder/other.txt", "old"),
                ("folder/x.txt", "folder/x.txt"),
                ("keep (1).txt", "keep.txt"),
                ("keep.txt", "old"),
                ("replace.txt", "replace.txt"),
                ("skip.txt", "old"),
                ("skipped", "old"),
                ("taken", "<folder>"),
                ("taken/z.txt", "taken/z.txt"),
            ])
        );
    }

    #[test]
    fn failed_extraction_restores_the_destination() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("archive.zip");
        let mut zip_writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        zip_writer
            .start_file("new/a.txt", zip_file_options())
            .unwrap();
        zip_writer.write_all(b"new").unwrap();
        zip_writer
            .start_file("replace.txt", zip_file_options())
            .unwrap();
        zip_writer.write_all(b"new").unwrap();
        zip_writer
            .start_file(
                "secret.txt",
                zip_file_options()
                    .with_deprecated_encryption(b"aaaaaa")
                    .unwrap(),
            )
            .unwrap();
        zip_writer.write_all(b"hidden").unwrap();
        zip_writer.finish().unwrap();
        let extract_dir = temp.path().join("extract");
        fs::create_dir_all(&extract_dir).unwrap();
        fs::write(extract_dir.join("replace.txt"), b"old").unwrap();

        let result =
            extract_with_resolutions(&zip_path, &extract_dir, &[("replace.txt", "replace")]);

        assert!(result.is_err());
        assert_eq!(list_files(&extract_dir), owned(&[("replace.txt", "old")]));

        let new_dir = temp.path().join("not").join("there").join("yet");
        assert!(extract_with_resolutions(&zip_path, &new_dir, &[]).is_err());
        assert!(!temp.path().join("not").exists());
    }

    #[test]
    fn extraction_never_replaces_its_own_archive() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("archive.zip");
        write_zip_with_files(&zip_path, &["archive.zip", "a.txt"]);

        let result =
            extract_with_resolutions(&zip_path, temp.path(), &[("archive.zip", "replace")]);

        assert!(result.is_err());
        assert!(ZipArchive::new(fs::File::open(&zip_path).unwrap()).is_ok());
        assert!(!temp.path().join("a.txt").exists());
    }

    #[test]
    fn extract_encrypted_zip_rejects_wrong_password() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("encrypted.zip");
        let mut zip_writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = zip_file_options()
            .with_deprecated_encryption(b"aaaaaa")
            .unwrap();
        zip_writer.start_file("secret.txt", options).unwrap();
        zip_writer.write_all(b"hidden").unwrap();
        zip_writer.finish().unwrap();

        let extract_dir = temp.path().join("extracted");
        fs::create_dir_all(&extract_dir).unwrap();
        let result = extract_zip_to_directory(&zip_path, &extract_dir, Some(b"wrong"), None);
        assert_eq!(result.unwrap_err(), ARCHIVE_ERROR_WRONG_PASSWORD);
    }

    #[test]
    fn extract_aes_encrypted_zip_with_password() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("aes.zip");
        let mut zip_writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = zip_file_options().with_aes_encryption(zip::AesMode::Aes256, "correct horse");
        zip_writer.start_file("secret.txt", options).unwrap();
        zip_writer.write_all(b"hidden").unwrap();
        zip_writer.finish().unwrap();

        let wrong_dir = temp.path().join("wrong");
        let result = extract_zip_to_directory(&zip_path, &wrong_dir, Some(b"wrong"), None);
        assert_eq!(result.unwrap_err(), ARCHIVE_ERROR_WRONG_PASSWORD);
        assert!(!wrong_dir.join("secret.txt").exists());

        let missing_dir = temp.path().join("missing");
        let error = extract_zip_to_directory(&zip_path, &missing_dir, None, None).unwrap_err();
        assert!(
            error.contains("password is needed"),
            "unexpected error: {error}"
        );
        assert!(!missing_dir.join("secret.txt").exists());

        let extract_dir = temp.path().join("extracted");
        extract_zip_to_directory(&zip_path, &extract_dir, Some(b"correct horse"), None).unwrap();
        assert_eq!(fs::read(extract_dir.join("secret.txt")).unwrap(), b"hidden");
    }

    #[test]
    fn symlink_entry_is_extracted_as_regular_file() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("symlink.zip");
        let mut zip_writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = zip_file_options();
        zip_writer
            .add_symlink("link", "../outside.txt", options)
            .unwrap();
        zip_writer.finish().unwrap();

        let extract_dir = temp.path().join("safe");
        fs::create_dir_all(&extract_dir).unwrap();
        extract_zip_to_directory(&zip_path, &extract_dir, None, None).unwrap();

        let link_metadata = fs::symlink_metadata(extract_dir.join("link")).unwrap();
        assert!(!link_metadata.file_type().is_symlink());
        assert!(link_metadata.is_file());
        assert_eq!(
            fs::read(extract_dir.join("link")).unwrap(),
            b"../outside.txt"
        );
        assert!(!temp.path().join("outside.txt").exists());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_ne!(link_metadata.permissions().mode() & 0o777, 0o777);
        }
    }

    #[cfg(unix)]
    #[test]
    fn extraction_does_not_follow_dangling_symlink_in_destination() {
        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("archive.zip");
        let mut zip_writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        zip_writer
            .start_file("hello.txt", zip_file_options())
            .unwrap();
        zip_writer.write_all(b"new").unwrap();
        zip_writer.finish().unwrap();

        let extract_dir = temp.path().join("extract");
        fs::create_dir_all(&extract_dir).unwrap();
        let outside_target = temp.path().join("outside.txt");
        std::os::unix::fs::symlink(&outside_target, extract_dir.join("hello.txt")).unwrap();

        let result = extract_zip_to_directory(&zip_path, &extract_dir, None, None);
        assert_eq!(result.unwrap_err(), ARCHIVE_ERROR_OUTPUT_ALREADY_EXISTS);
        assert!(!outside_target.exists());
    }

    #[cfg(unix)]
    #[test]
    fn extraction_strips_setuid_setgid_and_sticky_bits() {
        use std::os::unix::fs::PermissionsExt;

        let temp = tempfile::tempdir().unwrap();
        let zip_path = temp.path().join("modes.zip");
        let mut zip_writer = ZipWriter::new(fs::File::create(&zip_path).unwrap());
        let options = zip_file_options().external_attributes((0o100000 | 0o7755) << 16);
        zip_writer.start_file("tool", options).unwrap();
        zip_writer.write_all(b"#!/bin/sh").unwrap();
        zip_writer.finish().unwrap();

        let extract_dir = temp.path().join("extract");
        extract_zip_to_directory(&zip_path, &extract_dir, None, None).unwrap();

        let mode = fs::metadata(extract_dir.join("tool"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o7777, 0o755);
    }

    #[cfg(unix)]
    #[test]
    fn safe_unix_mode_keeps_only_permission_bits() {
        assert_eq!(safe_unix_mode(0o104755), 0o755);
        assert_eq!(safe_unix_mode(0o102755), 0o755);
        assert_eq!(safe_unix_mode(0o041777), 0o777);
        assert_eq!(safe_unix_mode(0o100644), 0o644);
    }
}
