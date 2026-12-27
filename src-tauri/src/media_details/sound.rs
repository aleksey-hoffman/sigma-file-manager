// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Sound files without a container: MP3, AAC, FLAC and Ogg.

use super::id3::{read_id3v1, read_id3v2};
use super::source::{be_u32, be_u64, le_u16, le_u32, le_u64, MediaSource};
use super::text::{clean_text, first_number, year};
use super::{MediaDetails, MediaKind};

const SYNC_SEARCH_BYTES: u64 = 64 * 1024;
const SAMPLED_FRAME_COUNT: usize = 64;
const MAX_COMMENT_BYTES: u64 = 256 * 1024;
const MAX_COMMENT_COUNT: u32 = 1024;
const MAX_FLAC_BLOCK_COUNT: usize = 128;
const MAX_OGG_PAGE_COUNT: usize = 256;
const OGG_TAIL_BYTES: u64 = 128 * 1024;

fn audio(codec: &str) -> MediaDetails {
    MediaDetails {
        kind: MediaKind::Audio,
        audio_codec: Some(codec.to_string()),
        ..Default::default()
    }
}

struct MpegFrame {
    codec: &'static str,
    bitrate: u32,
    sample_rate: u32,
    channels: u32,
    length: u64,
    sample_count: u32,
    /// Where a header for a variable bitrate would be.
    side_info_end: u64,
}

fn parse_mpeg_frame(header: [u8; 4]) -> Option<MpegFrame> {
    const BITRATES: [[u32; 14]; 5] = [
        [
            32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448,
        ],
        [
            32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384,
        ],
        [
            32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320,
        ],
        [
            32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256,
        ],
        [8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160],
    ];

    if header[0] != 0xff || header[1] & 0xe0 != 0xe0 {
        return None;
    }

    let version = header[1] >> 3 & 3;
    let layer = 4 - u32::from(header[1] >> 1 & 3);
    let bitrate_index = usize::from(header[2] >> 4);
    let rate_index = usize::from(header[2] >> 2 & 3);

    if version == 1 || layer == 4 || !(1..=14).contains(&bitrate_index) || rate_index == 3 {
        return None;
    }

    let is_first_version = version == 3;
    let row = match (is_first_version, layer) {
        (true, 1) => 0,
        (true, 2) => 1,
        (true, _) => 2,
        (false, 1) => 3,
        (false, _) => 4,
    };
    let bitrate = BITRATES[row][bitrate_index - 1] * 1000;
    let sample_rate = [44100, 48000, 32000][rate_index]
        >> match version {
            3 => 0,
            2 => 1,
            _ => 2,
        };
    let padding = u64::from(header[2] >> 1 & 1);
    let sample_count = match (layer, is_first_version) {
        (1, _) => 384,
        (3, false) => 576,
        _ => 1152,
    };
    let length = if layer == 1 {
        (12 * u64::from(bitrate) / u64::from(sample_rate) + padding) * 4
    } else {
        u64::from(sample_count / 8) * u64::from(bitrate) / u64::from(sample_rate) + padding
    };
    let is_mono = header[3] >> 6 == 3;

    Some(MpegFrame {
        codec: ["MP1", "MP2", "MP3"][layer as usize - 1],
        bitrate,
        sample_rate,
        channels: if is_mono { 1 } else { 2 },
        length,
        sample_count,
        side_info_end: match (is_first_version, is_mono) {
            (true, false) => 36,
            (true, true) | (false, false) => 21,
            (false, true) => 13,
        },
    })
}

/// Finds a frame that is followed by another one, because the start marker is only 11 bits.
fn find_mpeg_frame(source: &mut MediaSource, start: u64) -> Option<(u64, MpegFrame)> {
    let bytes = source.read_up_to(start, SYNC_SEARCH_BYTES)?;

    for (index, header) in bytes.windows(4).enumerate() {
        let Some(frame) = parse_mpeg_frame(header.try_into().ok()?) else {
            continue;
        };
        let position = start + index as u64;
        let next_position = position + frame.length;
        let is_followed = next_position + 4 > source.length()
            || source
                .read_array::<4>(next_position)
                .and_then(parse_mpeg_frame)
                .is_some_and(|next| next.sample_rate == frame.sample_rate);

        if is_followed {
            return Some((position, frame));
        }

        if source.failed() {
            return None;
        }
    }

    None
}

pub fn read_mpeg_audio(source: &mut MediaSource) -> Option<MediaDetails> {
    let mut details = MediaDetails::default();
    let start = read_id3v2(source, 0, &mut details).unwrap_or(0);

    if source.read_array::<4>(start).as_ref() == Some(b"fLaC") {
        return read_flac(source, start);
    }

    let (position, frame) = find_mpeg_frame(source, start)?;
    details.kind = MediaKind::Audio;
    details.audio_codec = Some(frame.codec.to_string());
    details.sample_rate = Some(frame.sample_rate);
    details.channels = Some(frame.channels);
    let has_old_tag = read_id3v1(source, &mut details).is_some();
    let end = source.length() - if has_old_tag { 128 } else { 0 };
    let audio_length = end.saturating_sub(position);
    let summary = read_variable_bitrate_header(source, position, &frame);

    if let Some((frame_count, byte_count)) = summary {
        let duration =
            f64::from(frame_count) * f64::from(frame.sample_count) / f64::from(frame.sample_rate);
        details.duration = Some(duration);
        let byte_count = byte_count.map_or(audio_length, u64::from).min(audio_length);
        details.bitrate = Some((byte_count as f64 * 8.0 / duration) as u32);
    } else {
        let bitrate = average_mpeg_bitrate(source, position, end);
        details.bitrate = Some(bitrate as u32);
        details.duration = Some(audio_length as f64 * 8.0 / bitrate);
    }

    Some(details)
}

/// The number of frames and bytes that an encoder with a variable bitrate wrote into the first frame.
fn read_variable_bitrate_header(
    source: &mut MediaSource,
    position: u64,
    frame: &MpegFrame,
) -> Option<(u32, Option<u32>)> {
    let header = source.read_array::<16>(position + frame.side_info_end)?;

    if header.starts_with(b"Xing") || header.starts_with(b"Info") {
        let flags = header[7];
        let frame_count = (flags & 1 != 0).then(|| be_u32(&header, 8)).flatten()?;
        let byte_count = (flags & 2 != 0).then(|| be_u32(&header, 12)).flatten();
        return (frame_count > 0).then_some((frame_count, byte_count));
    }

    let header = source.read_array::<18>(position + 36)?;

    if header.starts_with(b"VBRI") {
        let frame_count = be_u32(&header, 14)?;
        return (frame_count > 0).then_some((frame_count, be_u32(&header, 10)));
    }

    None
}

fn average_mpeg_bitrate(source: &mut MediaSource, start: u64, end: u64) -> f64 {
    let mut position = start;
    let mut frame_count = 0;
    let mut total = 0.0;

    while frame_count < SAMPLED_FRAME_COUNT && position < end {
        let Some(frame) = source.read_array::<4>(position).and_then(parse_mpeg_frame) else {
            break;
        };
        total += f64::from(frame.bitrate);
        frame_count += 1;
        position += frame.length;
    }

    total / frame_count.max(1) as f64
}

pub fn read_aac(source: &mut MediaSource) -> Option<MediaDetails> {
    const SAMPLE_RATES: [u32; 13] = [
        96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000, 7350,
    ];
    let mut details = audio("AAC");
    let start = read_id3v2(source, 0, &mut details).unwrap_or(0);
    let mut position = start;
    let mut frame_count = 0;

    while frame_count < SAMPLED_FRAME_COUNT {
        let Some(header) = source.read_array::<7>(position) else {
            break;
        };
        let length = u64::from(be_u32(&header, 3)? >> 13 & 0x1fff);

        if header[0] != 0xff || header[1] & 0xf6 != 0xf0 || length < 7 {
            break;
        }

        if frame_count == 0 {
            details.sample_rate = SAMPLE_RATES.get(usize::from(header[2] >> 2 & 15)).copied();
            details.channels = match (header[2] & 1) << 2 | header[3] >> 6 {
                0 => None,
                7 => Some(8),
                channels => Some(u32::from(channels)),
            };
        }

        frame_count += 1;
        position += length;
    }

    if frame_count < 2 {
        return None;
    }

    let seconds = frame_count as f64 * 1024.0 / f64::from(details.sample_rate?);
    let bytes_per_second = (position - start) as f64 / seconds;
    details.bitrate = Some((bytes_per_second * 8.0) as u32);
    details.duration = Some((source.length() - start) as f64 / bytes_per_second);
    Some(details)
}

/// `TITLE=...` lines of FLAC, Vorbis and Opus. The bytes may end early.
fn read_comments(bytes: &[u8], details: &mut MediaDetails) -> Option<()> {
    let vendor_length = le_u32(bytes, 0)? as usize;
    let mut position = vendor_length.checked_add(4)?;
    let count = le_u32(bytes, position)?.min(MAX_COMMENT_COUNT);
    position += 4;

    for _ in 0..count {
        let length = le_u32(bytes, position)? as usize;
        let comment = bytes.get(position + 4..(position + 4).checked_add(length)?)?;
        position += 4 + length;
        let Some(separator) = comment.iter().take(64).position(|byte| *byte == b'=') else {
            continue;
        };
        let name = comment[..separator].to_ascii_uppercase();
        let value = || {
            let value = &comment[separator + 1..];
            clean_text(&String::from_utf8_lossy(&value[..value.len().min(4096)]))
        };

        match name.as_slice() {
            b"TITLE" => details.title = details.title.take().or_else(value),
            b"ALBUM" => details.album = details.album.take().or_else(value),
            b"ARTIST" => {
                details.artist = match (details.artist.take(), value()) {
                    (Some(first), Some(other)) => Some(format!("{first}, {other}")),
                    (first, other) => first.or(other),
                };
            }
            b"TRACKNUMBER" => {
                let value = value().unwrap_or_default();
                details.track = first_number(&value);
                details.track_count = value
                    .split_once('/')
                    .and_then(|(_, count)| first_number(count))
                    .or(details.track_count);
            }
            b"TRACKTOTAL" | b"TOTALTRACKS" => {
                details.track_count = value().and_then(|value| first_number(&value));
            }
            b"DATE" | b"YEAR" => {
                details.year = details
                    .year
                    .or_else(|| value().and_then(|value| year(&value)));
            }
            _ => {}
        }
    }

    Some(())
}

fn read_flac_stream_info(info: &[u8], details: &mut MediaDetails) -> Option<()> {
    let packed = be_u64(info, 10)?;
    let sample_rate = (packed >> 44) as u32;
    let sample_count = packed & 0xf_ffff_ffff;
    details.sample_rate = Some(sample_rate);
    details.channels = Some((packed >> 41 & 7) as u32 + 1);
    details.duration =
        (sample_count > 0 && sample_rate > 0).then(|| sample_count as f64 / f64::from(sample_rate));
    Some(())
}

pub fn read_flac(source: &mut MediaSource, start: u64) -> Option<MediaDetails> {
    let mut details = audio("FLAC");
    let mut position = start + 4;

    for _ in 0..MAX_FLAC_BLOCK_COUNT {
        let Some(header) = source.read_array::<4>(position) else {
            break;
        };
        let length = u64::from(be_u32(&header, 0)? & 0x00ff_ffff);
        position += 4;

        match header[0] & 0x7f {
            0 => {
                read_flac_stream_info(&source.read_vec(position, 34)?, &mut details)?;
            }
            4 => {
                let comments = source.read_up_to(position, length.min(MAX_COMMENT_BYTES));
                comments.and_then(|bytes| read_comments(&bytes, &mut details));
            }
            _ => {}
        }

        position += length;

        if header[0] & 0x80 != 0 {
            break;
        }
    }

    details.sample_rate?;
    details.set_average_bitrate(source.length().saturating_sub(position));
    Some(details)
}

struct OggPage {
    serial: u32,
    /// Where the packets of the page end, counted from `content`.
    packet_ends: Vec<u64>,
    content: u64,
    end: u64,
    is_first: bool,
}

fn read_ogg_page(source: &mut MediaSource, position: u64) -> Option<OggPage> {
    let header = source.read_array::<27>(position)?;

    if !header.starts_with(b"OggS") {
        return None;
    }

    let segments = source.read_vec(position + 27, usize::from(header[26]))?;
    let mut packet_ends = Vec::new();
    let mut length = 0;

    for segment in &segments {
        length += u64::from(*segment);

        if *segment < 255 {
            packet_ends.push(length);
        }
    }

    let content = position + 27 + segments.len() as u64;

    Some(OggPage {
        serial: le_u32(&header, 14)?,
        packet_ends,
        content,
        end: content + length,
        is_first: header[5] & 2 != 0,
    })
}

#[derive(Default)]
struct OggAudioStream {
    serial: u32,
    ticks_per_second: u32,
    skipped_ticks: u64,
    comment_prefix_length: usize,
}

pub fn read_ogg(source: &mut MediaSource) -> Option<MediaDetails> {
    let mut details = MediaDetails {
        kind: MediaKind::Audio,
        ..Default::default()
    };
    let mut audio_stream = None;
    let mut position = 0;
    let mut comments: Option<Vec<u8>> = None;

    for _ in 0..MAX_OGG_PAGE_COUNT {
        let Some(page) = read_ogg_page(source, position) else {
            break;
        };
        position = page.end;

        if page.is_first {
            let first_packet = source.read_up_to(page.content, page.end - page.content)?;

            if let Some(stream) = read_ogg_stream_start(&first_packet, page.serial, &mut details) {
                audio_stream.get_or_insert(stream);
            }

            continue;
        }

        let Some(stream) = &audio_stream else {
            break;
        };

        if page.serial != stream.serial {
            continue;
        }

        // The second packet has the comments, and it can take several pages.
        let packet_length = page
            .packet_ends
            .first()
            .copied()
            .unwrap_or(page.end - page.content);
        let bytes = comments.get_or_insert_default();
        bytes.extend(source.read_up_to(page.content, packet_length)?);

        if !page.packet_ends.is_empty() || bytes.len() as u64 > MAX_COMMENT_BYTES {
            break;
        }
    }

    if let Some(stream) = audio_stream {
        if let Some(bytes) = comments {
            read_comments(
                bytes
                    .get(stream.comment_prefix_length..)
                    .unwrap_or_default(),
                &mut details,
            );
        }

        details.duration = last_ogg_position(source, stream.serial)
            .map(|ticks| ticks.saturating_sub(stream.skipped_ticks))
            .filter(|_| stream.ticks_per_second > 0)
            .map(|ticks| ticks as f64 / f64::from(stream.ticks_per_second));
    } else if details.kind == MediaKind::Audio {
        return None;
    }

    details.set_average_bitrate(source.length());
    Some(details)
}

fn read_ogg_stream_start(
    packet: &[u8],
    serial: u32,
    details: &mut MediaDetails,
) -> Option<OggAudioStream> {
    let stream = OggAudioStream {
        serial,
        ..Default::default()
    };

    if packet.starts_with(b"\x01vorbis") {
        let sample_rate = le_u32(packet, 12)?;
        details.audio_codec = Some("Vorbis".to_string());
        details.channels = packet.get(11).copied().map(u32::from);
        details.sample_rate = Some(sample_rate);
        return Some(OggAudioStream {
            ticks_per_second: sample_rate,
            comment_prefix_length: 7,
            ..stream
        });
    }

    if packet.starts_with(b"OpusHead") {
        details.audio_codec = Some("Opus".to_string());
        details.channels = packet.get(9).copied().map(u32::from);
        // Opus always plays at 48 kHz, the rate in the file is the one of the recording.
        details.sample_rate = Some(48000);
        return Some(OggAudioStream {
            ticks_per_second: 48000,
            skipped_ticks: u64::from(le_u16(packet, 10)?),
            comment_prefix_length: 8,
            ..stream
        });
    }

    if packet.starts_with(b"\x7fFLAC") {
        details.audio_codec = Some("FLAC".to_string());
        read_flac_stream_info(packet.get(17..)?, details)?;
        return Some(OggAudioStream {
            ticks_per_second: details.sample_rate?,
            comment_prefix_length: 4,
            ..stream
        });
    }

    if packet.starts_with(b"Speex   ") {
        let sample_rate = le_u32(packet, 36)?;
        details.audio_codec = Some("Speex".to_string());
        details.sample_rate = Some(sample_rate);
        details.channels = le_u32(packet, 48);
        return Some(OggAudioStream {
            ticks_per_second: sample_rate,
            ..stream
        });
    }

    if packet.starts_with(b"\x80theora") {
        details.kind = MediaKind::Video;
        details.video_codec = Some("Theora".to_string());
        details.width = be_u32(packet, 13).map(|width| width & 0x00ff_ffff);
        details.height = be_u32(packet, 16).map(|height| height & 0x00ff_ffff);
        let rate = f64::from(be_u32(packet, 22)?);
        let scale = f64::from(be_u32(packet, 26)?);
        details.frame_rate = Some(rate / scale);
    }

    None
}

fn last_ogg_position(source: &mut MediaSource, serial: u32) -> Option<u64> {
    let start = source.length().saturating_sub(OGG_TAIL_BYTES);
    let tail = source.read_up_to(start, OGG_TAIL_BYTES)?;

    (0..tail.len().saturating_sub(18)).rev().find_map(|index| {
        let page = &tail[index..];
        let position = le_u64(page, 6)?;
        (page.starts_with(b"OggS") && le_u32(page, 14)? == serial && position != u64::MAX)
            .then_some(position)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_header_of_an_mp3_frame() {
        let frame = parse_mpeg_frame([0xff, 0xfb, 0x90, 0x64]).unwrap();
        assert_eq!(
            (frame.codec, frame.bitrate, frame.sample_rate, frame.length),
            ("MP3", 128_000, 44100, 417)
        );
        assert!(parse_mpeg_frame([0xff, 0xff, 0xff, 0xff]).is_none());
        assert!(parse_mpeg_frame([0xff, 0xfb, 0x00, 0x64]).is_none());
    }
}
