// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The tags of MP3 files, which WAV and AIFF files also use.

use super::source::{be_u32, MediaSource};
use super::text::{clean_text, first_number, text_from_bytes, year};
use super::MediaDetails;

const MAX_FRAME_COUNT: usize = 256;
const MAX_TEXT_BYTES: usize = 4096;

fn synchsafe(bytes: &[u8]) -> Option<u32> {
    let bytes: [u8; 4] = bytes.get(..4)?.try_into().ok()?;
    Some(
        bytes
            .iter()
            .fold(0, |number, byte| number << 7 | u32::from(byte & 0x7f)),
    )
}

fn without_unsynchronisation(bytes: &[u8]) -> Vec<u8> {
    let mut previous = 0;
    bytes
        .iter()
        .copied()
        .filter(|byte| {
            let is_filler = previous == 0xff && *byte == 0;
            previous = *byte;
            !is_filler
        })
        .collect()
}

fn frame_text(bytes: &[u8]) -> Option<String> {
    let (encoding, bytes) = bytes.split_first()?;

    match encoding {
        1 | 2 => {
            let (is_little_endian, bytes) = match bytes {
                [0xff, 0xfe, rest @ ..] => (true, rest),
                [0xfe, 0xff, rest @ ..] => (false, rest),
                _ => (false, bytes),
            };
            let units: Vec<u16> = bytes
                .chunks_exact(2)
                .map(|unit| {
                    let unit = [unit[0], unit[1]];
                    if is_little_endian {
                        u16::from_le_bytes(unit)
                    } else {
                        u16::from_be_bytes(unit)
                    }
                })
                .collect();
            clean_text(&String::from_utf16_lossy(&units))
        }
        _ => text_from_bytes(bytes),
    }
}

/// Returns the position after the tag, or nothing without a tag.
pub fn read_id3v2(
    source: &mut MediaSource,
    position: u64,
    details: &mut MediaDetails,
) -> Option<u64> {
    let header = source.read_array::<10>(position)?;

    if !header.starts_with(b"ID3") || header[3] > 4 {
        return None;
    }

    let version = header[3];
    let is_unsynchronised = header[5] & 0x80 != 0;
    let content = position + 10;
    let end = content + u64::from(synchsafe(&header[6..])?);
    let (id_length, header_length) = if version == 2 { (3, 6) } else { (4, 10) };
    let mut position = content;

    if version > 2 && header[5] & 0x40 != 0 {
        let length = source.read_array::<4>(position);
        position += match version {
            4 => u64::from(length.and_then(|length| synchsafe(&length)).unwrap_or(0)),
            _ => 4 + u64::from(length.map_or(0, u32::from_be_bytes)),
        };
    }

    for _ in 0..MAX_FRAME_COUNT {
        if position + header_length > end {
            break;
        }

        let Some(frame) = source.read_vec(position, header_length as usize) else {
            break;
        };

        if !frame[0].is_ascii_uppercase() {
            break;
        }

        let length = match version {
            2 => u32::from_be_bytes([0, frame[3], frame[4], frame[5]]),
            4 => frame_length_v4(source, position, end, &frame).unwrap_or(0),
            _ => be_u32(&frame, 4).unwrap_or(0),
        };
        let frame_content = position + header_length;
        position = frame_content + u64::from(length);
        let name = match &frame[..id_length] {
            b"TIT2" | b"TT2" => "title",
            b"TPE1" | b"TP1" => "artist",
            b"TALB" | b"TAL" => "album",
            b"TRCK" | b"TRK" => "track",
            b"TDRC" | b"TYER" | b"TYE" => "year",
            _ => continue,
        };

        if position > end {
            break;
        }

        let Some(mut bytes) = source.read_vec(frame_content, (length as usize).min(MAX_TEXT_BYTES))
        else {
            break;
        };

        if version == 4 && frame[9] & 0x01 != 0 && bytes.len() > 4 {
            bytes.drain(..4);
        }

        if is_unsynchronised || (version == 4 && frame[9] & 0x02 != 0) {
            bytes = without_unsynchronisation(&bytes);
        }

        let Some(text) = frame_text(&bytes) else {
            continue;
        };

        match name {
            "title" => details.title = Some(text),
            "artist" => details.artist = Some(text),
            "album" => details.album = Some(text),
            "track" => {
                details.track = first_number(&text);
                details.track_count = text
                    .split_once('/')
                    .and_then(|(_, count)| first_number(count));
            }
            _ => details.year = year(&text).or(details.year),
        }
    }

    Some(end)
}

/// Some programs write plain numbers instead of the 7-bit ones that the format asks for.
fn frame_length_v4(source: &mut MediaSource, position: u64, end: u64, frame: &[u8]) -> Option<u32> {
    let correct = synchsafe(&frame[4..])?;
    let plain = be_u32(frame, 4)?;

    if correct == plain {
        return Some(correct);
    }

    let mut leads_to_frame = |length: u32| {
        let next = position + 10 + u64::from(length);
        next == end
            || (next < end
                && source
                    .read_array::<1>(next)
                    .is_some_and(|[byte]| byte == 0 || byte.is_ascii_uppercase()))
    };

    if !leads_to_frame(correct) && leads_to_frame(plain) {
        return Some(plain);
    }

    Some(correct)
}

/// The old tag in the last 128 bytes, for what the newer one doesn't say.
pub fn read_id3v1(source: &mut MediaSource, details: &mut MediaDetails) -> Option<()> {
    let tag = source.read_array::<128>(source.length().checked_sub(128)?)?;

    if !tag.starts_with(b"TAG") {
        return None;
    }

    let is_numbered = tag[125] == 0 && tag[126] != 0;
    details.title = details.title.take().or(text_from_bytes(&tag[3..33]));
    details.artist = details.artist.take().or(text_from_bytes(&tag[33..63]));
    details.album = details.album.take().or(text_from_bytes(&tag[63..93]));
    details.year = details
        .year
        .or(text_from_bytes(&tag[93..97]).and_then(|text| year(&text)));
    details.track = details.track.or(is_numbered.then(|| u32::from(tag[126])));
    Some(())
}
