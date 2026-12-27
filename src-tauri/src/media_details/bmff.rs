// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! MP4 and QuickTime, and the image formats that use the same boxes: HEIC, AVIF and Canon CR3.

use std::collections::HashMap;

use super::codecs::{audio_codec_from_mp4, video_codec_from_fourcc, wave_codec};
use super::exif::{camera_name, parse_date, read_tiff, DirectoryKind};
use super::source::{be_u16, be_u32, be_u64, MediaSource};
use super::text::{text_from_bytes, year};
use super::{GpsLocation, MediaDetails, MediaKind};

const MAX_BOX_COUNT: usize = 1024;
const MAX_FRAGMENT_COUNT: usize = 64;
const MAX_TRACK_COUNT: usize = 32;
const MAX_TAG_BYTES: u64 = 4096;
const SECONDS_FROM_1904_TO_1970: i64 = 2_082_844_800;
const CANON_METADATA_UUID: [u8; 16] = [
    0x85, 0xc0, 0xb6, 0x87, 0x82, 0x0f, 0x11, 0xe0, 0x81, 0x11, 0xf4, 0xce, 0x46, 0x2b, 0x6a, 0x48,
];

#[derive(Clone, Copy)]
struct MediaBox {
    kind: [u8; 4],
    start: u64,
    end: u64,
}

impl MediaBox {
    fn length(&self) -> u64 {
        self.end - self.start
    }
}

/// A box that claims to end after its parent, as in a truncated file, ends with the parent.
fn read_box(source: &mut MediaSource, position: u64, end: u64) -> Option<MediaBox> {
    if position.checked_add(8)? > end {
        return None;
    }

    let header = source.read_array::<8>(position)?;
    let (length, header_length) = match be_u32(&header, 0)? {
        0 => (end - position, 8),
        1 => (
            u64::from_be_bytes(source.read_array::<8>(position + 8)?),
            16,
        ),
        length => (u64::from(length), 8),
    };

    let start = position + header_length;

    if length < header_length || start > end {
        return None;
    }

    Some(MediaBox {
        kind: header[4..8].try_into().ok()?,
        start,
        end: position.saturating_add(length).min(end),
    })
}

fn boxes(source: &mut MediaSource, start: u64, end: u64) -> Vec<MediaBox> {
    let mut boxes = Vec::new();
    let mut position = start;

    while boxes.len() < MAX_BOX_COUNT {
        let Some(media_box) = read_box(source, position, end) else {
            break;
        };

        if media_box.end <= position {
            break;
        }

        position = media_box.end;
        boxes.push(media_box);
    }

    boxes
}

fn children(source: &mut MediaSource, parent: &MediaBox) -> Vec<MediaBox> {
    boxes(source, parent.start, parent.end)
}

fn find(boxes: &[MediaBox], kind: &[u8; 4]) -> Option<MediaBox> {
    boxes
        .iter()
        .find(|media_box| &media_box.kind == kind)
        .copied()
}

fn content(source: &mut MediaSource, media_box: &MediaBox, limit: u64) -> Option<Vec<u8>> {
    source.read_up_to(media_box.start, media_box.length().min(limit))
}

fn is_still_image_brand(brand: &[u8]) -> bool {
    matches!(
        brand,
        b"heic" | b"heix" | b"heim" | b"heis" | b"mif1" | b"msf1" | b"avif" | b"avis"
    )
}

pub fn read_bmff(source: &mut MediaSource, prefers_audio: bool) -> Option<MediaDetails> {
    let end = source.length();
    let mut movie = None;
    let mut metadata = None;
    let mut media_bytes = 0;
    let mut fragments = Fragments::default();
    let mut is_image = false;
    let mut is_canon_raw = false;
    let mut position = 0;

    for _ in 0..MAX_BOX_COUNT {
        let Some(top_box) = read_box(source, position, end) else {
            break;
        };

        match &top_box.kind {
            b"ftyp" => {
                let brand = source.read_array::<4>(top_box.start)?;
                is_image = is_still_image_brand(&brand);
                is_canon_raw = &brand == b"crx ";
            }
            b"moov" if movie.is_none() => movie = Some(top_box),
            b"meta" if metadata.is_none() => metadata = Some(top_box),
            b"mdat" => media_bytes += top_box.length(),
            b"sidx" => fragments.add_segment_index(source, &top_box),
            b"moof" => {
                fragments.count += 1;
                fragments.last = Some(top_box);
            }
            _ => {}
        }

        let has_all = (is_image && metadata.is_some())
            || (is_canon_raw && movie.is_some())
            || fragments.count > MAX_FRAGMENT_COUNT;

        if has_all || top_box.end <= position {
            break;
        }

        position = top_box.end;
    }

    if is_image {
        return read_heif(source, &metadata?);
    }

    if is_canon_raw {
        return read_canon_raw(source, &movie?);
    }

    let has_all_fragments = fragments.count <= MAX_FRAGMENT_COUNT;

    if !has_all_fragments {
        fragments.last = last_indexed_fragment(source);
    }

    let mut details = read_movie(source, &movie?, prefers_audio, &fragments)?;
    details.set_average_bitrate(if has_all_fragments {
        media_bytes
    } else {
        source.length()
    });
    Some(details)
}

/// Recorders write the video in pieces, so that a crash costs only the last one. The header of the
/// movie then doesn't know how long it became.
#[derive(Default)]
struct Fragments {
    count: usize,
    last: Option<MediaBox>,
    segment_durations: HashMap<u32, f64>,
}

impl Fragments {
    fn add_segment_index(&mut self, source: &mut MediaSource, index: &MediaBox) {
        if let Some((track, duration)) = segment_index_duration(source, index) {
            *self.segment_durations.entry(track).or_default() += duration;
        }
    }
}

fn segment_index_duration(source: &mut MediaSource, index: &MediaBox) -> Option<(u32, f64)> {
    let bytes = content(source, index, 64 * 1024)?;
    let track = be_u32(&bytes, 4)?;
    let timescale = be_u32(&bytes, 8)?;
    let entries_offset = if bytes[0] == 0 { 20 } else { 28 };
    let count = usize::from(be_u16(&bytes, entries_offset + 2)?);
    let ticks: u64 = (0..count)
        .map_while(|index| be_u32(&bytes, entries_offset + 4 + index * 12 + 4))
        .map(u64::from)
        .sum();

    Some((track, seconds(ticks, timescale)?))
}

/// The index at the end of the file has the position of every piece.
fn last_indexed_fragment(source: &mut MediaSource) -> Option<MediaBox> {
    let end = source.length();
    let index_length = u32::from_be_bytes(source.read_array::<4>(end.checked_sub(4)?)?);
    let index = read_box(source, end.checked_sub(u64::from(index_length))?, end)
        .filter(|index| &index.kind == b"mfra")?;
    let table = find(&children(source, &index), b"tfra")?;
    let header = source.read_array::<16>(table.start)?;
    let entry_count = u64::from(be_u32(&header, 12)?);
    let number_lengths = header[11];
    let number_length = |shift: u8| u64::from(number_lengths >> shift & 3) + 1;
    let position_length = if header[0] == 1 { 8 } else { 4 };
    let entry_length = 2 * position_length + number_length(0) + number_length(2) + number_length(4);
    let entry = table.start + 16 + entry_length * entry_count.checked_sub(1)?;
    let position = if header[0] == 1 {
        u64::from_be_bytes(source.read_array::<8>(entry + position_length)?)
    } else {
        u64::from(u32::from_be_bytes(
            source.read_array::<4>(entry + position_length)?,
        ))
    };

    read_box(source, position, end).filter(|fragment| &fragment.kind == b"moof")
}

struct FragmentTiming {
    end: u64,
    sample_duration: Option<u32>,
}

fn read_fragment_timing(
    source: &mut MediaSource,
    fragment: &MediaBox,
    track: u32,
    default_duration: Option<u32>,
) -> Option<FragmentTiming> {
    for part in children(source, fragment) {
        if &part.kind != b"traf" {
            continue;
        }

        let part_boxes = children(source, &part);
        let header = content(source, &find(&part_boxes, b"tfhd")?, 32)?;

        if be_u32(&header, 4)? != track {
            continue;
        }

        let flags = be_u32(&header, 0)?;
        let duration_offset =
            8 + if flags & 0x1 != 0 { 8 } else { 0 } + if flags & 0x2 != 0 { 4 } else { 0 };
        let sample_duration = if flags & 0x8 != 0 {
            be_u32(&header, duration_offset)
        } else {
            default_duration
        };
        let start = content(source, &find(&part_boxes, b"tfdt")?, 12)?;
        let mut end = if *start.first()? == 1 {
            be_u64(&start, 4)?
        } else {
            u64::from(be_u32(&start, 4)?)
        };

        for run in part_boxes.iter().filter(|child| &child.kind == b"trun") {
            let bytes = content(source, run, 256 * 1024)?;
            end = end.saturating_add(run_duration(&bytes, sample_duration)?);
        }

        return Some(FragmentTiming {
            end,
            sample_duration,
        });
    }

    None
}

fn run_duration(bytes: &[u8], sample_duration: Option<u32>) -> Option<u64> {
    let flags = be_u32(bytes, 0)?;
    let count = be_u32(bytes, 4)?;

    if flags & 0x100 == 0 {
        return Some(u64::from(count) * u64::from(sample_duration?));
    }

    let first_sample = 8 + 4 * ((flags & 0x1) + (flags >> 2 & 0x1)) as usize;
    let sample_length = 4 * (flags >> 8 & 0xf).count_ones() as usize;

    Some(
        (0..count as usize)
            .map_while(|index| be_u32(bytes, first_sample + index * sample_length))
            .map(u64::from)
            .sum(),
    )
}

struct MovieTime {
    created_at: u64,
    timescale: u32,
    duration: Option<u64>,
}

/// The common start of `mvhd` and `mdhd`.
fn read_time_header(source: &mut MediaSource, header: &MediaBox) -> Option<MovieTime> {
    let bytes = content(source, header, 32)?;

    let (created_at, timescale, duration, is_unknown) = if *bytes.first()? == 1 {
        let duration = be_u64(&bytes, 24)?;
        (
            be_u64(&bytes, 4)?,
            be_u32(&bytes, 20)?,
            duration,
            duration == u64::MAX,
        )
    } else {
        let duration = be_u32(&bytes, 16)?;
        (
            u64::from(be_u32(&bytes, 4)?),
            be_u32(&bytes, 12)?,
            u64::from(duration),
            duration == u32::MAX,
        )
    };

    Some(MovieTime {
        created_at,
        timescale,
        duration: (duration > 0 && !is_unknown).then_some(duration),
    })
}

fn seconds(ticks: u64, timescale: u32) -> Option<f64> {
    (timescale > 0).then(|| ticks as f64 / f64::from(timescale))
}

fn utc_date(seconds_since_1904: u64) -> Option<String> {
    let seconds = i64::try_from(seconds_since_1904).ok()? - SECONDS_FROM_1904_TO_1970;

    // A clock that was never set gives a date around 1904 or 1970.
    if seconds < 366 * 86_400 {
        return None;
    }

    super::utc_date_from_unix_seconds(seconds)
}

#[derive(Default)]
struct Track {
    id: u32,
    timescale: u32,
    is_video: bool,
    is_audio: bool,
    is_picture: bool,
    codec: Option<String>,
    width: u32,
    height: u32,
    frame_rate: Option<f64>,
    channels: Option<u32>,
    sample_rate: Option<u32>,
    duration: Option<f64>,
}

fn read_movie(
    source: &mut MediaSource,
    movie: &MediaBox,
    prefers_audio: bool,
    fragments: &Fragments,
) -> Option<MediaDetails> {
    let movie_boxes = children(source, movie);
    let mut details = MediaDetails::default();
    let time = find(&movie_boxes, b"mvhd").and_then(|header| read_time_header(source, &header));
    let mut default_durations = HashMap::new();

    if let Some(time) = &time {
        details.duration = time
            .duration
            .and_then(|duration| seconds(duration, time.timescale));
    }

    if let Some(extends) = find(&movie_boxes, b"mvex") {
        let extends_boxes = children(source, &extends);

        if let (Some(header), Some(time)) = (find(&extends_boxes, b"mehd"), &time) {
            let bytes = content(source, &header, 12)?;
            let ticks = if bytes.first() == Some(&1) {
                be_u64(&bytes, 4)
            } else {
                be_u32(&bytes, 4).map(u64::from)
            };
            details.duration = details
                .duration
                .or(ticks.and_then(|ticks| seconds(ticks, time.timescale)));
        }

        for defaults in extends_boxes.iter().filter(|child| &child.kind == b"trex") {
            if let Some(bytes) = source.read_array::<16>(defaults.start) {
                default_durations.insert(be_u32(&bytes, 4)?, be_u32(&bytes, 12)?);
            }
        }
    }

    let tracks: Vec<Track> = movie_boxes
        .iter()
        .filter(|media_box| &media_box.kind == b"trak")
        .take(MAX_TRACK_COUNT)
        .filter_map(|track| read_track(source, track))
        .collect();
    let audio = tracks.iter().find(|track| track.is_audio);
    // An audio book has the chapter pictures as a video track.
    let video = tracks
        .iter()
        .find(|track| track.is_video && !(track.is_picture && audio.is_some()))
        .filter(|_| !prefers_audio || audio.is_none());

    if let Some(video) = video {
        details.kind = MediaKind::Video;
        details.width = Some(video.width);
        details.height = Some(video.height);
        details.frame_rate = video.frame_rate;
        details.video_codec = video.codec.clone();
        details.taken_at = time.and_then(|time| utc_date(time.created_at));
    } else {
        details.kind = MediaKind::Audio;
        audio?;
    }

    if let Some(audio) = audio {
        details.audio_codec = audio.codec.clone();
        details.channels = audio.channels;
        details.sample_rate = audio.sample_rate;
    }

    if let Some(track) = video.or(audio) {
        let default_duration = default_durations.get(&track.id).copied();
        let timing = fragments.last.and_then(|fragment| {
            read_fragment_timing(source, &fragment, track.id, default_duration)
        });
        details.duration = details
            .duration
            .or(track.duration)
            .or(fragments.segment_durations.get(&track.id).copied())
            .or(timing
                .as_ref()
                .and_then(|timing| seconds(timing.end, track.timescale)));

        if track.is_video && details.frame_rate.is_none() {
            details.frame_rate = timing
                .and_then(|timing| timing.sample_duration)
                .map(|duration| f64::from(track.timescale) / f64::from(duration));
        }
    }

    read_movie_tags(source, &movie_boxes, &mut details);
    Some(details)
}

fn read_track(source: &mut MediaSource, track: &MediaBox) -> Option<Track> {
    let track_boxes = children(source, track);
    let media = find(&track_boxes, b"mdia")?;
    let media_boxes = children(source, &media);
    let handler = source.read_array::<4>(find(&media_boxes, b"hdlr")?.start + 8)?;
    let mut result = Track {
        is_video: &handler == b"vide",
        is_audio: &handler == b"soun",
        ..Default::default()
    };

    if !result.is_video && !result.is_audio {
        return None;
    }

    let time = find(&media_boxes, b"mdhd").and_then(|header| read_time_header(source, &header))?;
    result.duration = time
        .duration
        .and_then(|duration| seconds(duration, time.timescale));
    result.timescale = time.timescale;
    let track_header = find(&track_boxes, b"tkhd");
    result.id = track_header
        .and_then(|header| content(source, &header, 24))
        .and_then(|bytes| be_u32(&bytes, if *bytes.first()? == 1 { 20 } else { 12 }))
        .unwrap_or(0);
    let information = find(&media_boxes, b"minf")?;
    let information_boxes = children(source, &information);
    let table = find(&information_boxes, b"stbl")?;
    let table_boxes = children(source, &table);
    let descriptions = find(&table_boxes, b"stsd")?;
    let description = read_box(source, descriptions.start + 8, descriptions.end)?;

    if result.is_audio {
        read_audio_description(source, &description, time.timescale, &mut result);
        return Some(result);
    }

    let bytes = content(source, &description, 78)?;
    result.width = be_u16(&bytes, 24).map_or(0, u32::from);
    result.height = be_u16(&bytes, 26).map_or(0, u32::from);
    result.is_picture = matches!(&description.kind, b"jpeg" | b"png " | b"mjpa");
    result.codec = video_codec_from_fourcc(&description.kind);

    if let Some(header) = track_header {
        if is_turned_sideways(source, &header) == Some(true) {
            std::mem::swap(&mut result.width, &mut result.height);
        }
    }

    let sample_count = find(&table_boxes, b"stsz")
        .or(find(&table_boxes, b"stz2"))
        .and_then(|sizes| source.read_array::<4>(sizes.start + 8))
        .map_or(0, u32::from_be_bytes);
    result.frame_rate = result
        .duration
        .filter(|_| sample_count > 0)
        .map(|duration| f64::from(sample_count) / duration);

    Some(result)
}

/// The matrix of the track says how a phone was held.
fn is_turned_sideways(source: &mut MediaSource, header: &MediaBox) -> Option<bool> {
    let bytes = content(source, header, 92)?;
    let matrix = if *bytes.first()? == 1 { 52 } else { 40 };
    let value = |index: usize| {
        be_u32(&bytes, matrix + index * 4).map(|value| i64::from(value as i32).unsigned_abs())
    };
    Some(value(1)? > value(0)? && value(3)? > value(4)?)
}

fn read_audio_description(
    source: &mut MediaSource,
    description: &MediaBox,
    timescale: u32,
    track: &mut Track,
) {
    let Some(bytes) = content(source, description, 1024) else {
        return;
    };
    let version = be_u16(&bytes, 8).unwrap_or(0);

    if version == 2 {
        track.sample_rate = be_u64(&bytes, 32).map(|bits| f64::from_bits(bits) as u32);
        track.channels = be_u32(&bytes, 40);
    } else {
        track.sample_rate = be_u32(&bytes, 24)
            .map(|rate| rate >> 16)
            .filter(|rate| *rate > 0);
        track.channels = be_u16(&bytes, 16).map(u32::from);
    }

    // The field has 16 bits, too few for 96 kHz.
    if track
        .sample_rate
        .is_none_or(|rate| rate == 0 || timescale > 65535)
    {
        track.sample_rate = Some(timescale);
    }

    track.codec = match &description.kind {
        [b'm', b's', high, low] => wave_codec(u16::from_be_bytes([*high, *low])),
        kind => audio_codec_from_mp4(kind, mpeg4_object_type(&bytes)),
    };
}

/// `mp4a` can hold AAC, MP3 and more. The decoder description says which one.
fn mpeg4_object_type(bytes: &[u8]) -> Option<u8> {
    let start = bytes.windows(4).position(|kind| kind == b"esds")? + 8;
    let mut position = start;

    let mut skip_header = |tag: u8| {
        if *bytes.get(position)? != tag {
            return None;
        }

        position += 1;

        for _ in 0..4 {
            let length = *bytes.get(position)?;
            position += 1;

            if length & 0x80 == 0 {
                break;
            }
        }

        let content = position;
        position += 3;
        Some(content)
    };

    skip_header(3)?;
    let decoder = skip_header(4)?;
    bytes.get(decoder).copied()
}

fn read_movie_tags(source: &mut MediaSource, movie_boxes: &[MediaBox], details: &mut MediaDetails) {
    if let Some(metadata) = find(movie_boxes, b"meta") {
        read_apple_metadata(source, &metadata, details);
    }

    let Some(user_data) = find(movie_boxes, b"udta") else {
        return;
    };
    let mut make = None;
    let mut model = None;

    for item in children(source, &user_data) {
        if &item.kind == b"meta" {
            read_apple_metadata(source, &item, details);
            continue;
        }

        let [0xa9, name @ ..] = item.kind else {
            continue;
        };
        let text = content(source, &item, MAX_TAG_BYTES).and_then(|bytes| {
            let length = usize::from(be_u16(&bytes, 0)?);
            text_from_bytes(bytes.get(4..4 + length)?)
        });

        match &name {
            b"mak" => make = text,
            b"mod" => model = text,
            b"nam" if details.title.is_none() => details.title = text,
            b"xyz" => {
                details.location = details
                    .location
                    .take()
                    .or(text.as_deref().and_then(parse_iso_6709));
            }
            _ => {}
        }
    }

    if details.camera.is_none() {
        details.camera = camera_name(make, model);
    }
}

fn read_apple_metadata(source: &mut MediaSource, metadata: &MediaBox, details: &mut MediaDetails) {
    // QuickTime leaves out the version that MP4 has at the start.
    let has_version = source
        .read_array::<8>(metadata.start)
        .is_some_and(|bytes| &bytes[4..] != b"hdlr");
    let start = metadata.start + if has_version { 4 } else { 0 };
    let metadata_boxes = boxes(source, start, metadata.end);
    let keys = find(&metadata_boxes, b"keys")
        .map(|keys| read_metadata_keys(source, &keys))
        .unwrap_or_default();
    let Some(list) = find(&metadata_boxes, b"ilst") else {
        return;
    };
    let mut make = None;
    let mut model = None;

    for item in children(source, &list) {
        let Some(value) = read_box(source, item.start, item.end)
            .filter(|value| &value.kind == b"data")
            .and_then(|value| content(source, &value, MAX_TAG_BYTES))
            .and_then(|bytes| bytes.get(8..).map(<[u8]>::to_vec))
        else {
            continue;
        };
        let key = (u32::from_be_bytes(item.kind) as usize)
            .checked_sub(1)
            .and_then(|index| keys.get(index))
            .map(String::as_str);

        match (&item.kind, key) {
            (b"trkn", _) => {
                details.track = be_u16(&value, 2).map(u32::from);
                details.track_count = be_u16(&value, 4).map(u32::from);
            }
            ([0xa9, b'n', b'a', b'm'], _) | (_, Some("com.apple.quicktime.title" | "title")) => {
                details.title = text_from_bytes(&value);
            }
            ([0xa9, b'A', b'R', b'T'], _) | (_, Some("com.apple.quicktime.artist" | "artist")) => {
                details.artist = text_from_bytes(&value);
            }
            ([0xa9, b'a', b'l', b'b'], _) | (_, Some("com.apple.quicktime.album" | "album")) => {
                details.album = text_from_bytes(&value);
            }
            ([0xa9, b'd', b'a', b'y'], _) => {
                details.year = text_from_bytes(&value).and_then(|text| year(&text));
            }
            (_, Some("com.apple.quicktime.make")) => make = text_from_bytes(&value),
            (_, Some("com.apple.quicktime.model")) => model = text_from_bytes(&value),
            (_, Some("com.apple.quicktime.creationdate")) => {
                let taken_at = text_from_bytes(&value).and_then(|text| parse_date(&text));
                details.taken_at = taken_at.or(details.taken_at.take());
            }
            (_, Some("com.apple.quicktime.location.ISO6709")) => {
                details.location = text_from_bytes(&value).as_deref().and_then(parse_iso_6709);
            }
            _ => {}
        }
    }

    if details.camera.is_none() {
        details.camera = camera_name(make, model);
    }
}

fn read_metadata_keys(source: &mut MediaSource, keys: &MediaBox) -> Vec<String> {
    let count = source
        .read_array::<4>(keys.start + 4)
        .map_or(0, u32::from_be_bytes)
        .min(256);

    boxes(source, keys.start + 8, keys.end)
        .iter()
        .take(count as usize)
        .map(|key| {
            content(source, key, 256)
                .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                .unwrap_or_default()
        })
        .collect()
}

/// `+48.8584+002.2945+035.000/`
fn parse_iso_6709(text: &str) -> Option<GpsLocation> {
    let mut parts = Vec::new();

    for (index, character) in text.char_indices() {
        match character {
            '+' | '-' => parts.push(index),
            '0'..='9' | '.' => {}
            _ => {
                parts.push(index);
                break;
            }
        }
    }

    parts.push(text.len());
    let number = |index: usize| -> Option<f64> {
        text.get(*parts.get(index)?..*parts.get(index + 1)?)?
            .parse()
            .ok()
    };
    GpsLocation::new(number(0)?, number(1)?)
}

fn read_heif(source: &mut MediaSource, metadata: &MediaBox) -> Option<MediaDetails> {
    let metadata_boxes = boxes(source, metadata.start + 4, metadata.end);
    let primary_item = find(&metadata_boxes, b"pitm").and_then(|item| {
        let bytes = content(source, &item, 8)?;

        if *bytes.first()? == 0 {
            be_u16(&bytes, 4).map(u32::from)
        } else {
            be_u32(&bytes, 4)
        }
    });
    let properties = find(&metadata_boxes, b"iprp")?;
    let property_boxes = children(source, &properties);
    let container = find(&property_boxes, b"ipco")?;
    let all_properties = children(source, &container);
    let associations = find(&property_boxes, b"ipma")
        .and_then(|associations| content(source, &associations, 64 * 1024));
    let indices = primary_item
        .zip(associations)
        .and_then(|(item, bytes)| associated_properties(&bytes, item))
        .unwrap_or_else(|| (1..=all_properties.len()).collect());
    let mut details = MediaDetails {
        kind: MediaKind::Image,
        ..Default::default()
    };
    let mut is_sideways = false;

    for property in indices
        .iter()
        .filter_map(|index| all_properties.get(index.checked_sub(1)?))
    {
        match &property.kind {
            b"ispe" => {
                let bytes = source.read_array::<12>(property.start)?;
                let (width, height) = (be_u32(&bytes, 4)?, be_u32(&bytes, 8)?);

                if details.width.is_none_or(|known_width| known_width < width) {
                    details.width = Some(width);
                    details.height = Some(height);
                }
            }
            b"irot" => {
                is_sideways = source
                    .read_array::<1>(property.start)
                    .is_some_and(|[angle]| angle & 1 == 1);
            }
            b"pixi" => {
                let bytes = content(source, property, 32)?;
                let channels = usize::from(*bytes.get(4)?);
                let depths = bytes.get(5..5 + channels)?;
                details.bit_depth = Some(depths.iter().map(|depth| u32::from(*depth)).sum());
            }
            _ => {}
        }
    }

    if is_sideways {
        std::mem::swap(&mut details.width, &mut details.height);
    }

    if let Some(position) = heif_exif_position(source, &metadata_boxes) {
        // The width and height above already have the rotation that the EXIF data repeats.
        read_tiff(source, position, DirectoryKind::Image, &mut details);
    }

    Some(details)
}

fn associated_properties(bytes: &[u8], wanted_item: u32) -> Option<Vec<usize>> {
    let has_long_items = *bytes.first()? >= 1;
    let has_long_indices = bytes.get(3)? & 1 == 1;
    let count = be_u32(bytes, 4)?;
    let mut position = 8;

    for _ in 0..count {
        let item = if has_long_items {
            be_u32(bytes, position)?
        } else {
            u32::from(be_u16(bytes, position)?)
        };
        position += if has_long_items { 4 } else { 2 };
        let index_count = usize::from(*bytes.get(position)?);
        position += 1;
        let index_size = if has_long_indices { 2 } else { 1 };

        if item == wanted_item {
            return (0..index_count)
                .map(|index| {
                    let position = position + index * index_size;
                    if has_long_indices {
                        be_u16(bytes, position).map(|value| usize::from(value & 0x7fff))
                    } else {
                        bytes.get(position).map(|value| usize::from(value & 0x7f))
                    }
                })
                .collect();
        }

        position += index_count * index_size;
    }

    None
}

fn heif_exif_position(source: &mut MediaSource, metadata_boxes: &[MediaBox]) -> Option<u64> {
    let information = find(metadata_boxes, b"iinf")?;
    let is_long = source.read_array::<1>(information.start)? != [0];
    let entries_start = information.start + if is_long { 8 } else { 6 };
    let mut exif_item = None;

    for entry in boxes(source, entries_start, information.end) {
        let bytes = content(source, &entry, 16)?;
        let (item, kind) = match bytes.first()? {
            2 => (u32::from(be_u16(&bytes, 4)?), bytes.get(8..12)?),
            3 => (be_u32(&bytes, 4)?, bytes.get(10..14)?),
            _ => continue,
        };

        if kind == b"Exif" {
            exif_item = Some(item);
            break;
        }
    }

    let locations = find(metadata_boxes, b"iloc")?;
    let bytes = content(source, &locations, 128 * 1024)?;
    let position = item_position(&bytes, exif_item?)?;
    let header_length = u32::from_be_bytes(source.read_array::<4>(position)?);
    position.checked_add(4 + u64::from(header_length))
}

fn item_position(bytes: &[u8], wanted_item: u32) -> Option<u64> {
    let version = *bytes.first()?;
    let sizes = [bytes.get(4)? >> 4, bytes[4] & 15, bytes.get(5)? >> 4].map(usize::from);
    let [offset_size, length_size, base_size] = sizes;
    let index_size = if version == 0 {
        0
    } else {
        usize::from(bytes[5] & 15)
    };
    let mut position = 6;
    let mut number = |size: usize| -> Option<u64> {
        let value = bytes.get(position..position + size)?;
        position += size;
        Some(
            value
                .iter()
                .take(8)
                .fold(0, |number, byte| number << 8 | u64::from(*byte)),
        )
    };
    let item_size = if version < 2 { 2 } else { 4 };
    let count = number(item_size)?;

    for _ in 0..count {
        let item = number(item_size)?;
        let construction_method = if version == 0 { 0 } else { number(2)? & 15 };
        number(2)?;
        let base = number(base_size)?;
        let extent_count = number(2)?;
        let mut first_offset = None;

        for _ in 0..extent_count {
            number(index_size)?;
            let offset = number(offset_size)?;
            number(length_size)?;
            first_offset = first_offset.or(Some(offset));
        }

        if item == u64::from(wanted_item) {
            return (construction_method == 0)
                .then(|| base.checked_add(first_offset?))
                .flatten();
        }
    }

    None
}

fn read_canon_raw(source: &mut MediaSource, movie: &MediaBox) -> Option<MediaDetails> {
    let canon = children(source, movie).into_iter().find(|media_box| {
        &media_box.kind == b"uuid"
            && source.read_array::<16>(media_box.start) == Some(CANON_METADATA_UUID)
    })?;
    let mut details = MediaDetails {
        kind: MediaKind::Image,
        ..Default::default()
    };
    let mut orientation = None;

    for item in boxes(source, canon.start + 16, canon.end) {
        let kind = match &item.kind {
            b"CMT1" => DirectoryKind::Image,
            b"CMT2" => DirectoryKind::Exif,
            b"CMT4" => DirectoryKind::Gps,
            _ => continue,
        };
        let Some(tiff) = read_tiff(source, item.start, kind, &mut details) else {
            continue;
        };
        orientation = orientation.or(tiff.orientation);
        let size = tiff.photo_size.or(tiff
            .images
            .first()
            .map(|directory| (directory.width, directory.height)));

        if let Some((width, height)) = size {
            details.width = Some(width);
            details.height = Some(height);
        }
    }

    if super::exif::is_sideways(orientation) {
        std::mem::swap(&mut details.width, &mut details.height);
    }

    details.dpi = None;
    Some(details)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_location_has_signs_between_its_parts() {
        let location = parse_iso_6709("+48.8584-002.2945+035.000/").unwrap();
        assert_eq!((location.latitude, location.longitude), (48.8584, -2.2945));
        assert!(parse_iso_6709("+48.8584-002.2945/").is_some());
        assert!(parse_iso_6709("+48.8584").is_none());
        assert!(parse_iso_6709("+91.0+000.0/").is_none());
        assert!(parse_iso_6709("").is_none());
    }

    #[test]
    fn a_clock_that_was_never_set_gives_no_date() {
        assert_eq!(utc_date(0), None);
        assert_eq!(utc_date(SECONDS_FROM_1904_TO_1970 as u64 + 5), None);
        assert_eq!(
            utc_date(SECONDS_FROM_1904_TO_1970 as u64 + 1_714_557_600).as_deref(),
            Some("2024-05-01T10:00:00Z")
        );
        assert_eq!(utc_date(u64::MAX), None);
    }
}
