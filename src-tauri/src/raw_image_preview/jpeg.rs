// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::path::Path;

use image::metadata::Orientation;
use image::{DynamicImage, Limits};

use super::{
    decode_preview, order_previews_for_target, preview_dimensions, read_tiff_directory, scan_tiff,
    ByteOrder, PreviewData, SourceReader, MAX_JPEG_HEADER_SEGMENT_COUNT,
};

const EXIF_SEGMENT_HEADER: &[u8; 6] = b"Exif\0\0";
const MULTI_PICTURE_SEGMENT_HEADER: &[u8; 4] = b"MPF\0";
const MULTI_PICTURE_TAG_ENTRIES: u16 = 0xb002;
const MULTI_PICTURE_ENTRY_SIZE: u32 = 16;
const MAX_MULTI_PICTURE_COUNT: u32 = 16;

/// Smaller copies of a photo that the camera stored in the same JPEG file.
pub struct JpegPreviews {
    reader: SourceReader,
    previews: Vec<PreviewData>,
    pub orientation: Orientation,
}

impl JpegPreviews {
    pub fn open(path: &Path) -> Option<Self> {
        let mut reader = SourceReader::open(path).ok()?;
        let mut start_marker = [0; 3];
        reader.read_at(0, &mut start_marker)?;

        if start_marker != [0xff, 0xd8, 0xff] {
            return None;
        }

        let mut previews = Vec::new();
        let mut orientation = None;
        let mut position = 2;

        for _ in 0..MAX_JPEG_HEADER_SEGMENT_COUNT {
            let mut segment = [0; 4];

            if reader.read_at(position, &mut segment).is_none() || segment[0] != 0xff {
                break;
            }

            match segment[1] {
                0xff => {
                    position += 1;
                    continue;
                }
                0xe1 if orientation.is_none() => {
                    if let Some(scan) = scan_exif_segment(&mut reader, position + 4) {
                        previews.extend(scan.previews);
                        orientation = scan.orientation;
                    }
                }
                0xe2 => previews.extend(scan_multi_picture_segment(&mut reader, position + 4)),
                0xc0..=0xc3 | 0xd9 | 0xda => break,
                _ => {}
            }

            position += 2 + u64::from(u16::from_be_bytes([segment[2], segment[3]]));
        }

        Some(Self {
            reader,
            previews,
            orientation: orientation
                .and_then(Orientation::from_exif)
                .unwrap_or(Orientation::NoTransforms),
        })
    }

    /// The smallest preview that covers `min_dimension` and shows the whole photo.
    pub fn decode(
        &mut self,
        photo_dimensions: (u32, u32),
        min_dimension: u32,
        limits: &Limits,
    ) -> Option<DynamicImage> {
        let reader = &mut self.reader;
        let usable_previews = self
            .previews
            .iter()
            .filter_map(|preview| {
                let (width, height) = preview_dimensions(reader, *preview)?;
                let is_usable = width.max(height) >= min_dimension
                    && has_same_aspect_ratio((width, height), photo_dimensions);
                is_usable.then_some((*preview, width, height))
            })
            .collect();

        order_previews_for_target(usable_previews, min_dimension)
            .into_iter()
            .find_map(|preview| decode_preview(reader, preview, limits))
            .map(|(image, _)| image)
    }
}

/// Cameras add black bars to a preview that has other proportions than the photo.
fn has_same_aspect_ratio(preview: (u32, u32), photo: (u32, u32)) -> bool {
    let (preview_width, preview_height) = (f64::from(preview.0), f64::from(preview.1));
    let expected_height = preview_width * f64::from(photo.1) / f64::from(photo.0);

    (preview_height - expected_height).abs() <= 1.0 + expected_height * 0.01
}

fn scan_exif_segment(reader: &mut SourceReader, position: u64) -> Option<super::PreviewScan> {
    let mut header = [0; 14];
    reader.read_at(position, &mut header)?;

    if !header.starts_with(EXIF_SEGMENT_HEADER) {
        return None;
    }

    let order = ByteOrder::from_marker(&header[6..8])?;
    let base = position + EXIF_SEGMENT_HEADER.len() as u64;
    Some(scan_tiff(reader, order, base, order.u32(&header[10..14])))
}

fn scan_multi_picture_segment(reader: &mut SourceReader, position: u64) -> Vec<PreviewData> {
    read_multi_picture_entries(reader, position).unwrap_or_default()
}

fn read_multi_picture_entries(
    reader: &mut SourceReader,
    position: u64,
) -> Option<Vec<PreviewData>> {
    let mut header = [0; 12];
    reader.read_at(position, &mut header)?;

    if !header.starts_with(MULTI_PICTURE_SEGMENT_HEADER) {
        return None;
    }

    let order = ByteOrder::from_marker(&header[4..6])?;
    let base = position + MULTI_PICTURE_SEGMENT_HEADER.len() as u64;
    let directory =
        read_tiff_directory(reader, order, base + u64::from(order.u32(&header[8..12])))?;
    let entries = directory
        .entries
        .iter()
        .find(|entry| entry.tag == MULTI_PICTURE_TAG_ENTRIES)?;
    let picture_count = (entries.count / MULTI_PICTURE_ENTRY_SIZE).min(MAX_MULTI_PICTURE_COUNT);
    let pictures = reader.read_vec(
        base + u64::from(entries.pointer(order)),
        u64::from(picture_count * MULTI_PICTURE_ENTRY_SIZE),
    )?;

    Some(
        pictures
            .chunks_exact(MULTI_PICTURE_ENTRY_SIZE as usize)
            // The first picture is the photo itself.
            .skip(1)
            .filter(|picture| is_large_thumbnail(order.u32(picture)))
            .map(|picture| PreviewData::Jpeg {
                offset: base + u64::from(order.u32(&picture[8..])),
                length: u64::from(order.u32(&picture[4..])),
            })
            .collect(),
    )
}

/// Phones store HDR gain maps and depth maps the same way, with another picture type.
fn is_large_thumbnail(picture_attributes: u32) -> bool {
    picture_attributes & 0x00ff_0000 == 0x0001_0000
}

#[cfg(test)]
mod tests {
    use super::super::test_files::{
        append, append_directory, jpeg_bytes, long_entry, set_first_directory, short_entry,
        tiff_header, write_source, TestEntry,
    };
    use super::*;

    const PHOTO: (u32, u32) = (1200, 800);

    fn with_segment(jpeg: &[u8], marker: u8, content: &[u8]) -> Vec<u8> {
        let mut bytes = jpeg[..2].to_vec();
        bytes.extend_from_slice(&[0xff, marker]);
        bytes.extend_from_slice(&((content.len() + 2) as u16).to_be_bytes());
        bytes.extend_from_slice(content);
        bytes.extend_from_slice(&jpeg[2..]);
        bytes
    }

    fn photo_with_exif_preview(width: u32, height: u32) -> Vec<u8> {
        let mut tiff = tiff_header(b"II*\0");
        let preview = jpeg_bytes(width, height);
        let preview_offset = append(&mut tiff, &preview);
        let preview_directory = append_directory(
            &mut tiff,
            &[
                long_entry(513, preview_offset),
                long_entry(514, preview.len() as u32),
            ],
            0,
        );
        let first_directory =
            append_directory(&mut tiff, &[short_entry(274, 6)], preview_directory);
        set_first_directory(&mut tiff, first_directory);

        with_segment(
            &jpeg_bytes(PHOTO.0, PHOTO.1),
            0xe1,
            &[b"Exif\0\0".as_slice(), &tiff].concat(),
        )
    }

    fn photo_with_second_picture(attributes: u32, width: u32, height: u32) -> Vec<u8> {
        const PICTURES_OFFSET: u32 = 26;
        let photo = jpeg_bytes(PHOTO.0, PHOTO.1);
        let second_picture = jpeg_bytes(width, height);
        let content_length = 4 + PICTURES_OFFSET + 32;
        let photo_length = photo.len() as u32 + 4 + content_length;
        // Offsets are counted from the byte order mark, which follows the marker and "MPF\0".
        let second_picture_offset = photo_length - 10;

        let mut tiff = tiff_header(b"II*\0");
        let directory = append_directory(
            &mut tiff,
            &[TestEntry {
                tag: MULTI_PICTURE_TAG_ENTRIES,
                field_type: 7,
                count: 32,
                value: PICTURES_OFFSET,
            }],
            0,
        );
        set_first_directory(&mut tiff, directory);
        assert_eq!(tiff.len() as u32, PICTURES_OFFSET);

        for value in [0x0003_0000, photo_length, 0, 0] {
            append(&mut tiff, &u32::to_le_bytes(value));
        }
        for value in [
            attributes,
            second_picture.len() as u32,
            second_picture_offset,
            0,
        ] {
            append(&mut tiff, &value.to_le_bytes());
        }

        let mut bytes = with_segment(&photo, 0xe2, &[b"MPF\0".as_slice(), &tiff].concat());
        assert_eq!(bytes.len() as u32, photo_length);
        bytes.extend_from_slice(&second_picture);
        bytes
    }

    fn preview_dimensions_for(photo: &[u8], min_dimension: u32) -> Option<(u32, u32)> {
        let temp_dir = tempfile::tempdir().unwrap();
        let path = write_source(temp_dir.path(), "photo.jpg", photo);
        let preview =
            JpegPreviews::open(&path)
                .unwrap()
                .decode(PHOTO, min_dimension, &Limits::default())?;

        Some((preview.width(), preview.height()))
    }

    #[test]
    fn exif_preview_is_used_when_it_covers_the_thumbnail_and_the_whole_photo() {
        assert_eq!(
            preview_dimensions_for(&photo_with_exif_preview(240, 160), 180),
            Some((240, 160))
        );
        assert_eq!(
            preview_dimensions_for(&photo_with_exif_preview(240, 160), 384),
            None
        );
        assert_eq!(
            preview_dimensions_for(&photo_with_exif_preview(240, 180), 180),
            None,
            "a preview with black bars was used"
        );
    }

    #[test]
    fn large_thumbnail_is_used_but_a_gain_map_is_not() {
        assert_eq!(
            preview_dimensions_for(&photo_with_second_picture(0x0001_0002, 600, 400), 384),
            Some((600, 400))
        );
        assert_eq!(
            preview_dimensions_for(&photo_with_second_picture(0x0005_0000, 600, 400), 384),
            None
        );
    }
}
