// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Details from the property handlers of Windows, for WMV, WMA, MPEG, MTS and whatever else is installed.

use std::path::Path;
use std::time::Duration;

use windows::core::{BSTR, HSTRING, PROPVARIANT};
use windows::Win32::Storage::EnhancedStorage::*;
use windows::Win32::UI::Shell::PropertiesSystem::{
    IPropertyStore, SHGetPropertyStoreFromParsingName, GPS_BESTEFFORT, PROPERTYKEY,
};

use super::codecs::video_codec_from_fourcc;
use super::exif::{camera_name, is_sideways};
use super::text::clean_text;
use super::{MediaDetails, MediaKind};
use crate::open_with::shell_path;
use crate::shell_threads::{ShellCallError, ShellThreads};

const PROPERTY_TIME_LIMIT: Duration = Duration::from_secs(5);

static PROPERTY_THREADS: ShellThreads = ShellThreads::new("media-properties", 4);

struct Properties(IPropertyStore);

impl Properties {
    fn value(&self, key: &PROPERTYKEY) -> Option<PROPVARIANT> {
        unsafe { self.0.GetValue(key) }
            .ok()
            .filter(|value| !value.is_empty())
    }

    fn integer(&self, key: &PROPERTYKEY) -> Option<u32> {
        u32::try_from(&self.value(key)?).ok()
    }

    fn float(&self, key: &PROPERTYKEY) -> Option<f64> {
        f64::try_from(&self.value(key)?).ok()
    }

    fn text(&self, key: &PROPERTYKEY) -> Option<String> {
        clean_text(&BSTR::try_from(&self.value(key)?).ok()?.to_string())
    }
}

fn request_properties(shell_path: &str) -> Option<MediaDetails> {
    let store: IPropertyStore = unsafe {
        SHGetPropertyStoreFromParsingName(&HSTRING::from(shell_path), None, GPS_BESTEFFORT)
    }
    .ok()?;
    let properties = Properties(store);
    let duration = properties
        .value(&PKEY_Media_Duration)
        .and_then(|value| u64::try_from(&value).ok())
        .map(|ticks| ticks as f64 / 1e7);
    let video_size = properties
        .integer(&PKEY_Video_FrameWidth)
        .zip(properties.integer(&PKEY_Video_FrameHeight));
    let image_size = properties
        .integer(&PKEY_Image_HorizontalSize)
        .zip(properties.integer(&PKEY_Image_VerticalSize));
    let mut details = MediaDetails {
        duration,
        title: properties.text(&PKEY_Title),
        ..Default::default()
    };

    if let Some((width, height)) = video_size {
        let is_turned = properties
            .integer(&PKEY_Video_Orientation)
            .is_some_and(|degrees| degrees % 180 == 90);
        details.kind = MediaKind::Video;
        (details.width, details.height) = if is_turned {
            (Some(height), Some(width))
        } else {
            (Some(width), Some(height))
        };
        details.frame_rate = properties
            .integer(&PKEY_Video_FrameRate)
            .map(|rate| f64::from(rate) / 1000.0);
        details.video_codec = properties
            .integer(&PKEY_Video_FourCC)
            .and_then(|fourcc| video_codec_from_fourcc(&fourcc.to_le_bytes()));
        details.bitrate = properties.integer(&PKEY_Video_TotalBitrate);
    } else if let Some((width, height)) = image_size.filter(|_| duration.is_none()) {
        details.kind = MediaKind::Image;
        (details.width, details.height) =
            if is_sideways(properties.integer(&PKEY_Photo_Orientation)) {
                (Some(height), Some(width))
            } else {
                (Some(width), Some(height))
            };
        details.bit_depth = properties.integer(&PKEY_Image_BitDepth);
        details.dpi = properties.float(&PKEY_Image_HorizontalResolution);
        details.camera = camera_name(
            properties.text(&PKEY_Photo_CameraManufacturer),
            properties.text(&PKEY_Photo_CameraModel),
        );
        details.lens = properties.text(&PKEY_Photo_LensModel);
        details.exposure_time = properties.float(&PKEY_Photo_ExposureTime);
        details.aperture = properties.float(&PKEY_Photo_FNumber);
        details.iso = properties.integer(&PKEY_Photo_ISOSpeed);
        details.focal_length = properties.float(&PKEY_Photo_FocalLength);
        return Some(details);
    } else if duration.is_some() {
        details.kind = MediaKind::Audio;
        details.bitrate = properties.integer(&PKEY_Audio_EncodingBitrate);
    } else {
        return None;
    }

    details.sample_rate = properties.integer(&PKEY_Audio_SampleRate);
    details.channels = properties.integer(&PKEY_Audio_ChannelCount);
    details.artist = properties.text(&PKEY_Music_Artist);
    details.album = properties.text(&PKEY_Music_AlbumTitle);
    details.track = properties.integer(&PKEY_Music_TrackNumber);
    details.year = properties.integer(&PKEY_Media_Year);
    Some(details)
}

/// The caller makes sure that the file is stored on this device.
pub fn read_shell_properties(path: &Path) -> Result<Option<MediaDetails>, ShellCallError> {
    let shell_path = shell_path(&path.to_string_lossy());
    PROPERTY_THREADS.run(PROPERTY_TIME_LIMIT, move || request_properties(&shell_path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_without_media_has_no_details() {
        let temp_dir = tempfile::tempdir().unwrap();
        let path = temp_dir.path().join("notes.txt");
        std::fs::write(&path, b"text").unwrap();
        assert_eq!(read_shell_properties(&path), Ok(None));
    }

    #[test]
    fn windows_knows_the_size_of_a_picture() {
        let temp_dir = tempfile::tempdir().unwrap();
        let path = temp_dir.path().join("picture.png");
        image::RgbImage::new(30, 20).save(&path).unwrap();
        let details = read_shell_properties(&path).unwrap().unwrap();
        assert_eq!((details.width, details.height), (Some(30), Some(20)));
    }
}
