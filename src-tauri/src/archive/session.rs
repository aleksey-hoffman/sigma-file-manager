// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! What the application keeps about archives while it runs: the passwords that the user gave, only
//! in memory, and the copies of files that were opened from inside of an archive.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::AppHandle;

use crate::utils::normalize_path;

use super::browse::split_archive_path;
use super::errors::{ARCHIVE_ERROR_ENTRY_NOT_FOUND, ARCHIVE_ERROR_PASSWORD_REQUIRED};
use super::extract::{extract_archive, writable_path, ExtractOptions, Selection};
use super::jobs::{run_with_progress, selection_options, ProgressSink};
use super::listing::{guard_decoder, read_listing};
use super::readers::{self, EntryOutput};

const COPY_MAX_AGE: Duration = Duration::from_secs(24 * 60 * 60);

static PASSWORDS: LazyLock<Mutex<HashMap<PathBuf, Vec<u8>>>> = LazyLock::new(Default::default);

pub fn password_for(archive: &Path) -> Option<Vec<u8>> {
    PASSWORDS.lock().ok()?.get(archive).cloned()
}

pub fn remember_password(archive: &Path, password: Vec<u8>) {
    if let Ok(mut passwords) = PASSWORDS.lock() {
        passwords.insert(archive.to_path_buf(), password);
    }
}

pub fn browsing_encoding(
    archive: &Path,
    password: Option<&[u8]>,
) -> Result<Option<String>, String> {
    Ok(read_listing(archive, password)?.listing.browsing_encoding())
}

/// Reads an entry only to see that the password fits.
struct NoOutput;

impl EntryOutput for NoOutput {
    fn begin(&mut self, _index: usize) -> Result<bool, String> {
        Ok(true)
    }
    fn write(&mut self, _data: &[u8]) -> Result<(), String> {
        Ok(())
    }
    fn restart(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn finish(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn check_cancelled(&self) -> Result<(), String> {
        Ok(())
    }
    fn report_source(&mut self, _read_bytes: u64, _total_bytes: u64) {}
}

fn check_password(archive_path: &Path, password: &[u8]) -> Result<(), String> {
    let archive = read_listing(archive_path, Some(password))?;
    let smallest_entry = archive
        .listing
        .entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.is_encrypted && !entry.is_dir && entry.content_index.is_none())
        .filter(|(_, entry)| entry.link_target.is_none() && entry.size.unwrap_or(0) > 0)
        .min_by_key(|(_, entry)| entry.size);

    let Some((index, _)) = smallest_entry else {
        return Ok(());
    };
    guard_decoder(|| {
        readers::extract(
            archive_path,
            &archive.listing,
            &[index],
            Some(password),
            &mut NoOutput,
        )
    })
}

#[tauri::command]
pub async fn unlock_archive(archive_path: String, password: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let archive = PathBuf::from(normalize_path(&archive_path));
        check_password(&archive, password.as_bytes())?;
        remember_password(&archive, password.into_bytes());
        Ok(())
    })
    .await
    .map_err(|error| format!("Password check failed: {}", error))?
}

/// Paths from one folder of one archive go together, because they are read in one pass.
pub fn group_by_archive(entry_paths: &[String]) -> Result<Vec<(PathBuf, Selection)>, String> {
    let mut groups: Vec<(PathBuf, Selection)> = Vec::new();

    for entry_path in entry_paths {
        let path = PathBuf::from(normalize_path(entry_path));
        let known_archive = groups.iter().find_map(|(archive, _)| {
            path.strip_prefix(archive)
                .ok()
                .map(|inner_path| (archive.clone(), inner_path.to_path_buf()))
        });
        let (archive, inner_path) = match known_archive {
            Some(known) => known,
            None => split_archive_path(&path)
                .map(|location| (location.archive_path, location.inner_path))
                .ok_or_else(|| ARCHIVE_ERROR_ENTRY_NOT_FOUND.to_string())?,
        };
        let Some(base) = inner_path.parent().map(Path::to_path_buf) else {
            return Err(ARCHIVE_ERROR_ENTRY_NOT_FOUND.to_string());
        };

        match groups
            .iter_mut()
            .find(|(group_archive, selection)| *group_archive == archive && selection.base == base)
        {
            Some((_, selection)) => {
                selection.paths.insert(inner_path);
            }
            None => groups.push((
                archive,
                Selection {
                    base,
                    paths: HashSet::from([inner_path]),
                },
            )),
        }
    }

    Ok(groups)
}

fn copies_root() -> PathBuf {
    std::env::temp_dir()
        .join("sigma-file-manager")
        .join("archive-files")
}

pub fn remove_old_copies() {
    let Ok(entries) = fs::read_dir(copies_root()) else {
        return;
    };

    for entry in entries.flatten() {
        let is_old = entry
            .metadata()
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > COPY_MAX_AGE);

        if is_old {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

fn new_copy_folder() -> Result<PathBuf, String> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let folder = copies_root().join(format!("{}-{time}", std::process::id()));
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    // The folder for temporary files is open to every user of the computer.
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&folder).map_err(|error| error.to_string())?;
    Ok(folder)
}

#[derive(PartialEq, Eq, Hash)]
struct CopyKey {
    entry_path: PathBuf,
    archive_size: u64,
    archive_modified: Option<SystemTime>,
    is_read_only: bool,
}

/// The copies that were already made in this session, by the path in the archive.
type Copies = HashMap<CopyKey, PathBuf>;
static COPIES: LazyLock<Mutex<Copies>> = LazyLock::new(Default::default);

fn copy_key(entry_path: &Path, archive: &Path, is_read_only: bool) -> Option<CopyKey> {
    let metadata = fs::metadata(archive).ok()?;
    Some(CopyKey {
        entry_path: entry_path.to_path_buf(),
        archive_size: metadata.len(),
        archive_modified: metadata.modified().ok(),
        is_read_only,
    })
}

/// The name that an entry gets on the disk.
fn copy_name(inner_path: &Path, base: &Path) -> PathBuf {
    writable_path(
        inner_path
            .strip_prefix(base)
            .unwrap_or(inner_path)
            .to_path_buf(),
    )
}

/// Entries like `a?` and `a*`, or `Makefile` and `makefile`, can have one name on the disk. Each
/// of the returned selections goes into its own folder, so none gets the content of another.
fn split_equal_names(selection: Selection) -> Vec<Selection> {
    let Selection { base, paths } = selection;
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut selections: Vec<Selection> = Vec::new();

    for path in paths {
        let name = copy_name(&path, &base).to_string_lossy().to_lowercase();
        let count = counts.entry(name).or_default();
        if *count == selections.len() {
            selections.push(Selection {
                base: base.clone(),
                paths: HashSet::new(),
            });
        }
        selections[*count].paths.insert(path);
        *count += 1;
    }
    selections
}

pub fn copy_entries_to_temp(
    entry_paths: &[String],
    is_read_only: bool,
    sink: Option<&ProgressSink>,
) -> Result<Vec<String>, String> {
    let mut copied_paths: HashMap<PathBuf, PathBuf> = HashMap::new();

    for (archive, mut selection) in group_by_archive(entry_paths)? {
        let password = password_for(&archive);
        let listing = read_listing(&archive, password.as_deref())?;
        let encoding = listing.listing.browsing_encoding();

        selection.paths.retain(|inner_path| {
            let entry_path = archive.join(inner_path);
            let made_copy = copy_key(&entry_path, &archive, is_read_only)
                .and_then(|key| COPIES.lock().ok()?.get(&key).cloned())
                .filter(|copy| copy.exists());
            match made_copy {
                Some(copy) => {
                    copied_paths.insert(entry_path, copy);
                    false
                }
                None => true,
            }
        });
        if selection.paths.is_empty() {
            continue;
        }
        if password.is_none() && listing.listing.is_encrypted() {
            return Err(ARCHIVE_ERROR_PASSWORD_REQUIRED.to_string());
        }

        for selection in split_equal_names(selection) {
            let folder = new_copy_folder()?;
            let result = extract_archive(
                &archive,
                &folder,
                ExtractOptions {
                    sink,
                    ..selection_options(password.as_deref(), encoding.as_deref(), &selection)
                },
            );
            if let Err(message) = result {
                let _ = fs::remove_dir_all(&folder);
                return Err(message);
            }

            for inner_path in &selection.paths {
                let entry_path = archive.join(inner_path);
                let copy = folder.join(copy_name(inner_path, &selection.base));
                if !copy.exists() {
                    return Err(ARCHIVE_ERROR_ENTRY_NOT_FOUND.to_string());
                }
                if is_read_only {
                    set_read_only(&copy);
                }
                if let (Some(key), Ok(mut copies)) =
                    (copy_key(&entry_path, &archive, is_read_only), COPIES.lock())
                {
                    copies.insert(key, copy.clone());
                }
                copied_paths.insert(entry_path, copy);
            }
        }
    }

    entry_paths
        .iter()
        .map(|entry_path| {
            copied_paths
                .get(Path::new(&normalize_path(entry_path)))
                .map(|copy| normalize_path(&copy.to_string_lossy()))
                .ok_or_else(|| ARCHIVE_ERROR_ENTRY_NOT_FOUND.to_string())
        })
        .collect()
}

/// Gives real files to a program, a preview or a drag out of the window. Files that are opened are
/// read-only, so an editor tells that changes don't go back into the archive.
#[tauri::command]
pub async fn copy_archive_entries_to_temp(
    app: AppHandle,
    entry_paths: Vec<String>,
    read_only: bool,
    job_id: String,
) -> Result<Vec<String>, String> {
    run_with_progress(&app, &job_id, move |sink| {
        copy_entries_to_temp(&entry_paths, read_only, Some(sink))
    })
    .await
}

fn set_read_only(path: &Path) {
    let Ok(metadata) = fs::metadata(path) else {
        return;
    };
    if metadata.is_file() {
        let mut permissions = metadata.permissions();
        permissions.set_readonly(true);
        let _ = fs::set_permissions(path, permissions);
    }
}
