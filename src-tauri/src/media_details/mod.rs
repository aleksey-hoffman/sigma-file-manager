// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Dimensions, duration, camera, tags and other details of photos, videos and music.
//!
//! Only the headers are read, with parsers that need no codecs. Windows adds what its own property
//! handlers know about other formats.

mod bmff;
mod chunks;
mod codecs;
mod exif;
mod id3;
mod images;
mod matroska;
mod reader_threads;
mod sound;
mod source;
mod text;
#[cfg(windows)]
mod windows_properties;

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use once_cell::sync::Lazy;

use crate::raw_image_preview::is_raw_image_path;
use crate::utils::{is_online_only_from_metadata, path_extension_lowercase};
use source::MediaSource;

const MAX_PATHS_PER_REQUEST: usize = 1000;
const MAX_SIDE: u32 = 10_000_000;
const MAX_DURATION_SECONDS: f64 = 1e8;

static ACTIVE_REQUESTS: Lazy<Mutex<HashMap<String, Arc<AtomicBool>>>> = Lazy::new(Mutex::default);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaKind {
    #[default]
    Image,
    Video,
    Audio,
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct GpsLocation {
    pub latitude: f64,
    pub longitude: f64,
}

impl GpsLocation {
    /// Devices without a signal write zeros.
    fn new(latitude: f64, longitude: f64) -> Option<Self> {
        let is_valid = latitude.abs() <= 90.0
            && longitude.abs() <= 180.0
            && (latitude != 0.0 || longitude != 0.0);
        is_valid.then_some(Self {
            latitude,
            longitude,
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaDetails {
    pub kind: MediaKind,
    /// The way the picture is shown, after its rotation.
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub bit_depth: Option<u32>,
    pub dpi: Option<f64>,
    pub camera: Option<String>,
    pub lens: Option<String>,
    pub exposure_time: Option<f64>,
    pub aperture: Option<f64>,
    pub iso: Option<u32>,
    pub focal_length: Option<f64>,
    pub focal_length_35mm: Option<u32>,
    /// ISO 8601. The clock of the camera, or UTC when it ends with `Z`.
    pub taken_at: Option<String>,
    pub location: Option<GpsLocation>,
    pub duration: Option<f64>,
    pub frame_rate: Option<f64>,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub bitrate: Option<u32>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u32>,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub track: Option<u32>,
    pub track_count: Option<u32>,
    pub year: Option<u32>,
}

impl MediaDetails {
    fn set_average_bitrate(&mut self, byte_count: u64) {
        self.bitrate = self
            .duration
            .filter(|duration| *duration > 0.0)
            .map(|duration| (byte_count as f64 * 8.0 / duration) as u32);
    }

    /// Drops the values that only a damaged file can have.
    fn checked(mut self) -> Option<Self> {
        let is_positive = |number: &f64| number.is_finite() && *number > 0.0;
        let is_side = |side: &u32| (1..=MAX_SIDE).contains(side);

        if !(self.width.as_ref().is_some_and(is_side) && self.height.as_ref().is_some_and(is_side))
        {
            self.width = None;
            self.height = None;
        }

        self.bit_depth = self.bit_depth.filter(|bits| (1..=1024).contains(bits));
        self.dpi = self.dpi.filter(|dpi| (1.0..100_000.0).contains(dpi));
        self.exposure_time = self.exposure_time.filter(is_positive);
        self.aperture = self.aperture.filter(is_positive);
        self.iso = self.iso.filter(|iso| *iso > 0);
        self.focal_length = self.focal_length.filter(is_positive);
        self.focal_length_35mm = self.focal_length_35mm.filter(|length| *length > 0);
        self.duration = self
            .duration
            .filter(|duration| is_positive(duration) && *duration < MAX_DURATION_SECONDS);
        self.frame_rate = self
            .frame_rate
            .filter(|rate| is_positive(rate) && *rate <= 1000.0);
        self.bitrate = self
            .bitrate
            .filter(|bitrate| *bitrate > 0 && *bitrate < u32::MAX);
        self.sample_rate = self
            .sample_rate
            .filter(|rate| (1..=10_000_000).contains(rate));
        self.channels = self
            .channels
            .filter(|channels| (1..=255).contains(channels));
        self.track = self.track.filter(|track| *track > 0);
        self.track_count = self.track_count.filter(|count| *count > 0);

        let has_details = self.width.is_some()
            || self.duration.is_some()
            || self.sample_rate.is_some()
            || self.camera.is_some();
        has_details.then_some(self)
    }
}

#[derive(Clone, Debug, PartialEq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaDetailsResult {
    /// False when the file could not be read now, for example because its drive doesn't respond.
    pub is_read: bool,
    pub details: Option<MediaDetails>,
}

impl MediaDetailsResult {
    const UNREAD: Self = Self {
        is_read: false,
        details: None,
    };
}

fn utc_date_from_unix_seconds(seconds: i64) -> Option<String> {
    let days = seconds.div_euclid(86_400);
    let time = seconds.rem_euclid(86_400);

    if !(-60_000..=2_000_000).contains(&days) {
        return None;
    }

    // Counts the years from March, so that a leap day is the last day of a year.
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = (shifted_month + 2) % 12 + 1;
    let year = era * 400 + year_of_era + i64::from(month <= 2);

    Some(format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        time / 3600,
        time / 60 % 60,
        time % 60
    ))
}

fn parse(source: &mut MediaSource, extension: &str, is_raw: bool) -> Option<MediaDetails> {
    let header = source.read_up_to(0, 12)?;
    let prefers_audio = matches!(extension, "m4a" | "m4b" | "m4r" | "aax");

    let details = match header.as_slice() {
        [0xff, 0xd8, 0xff, ..] => images::read_jpeg(source, 0),
        [0x89, b'P', b'N', b'G', ..] => images::read_png(source),
        [b'G', b'I', b'F', b'8', ..] => images::read_gif(source),
        [b'B', b'M', ..] if matches!(extension, "bmp" | "dib") => images::read_bmp(source),
        [b'8', b'B', b'P', b'S', ..] => images::read_photoshop(source),
        [0, 0, 1 | 2, 0, ..] if matches!(extension, "ico" | "cur") => images::read_icon(source),
        [b'I', b'I', b'*', 0, ..]
        | [b'M', b'M', 0, b'*', ..]
        | [b'I', b'I', b'U', 0, ..]
        | [b'I', b'I', b'R', b'O' | b'S', ..]
        | [b'M', b'M', b'O', b'R', ..] => images::read_tiff_image(source, is_raw),
        [b'F', b'U', b'J', b'I', b'F', b'I', b'L', b'M', ..] => images::read_fujifilm_raw(source),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P'] => images::read_webp(source),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'A', b'V', b'I', b' '] => chunks::read_avi(source),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'A', b'V', b'E']
        | [b'R', b'F', b'6', b'4', _, _, _, _, b'W', b'A', b'V', b'E'] => chunks::read_wave(source),
        [b'F', b'O', b'R', b'M', _, _, _, _, b'A', b'I', b'F', b'F' | b'C'] => {
            chunks::read_aiff(source)
        }
        [_, _, _, _, b'f', b't', b'y', b'p', ..]
        | [_, _, _, _, b'm', b'o', b'o', b'v', ..]
        | [_, _, _, _, b'm', b'd', b'a', b't', ..]
        | [_, _, _, _, b'w', b'i', b'd', b'e', ..]
        | [_, _, _, _, b'f', b'r', b'e', b'e', ..]
        | [_, _, _, _, b's', b'k', b'i', b'p', ..] => bmff::read_bmff(source, prefers_audio),
        [0x1a, 0x45, 0xdf, 0xa3, ..] => matroska::read_matroska(source),
        [b'O', b'g', b'g', b'S', ..] => sound::read_ogg(source),
        [b'f', b'L', b'a', b'C', ..] => sound::read_flac(source, 0),
        _ if extension == "svg" => images::read_svg(source),
        _ if extension == "aac" => sound::read_aac(source),
        _ if matches!(extension, "mp3" | "mp2" | "mp1" | "mpa") || header.starts_with(b"ID3") => {
            sound::read_mpeg_audio(source)
        }
        _ => None,
    };

    details.and_then(MediaDetails::checked)
}

fn read_details(path: &Path, is_cancelled: &Arc<AtomicBool>) -> MediaDetailsResult {
    // Opening a pipe or a device could wait forever, and an online-only file would be downloaded.
    let Ok(metadata) = std::fs::metadata(path) else {
        return MediaDetailsResult::UNREAD;
    };

    if !metadata.is_file() || is_online_only_from_metadata(&metadata) {
        return MediaDetailsResult::UNREAD;
    }

    let Some(mut source) = MediaSource::open(path, metadata.len(), Arc::clone(is_cancelled)) else {
        return MediaDetailsResult::UNREAD;
    };
    let extension = path_extension_lowercase(path).unwrap_or_default();
    let details = catch_unwind(AssertUnwindSafe(|| {
        parse(&mut source, &extension, is_raw_image_path(path))
    }))
    .unwrap_or_default();

    if source.failed() {
        return MediaDetailsResult::UNREAD;
    }

    #[cfg(windows)]
    let details = match details {
        Some(details) => Some(details),
        None => match windows_properties::read_shell_properties(path) {
            Ok(details) => details.and_then(MediaDetails::checked),
            Err(_) => return MediaDetailsResult::UNREAD,
        },
    };

    MediaDetailsResult {
        is_read: true,
        details,
    }
}

fn active_requests() -> std::sync::MutexGuard<'static, HashMap<String, Arc<AtomicBool>>> {
    ACTIVE_REQUESTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Answers in the order of the paths. A background request leaves a thread for the visible files.
#[tauri::command]
pub async fn get_media_details(
    request_id: String,
    paths: Vec<String>,
    is_background: bool,
) -> Result<Vec<MediaDetailsResult>, String> {
    if paths.len() > MAX_PATHS_PER_REQUEST {
        return Err("Too many files in one request".to_string());
    }

    let is_cancelled = Arc::new(AtomicBool::new(false));
    active_requests().insert(request_id.clone(), Arc::clone(&is_cancelled));

    let result = tauri::async_runtime::spawn_blocking(move || {
        reader_threads::read_all(paths, is_background, &is_cancelled, read_details)
    })
    .await
    .map_err(|error| format!("Failed to read media details: {error}"));

    active_requests().remove(&request_id);
    result
}

#[tauri::command]
pub fn cancel_media_details(request_id: String) {
    if let Some(is_cancelled) = active_requests().get(&request_id) {
        is_cancelled.store(true, Ordering::Relaxed);
    }
}
