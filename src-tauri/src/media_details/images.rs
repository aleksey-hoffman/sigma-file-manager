// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Still images. HEIC, AVIF and CR3 share their container with videos, see `bmff.rs`.

use super::exif::{is_sideways, read_tiff, DirectoryKind, TiffDetails};
use super::source::{be_u16, be_u32, le_u16, le_u32, MediaSource};
use super::{MediaDetails, MediaKind};

const MAX_JPEG_SEGMENT_COUNT: usize = 256;
const MAX_CHUNK_COUNT: usize = 256;
const SVG_HEADER_BYTES: u64 = 64 * 1024;
const EXIF_HEADER: &[u8; 6] = b"Exif\0\0";
const INCHES_PER_METER: f64 = 39.3701;

fn image(width: u32, height: u32) -> MediaDetails {
    MediaDetails {
        kind: MediaKind::Image,
        width: Some(width),
        height: Some(height),
        ..Default::default()
    }
}

fn apply_orientation(details: &mut MediaDetails, orientation: Option<u32>) {
    if is_sideways(orientation) {
        std::mem::swap(&mut details.width, &mut details.height);
    }
}

fn pixels_per_meter_to_dpi(pixels: u32) -> Option<f64> {
    (pixels > 0).then(|| f64::from(pixels) / INCHES_PER_METER)
}

/// The position of the TIFF structure, for writers that leave the `Exif` marker in and out.
fn exif_base(source: &mut MediaSource, position: u64) -> Option<u64> {
    let header = source.read_array::<6>(position)?;
    Some(if &header == EXIF_HEADER {
        position + EXIF_HEADER.len() as u64
    } else {
        position
    })
}

pub fn read_jpeg(source: &mut MediaSource, start: u64) -> Option<MediaDetails> {
    let mut details = image(0, 0);
    let mut has_size = false;
    let mut orientation = None;
    let mut jfif_dpi = None;
    let mut position = start + 2;

    for _ in 0..MAX_JPEG_SEGMENT_COUNT {
        let Some([0xff, marker, length_high, length_low]) = source.read_array::<4>(position) else {
            break;
        };

        if marker == 0xff {
            position += 1;
            continue;
        }

        let content = position + 4;

        match marker {
            0xe0 => {
                if let Some(header) = source.read_array::<12>(content) {
                    if header.starts_with(b"JFIF\0") {
                        let density = f64::from(u16::from_be_bytes([header[8], header[9]]));
                        jfif_dpi = match header[7] {
                            1 => Some(density),
                            2 => Some(density * 2.54),
                            _ => None,
                        };
                    }
                }
            }
            0xe1 if orientation.is_none() => {
                if source.read_array::<6>(content).as_ref() == Some(EXIF_HEADER) {
                    let base = content + EXIF_HEADER.len() as u64;
                    let tiff = read_tiff(source, base, DirectoryKind::Image, &mut details);
                    orientation = tiff.and_then(|tiff| tiff.orientation);
                }
            }
            0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => {
                let frame = source.read_array::<6>(content)?;
                details.height = be_u16(&frame, 1).map(u32::from);
                details.width = be_u16(&frame, 3).map(u32::from);
                details.bit_depth = Some(u32::from(frame[0]) * u32::from(frame[5]));
                has_size = true;
                break;
            }
            0xd9 | 0xda => break,
            _ => {}
        }

        position += 2 + u64::from(u16::from_be_bytes([length_high, length_low]));
    }

    if !has_size {
        return None;
    }

    details.dpi = details.dpi.or(jfif_dpi);
    apply_orientation(&mut details, orientation);
    Some(details)
}

pub fn read_png(source: &mut MediaSource) -> Option<MediaDetails> {
    let header = source.read_array::<26>(8)?;

    if &header[4..8] != b"IHDR" {
        return None;
    }

    let mut details = image(be_u32(&header, 8)?, be_u32(&header, 12)?);
    let channels = match header[17] {
        2 => 3,
        4 => 2,
        6 => 4,
        _ => 1,
    };
    details.bit_depth = Some(u32::from(header[16]) * channels);
    let mut orientation = None;
    let mut position = 8;

    for _ in 0..MAX_CHUNK_COUNT {
        let Some(chunk) = source.read_array::<8>(position) else {
            break;
        };
        let length = u64::from(be_u32(&chunk, 0)?);
        let content = position + 8;

        match &chunk[4..8] {
            b"pHYs" => {
                if let Some(density) = source.read_array::<9>(content) {
                    if density[8] == 1 {
                        details.dpi = be_u32(&density, 0).and_then(pixels_per_meter_to_dpi);
                    }
                }
            }
            b"eXIf" => {
                let tiff = exif_base(source, content)
                    .and_then(|base| read_tiff(source, base, DirectoryKind::Image, &mut details));
                orientation = tiff.and_then(|tiff| tiff.orientation);
            }
            b"IDAT" | b"IEND" => break,
            _ => {}
        }

        position = content + length + 4;
    }

    apply_orientation(&mut details, orientation);
    Some(details)
}

pub fn read_gif(source: &mut MediaSource) -> Option<MediaDetails> {
    let header = source.read_array::<11>(0)?;
    let mut details = image(
        u32::from(le_u16(&header, 6)?),
        u32::from(le_u16(&header, 8)?),
    );
    details.bit_depth = Some(8);
    Some(details)
}

pub fn read_bmp(source: &mut MediaSource) -> Option<MediaDetails> {
    let header = source.read_array::<30>(0)?;
    let info_length = le_u32(&header, 14)?;

    if info_length == 12 {
        let mut details = image(
            u32::from(le_u16(&header, 18)?),
            u32::from(le_u16(&header, 20)?),
        );
        details.bit_depth = le_u16(&header, 24).map(u32::from);
        return Some(details);
    }

    if !(40..=1024).contains(&info_length) {
        return None;
    }

    // A negative height means that the rows start at the top.
    let width = (le_u32(&header, 18)? as i32).unsigned_abs();
    let height = (le_u32(&header, 22)? as i32).unsigned_abs();
    let mut details = image(width, height);
    details.bit_depth = le_u16(&header, 28).map(u32::from);
    details.dpi = source
        .read_array::<4>(38)
        .and_then(|density| pixels_per_meter_to_dpi(u32::from_le_bytes(density)));
    Some(details)
}

pub fn read_webp(source: &mut MediaSource) -> Option<MediaDetails> {
    let mut size = None;
    let mut has_canvas = false;
    let mut exif_position = None;
    let mut position = 12;

    for _ in 0..MAX_CHUNK_COUNT {
        let Some(chunk) = source.read_array::<8>(position) else {
            break;
        };
        let length = u64::from(le_u32(&chunk, 4)?);
        let content = position + 8;

        match &chunk[..4] {
            b"VP8X" => {
                let header = source.read_array::<10>(content)?;
                let u24 = |offset: usize| {
                    u32::from_le_bytes([header[offset], header[offset + 1], header[offset + 2], 0])
                };
                size = Some((u24(4) + 1, u24(7) + 1));
                has_canvas = true;

                if header[0] & 0x08 == 0 {
                    break;
                }
            }
            b"VP8 " if size.is_none() => {
                let header = source.read_array::<10>(content)?;
                size = Some((
                    u32::from(le_u16(&header, 6)? & 0x3fff),
                    u32::from(le_u16(&header, 8)? & 0x3fff),
                ));
            }
            b"VP8L" if size.is_none() => {
                let bits = le_u32(&source.read_array::<5>(content)?, 1)?;
                size = Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1));
            }
            b"EXIF" => {
                exif_position = Some(content);
                break;
            }
            _ => {}
        }

        if size.is_some() && !has_canvas {
            break;
        }

        position = content + length + (length & 1);
    }

    let (width, height) = size?;
    let mut details = image(width, height);
    let base = exif_position.and_then(|position| exif_base(source, position));

    if let Some(base) = base {
        let tiff = read_tiff(source, base, DirectoryKind::Image, &mut details);
        apply_orientation(&mut details, tiff.and_then(|tiff| tiff.orientation));
    }

    Some(details)
}

pub fn read_icon(source: &mut MediaSource) -> Option<MediaDetails> {
    let count = u16::from_le_bytes(source.read_array::<2>(4)?).min(64);
    let entries = source.read_vec(6, usize::from(count) * 16)?;
    let side = |value: u8| if value == 0 { 256 } else { u32::from(value) };
    let largest = entries
        .chunks_exact(16)
        .max_by_key(|entry| (side(entry[0]) * side(entry[1]), le_u16(entry, 6)))?;
    Some(image(side(largest[0]), side(largest[1])))
}

pub fn read_photoshop(source: &mut MediaSource) -> Option<MediaDetails> {
    let header = source.read_array::<26>(0)?;
    let mut details = image(be_u32(&header, 18)?, be_u32(&header, 14)?);
    let channels = be_u16(&header, 12)?;
    let depth = be_u16(&header, 22)?;
    details.bit_depth = Some(u32::from(channels) * u32::from(depth));
    Some(details)
}

pub fn read_tiff_image(source: &mut MediaSource, is_raw: bool) -> Option<MediaDetails> {
    let mut details = image(0, 0);
    let tiff = read_tiff(source, 0, DirectoryKind::Image, &mut details)?;

    if is_raw {
        let (width, height) = raw_photo_size(&tiff)?;
        details.width = Some(width);
        details.height = Some(height);
    } else {
        let first_page = tiff.images.first()?;
        details.width = Some(first_page.width);
        details.height = Some(first_page.height);
        details.bit_depth = first_page.bits_per_pixel;
    }

    apply_orientation(&mut details, tiff.orientation);
    Some(details)
}

/// The sensor is a little larger than the photo, and the file also holds small previews.
fn raw_photo_size(tiff: &TiffDetails) -> Option<(u32, u32)> {
    let area = |(width, height): (u32, u32)| u64::from(width) * u64::from(height);
    let largest = tiff
        .images
        .iter()
        .map(|directory| (directory.width, directory.height))
        .max_by_key(|size| area(*size));
    let is_full_size = |size: &(u32, u32)| {
        largest
            .is_none_or(|largest| area(*size) <= area(largest) && area(*size) > area(largest) / 2)
    };

    tiff.crop
        .filter(is_full_size)
        .or(tiff.photo_size.filter(is_full_size))
        .or(largest)
}

pub fn read_fujifilm_raw(source: &mut MediaSource) -> Option<MediaDetails> {
    let pointers = source.read_array::<16>(84)?;
    let jpeg_offset = u64::from(be_u32(&pointers, 0)?);
    let mut details = read_jpeg(source, jpeg_offset).unwrap_or_else(|| image(0, 0));
    details.bit_depth = None;
    details.dpi = None;

    if let Some((width, height)) = fujifilm_photo_size(source, u64::from(be_u32(&pointers, 8)?)) {
        let is_preview_upright = details.height > details.width;
        let (long, short) = (width.max(height), width.min(height));
        (details.width, details.height) = if is_preview_upright {
            (Some(short), Some(long))
        } else {
            (Some(long), Some(short))
        };
    }

    Some(details)
}

fn fujifilm_photo_size(source: &mut MediaSource, position: u64) -> Option<(u32, u32)> {
    const CROPPED_SIZE_TAG: u16 = 0x0111;
    let count = u32::from_be_bytes(source.read_array::<4>(position)?).min(256);
    let mut position = position + 4;

    for _ in 0..count {
        let entry = source.read_array::<8>(position)?;

        if be_u16(&entry, 0)? == CROPPED_SIZE_TAG {
            return Some((u32::from(be_u16(&entry, 6)?), u32::from(be_u16(&entry, 4)?)));
        }

        position += 4 + u64::from(be_u16(&entry, 2)?);
    }

    None
}

pub fn read_svg(source: &mut MediaSource) -> Option<MediaDetails> {
    let bytes = source.read_up_to(0, SVG_HEADER_BYTES)?;
    let text = String::from_utf8_lossy(&bytes);
    let tag_start = text.find("<svg").map(|start| start + 4)?;
    let attributes = svg_attributes(&text[tag_start..]);
    let attribute = |name: &str| {
        attributes
            .iter()
            .find(|(attribute, _)| *attribute == name)
            .map(|(_, value)| *value)
    };
    let view_box: Vec<f64> = attribute("viewBox")
        .unwrap_or_default()
        .split(|character: char| character.is_whitespace() || character == ',')
        .filter_map(|part| part.parse().ok())
        .collect();
    let view_size = match view_box[..] {
        [_, _, width, height] if width > 0.0 && height > 0.0 => Some((width, height)),
        _ => None,
    };
    let width = attribute("width").and_then(svg_length);
    let height = attribute("height").and_then(svg_length);
    let (width, height) = match (width, height, view_size) {
        (Some(width), Some(height), _) => (width, height),
        (Some(width), None, Some((view_width, view_height))) => {
            (width, width * view_height / view_width)
        }
        (None, Some(height), Some((view_width, view_height))) => {
            (height * view_width / view_height, height)
        }
        (_, _, view_size) => view_size?,
    };

    Some(image(width.round() as u32, height.round() as u32))
}

/// The attributes of the tag whose name ends where `text` starts.
fn svg_attributes(text: &str) -> Vec<(&str, &str)> {
    let mut attributes = Vec::new();
    let mut rest = text.trim_start();

    while !rest.is_empty() && !rest.starts_with(['>', '/']) && attributes.len() < 64 {
        let Some((name, after_name)) = rest.split_once('=') else {
            break;
        };
        let after_name = after_name.trim_start();
        let Some(quote) = after_name
            .chars()
            .next()
            .filter(|character| matches!(character, '"' | '\''))
        else {
            break;
        };
        let Some((value, after_value)) = after_name[1..].split_once(quote) else {
            break;
        };
        attributes.push((name.trim(), value.trim()));
        rest = after_value.trim_start();
    }

    attributes
}

/// CSS pixels, or nothing for a length that depends on the page.
fn svg_length(text: &str) -> Option<f64> {
    let number_end = text
        .find(|character: char| !matches!(character, '0'..='9' | '.' | '-' | '+'))
        .unwrap_or(text.len());
    let number: f64 = text[..number_end].parse().ok()?;
    let pixels_per_unit = match text[number_end..].trim() {
        "" | "px" => 1.0,
        "pt" => 96.0 / 72.0,
        "pc" => 16.0,
        "in" => 96.0,
        "cm" => 96.0 / 2.54,
        "mm" => 96.0 / 25.4,
        _ => return None,
    };

    (number > 0.0).then_some(number * pixels_per_unit)
}
