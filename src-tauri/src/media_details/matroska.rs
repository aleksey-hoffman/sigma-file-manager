// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! MKV and WebM.

use super::codecs::{matroska_codec, video_codec_from_fourcc, wave_codec};
use super::source::{le_u16, MediaSource};
use super::text::{first_number, text_from_bytes, year};
use super::{MediaDetails, MediaKind};

const MAX_ELEMENT_COUNT: usize = 512;
const MAX_TRACK_COUNT: usize = 32;
const MAX_TAG_COUNT: usize = 128;
const MAX_VALUE_BYTES: u64 = 4096;
const SECONDS_FROM_1970_TO_2001: i64 = 978_307_200;

const SEGMENT: u32 = 0x1853_8067;
const SEEK_HEAD: u32 = 0x114d_9b74;
const SEEK: u32 = 0x4dbb;
const SEEK_ID: u32 = 0x53ab;
const SEEK_POSITION: u32 = 0x53ac;
const INFO: u32 = 0x1549_a966;
const TRACKS: u32 = 0x1654_ae6b;
const TAGS: u32 = 0x1254_c367;
const CLUSTER: u32 = 0x1f43_b675;

struct Element {
    id: u32,
    start: u64,
    end: u64,
}

fn read_element(source: &mut MediaSource, position: u64, end: u64) -> Option<Element> {
    if position >= end {
        return None;
    }

    let header = source.read_up_to(position, 12.min(end - position))?;
    let id_length = header.first()?.leading_zeros() as usize + 1;

    if id_length > 4 {
        return None;
    }

    let id = header
        .get(..id_length)?
        .iter()
        .fold(0, |id, byte| id << 8 | u32::from(*byte));
    let first = *header.get(id_length)?;
    let size_length = first.leading_zeros() as usize + 1;

    if size_length > 8 {
        return None;
    }

    let size_bytes = header.get(id_length..id_length + size_length)?;
    let value_mask = (1u64 << (7 * size_length)) - 1;
    let size = size_bytes
        .iter()
        .fold(0u64, |size, byte| size << 8 | u64::from(*byte))
        & value_mask;
    let start = position + (id_length + size_length) as u64;
    // All bits set means that the size was not known while recording.
    let element_end = if size == value_mask {
        end
    } else {
        start.saturating_add(size).min(end)
    };

    Some(Element {
        id,
        start,
        end: element_end.max(start.min(end)),
    })
}

fn children(source: &mut MediaSource, parent: &Element) -> Vec<Element> {
    let mut elements = Vec::new();
    let mut position = parent.start;

    while elements.len() < MAX_ELEMENT_COUNT {
        let Some(element) = read_element(source, position, parent.end) else {
            break;
        };
        position = element.end;
        elements.push(element);
    }

    elements
}

fn bytes(source: &mut MediaSource, element: &Element) -> Option<Vec<u8>> {
    source.read_up_to(
        element.start,
        element
            .end
            .saturating_sub(element.start)
            .min(MAX_VALUE_BYTES),
    )
}

fn unsigned(source: &mut MediaSource, element: &Element) -> Option<u64> {
    let bytes = bytes(source, element)?;
    (bytes.len() <= 8).then(|| {
        bytes
            .iter()
            .fold(0, |number, byte| number << 8 | u64::from(*byte))
    })
}

fn float(source: &mut MediaSource, element: &Element) -> Option<f64> {
    let bytes = bytes(source, element)?;

    match bytes.len() {
        4 => Some(f64::from(f32::from_be_bytes(bytes.try_into().ok()?))),
        8 => Some(f64::from_be_bytes(bytes.try_into().ok()?)),
        _ => None,
    }
}

fn text(source: &mut MediaSource, element: &Element) -> Option<String> {
    text_from_bytes(&bytes(source, element)?)
}

#[derive(Default)]
struct Track {
    kind: u64,
    codec: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    is_sideways: bool,
    frame_rate: Option<f64>,
    sample_rate: Option<u32>,
    channels: Option<u32>,
}

pub fn read_matroska(source: &mut MediaSource) -> Option<MediaDetails> {
    let end = source.length();
    let header = read_element(source, 0, end)?;
    let segment = read_element(source, header.end, end).filter(|element| element.id == SEGMENT)?;
    let mut details = MediaDetails::default();
    let mut tracks = Vec::new();
    let mut later_positions = Vec::new();
    let mut read_ids = Vec::new();
    let mut position = segment.start;

    for _ in 0..MAX_ELEMENT_COUNT {
        let Some(element) = read_element(source, position, segment.end) else {
            break;
        };

        match element.id {
            CLUSTER => break,
            SEEK_HEAD => later_positions.extend(read_seek_head(source, &element, segment.start)),
            _ => read_section(source, &element, &mut read_ids, &mut details, &mut tracks),
        }

        position = element.end;
    }

    for position in later_positions {
        if let Some(element) = read_element(source, position, segment.end) {
            read_section(source, &element, &mut read_ids, &mut details, &mut tracks);
        }
    }

    const VIDEO: u64 = 1;
    const AUDIO: u64 = 2;
    let video = tracks.iter().find(|track| track.kind == VIDEO);
    let audio = tracks.iter().find(|track| track.kind == AUDIO);

    if let Some(video) = video {
        details.kind = MediaKind::Video;
        (details.width, details.height) = if video.is_sideways {
            (video.height, video.width)
        } else {
            (video.width, video.height)
        };
        details.frame_rate = video.frame_rate;
        details.video_codec = video.codec.clone();
    } else {
        details.kind = MediaKind::Audio;
        details.taken_at = None;
        audio?;
    }

    if let Some(audio) = audio {
        details.audio_codec = audio.codec.clone();
        details.sample_rate = audio.sample_rate;
        details.channels = audio.channels;
    }

    details.set_average_bitrate(source.length());
    Some(details)
}

fn read_section(
    source: &mut MediaSource,
    element: &Element,
    read_ids: &mut Vec<u32>,
    details: &mut MediaDetails,
    tracks: &mut Vec<Track>,
) {
    if read_ids.contains(&element.id) {
        return;
    }

    match element.id {
        INFO => read_info(source, element, details),
        TRACKS => {
            tracks.extend(
                children(source, element)
                    .iter()
                    .filter(|child| child.id == 0xae)
                    .take(MAX_TRACK_COUNT)
                    .map(|entry| read_track(source, entry)),
            );
        }
        TAGS => read_tags(source, element, details),
        _ => return,
    }

    read_ids.push(element.id);
}

fn read_seek_head(source: &mut MediaSource, seek_head: &Element, segment_start: u64) -> Vec<u64> {
    let mut positions = Vec::new();

    for seek in children(source, seek_head) {
        if seek.id != SEEK {
            continue;
        }

        let mut id = None;
        let mut position = None;

        for child in children(source, &seek) {
            match child.id {
                SEEK_ID => id = unsigned(source, &child),
                SEEK_POSITION => position = unsigned(source, &child),
                _ => {}
            }
        }

        if [INFO, TRACKS, TAGS].map(u64::from).map(Some).contains(&id) {
            positions.extend(position.and_then(|position| segment_start.checked_add(position)));
        }
    }

    positions.truncate(16);
    positions
}

fn read_info(source: &mut MediaSource, info: &Element, details: &mut MediaDetails) {
    let mut nanoseconds_per_tick = 1_000_000;
    let mut ticks = None;

    for element in children(source, info) {
        match element.id {
            0x2a_d7b1 => {
                nanoseconds_per_tick = unsigned(source, &element).unwrap_or(nanoseconds_per_tick);
            }
            0x4489 => ticks = float(source, &element),
            0x4461 => {
                details.taken_at = unsigned(source, &element).and_then(|nanoseconds| {
                    let seconds = nanoseconds as i64 / 1_000_000_000;
                    super::utc_date_from_unix_seconds(seconds + SECONDS_FROM_1970_TO_2001)
                });
            }
            0x7ba9 => details.title = text(source, &element),
            _ => {}
        }
    }

    details.duration = ticks.map(|ticks| ticks * nanoseconds_per_tick as f64 / 1e9);
}

fn read_track(source: &mut MediaSource, entry: &Element) -> Track {
    let mut track = Track::default();
    let mut codec_id = None;
    let mut codec_data = None;

    for element in children(source, entry) {
        match element.id {
            0x83 => track.kind = unsigned(source, &element).unwrap_or(0),
            0x86 => codec_id = text(source, &element),
            0x63a2 => codec_data = bytes(source, &element),
            0x23_e383 => {
                track.frame_rate = unsigned(source, &element)
                    .filter(|nanoseconds| *nanoseconds > 0)
                    .map(|nanoseconds| 1e9 / nanoseconds as f64);
            }
            0xe0 => {
                for value in children(source, &element) {
                    match value.id {
                        0xb0 => track.width = unsigned(source, &value).map(|width| width as u32),
                        0xba => {
                            track.height = unsigned(source, &value).map(|height| height as u32);
                        }
                        0x7670 => track.is_sideways = has_sideways_roll(source, &value),
                        _ => {}
                    }
                }
            }
            0xe1 => {
                // Mono at 8 kHz is what the format assumes without these.
                track.sample_rate = Some(8000);
                track.channels = Some(1);

                for value in children(source, &element) {
                    match value.id {
                        0xb5 => track.sample_rate = float(source, &value).map(|rate| rate as u32),
                        0x9f => {
                            track.channels = unsigned(source, &value).map(|count| count as u32);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    track.codec = match codec_id.as_deref() {
        Some("V_MS/VFW/FOURCC") => codec_data
            .as_deref()
            .and_then(|data| data.get(16..20)?.try_into().ok())
            .and_then(|fourcc| video_codec_from_fourcc(&fourcc)),
        Some("A_MS/ACM") => codec_data
            .as_deref()
            .and_then(|data| le_u16(data, 0))
            .and_then(wave_codec),
        Some(id) => matroska_codec(id),
        None => None,
    };
    track
}

fn has_sideways_roll(source: &mut MediaSource, projection: &Element) -> bool {
    children(source, projection)
        .iter()
        .find(|element| element.id == 0x7675)
        .and_then(|roll| float(source, roll))
        .is_some_and(|roll| (roll.abs() - 90.0).abs() < 1.0 || (roll.abs() - 270.0).abs() < 1.0)
}

fn read_tags(source: &mut MediaSource, tags: &Element, details: &mut MediaDetails) {
    let mut remaining_tags = MAX_TAG_COUNT;

    for tag in children(source, tags) {
        let tag_children = children(source, &tag);

        for simple_tag in tag_children.iter().filter(|child| child.id == 0x67c8) {
            if remaining_tags == 0 {
                return;
            }

            remaining_tags -= 1;
            let mut name = None;
            let mut value = None;

            for element in children(source, simple_tag) {
                match element.id {
                    0x45a3 => name = text(source, &element),
                    0x4487 => value = text(source, &element),
                    _ => {}
                }
            }

            let (Some(name), Some(value)) = (name, value) else {
                continue;
            };

            match name.to_ascii_uppercase().as_str() {
                "ARTIST" => details.artist = Some(value),
                "ALBUM" => details.album = Some(value),
                "TITLE" if details.title.is_none() => details.title = Some(value),
                "PART_NUMBER" | "TRACK" => details.track = first_number(&value),
                "DATE" | "DATE_RELEASED" | "YEAR" => details.year = year(&value),
                _ => {}
            }
        }
    }
}
