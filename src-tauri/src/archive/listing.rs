// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! What an archive holds, the same for every format, and a cache of it. Reading the list of a big
//! compressed tar means decompressing all of it, so it's read once for the check, the conflicts,
//! the extraction and the browsing.

use std::path::{is_separator, Component, Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::SystemTime;

use super::browse::ArchiveTree;
use super::encoding::{decode_zip_entry_path_str, detect_zip_entry_encoding};
use super::errors::{ARCHIVE_ERROR_CORRUPTED, ARCHIVE_ERROR_UNSAFE_PATH};
use super::extract::is_safe_archive_relative_path;
use super::format::ArchiveFormat;
use super::readers;

const MAX_ENCODING_SAMPLES: usize = 32;
const MAX_CACHED_ARCHIVES: usize = 6;
const MAX_CACHED_ENTRIES: usize = 600_000;

#[derive(Clone, Debug, Default)]
pub struct ArchiveEntry {
    pub name: String,
    /// The stored bytes of a name that isn't plain ASCII and whose encoding the format doesn't tell.
    pub raw_name: Option<Vec<u8>>,
    pub is_dir: bool,
    pub is_link: bool,
    /// `None` when the format doesn't store it.
    pub size: Option<u64>,
    pub modified_ms: Option<u64>,
    pub unix_mode: Option<u32>,
    pub is_encrypted: bool,
    /// The entry whose data this one shares, like for a hard link in a tar.
    pub content_index: Option<usize>,
    pub link_target: Option<Vec<u8>>,
}

/// Looks like a colon, but has no meaning in a path.
const COLON_LOOKALIKE: char = '\u{a789}';

/// Windows takes a name like `c:notes` for a path on that drive, which would replace the folders
/// before it.
fn without_drive(name: &str, is_windows: bool) -> String {
    match name.as_bytes() {
        [letter, b':', ..] if is_windows && letter.is_ascii_alphabetic() => {
            name.replacen(':', &COLON_LOOKALIKE.to_string(), 1)
        }
        _ => name.to_string(),
    }
}

/// Whether the name got its colon replaced by `without_drive`.
pub fn is_named_like_drive(name: &str) -> bool {
    let mut characters = name.chars();
    characters
        .next()
        .is_some_and(|letter| letter.is_ascii_alphabetic())
        && characters.next() == Some(COLON_LOOKALIKE)
}

impl ArchiveEntry {
    fn decoded_name(&self, encoding: Option<&str>) -> Result<String, String> {
        match (encoding, &self.raw_name) {
            (Some(label), Some(raw_name)) => decode_zip_entry_path_str(raw_name, label),
            _ => Ok(self.name.clone()),
        }
    }

    /// The path inside the archive, without anything that could lead out of the destination.
    pub fn relative_path(&self, encoding: Option<&str>) -> Result<PathBuf, String> {
        let name = self.decoded_name(encoding)?;
        let path = name
            .trim_start_matches(['/', '\\'])
            .split(is_separator)
            .map(|name| without_drive(name, cfg!(windows)))
            .collect::<PathBuf>();

        if name.contains('\0') || !is_safe_archive_relative_path(&path) {
            return Err(ARCHIVE_ERROR_UNSAFE_PATH.to_string());
        }

        Ok(path
            .components()
            .filter_map(|component| match component {
                Component::Normal(name) => Some(name),
                _ => None,
            })
            .collect())
    }
}

#[derive(Debug)]
pub struct ArchiveListing {
    pub format: ArchiveFormat,
    pub entries: Vec<ArchiveEntry>,
    /// Not even the names can be read without the password.
    pub has_encrypted_names: bool,
}

impl ArchiveListing {
    pub fn is_encrypted(&self) -> bool {
        self.has_encrypted_names || self.entries.iter().any(|entry| entry.is_encrypted)
    }

    fn undetermined_names(&self) -> Vec<Vec<u8>> {
        self.entries
            .iter()
            .filter_map(|entry| entry.raw_name.as_ref())
            .filter(|raw_name| std::str::from_utf8(raw_name).is_err())
            .take(MAX_ENCODING_SAMPLES)
            .cloned()
            .collect()
    }

    pub fn has_undetermined_encoding(&self) -> bool {
        !self.undetermined_names().is_empty()
    }

    /// Names are shown with the best guess. Only an extraction asks about it.
    pub fn browsing_encoding(&self) -> Option<String> {
        self.has_undetermined_encoding()
            .then(|| self.detected_encoding())
            .flatten()
    }

    pub fn detected_encoding(&self) -> Option<String> {
        detect_zip_entry_encoding(&self.undetermined_names())
    }
}

#[derive(Clone, PartialEq, Eq)]
struct FileVersion {
    path: PathBuf,
    size: u64,
    modified: Option<SystemTime>,
}

impl FileVersion {
    fn read(path: &Path) -> Result<Self, String> {
        let metadata = std::fs::metadata(path)
            .map_err(|error| format!("Failed to open the archive: {error}"))?;

        if !metadata.is_file() {
            return Err("Failed to open the archive: it isn't a file".to_string());
        }

        Ok(Self {
            path: path.to_path_buf(),
            size: metadata.len(),
            modified: metadata.modified().ok(),
        })
    }
}

pub struct CachedArchive {
    version: FileVersion,
    names_password: Option<Vec<u8>>,
    pub listing: ArchiveListing,
    tree: OnceLock<ArchiveTree>,
}

impl CachedArchive {
    pub fn tree(&self) -> &ArchiveTree {
        self.tree.get_or_init(|| ArchiveTree::new(&self.listing))
    }
}

static CACHE: LazyLock<Mutex<Vec<Arc<CachedArchive>>>> = LazyLock::new(|| Mutex::new(Vec::new()));

/// Two panes that open the same archive wait for one reading instead of starting two.
static READING: LazyLock<Mutex<std::collections::HashMap<PathBuf, Arc<Mutex<()>>>>> =
    LazyLock::new(Default::default);

fn find_cached(version: &FileVersion, password: Option<&[u8]>) -> Option<Arc<CachedArchive>> {
    let mut cache = CACHE.lock().ok()?;
    let position = cache.iter().position(|cached| {
        cached.version == *version
            && (!cached.listing.has_encrypted_names || cached.names_password.as_deref() == password)
    })?;
    let cached = cache.remove(position);
    cache.push(cached.clone());
    Some(cached)
}

fn remember(archive: &Arc<CachedArchive>) {
    let Ok(mut cache) = CACHE.lock() else {
        return;
    };
    cache.retain(|cached| cached.version.path != archive.version.path);
    cache.push(archive.clone());

    while cache.len() > 1
        && (cache.len() > MAX_CACHED_ARCHIVES
            || cache
                .iter()
                .map(|cached| cached.listing.entries.len())
                .sum::<usize>()
                > MAX_CACHED_ENTRIES)
    {
        cache.remove(0);
    }
}

/// A damaged archive must never take the application down, whatever a decoder does with it.
pub fn guard_decoder<T>(read: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(read))
        .unwrap_or_else(|_| Err(ARCHIVE_ERROR_CORRUPTED.to_string()))
}

pub fn read_listing(path: &Path, password: Option<&[u8]>) -> Result<Arc<CachedArchive>, String> {
    let version = FileVersion::read(path)?;

    if let Some(cached) = find_cached(&version, password) {
        return Ok(cached);
    }

    let reading = READING
        .lock()
        .map_err(|error| error.to_string())?
        .entry(path.to_path_buf())
        .or_default()
        .clone();
    let guard = reading.lock().unwrap_or_else(|error| error.into_inner());

    let result = match find_cached(&version, password) {
        Some(cached) => Ok(cached),
        None => guard_decoder(|| readers::list(path, password)).map(|listing| {
            let archive = Arc::new(CachedArchive {
                version,
                names_password: password
                    .filter(|_| listing.has_encrypted_names)
                    .map(<[u8]>::to_vec),
                listing,
                tree: OnceLock::new(),
            });
            remember(&archive);
            archive
        }),
    };

    drop(guard);
    if let Ok(mut all_readings) = READING.lock() {
        // The map and this call hold it. Anyone else still waits for it.
        if Arc::strong_count(&reading) <= 2 {
            all_readings.remove(path);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_like_a_drive_stays_apart_from_similar_names() {
        let name = without_drive("c:d.txt", true);
        assert_eq!(name, "c\u{a789}d.txt");
        assert!(is_named_like_drive(&name));

        for other in ["c_d.txt", "10:30.txt", "c", ":d", "é:d"] {
            assert_eq!(without_drive(other, true), other);
            assert!(!is_named_like_drive(other), "{other}");
        }
        assert_eq!(without_drive("c:d.txt", false), "c:d.txt");
    }
}
