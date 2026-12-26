// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Thumbnails that Windows makes, for files SFM cannot decode itself.

use image::{DynamicImage, RgbaImage};
use once_cell::sync::Lazy;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::DeleteObject;
use windows::Win32::UI::Shell::{
    AssocQueryStringW, IShellItemImageFactory, SHCreateItemFromParsingName, ASSOCF_NONE,
    ASSOCSTR_SHELLEXTENSION, SIIGBF_THUMBNAILONLY,
};

use crate::open_with::{hbitmap_to_rgba, shell_path};
use crate::shell_threads::{ShellCallError, ShellThreads};

const THUMBNAIL_TIME_LIMIT: Duration = Duration::from_secs(10);
/// IThumbnailProvider and the older IExtractImage, which font previews still use.
const THUMBNAIL_HANDLER_INTERFACES: [&str; 2] = [
    "{E357FCCD-A995-4576-B01F-234630154E96}",
    "{BB2E617C-0920-11D1-9A0B-00C04FC2D6C1}",
];
/// The handler for shortcuts draws the thumbnail of the target, so a shortcut would look like it.
const EXTENSIONS_WITHOUT_THUMBNAILS: [&str; 1] = ["lnk"];

static THUMBNAIL_THREADS: ShellThreads = ShellThreads::new("shell-thumbnail", 4);
static HANDLER_BY_EXTENSION: Lazy<Mutex<HashMap<String, bool>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));
static TIMED_OUT_SOURCES: Lazy<Mutex<HashSet<(PathBuf, u64)>>> =
    Lazy::new(|| Mutex::new(HashSet::new()));

fn has_registered_handler(extension: &str) -> bool {
    let association = HSTRING::from(format!(".{extension}"));

    THUMBNAIL_HANDLER_INTERFACES.iter().any(|interface_id| {
        let mut handler_id = [0u16; 64];
        let mut handler_id_length = handler_id.len() as u32;

        unsafe {
            AssocQueryStringW(
                ASSOCF_NONE,
                ASSOCSTR_SHELLEXTENSION,
                &association,
                &HSTRING::from(*interface_id),
                PWSTR(handler_id.as_mut_ptr()),
                &mut handler_id_length,
            )
        }
        .is_ok()
    })
}

pub fn has_thumbnail_handler(extension: &str) -> bool {
    let extension = extension.to_lowercase();

    if extension.is_empty() || EXTENSIONS_WITHOUT_THUMBNAILS.contains(&extension.as_str()) {
        return false;
    }

    if let Some(has_handler) = HANDLER_BY_EXTENSION
        .lock()
        .ok()
        .and_then(|handlers| handlers.get(&extension).copied())
    {
        return has_handler;
    }

    let has_handler = has_registered_handler(&extension);

    if let Ok(mut handlers) = HANDLER_BY_EXTENSION.lock() {
        handlers.insert(extension, has_handler);
    }

    has_handler
}

fn remove_premultiplied_alpha(pixels: &mut [u8]) {
    for pixel in pixels.chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);

        if alpha == 0 || alpha == 255 {
            continue;
        }

        for channel in &mut pixel[..3] {
            *channel = ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
        }
    }
}

/// Windows does not read an online-only file here: it asks the sync provider for a thumbnail.
fn request_thumbnail(shell_path: &str, max_dimension: u32) -> Result<DynamicImage, String> {
    let dimension = max_dimension as i32;

    unsafe {
        let image_factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(&HSTRING::from(shell_path), None)
                .map_err(|error| format!("Failed to open the file in the shell: {error}"))?;
        let bitmap = image_factory
            .GetImage(
                SIZE {
                    cx: dimension,
                    cy: dimension,
                },
                SIIGBF_THUMBNAILONLY,
            )
            .map_err(|error| format!("Windows has no thumbnail for the file: {error}"))?;
        let pixels = hbitmap_to_rgba(bitmap);
        let _ = DeleteObject(bitmap);

        let (mut pixels, width, height) =
            pixels.ok_or_else(|| "Failed to read the shell thumbnail".to_string())?;
        remove_premultiplied_alpha(&mut pixels);

        RgbaImage::from_raw(width, height, pixels)
            .map(DynamicImage::ImageRgba8)
            .ok_or_else(|| "The shell thumbnail has an invalid size".to_string())
    }
}

pub fn shell_thumbnail(
    source_path: &Path,
    modified_time: u64,
    max_dimension: u32,
) -> Result<DynamicImage, String> {
    let source_key = (source_path.to_path_buf(), modified_time);

    if TIMED_OUT_SOURCES
        .lock()
        .is_ok_and(|sources| sources.contains(&source_key))
    {
        return Err("Windows took too long to make this thumbnail earlier".to_string());
    }

    let shell_path = shell_path(&source_path.to_string_lossy());
    let result = THUMBNAIL_THREADS.run(THUMBNAIL_TIME_LIMIT, move || {
        request_thumbnail(&shell_path, max_dimension)
    });

    match result {
        Ok(thumbnail) => thumbnail,
        Err(error) => {
            if error == ShellCallError::TimedOut {
                log::warn!(
                    "Windows took too long to make a thumbnail of {}",
                    source_path.display()
                );
                if let Ok(mut sources) = TIMED_OUT_SOURCES.lock() {
                    sources.insert(source_key);
                }
            }

            Err(error.to_string())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_type_without_a_handler_has_no_thumbnail_instead_of_an_icon() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = temp_dir.path().join("notes.sfm-unknown-type");
        std::fs::write(&source_path, b"text").unwrap();

        assert!(!has_thumbnail_handler("sfm-unknown-type"));
        assert!(shell_thumbnail(&source_path, 1, 128).is_err());
    }

    #[test]
    fn a_shell_thumbnail_is_upright_and_keeps_its_colors() {
        let temp_dir = tempfile::tempdir().unwrap();
        let source_path = temp_dir.path().join("photo.bmp");
        let source = RgbaImage::from_fn(600, 300, |_, row| {
            if row < 150 {
                image::Rgba([250, 10, 10, 255])
            } else {
                image::Rgba([10, 10, 250, 255])
            }
        });
        DynamicImage::ImageRgba8(source)
            .to_rgb8()
            .save_with_format(&source_path, image::ImageFormat::Bmp)
            .unwrap();

        let thumbnail = shell_thumbnail(&source_path, 1, 128).unwrap().to_rgba8();

        assert_eq!(thumbnail.dimensions(), (128, 64));
        let top = thumbnail.get_pixel(64, 8).0;
        let bottom = thumbnail.get_pixel(64, 56).0;
        assert!(top[0] > 200 && top[2] < 60 && top[3] == 255, "{top:?}");
        assert!(
            bottom[2] > 200 && bottom[0] < 60 && bottom[3] == 255,
            "{bottom:?}"
        );
    }

    #[test]
    fn translucent_pixels_get_their_color_back() {
        let mut pixels = [50, 0, 100, 128, 0, 0, 0, 0, 9, 8, 7, 255];
        remove_premultiplied_alpha(&mut pixels);
        assert_eq!(pixels, [100, 0, 199, 128, 0, 0, 0, 0, 9, 8, 7, 255]);
    }
}
