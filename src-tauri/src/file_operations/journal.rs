// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Writes down what a transfer does, so that it can go on after the app or the computer stopped.
//! There is one file per transfer with one record per line. It is deleted when the transfer ends,
//! and locked while a process works with it.

use crate::copy_move_job::CopyMoveJobRequest;
use serde::{Deserialize, Serialize};
use std::fs::{self, File, TryLockError};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const FORMAT_VERSION: u32 = 1;
const EXTENSION: &str = "transfer";
/// Another window can be reading the list right now.
const LOCK_PATIENCE: Duration = Duration::from_secs(2);
/// The records reach the disk at least this often. The files themselves are left to the system.
const SYNC_INTERVAL: Duration = Duration::from_secs(5);

/// Another process can be writing a younger one right now.
const TORN_HEADER_AGE: Duration = Duration::from_secs(60);

/// The size and the modified time of a file.
pub(super) type Version = (u64, i64);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Header {
    version: u32,
    pub created_at: u64,
    /// Another drive can get the letter of the one that was there.
    pub destination_volume: Option<u64>,
    pub request: CopyMoveJobRequest,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Beat {
    pub at: u64,
    pub bytes: u64,
    pub items: u64,
    pub total_bytes: Option<u64>,
    pub total_items: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) enum Record {
    /// The transfer starts or goes on.
    Run {
        at: u64,
        boot: u64,
    },
    /// `target` had a free name and is made from `source`.
    Item {
        #[serde(with = "path_text")]
        source: PathBuf,
        #[serde(with = "path_text")]
        target: PathBuf,
    },
    /// A move that has to copy.
    Copying {
        #[serde(with = "path_text")]
        source: PathBuf,
    },
    /// Everything of this move is copied and checked.
    Removing {
        #[serde(with = "path_text")]
        source: PathBuf,
    },
    RemovedFolder {
        #[serde(with = "path_text")]
        path: PathBuf,
    },
    Start {
        id: u32,
        at: u64,
        #[serde(with = "path_text")]
        target: PathBuf,
    },
    Done {
        id: u32,
        at: u64,
        source: Version,
        target: Version,
    },
    /// A replacement is prepared in `directory`.
    Stage {
        #[serde(with = "path_text")]
        directory: PathBuf,
        #[serde(with = "path_text")]
        source: PathBuf,
        #[serde(with = "path_text")]
        target: PathBuf,
    },
    /// `target` goes to `directory` until `from` has taken its place.
    Backup {
        #[serde(with = "path_text")]
        directory: PathBuf,
        #[serde(with = "path_text")]
        from: PathBuf,
        #[serde(with = "path_text")]
        target: PathBuf,
    },
    Installed {
        #[serde(with = "path_text")]
        directory: PathBuf,
    },
    Beat(Beat),
    /// A drive of the transfer was gone at this moment.
    LostDrive {
        at: u64,
    },
}

/// Keeps names that are not valid Unicode.
mod path_text {
    use super::{Path, PathBuf};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Serialize, Deserialize)]
    #[serde(untagged)]
    enum PathText<Text> {
        Text(Text),
        Raw(Vec<u16>),
    }

    pub(super) fn serialize<S: Serializer>(path: &Path, serializer: S) -> Result<S::Ok, S::Error> {
        match path.to_str() {
            Some(text) => PathText::Text(text),
            None => PathText::Raw(raw_units(path)),
        }
        .serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<PathBuf, D::Error> {
        Ok(match PathText::<String>::deserialize(deserializer)? {
            PathText::Text(text) => text.into(),
            PathText::Raw(units) => from_raw_units(units),
        })
    }

    #[cfg(windows)]
    fn raw_units(path: &Path) -> Vec<u16> {
        use std::os::windows::ffi::OsStrExt;
        path.as_os_str().encode_wide().collect()
    }

    #[cfg(windows)]
    fn from_raw_units(units: Vec<u16>) -> PathBuf {
        use std::os::windows::ffi::OsStringExt;
        std::ffi::OsString::from_wide(&units).into()
    }

    #[cfg(unix)]
    fn raw_units(path: &Path) -> Vec<u16> {
        use std::os::unix::ffi::OsStrExt;
        path.as_os_str()
            .as_bytes()
            .iter()
            .copied()
            .map(u16::from)
            .collect()
    }

    #[cfg(unix)]
    fn from_raw_units(units: Vec<u16>) -> PathBuf {
        use std::os::unix::ffi::OsStringExt;
        let bytes = units.into_iter().map(|unit| unit as u8).collect();
        std::ffi::OsString::from_vec(bytes).into()
    }
}

pub(super) fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn destination_volume(request: &CopyMoveJobRequest) -> Option<u64> {
    #[cfg(windows)]
    {
        super::transfer::Stamp::read(Path::new(&request.destination_path))
            .ok()
            .map(|stamp| stamp.volume())
    }
    // The number of a volume changes when it is connected again.
    #[cfg(not(windows))]
    {
        let _ = request;
        None
    }
}

fn line_of(record: &Record) -> Vec<u8> {
    let mut line = serde_json::to_vec(record).unwrap_or_default();
    line.push(b'\n');
    line
}

struct Writer {
    file: File,
    /// Records that are written together with the next one.
    pending: Vec<u8>,
}

impl Writer {
    /// The transfer goes on when it can't be written down, for example because of a full disk.
    fn flush(&mut self) {
        if self.file.write_all(&self.pending).is_err() {
            let _ = self.file.write_all(b"\n");
        }
        self.pending.clear();
    }
}

/// A journal this process works with. Nobody else can take it until it is dropped.
pub(crate) struct Journal {
    path: PathBuf,
    writer: Mutex<Writer>,
    next_id: AtomicU32,
    last_sync: Mutex<Option<Instant>>,
    is_syncing: Arc<AtomicBool>,
    /// They are there as long as the drives are.
    folders: Vec<PathBuf>,
}

fn file_name(id: &str) -> Option<String> {
    let is_plain = !id.is_empty()
        && id.len() <= 100
        && id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "-_".contains(character));
    is_plain.then(|| format!("{id}.{EXTENSION}"))
}

fn lock_patiently(file: &File) -> std::io::Result<()> {
    let give_up_at = Instant::now() + LOCK_PATIENCE;

    loop {
        match file.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::Error(error)) => return Err(error),
            Err(TryLockError::WouldBlock) if Instant::now() >= give_up_at => {
                return Err(std::io::ErrorKind::WouldBlock.into())
            }
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

impl Journal {
    fn new(path: PathBuf, file: File, next_id: u32, request: &CopyMoveJobRequest) -> Self {
        // One source is enough, because this is looked at for each of many failed files.
        let source_folder = request
            .source_paths
            .first()
            .and_then(|path| Path::new(path).parent());
        let folders = source_folder
            .into_iter()
            .chain([Path::new(&request.destination_path)])
            .map(Path::to_owned)
            .collect();
        Self {
            path,
            writer: Mutex::new(Writer {
                file,
                pending: Vec::new(),
            }),
            next_id: AtomicU32::new(next_id),
            last_sync: Mutex::default(),
            is_syncing: Arc::default(),
            folders,
        }
    }

    pub(crate) fn create(folder: &Path, request: &CopyMoveJobRequest) -> std::io::Result<Self> {
        let name = file_name(&request.job_id).ok_or(std::io::ErrorKind::InvalidInput)?;
        fs::create_dir_all(folder)?;
        let path = folder.join(name);
        let mut file = File::options()
            .read(true)
            .append(true)
            .create_new(true)
            .open(&path)?;
        file.try_lock()?;
        let header = Header {
            version: FORMAT_VERSION,
            created_at: now_ms(),
            destination_volume: destination_volume(request),
            request: request.clone(),
        };
        let mut line = serde_json::to_vec(&header)?;
        line.push(b'\n');
        file.write_all(&line)?;
        Ok(Self::new(path, file, 0, request))
    }

    /// Takes the journal of a transfer that was interrupted.
    pub(crate) fn take(folder: &Path, id: &str) -> std::io::Result<(Self, SavedTransfer)> {
        let path = folder.join(file_name(id).ok_or(std::io::ErrorKind::InvalidInput)?);
        let mut file = File::options().read(true).append(true).open(&path)?;
        lock_patiently(&file)?;
        // Another process can have finished and deleted it while this one waited for the lock.
        if !path.exists() {
            return Err(std::io::ErrorKind::NotFound.into());
        }
        let saved = SavedTransfer::read(&mut file)?;
        // The last line can be cut off.
        file.write_all(b"\n")?;
        let next_id = saved
            .records
            .iter()
            .filter_map(|record| match record {
                Record::Start { id, .. } => Some(id + 1),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        let journal = Self::new(path, file, next_id, &saved.header.request);
        Ok((journal, saved))
    }

    fn writer(&self) -> MutexGuard<'_, Writer> {
        self.writer.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn write(&self, record: &Record) {
        let line = line_of(record);
        let mut writer = self.writer();
        writer.pending.extend(line);
        writer.flush();
    }

    /// For a record that may get lost. Without it a finished file is only compared again.
    pub(super) fn write_later(&self, record: &Record) {
        let line = line_of(record);
        self.writer().pending.extend(line);
    }

    pub(super) fn begin_run(&self) {
        self.write(&Record::Run {
            at: now_ms(),
            boot: sysinfo::System::boot_time(),
        });
    }

    pub(super) fn start_file(&self, target: &Path) -> u32 {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        self.write(&Record::Start {
            id,
            at: now_ms(),
            target: target.to_owned(),
        });
        id
    }

    /// A slow disk must not hold up the caller, so the sync runs on its own thread.
    pub(super) fn beat(&self, beat: Beat) {
        self.write(&Record::Beat(beat));
        let mut last_sync = self
            .last_sync
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if last_sync.is_some_and(|last_sync| last_sync.elapsed() < SYNC_INTERVAL)
            || self.is_syncing.swap(true, Ordering::Relaxed)
        {
            return;
        }
        *last_sync = Some(Instant::now());
        let file = self.writer().file.try_clone();
        let is_syncing = self.is_syncing.clone();
        std::thread::spawn(move || {
            if let Ok(file) = file {
                let _ = file.sync_data();
            }
            is_syncing.store(false, Ordering::Relaxed);
        });
    }

    pub(super) fn is_drive_gone(&self) -> bool {
        self.folders.iter().any(|folder| !folder.exists())
    }

    pub(crate) fn delete(self) {
        let _ = fs::remove_file(&self.path);
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        self.writer().flush();
    }
}

/// The content of a journal.
pub(crate) struct SavedTransfer {
    pub header: Header,
    pub(super) records: Vec<Record>,
}

impl SavedTransfer {
    fn read(file: &mut File) -> std::io::Result<Self> {
        let mut content = Vec::new();
        file.rewind()?;
        file.read_to_end(&mut content)?;
        if !content.contains(&b'\n') {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        let mut lines = content.split(|byte| *byte == b'\n');
        let header: Header = serde_json::from_slice(lines.next().unwrap_or_default())?;
        if header.version != FORMAT_VERSION {
            return Err(std::io::ErrorKind::Unsupported.into());
        }
        // A line that was cut off, or that a power loss filled with zeros, is left out.
        let records = lines
            .filter_map(|line| serde_json::from_slice(line).ok())
            .collect();
        Ok(Self { header, records })
    }

    /// Whether anything can have been written. If not, the transfer can start like a new one.
    pub(crate) fn has_started(&self) -> bool {
        !self.records.is_empty()
    }

    pub(crate) fn last_beat(&self) -> Beat {
        self.records
            .iter()
            .rev()
            .find_map(|record| match record {
                Record::Beat(beat) => Some(*beat),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// The folder of the transfer that can't be reached now, because its drive is not connected.
    pub(crate) fn missing_path(&self) -> Option<&str> {
        let request = &self.header.request;
        let is_other_volume = || {
            self.header.destination_volume.is_some()
                && self.header.destination_volume != destination_volume(request)
        };
        if !Path::new(&request.destination_path).is_dir() || is_other_volume() {
            return Some(&request.destination_path);
        }
        lost_source(request)
    }
}

fn lost_source(request: &CopyMoveJobRequest) -> Option<&str> {
    request
        .source_paths
        .iter()
        .find(|path| {
            Path::new(path)
                .parent()
                .is_some_and(|folder| !folder.exists())
        })
        .map(String::as_str)
}

/// Whether a transfer failed because one of its drives is gone.
pub(crate) fn has_lost_drive(request: &CopyMoveJobRequest) -> bool {
    !Path::new(&request.destination_path).exists() || lost_source(request).is_some()
}

/// The transfers that no process works with, the newest first.
pub(crate) fn list_saved(folder: &Path) -> Vec<(String, SavedTransfer)> {
    let mut found: Vec<(String, SavedTransfer)> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().is_none_or(|found| found != EXTENSION) {
                return None;
            }
            let mut file = File::open(&path).ok()?;
            file.try_lock_shared().ok()?;
            match SavedTransfer::read(&mut file) {
                Ok(saved) => Some((path.file_stem()?.to_str()?.to_owned(), saved)),
                Err(error) => {
                    // The app stopped while it created the journal, so nothing was copied yet.
                    let is_old = entry
                        .metadata()
                        .and_then(|metadata| metadata.modified())
                        .is_ok_and(|modified| {
                            modified.elapsed().is_ok_and(|age| age > TORN_HEADER_AGE)
                        });
                    if is_old && error.kind() == std::io::ErrorKind::UnexpectedEof {
                        let _ = fs::remove_file(&path);
                    }
                    None
                }
            }
        })
        .collect();
    found.sort_by_key(|(_, saved)| std::cmp::Reverse(saved.header.created_at));
    found
}
