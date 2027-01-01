// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Linux file managers mark cut files with a format of their own next to the file list. GNOME
//! Files, Nemo, Caja, Thunar and PCManFM share one, Dolphin has another.

use std::path::PathBuf;

use arboard::{Clipboard, GetExtLinux, SetExtLinux};
use tauri::Url;

const URI_LIST_FORMAT: &str = "text/uri-list";
const GNOME_FORMAT: &str = "x-special/gnome-copied-files";
const KDE_CUT_FORMAT: &str = "application/x-kde-cutselection";

pub(super) fn set_files(
    clipboard: &mut Clipboard,
    paths: &[PathBuf],
    is_move: bool,
) -> Result<(), String> {
    // Links stay links here: resolving them would make another app move the file they point to.
    let uris: Vec<String> = paths
        .iter()
        .filter(|path| path.symlink_metadata().is_ok())
        .filter_map(|path| Url::from_file_path(path).ok())
        .map(String::from)
        .collect();

    if uris.is_empty() {
        return Err("None of the files can be put on the clipboard".to_string());
    }

    clipboard
        .set()
        .named_formats(file_formats(&uris, is_move))
        .map_err(|error| error.to_string())
}

/// Returns `None` when the app that filled the clipboard didn't say if the files were cut.
pub(super) fn read_is_move(clipboard: &mut Clipboard) -> Option<bool> {
    let mut read = |name| clipboard.get().named_format(name).ok();

    read(GNOME_FORMAT)
        .and_then(|content| parse_gnome_format(&content))
        .or_else(|| read(KDE_CUT_FORMAT).map(|content| content.first() == Some(&b'1')))
}

fn file_formats(uris: &[String], is_move: bool) -> Vec<(String, Vec<u8>)> {
    let gnome_operation = if is_move { "cut" } else { "copy" };
    let kde_cut = if is_move { "1" } else { "0" };

    vec![
        (
            URI_LIST_FORMAT.to_string(),
            format!("{}\r\n", uris.join("\r\n")).into_bytes(),
        ),
        (
            GNOME_FORMAT.to_string(),
            format!("{gnome_operation}\n{}", uris.join("\n")).into_bytes(),
        ),
        (KDE_CUT_FORMAT.to_string(), kde_cut.as_bytes().to_vec()),
    ]
}

fn parse_gnome_format(content: &[u8]) -> Option<bool> {
    match content.split(|byte| *byte == b'\n').next()? {
        b"cut" => Some(true),
        b"copy" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cut_files_are_marked_for_other_file_managers() {
        let uris = ["file:///a%20b".to_string(), "file:///c".to_string()];
        let formats = file_formats(&uris, true);

        assert_eq!(formats[0].1, b"file:///a%20b\r\nfile:///c\r\n");
        assert_eq!(formats[1].1, b"cut\nfile:///a%20b\nfile:///c");
        assert_eq!(formats[2].1, b"1");
        assert_eq!(file_formats(&uris, false)[2].1, b"0");
    }

    #[test]
    fn the_gnome_format_says_if_files_were_cut() {
        assert_eq!(parse_gnome_format(b"cut\nfile:///a"), Some(true));
        assert_eq!(parse_gnome_format(b"copy\nfile:///a"), Some(false));
        assert_eq!(parse_gnome_format(b""), None);
    }
}
