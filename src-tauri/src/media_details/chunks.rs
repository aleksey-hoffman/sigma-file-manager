// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! AVI, WAV and AIFF, which are lists of chunks with a four letter name.

use super::codecs::{audio_codec_from_mp4, video_codec_from_fourcc, wave_codec};
use super::id3::read_id3v2;
use super::source::{be_u16, be_u32, le_u16, le_u32, le_u64, MediaSource};
use super::text::{first_number, text_from_bytes, year};
use super::{MediaDetails, MediaKind};

const MAX_CHUNK_COUNT: usize = 256;

struct Chunk {
    name: [u8; 4],
    /// Only for `LIST` chunks.
    list_name: [u8; 4],
    start: u64,
    end: u64,
}

fn chunks(source: &mut MediaSource, start: u64, end: u64, is_big_endian: bool) -> Vec<Chunk> {
    let mut chunks = Vec::new();
    let mut position = start;

    while position + 8 <= end && chunks.len() < MAX_CHUNK_COUNT {
        let Some(header) = source.read_array::<8>(position) else {
            break;
        };
        let length_bytes = [header[4], header[5], header[6], header[7]];
        let length = u64::from(if is_big_endian {
            u32::from_be_bytes(length_bytes)
        } else {
            u32::from_le_bytes(length_bytes)
        });
        let name = [header[0], header[1], header[2], header[3]];
        let content = position + 8;
        let list_name = if &name == b"LIST" {
            source.read_array::<4>(content).unwrap_or_default()
        } else {
            [0; 4]
        };
        chunks.push(Chunk {
            name,
            list_name,
            start: content,
            end: (content + length).min(end),
        });
        position = content + length + (length & 1);
    }

    chunks
}

struct WaveFormat {
    codec: Option<String>,
    channels: u32,
    sample_rate: u32,
    bytes_per_second: u32,
}

fn read_wave_format(source: &mut MediaSource, chunk: &Chunk) -> Option<WaveFormat> {
    const EXTENSIBLE: u16 = 0xfffe;
    let bytes = source.read_up_to(chunk.start, (chunk.end - chunk.start).min(40))?;
    let format = match le_u16(&bytes, 0)? {
        EXTENSIBLE => le_u16(&bytes, 24)?,
        format => format,
    };

    Some(WaveFormat {
        codec: wave_codec(format),
        channels: u32::from(le_u16(&bytes, 2)?),
        sample_rate: le_u32(&bytes, 4)?,
        bytes_per_second: le_u32(&bytes, 8)?,
    })
}

fn read_info_list(source: &mut MediaSource, list: &Chunk, details: &mut MediaDetails) {
    for chunk in chunks(source, list.start + 4, list.end, false) {
        let text = source
            .read_up_to(chunk.start, (chunk.end - chunk.start).min(1024))
            .and_then(|bytes| text_from_bytes(&bytes));

        match &chunk.name {
            b"INAM" => details.title = text,
            b"IART" => details.artist = text,
            b"IPRD" => details.album = text,
            b"IPRT" | b"ITRK" => details.track = text.and_then(|text| first_number(&text)),
            b"ICRD" => details.year = text.and_then(|text| year(&text)),
            _ => {}
        }
    }
}

pub fn read_wave(source: &mut MediaSource) -> Option<MediaDetails> {
    let end = source.length();
    let mut details = MediaDetails {
        kind: MediaKind::Audio,
        ..Default::default()
    };
    let mut format = None;
    let mut data_length = None;
    let mut long_data_length = None;
    let mut position = 12;

    for _ in 0..MAX_CHUNK_COUNT {
        let Some(chunk) = chunks_at(source, position, end) else {
            break;
        };
        let mut chunk_end = chunk.end;

        match &chunk.name {
            b"ds64" => {
                long_data_length = source
                    .read_array::<16>(chunk.start)
                    .and_then(|bytes| le_u64(&bytes, 8));
            }
            b"fmt " => format = read_wave_format(source, &chunk),
            b"data" => {
                // Recorders that were stopped early and files over 4 GB have no usable length.
                let declared = le_u32(&source.read_array::<4>(chunk.start - 4)?, 0)?;
                let length = match (declared, long_data_length) {
                    (u32::MAX, Some(length)) => length.min(end - chunk.start),
                    (0 | u32::MAX, _) => end - chunk.start,
                    _ => chunk.end - chunk.start,
                };
                data_length = Some(length);
                chunk_end = chunk.start + length;
            }
            b"LIST" if &chunk.list_name == b"INFO" => {
                read_info_list(source, &chunk, &mut details);
            }
            b"id3 " | b"ID3 " => {
                read_id3v2(source, chunk.start, &mut details);
            }
            _ => {}
        }

        position = chunk_end + (chunk_end - chunk.start) % 2;
    }

    let format = format?;
    details.audio_codec = format.codec;
    details.channels = Some(format.channels);
    details.sample_rate = Some(format.sample_rate);
    details.bitrate = Some(format.bytes_per_second.saturating_mul(8));
    details.duration = data_length.map(|length| length as f64 / f64::from(format.bytes_per_second));
    Some(details)
}

fn chunks_at(source: &mut MediaSource, position: u64, end: u64) -> Option<Chunk> {
    let header = source.read_array::<12>(position)?;
    let start = position + 8;
    Some(Chunk {
        name: header[..4].try_into().ok()?,
        list_name: header[8..].try_into().ok()?,
        start,
        end: (start + u64::from(le_u32(&header, 4)?)).min(end),
    })
}

pub fn read_avi(source: &mut MediaSource) -> Option<MediaDetails> {
    let end = source.length();
    let mut details = MediaDetails {
        kind: MediaKind::Video,
        ..Default::default()
    };
    let mut frame_count = None;
    let mut stream_duration = None;

    // The lists with the frames come after the header, and there is no need to walk through them.
    let mut position = 12;

    for _ in 0..16 {
        let Some(list) = chunks_at(source, position, end) else {
            break;
        };

        match &list.list_name {
            b"hdrl" => {
                for chunk in chunks(source, list.start + 4, list.end, false) {
                    if &chunk.name == b"avih" {
                        let header = source.read_array::<40>(chunk.start)?;
                        details.width = le_u32(&header, 32);
                        details.height = le_u32(&header, 36);
                        details.frame_rate = le_u32(&header, 0)
                            .filter(|duration| *duration > 0)
                            .map(|duration| 1e6 / f64::from(duration));
                        frame_count = le_u32(&header, 16);
                    }

                    match &chunk.list_name {
                        b"strl" => {
                            read_avi_stream(source, &chunk, &mut details, &mut stream_duration);
                        }
                        b"odml" => {
                            // The plain header stops counting at the first gigabyte.
                            frame_count = chunks(source, chunk.start + 4, chunk.end, false)
                                .iter()
                                .find(|child| &child.name == b"dmlh")
                                .and_then(|header| source.read_array::<4>(header.start))
                                .map(u32::from_le_bytes)
                                .filter(|count| *count > 0)
                                .or(frame_count);
                        }
                        _ => {}
                    }
                }
            }
            b"INFO" => read_info_list(source, &list, &mut details),
            _ => {}
        }

        position = list.end + (list.end - list.start) % 2;
    }

    details.duration = frame_count
        .filter(|count| *count > 0)
        .zip(details.frame_rate)
        .map(|(count, rate)| f64::from(count) / rate)
        .or(stream_duration);
    details.video_codec.as_ref()?;
    details.set_average_bitrate(source.length());
    Some(details)
}

fn read_avi_stream(
    source: &mut MediaSource,
    list: &Chunk,
    details: &mut MediaDetails,
    stream_duration: &mut Option<f64>,
) {
    let stream_chunks = chunks(source, list.start + 4, list.end, false);
    let find = |name: &[u8; 4]| stream_chunks.iter().find(|chunk| &chunk.name == name);
    let Some(header) = find(b"strh").and_then(|chunk| source.read_array::<36>(chunk.start)) else {
        return;
    };
    let Some(format) = find(b"strf") else {
        return;
    };

    match &header[..4] {
        b"vids" if details.video_codec.is_none() => {
            let compression = source.read_array::<4>(format.start + 16);
            details.video_codec = compression
                .and_then(|fourcc| video_codec_from_fourcc(&fourcc))
                .or(Some("RGB".to_string()));
            let scale = le_u32(&header, 20).map_or(0.0, f64::from);
            let rate = le_u32(&header, 24).map_or(0.0, f64::from);

            if scale > 0.0 && rate > 0.0 {
                details.frame_rate = Some(rate / scale);
                *stream_duration =
                    le_u32(&header, 32).map(|length| f64::from(length) * scale / rate);
            }
        }
        b"auds" if details.sample_rate.is_none() => {
            if let Some(format) = read_wave_format(source, format) {
                details.audio_codec = format.codec;
                details.channels = Some(format.channels);
                details.sample_rate = Some(format.sample_rate);
            }
        }
        _ => {}
    }
}

pub fn read_aiff(source: &mut MediaSource) -> Option<MediaDetails> {
    let end = source.length();
    let mut details = MediaDetails {
        kind: MediaKind::Audio,
        ..Default::default()
    };
    let is_compressed = &source.read_array::<4>(8)? == b"AIFC";

    for chunk in chunks(source, 12, end, true) {
        match &chunk.name {
            b"COMM" => {
                let bytes = source.read_up_to(chunk.start, (chunk.end - chunk.start).min(22))?;
                let channels = u32::from(be_u16(&bytes, 0)?);
                let frame_count = f64::from(be_u32(&bytes, 2)?);
                let bits = f64::from(be_u16(&bytes, 6)?);
                let sample_rate = extended_float(bytes.get(8..18)?)?;
                let codec = is_compressed
                    .then(|| bytes.get(18..22)?.try_into().ok())
                    .flatten()
                    .filter(|codec: &[u8; 4]| codec != b"NONE");
                details.audio_codec = match codec {
                    Some(codec) => audio_codec_from_mp4(&codec, None),
                    None => Some("PCM".to_string()),
                };
                details.channels = Some(channels);
                details.sample_rate = Some(sample_rate as u32);
                details.duration = Some(frame_count / sample_rate);
                details.bitrate = Some((sample_rate * bits * f64::from(channels)) as u32);
            }
            b"NAME" => {
                details.title = source
                    .read_up_to(chunk.start, chunk.end - chunk.start)
                    .and_then(|bytes| text_from_bytes(&bytes));
            }
            b"ID3 " => {
                read_id3v2(source, chunk.start, &mut details);
            }
            _ => {}
        }
    }

    details.sample_rate?;
    Some(details)
}

/// The 80-bit numbers of old Macs.
fn extended_float(bytes: &[u8]) -> Option<f64> {
    let exponent = i32::from(be_u16(bytes, 0)? & 0x7fff) - 16383 - 63;
    let mantissa = super::source::be_u64(bytes, 2)? as f64;
    Some(mantissa * 2f64.powi(exponent))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_sample_rate_of_aiff() {
        assert_eq!(
            extended_float(&[0x40, 0x0e, 0xac, 0x44, 0, 0, 0, 0, 0, 0]),
            Some(44100.0)
        );
        assert_eq!(extended_float(&[0x40]), None);
    }
}
