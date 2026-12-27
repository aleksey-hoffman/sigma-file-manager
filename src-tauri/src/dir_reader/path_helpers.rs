// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::blocking_timeout::with_blocking_timeout;
use crate::utils::normalize_path;
use std::path::Path;
use std::sync::{Arc, OnceLock};
use tokio::sync::Semaphore;

const MAX_IN_FLIGHT_PATH_EXISTS_CHECKS: usize = 4;

fn path_exists_semaphore() -> Arc<Semaphore> {
    static SEMAPHORE: OnceLock<Arc<Semaphore>> = OnceLock::new();
    SEMAPHORE
        .get_or_init(|| Arc::new(Semaphore::new(MAX_IN_FLIGHT_PATH_EXISTS_CHECKS)))
        .clone()
}

pub fn get_parent_dir(path: String) -> Option<String> {
    Path::new(&path)
        .parent()
        .and_then(|parent| parent.to_str())
        .map(normalize_path)
}

pub fn path_exists(path: String) -> bool {
    let path = Path::new(&path);
    path.exists() || crate::archive::exists_in_archive(path)
}

pub fn path_is_regular_file(path: String) -> bool {
    Path::new(&path)
        .symlink_metadata()
        .map(|metadata| metadata.is_file())
        .unwrap_or(false)
}

pub async fn path_exists_with_timeout(path: String, timeout_ms: u64) -> Option<bool> {
    let permit = path_exists_semaphore().acquire_owned().await.ok()?;

    with_blocking_timeout(timeout_ms, move || {
        let _permit = permit;
        let path = Path::new(&path);
        if crate::archive::exists_in_archive(path) {
            return Some(true);
        }
        match path.symlink_metadata() {
            Ok(_) => Some(true),
            // A missing parent can be an offline volume or an unavailable share.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                let parent = path.parent()?;
                std::fs::read_dir(parent).ok().map(|_| false)
            }
            Err(_) => None,
        }
    })
    .await
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::path_exists_with_timeout;

    #[tokio::test]
    async fn only_a_missing_entry_under_an_accessible_parent_is_confirmed_absent() {
        let root = tempfile::tempdir().unwrap();
        let check = |name: &str| {
            path_exists_with_timeout(root.path().join(name).to_string_lossy().into_owned(), 2500)
        };
        std::fs::write(root.path().join("available"), b"keep").unwrap();
        assert_eq!(check("available").await, Some(true));
        assert_eq!(check("removed").await, Some(false));
        assert_eq!(check("unavailable/child").await, None);
    }
}
