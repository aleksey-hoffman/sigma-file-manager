// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use crate::utils::{is_unc_recycle_path, path_is_gone};
use rayon::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const SIZE_CHECK_TIME_LIMIT: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BinLimits {
    available: bool,
    max_item_bytes: Option<u64>,
}

const UNLIMITED: BinLimits = BinLimits {
    available: true,
    max_item_bytes: None,
};
const UNAVAILABLE: BinLimits = BinLimits {
    available: false,
    max_item_bytes: None,
};

/// Remembers the limits per parent folder, so a big selection asks Windows only once.
#[derive(Default)]
pub struct BinLookup {
    limits_by_folder: HashMap<PathBuf, BinLimits>,
}

impl BinLookup {
    fn limits(&mut self, path: &str) -> BinLimits {
        if is_unc_recycle_path(path) {
            return UNAVAILABLE;
        }

        let folder = Path::new(path).parent().unwrap_or(Path::new(path));

        if let Some(limits) = self.limits_by_folder.get(folder) {
            return *limits;
        }

        let limits = folder_bin_limits(folder);
        self.limits_by_folder.insert(folder.to_path_buf(), limits);
        limits
    }

    pub fn is_available(&mut self, path: &str) -> bool {
        self.limits(path).available
    }
}

#[cfg(not(windows))]
fn folder_bin_limits(_folder: &Path) -> BinLimits {
    UNLIMITED
}

#[cfg(windows)]
fn folder_bin_limits(folder: &Path) -> BinLimits {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        GetDriveTypeW, GetVolumeNameForVolumeMountPointW, GetVolumePathNameW,
    };

    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_REMOTE: u32 = 4;

    if !folder.is_absolute() {
        return UNLIMITED;
    }

    let folder_text = folder.to_string_lossy().replace('/', "\\");
    let folder_wide = crate::utils::windows_api_path(Path::new(&folder_text));
    let mut volume_root = vec![0u16; folder_wide.len().max(260) + 1];

    if unsafe { GetVolumePathNameW(PCWSTR(folder_wide.as_ptr()), &mut volume_root) }.is_err() {
        return UNLIMITED;
    }

    let drive_type = unsafe { GetDriveTypeW(PCWSTR(volume_root.as_ptr())) };

    if matches!(drive_type, DRIVE_REMOVABLE | DRIVE_REMOTE) || recycling_disabled_by_policy() {
        return UNAVAILABLE;
    }

    let mut volume_name = [0u16; 64];

    if unsafe { GetVolumeNameForVolumeMountPointW(PCWSTR(volume_root.as_ptr()), &mut volume_name) }
        .is_err()
    {
        return UNLIMITED;
    }

    let volume_name = String::from_utf16_lossy(&volume_name);

    match (volume_name.find('{'), volume_name.find('}')) {
        (Some(start), Some(end)) if start < end => volume_bin_limits(&volume_name[start..=end]),
        _ => UNLIMITED,
    }
}

#[cfg(windows)]
fn recycling_disabled_by_policy() -> bool {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;

    [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .any(|hive| {
            RegKey::predef(hive)
                .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer")
                .and_then(|key| key.get_value::<u32, _>("NoRecycleFiles"))
                .is_ok_and(|value| value != 0)
        })
}

#[cfg(windows)]
fn volume_bin_limits(volume_guid: &str) -> BinLimits {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(format!(
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume\{volume_guid}"
    )) else {
        return UNLIMITED;
    };

    if key
        .get_value::<u32, _>("NukeOnDelete")
        .is_ok_and(|value| value != 0)
    {
        return UNAVAILABLE;
    }

    BinLimits {
        available: true,
        max_item_bytes: key
            .get_value::<u32, _>("MaxCapacity")
            .ok()
            .map(|megabytes| u64::from(megabytes) * 1024 * 1024),
    }
}

/// Stops at the limit or the deadline. An unfinished check counts as "fits", because Windows
/// asks by itself before it deletes an item that turns out to be too large.
fn is_larger_than(path: &Path, limit: u64, deadline: Instant) -> bool {
    let mut total: u64 = 0;

    for entry in walkdir::WalkDir::new(path)
        .follow_root_links(false)
        .into_iter()
        .flatten()
    {
        if entry.file_type().is_file() {
            total += entry.metadata().map_or(0, |metadata| metadata.len());
        }

        if total > limit {
            return true;
        }

        if Instant::now() > deadline {
            return false;
        }
    }

    false
}

fn cannot_be_recycled(path: &str, limits: BinLimits, deadline: Instant) -> bool {
    !limits.available
        || limits
            .max_item_bytes
            .is_some_and(|limit| is_larger_than(Path::new(path), limit, deadline))
}

pub fn unavailable_paths(paths: Vec<String>) -> Vec<String> {
    let mut lookup = BinLookup::default();
    let paths_with_limits: Vec<(String, BinLimits)> = paths
        .into_iter()
        .map(|path| {
            let limits = lookup.limits(&path);
            (path, limits)
        })
        .collect();
    let deadline = Instant::now() + SIZE_CHECK_TIME_LIMIT;

    paths_with_limits
        .into_par_iter()
        .filter(|(path, limits)| cannot_be_recycled(path, *limits, deadline))
        .map(|(path, _)| path)
        .collect()
}

/// Windows needs about as long to start a recycle operation as to recycle several files, so
/// items are sent together. A batch reports only its first failure and may stop early, so the
/// items it left behind are sent again one by one to get a result for each of them. Items that
/// are left after a cancel are not errors: their result is `Ok(false)`.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn send_batch(
    paths: &[&Path],
    cancel: &AtomicBool,
    send: impl Fn(&[&Path]) -> Result<(), String>,
) -> Vec<Result<bool, String>> {
    let batch_result = send(paths);
    // An item Windows already gave a reason for would only fail, or ask the user, once more.
    let is_batch_failure = |path: &Path| {
        batch_result.as_ref().is_err_and(|error| {
            let same_slashes = |text: &str| text.replace('\\', "/");
            same_slashes(error).contains(&format!("{}: ", same_slashes(&path.to_string_lossy())))
        })
    };

    paths
        .iter()
        .map(|path| {
            if path_is_gone(path) {
                return Ok(true);
            }

            let result = if paths.len() == 1 || is_batch_failure(path) {
                batch_result.clone()
            } else if cancel.load(Ordering::Relaxed) {
                return Ok(false);
            } else {
                send(&[path])
            };

            if path_is_gone(path) {
                Ok(true)
            } else {
                Err(result
                    .err()
                    .unwrap_or_else(|| format!("Could not move to the trash: {}", path.display())))
            }
        })
        .collect()
}

#[cfg(not(target_os = "macos"))]
pub fn move_to_trash(paths: &[&Path], cancel: &AtomicBool) -> Vec<Result<bool, String>> {
    send_batch(paths, cancel, |batch| {
        trash::delete_all(batch).map_err(crate::utils::format_trash_error)
    })
}

#[cfg(target_os = "macos")]
pub fn move_to_trash(paths: &[&Path], cancel: &AtomicBool) -> Vec<Result<bool, String>> {
    paths
        .iter()
        .map(|path| {
            if cancel.load(Ordering::Relaxed) {
                return Ok(false);
            }

            let trashed_path = crate::utils::trash_macos_item(path)?;
            crate::delete_job::record_macos_trashed_item(&path.to_string_lossy(), trashed_path);
            Ok(true)
        })
        .collect()
}

/// `$Rxxxxxx.ext` holds the item and `$Ixxxxxx.ext` says where it came from.
#[cfg(windows)]
fn bin_record_path(item_path: &Path) -> Option<PathBuf> {
    let name = item_path.file_name()?.to_str()?;
    Some(item_path.with_file_name(format!("$I{}", name.strip_prefix("$R")?)))
}

/// Moving an item out of the bin leaves its record behind.
#[cfg(windows)]
pub fn remove_stale_bin_records(item_paths: &[PathBuf]) {
    for item_path in item_paths {
        if let Some(record_path) = bin_record_path(item_path) {
            if path_is_gone(item_path) {
                let _ = std::fs::remove_file(record_path);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::fs;

    #[test]
    fn only_items_over_the_limit_cannot_be_recycled() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("photos");
        fs::create_dir_all(folder.join("nested")).unwrap();
        fs::write(folder.join("first.jpg"), [0; 600]).unwrap();
        fs::write(folder.join("nested/second.jpg"), [0; 600]).unwrap();
        let folder_text = folder.to_string_lossy();
        let deadline = Instant::now() + Duration::from_secs(60);
        let limited = |bytes| BinLimits {
            available: true,
            max_item_bytes: Some(bytes),
        };

        assert!(cannot_be_recycled(&folder_text, limited(1199), deadline));
        assert!(!cannot_be_recycled(&folder_text, limited(1200), deadline));
        assert!(!cannot_be_recycled(&folder_text, UNLIMITED, deadline));
        assert!(cannot_be_recycled(&folder_text, UNAVAILABLE, deadline));
    }

    #[test]
    fn a_link_is_not_measured_by_what_it_points_to() {
        let temp = tempfile::tempdir().unwrap();
        let folder = temp.path().join("photos");
        let link = temp.path().join("link");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("photo.jpg"), [0; 600]).unwrap();
        crate::permanent_delete::tests::link_folder(&folder, &link);
        let deadline = Instant::now() + Duration::from_secs(60);

        assert!(is_larger_than(&folder, 500, deadline));
        assert!(!is_larger_than(&link, 500, deadline));
    }

    #[test]
    fn cancel_stops_the_one_by_one_retry() {
        let temp = tempfile::tempdir().unwrap();
        let first = temp.path().join("first.txt");
        let second = temp.path().join("second.txt");
        fs::write(&first, b"first").unwrap();
        fs::write(&second, b"second").unwrap();
        let cancel = AtomicBool::new(false);

        let results = send_batch(&[&first, &second], &cancel, |batch| {
            if batch.len() > 1 {
                return Err("batch failed".to_string());
            }
            cancel.store(true, Ordering::Relaxed);
            fs::remove_file(batch[0]).map_err(|error| error.to_string())
        });

        assert_eq!(results, vec![Ok(true), Ok(false)]);
        assert!(second.exists());
    }

    #[test]
    fn network_paths_cannot_be_recycled() {
        let share_path = r"\\server\share\file.txt".to_string();
        let local_path = std::env::temp_dir()
            .join("notes.txt")
            .to_string_lossy()
            .into_owned();

        assert_eq!(
            unavailable_paths(vec![local_path, share_path.clone()]),
            vec![share_path]
        );
    }

    #[test]
    fn a_failed_batch_still_trashes_the_items_that_can_be_trashed() {
        let temp = tempfile::tempdir().unwrap();
        let free = temp.path().join("free.txt");
        let locked = temp.path().join("locked.txt");
        fs::write(&free, b"free").unwrap();
        fs::write(&locked, b"locked").unwrap();
        let batch_sizes = RefCell::new(Vec::new());

        let results = send_batch(&[&locked, &free], &AtomicBool::new(false), |batch| {
            batch_sizes.borrow_mut().push(batch.len());

            for path in batch {
                if *path == locked {
                    return Err("in use".to_string());
                }
                fs::remove_file(path).unwrap();
            }
            Ok(())
        });

        assert_eq!(results, vec![Err("in use".to_string()), Ok(true)]);
        assert_eq!(*batch_sizes.borrow(), vec![2, 1, 1]);
        assert!(locked.exists());
    }

    #[test]
    fn an_item_that_windows_refused_by_name_is_not_sent_again() {
        let temp = tempfile::tempdir().unwrap();
        let refused = temp.path().join("refused.bin");
        let other = temp.path().join("other.txt");
        fs::write(&refused, b"refused").unwrap();
        fs::write(&other, b"other").unwrap();
        let sent = RefCell::new(Vec::new());

        let results = send_batch(&[&refused, &other], &AtomicBool::new(false), |batch| {
            sent.borrow_mut().push(batch.len());

            if batch.contains(&refused.as_path()) {
                return Err(format!("windows error: {}: cancelled", refused.display()));
            }
            fs::remove_file(batch[0]).map_err(|error| error.to_string())
        });

        assert!(results[0].is_err());
        assert_eq!(results[1], Ok(true));
        assert_eq!(*sent.borrow(), vec![2, 1]);
    }

    #[test]
    fn an_item_that_was_left_in_place_is_not_reported_as_trashed() {
        let temp = tempfile::tempdir().unwrap();
        let kept = temp.path().join("kept.txt");
        fs::write(&kept, b"kept").unwrap();

        assert!(send_batch(&[&kept], &AtomicBool::new(false), |_| Ok(()))[0].is_err());
    }

    #[cfg(windows)]
    #[test]
    fn only_records_of_restored_items_are_removed() {
        let temp = tempfile::tempdir().unwrap();
        let restored = temp.path().join("$RABC123.txt");
        let still_in_bin = temp.path().join("$RXYZ789");
        fs::write(temp.path().join("$IABC123.txt"), b"record").unwrap();
        fs::write(temp.path().join("$IXYZ789"), b"record").unwrap();
        fs::write(&still_in_bin, b"data").unwrap();

        remove_stale_bin_records(&[restored, still_in_bin]);

        assert!(!temp.path().join("$IABC123.txt").exists());
        assert!(temp.path().join("$IXYZ789").exists());
    }
}
