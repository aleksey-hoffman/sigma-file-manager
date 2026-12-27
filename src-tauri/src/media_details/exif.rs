// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! EXIF and TIFF directories, which JPEG, PNG, WebP, HEIC and most camera RAW files share.

use std::collections::HashSet;

use super::source::MediaSource;
use super::text::{clean_text, text_from_bytes};
use super::{GpsLocation, MediaDetails};
use crate::raw_image_preview::ByteOrder;

const MAX_DIRECTORY_COUNT: usize = 32;
const MAX_ENTRY_COUNT: u16 = 1024;
const MAX_SUB_DIRECTORY_COUNT: usize = 16;
const MAX_TEXT_BYTES: usize = 1024;
const MAX_NUMBER_COUNT: usize = 16;
const COMPANY_WORDS: [&str; 9] = [
    "corporation",
    "corp",
    "imaging",
    "optical",
    "company",
    "co",
    "electronics",
    "inc",
    "ltd",
];

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum DirectoryKind {
    Image,
    Exif,
    Gps,
}

struct Entry {
    tag: u16,
    field_type: u16,
    count: u32,
    value_position: u64,
}

pub struct ImageDirectory {
    pub width: u32,
    pub height: u32,
    pub bits_per_pixel: Option<u32>,
}

#[derive(Default)]
pub struct TiffDetails {
    pub orientation: Option<u32>,
    /// The ones with a size, in the order of the file.
    pub images: Vec<ImageDirectory>,
    pub crop: Option<(u32, u32)>,
    pub photo_size: Option<(u32, u32)>,
}

pub fn is_sideways(orientation: Option<u32>) -> bool {
    orientation.is_some_and(|orientation| (5..=8).contains(&orientation))
}

fn type_size(field_type: u16) -> Option<usize> {
    match field_type {
        1 | 2 | 6 | 7 => Some(1),
        3 | 8 => Some(2),
        4 | 9 | 11 | 13 => Some(4),
        5 | 10 | 12 => Some(8),
        _ => None,
    }
}

struct DirectoryReader<'a> {
    source: &'a mut MediaSource,
    order: ByteOrder,
    base: u64,
}

impl DirectoryReader<'_> {
    fn directory(&mut self, offset: u64) -> Option<(Vec<Entry>, u32)> {
        let position = self.base.checked_add(offset)?;
        let count = self.order.u16(&self.source.read_array::<2>(position)?);

        if count == 0 || count > MAX_ENTRY_COUNT {
            return None;
        }

        let entries_length = usize::from(count) * 12;
        let bytes = self.source.read_vec(position + 2, entries_length)?;
        let entries = bytes
            .chunks_exact(12)
            .enumerate()
            .filter_map(|(index, entry)| {
                let field_type = self.order.u16(&entry[2..]);
                let count = self.order.u32(&entry[4..]);
                let value_length = type_size(field_type)?.checked_mul(count as usize)?;
                let value_position = if value_length <= 4 {
                    position + 2 + index as u64 * 12 + 8
                } else {
                    self.base
                        .checked_add(u64::from(self.order.u32(&entry[8..])))?
                };

                Some(Entry {
                    tag: self.order.u16(entry),
                    field_type,
                    count,
                    value_position,
                })
            })
            .collect();
        let next_offset = self
            .source
            .read_array::<4>(position + 2 + entries_length as u64)
            .map_or(0, |bytes| self.order.u32(&bytes));

        Some((entries, next_offset))
    }

    fn numbers(&mut self, entry: &Entry) -> Option<Vec<f64>> {
        let count = (entry.count as usize).min(MAX_NUMBER_COUNT);
        let size = type_size(entry.field_type)?;
        let bytes = self.source.read_vec(entry.value_position, size * count)?;
        let order = self.order;

        bytes
            .chunks_exact(size)
            .map(|value| match entry.field_type {
                1 | 7 => Some(f64::from(value[0])),
                3 => Some(f64::from(order.u16(value))),
                4 | 13 => Some(f64::from(order.u32(value))),
                9 => Some(f64::from(order.u32(value) as i32)),
                11 => Some(f64::from(f32::from_bits(order.u32(value)))),
                5 => Some(f64::from(order.u32(value)) / f64::from(order.u32(&value[4..]))),
                10 => Some(
                    f64::from(order.u32(value) as i32) / f64::from(order.u32(&value[4..]) as i32),
                ),
                _ => None,
            })
            .collect()
    }

    fn number(&mut self, entry: &Entry) -> Option<f64> {
        self.numbers(entry)?
            .first()
            .copied()
            .filter(|number| number.is_finite())
    }

    fn integer(&mut self, entry: &Entry) -> Option<u32> {
        self.number(entry)
            .filter(|number| *number >= 0.0)
            .map(|number| number as u32)
    }

    fn text(&mut self, entry: &Entry) -> Option<String> {
        if !matches!(entry.field_type, 1 | 2 | 7) {
            return None;
        }

        let length = (entry.count as usize).min(MAX_TEXT_BYTES);
        text_from_bytes(&self.source.read_vec(entry.value_position, length)?)
    }
}

#[derive(Default)]
struct GpsValues {
    latitude: Option<f64>,
    longitude: Option<f64>,
    is_south: bool,
    is_west: bool,
}

impl GpsValues {
    fn location(&self) -> Option<GpsLocation> {
        let sign = |is_negative: bool| if is_negative { -1.0 } else { 1.0 };

        GpsLocation::new(
            self.latitude? * sign(self.is_south),
            self.longitude? * sign(self.is_west),
        )
    }
}

fn degrees(parts: &[f64]) -> Option<f64> {
    let part = |index: usize| parts.get(index).copied().filter(|part| part.is_finite());
    let degrees = part(0)? + part(1).unwrap_or(0.0) / 60.0 + part(2).unwrap_or(0.0) / 3600.0;
    (degrees >= 0.0).then_some(degrees)
}

/// `2024:05:01 10:00:00` to `2024-05-01T10:00:00`. Cameras write zeros or spaces without a clock.
pub fn parse_date(text: &str) -> Option<String> {
    let parts: Vec<u32> = text
        .get(..19)?
        .split(|character: char| !character.is_ascii_digit())
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    let [year, month, day, hour, minute, second] = parts[..] else {
        return None;
    };
    let is_valid = (1800..=9999).contains(&year)
        && (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && hour < 24
        && minute < 60
        && second <= 60;

    is_valid.then(|| {
        format!(
            "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{:02}",
            second.min(59)
        )
    })
}

fn first_known<T>(target: &mut Option<T>, value: Option<T>) {
    if target.is_none() {
        *target = value;
    }
}

/// `Canon` and `Canon EOS R6` become `Canon EOS R6`, `NIKON CORPORATION` and `NIKON Z 6` become `NIKON Z 6`.
pub fn camera_name(make: Option<String>, model: Option<String>) -> Option<String> {
    let Some(model) = model else {
        return make;
    };
    let brand = make
        .unwrap_or_default()
        .split_whitespace()
        .take_while(|word| {
            let word = word.trim_matches(|character: char| !character.is_alphanumeric());
            let word = word.to_lowercase();
            let word = word.split('.').next().unwrap_or_default();
            !COMPANY_WORDS.contains(&word)
        })
        .collect::<Vec<_>>()
        .join(" ");
    let first_word = brand
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_lowercase();

    if brand.is_empty() || model.to_lowercase().starts_with(&first_word) {
        return Some(model);
    }

    clean_text(&format!("{brand} {model}"))
}

/// Reads a whole TIFF structure whose offsets count from `base`.
pub fn read_tiff(
    source: &mut MediaSource,
    base: u64,
    kind: DirectoryKind,
    details: &mut MediaDetails,
) -> Option<TiffDetails> {
    let header = source.read_array::<8>(base)?;
    let order = ByteOrder::from_marker(&header[..2])?;
    let mut reader = DirectoryReader {
        source,
        order,
        base,
    };
    let mut tiff = TiffDetails::default();
    let mut pending = vec![(order.u32(&header[4..]), kind)];
    let mut visited = HashSet::new();
    let mut make = None;
    let mut model = None;
    let mut created_at = None;

    while let Some((offset, kind)) = pending.pop() {
        if visited.len() >= MAX_DIRECTORY_COUNT {
            break;
        }

        if offset == 0 || !visited.insert(offset) {
            continue;
        }

        let Some((entries, next_offset)) = reader.directory(u64::from(offset)) else {
            continue;
        };

        match kind {
            DirectoryKind::Image => {
                let is_first = visited.len() == 1;
                read_image_directory(&mut reader, &entries, is_first, &mut tiff, details);

                // The last one pushed is read first.
                pending.push((next_offset, DirectoryKind::Image));

                for entry in &entries {
                    match entry.tag {
                        0x010f => first_known(&mut make, reader.text(entry)),
                        0x0110 => first_known(&mut model, reader.text(entry)),
                        0x014a => {
                            let offsets = reader.numbers(entry).unwrap_or_default();
                            pending.extend(
                                offsets
                                    .iter()
                                    .take(MAX_SUB_DIRECTORY_COUNT)
                                    .map(|offset| (*offset as u32, DirectoryKind::Image)),
                            );
                        }
                        0x8769 => pending.extend(
                            reader
                                .integer(entry)
                                .map(|offset| (offset, DirectoryKind::Exif)),
                        ),
                        0x8825 => pending.extend(
                            reader
                                .integer(entry)
                                .map(|offset| (offset, DirectoryKind::Gps)),
                        ),
                        _ => {}
                    }
                }
            }
            DirectoryKind::Exif => {
                read_exif_directory(&mut reader, &entries, &mut tiff, &mut created_at, details);
            }
            DirectoryKind::Gps => {
                let mut gps = GpsValues::default();

                for entry in &entries {
                    match entry.tag {
                        1 => gps.is_south = reader.text(entry).is_some_and(|text| text == "S"),
                        2 => {
                            gps.latitude = reader.numbers(entry).as_deref().and_then(degrees);
                        }
                        3 => gps.is_west = reader.text(entry).is_some_and(|text| text == "W"),
                        4 => {
                            gps.longitude = reader.numbers(entry).as_deref().and_then(degrees);
                        }
                        _ => {}
                    }
                }

                first_known(&mut details.location, gps.location());
            }
        }
    }

    first_known(&mut details.camera, camera_name(make, model));
    first_known(&mut details.taken_at, created_at);
    Some(tiff)
}

fn read_image_directory(
    reader: &mut DirectoryReader,
    entries: &[Entry],
    is_first: bool,
    tiff: &mut TiffDetails,
    details: &mut MediaDetails,
) {
    let mut width = 0;
    let mut height = 0;
    let mut bits = None;
    let mut bits_count = 1;
    let mut samples_per_pixel = 1;
    let mut resolution = None;
    let mut resolution_unit = 2;
    // Panasonic RW2 has the edges of the photo on the sensor instead of a size.
    let mut sensor_edges = [None; 4];

    for entry in entries {
        match entry.tag {
            0x0100 => width = reader.integer(entry).unwrap_or(0),
            0x0101 => height = reader.integer(entry).unwrap_or(0),
            0x0004..=0x0007 => {
                sensor_edges[usize::from(entry.tag - 4)] = reader.integer(entry);
            }
            0x0102 => {
                let values = reader.numbers(entry).unwrap_or_default();
                bits_count = values.len() as u32;
                bits = Some(values.iter().sum::<f64>() as u32);
            }
            0x0115 => samples_per_pixel = reader.integer(entry).unwrap_or(1),
            0x0112 if is_first => tiff.orientation = reader.integer(entry),
            0x011a if is_first => resolution = reader.number(entry),
            0x0128 if is_first => resolution_unit = reader.integer(entry).unwrap_or(2),
            0xc620 => {
                if let Some(&[width, height]) = reader.numbers(entry).as_deref() {
                    if width >= 1.0 && height >= 1.0 {
                        tiff.crop = Some((width.round() as u32, height.round() as u32));
                    }
                }
            }
            _ => {}
        }
    }

    if let [Some(top), Some(left), Some(bottom), Some(right)] = sensor_edges {
        if is_first && width == 0 {
            width = right.saturating_sub(left);
            height = bottom.saturating_sub(top);
        }
    }

    if width > 0 && height > 0 {
        tiff.images.push(ImageDirectory {
            width,
            height,
            bits_per_pixel: bits.map(|bits| {
                if bits_count == 1 {
                    bits.saturating_mul(samples_per_pixel)
                } else {
                    bits
                }
            }),
        });
    }

    let dpi = resolution.and_then(|resolution| match resolution_unit {
        2 => Some(resolution),
        3 => Some(resolution * 2.54),
        _ => None,
    });
    first_known(&mut details.dpi, dpi);
}

fn read_exif_directory(
    reader: &mut DirectoryReader,
    entries: &[Entry],
    tiff: &mut TiffDetails,
    created_at: &mut Option<String>,
    details: &mut MediaDetails,
) {
    let mut photo_width = None;
    let mut photo_height = None;

    for entry in entries {
        match entry.tag {
            0x829a => first_known(&mut details.exposure_time, reader.number(entry)),
            0x829d => first_known(&mut details.aperture, reader.number(entry)),
            // Cameras write 65535 here when the value needs the longer field below.
            0x8827 => {
                let iso = reader.integer(entry).filter(|iso| *iso < 65535);
                first_known(&mut details.iso, iso);
            }
            0x8832 => first_known(&mut details.iso, reader.integer(entry)),
            0x9003 => {
                let taken_at = reader.text(entry).and_then(|text| parse_date(&text));
                first_known(&mut details.taken_at, taken_at);
            }
            0x9004 => *created_at = reader.text(entry).and_then(|text| parse_date(&text)),
            0x920a => first_known(&mut details.focal_length, reader.number(entry)),
            0xa002 => photo_width = reader.integer(entry),
            0xa003 => photo_height = reader.integer(entry),
            0xa405 => first_known(&mut details.focal_length_35mm, reader.integer(entry)),
            0xa434 => first_known(&mut details.lens, reader.text(entry)),
            _ => {}
        }
    }

    first_known(&mut tiff.photo_size, photo_width.zip(photo_height));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_brand_of_a_camera_once() {
        let name = |make: &str, model: &str| {
            camera_name(Some(make.to_string()), Some(model.to_string())).unwrap()
        };
        assert_eq!(name("Canon", "Canon EOS R6"), "Canon EOS R6");
        assert_eq!(name("NIKON CORPORATION", "NIKON Z 6"), "NIKON Z 6");
        assert_eq!(name("SONY", "ILCE-7M3"), "SONY ILCE-7M3");
        assert_eq!(name("OLYMPUS IMAGING CORP.", "E-M10"), "OLYMPUS E-M10");
        assert_eq!(name("Apple", "iPhone 15 Pro"), "Apple iPhone 15 Pro");
        assert_eq!(camera_name(None, None), None);
    }

    #[test]
    fn a_date_needs_a_real_day() {
        assert_eq!(
            parse_date("2024:05:01 10:20:30").as_deref(),
            Some("2024-05-01T10:20:30")
        );
        assert_eq!(
            parse_date("2024-05-01T10:20:30+0200").as_deref(),
            Some("2024-05-01T10:20:30")
        );
        assert_eq!(parse_date("0000:00:00 00:00:00"), None);
        assert_eq!(parse_date("    :  :     :  :  "), None);
        assert_eq!(parse_date("2024:13:01 10:20:30"), None);
        assert_eq!(parse_date("2024"), None);
        assert_eq!(parse_date("ééééééééééééééé"), None);
    }
}
