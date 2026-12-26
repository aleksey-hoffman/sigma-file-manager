// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The mark that tells Windows a file came from the internet. SmartScreen and Office check it
//! before they open the file.

use std::io;
use std::path::Path;

pub struct WebMark(#[cfg(windows)] Vec<u8>);

#[cfg(windows)]
const MAX_MARK_BYTES: u64 = 64 * 1024;

#[cfg(windows)]
fn mark_stream(path: &Path) -> std::path::PathBuf {
    let mut stream = path.as_os_str().to_owned();
    stream.push(":Zone.Identifier");
    stream.into()
}

/// FAT drives and some network folders can't keep the mark at all.
#[cfg(windows)]
fn is_unsupported(error: &io::Error) -> bool {
    use windows::Win32::Foundation::{
        ERROR_INVALID_NAME, ERROR_INVALID_PARAMETER, ERROR_NOT_SUPPORTED,
    };

    error.raw_os_error().is_some_and(|code| {
        [
            ERROR_INVALID_NAME,
            ERROR_INVALID_PARAMETER,
            ERROR_NOT_SUPPORTED,
        ]
        .iter()
        .any(|unsupported| unsupported.0 as i32 == code)
    })
}

impl WebMark {
    #[cfg(windows)]
    pub fn read(path: &Path) -> io::Result<Option<Self>> {
        use std::io::Read;

        let stream = match std::fs::File::open(mark_stream(path)) {
            Ok(stream) => stream,
            Err(error) if error.kind() == io::ErrorKind::NotFound || is_unsupported(&error) => {
                return Ok(None)
            }
            Err(error) => return Err(error),
        };
        let mut mark = Vec::new();
        stream.take(MAX_MARK_BYTES).read_to_end(&mut mark)?;

        Ok(Some(Self(mark)))
    }

    #[cfg(not(windows))]
    pub fn read(_path: &Path) -> io::Result<Option<Self>> {
        Ok(None)
    }

    /// Whether files in this folder can have the mark.
    pub fn fits(folder: &Path) -> bool {
        #[cfg(windows)]
        return !crate::disk_space::is_without_named_streams(folder);
        #[cfg(not(windows))]
        {
            let _ = folder;
            false
        }
    }

    #[cfg(windows)]
    pub fn write_to(&self, path: &Path) -> io::Result<()> {
        match std::fs::write(mark_stream(path), &self.0) {
            Err(error) if is_unsupported(&error) => Ok(()),
            result => result,
        }
    }

    #[cfg(not(windows))]
    pub fn write_to(&self, _path: &Path) -> io::Result<()> {
        Ok(())
    }
}
