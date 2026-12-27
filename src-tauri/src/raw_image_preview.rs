// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

mod jpeg;

use std::collections::HashSet;
use std::fs::File;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::Path;

use image::codecs::jpeg::JpegDecoder;
use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, Limits, RgbImage};

pub use jpeg::JpegPreviews;

const RAW_IMAGE_EXTENSIONS: &[&str] = &[
    "3fr", "arw", "cr2", "cr3", "dng", "erf", "kdc", "mef", "mos", "nef", "nrw", "orf", "raf",
    "rw2", "rwl", "sr2", "srf", "srw",
];

const MAX_TIFF_DIRECTORY_COUNT: usize = 32;
const MAX_TIFF_DIRECTORY_ENTRY_COUNT: usize = 1024;
const MAX_SUB_DIRECTORY_COUNT: u32 = 16;
const MAX_JPEG_HEADER_SEGMENT_COUNT: usize = 64;
const MAX_BMFF_BOX_COUNT: usize = 512;
const MAX_PREVIEW_BYTES: u64 = 64 * 1024 * 1024;
const JPEG_START_SEARCH_BYTES: usize = 64;

const TIFF_TAG_IMAGE_WIDTH: u16 = 256;
const TIFF_TAG_IMAGE_HEIGHT: u16 = 257;
const TIFF_TAG_BITS_PER_SAMPLE: u16 = 258;
const TIFF_TAG_COMPRESSION: u16 = 259;
const TIFF_TAG_PHOTOMETRIC: u16 = 262;
const TIFF_TAG_STRIP_OFFSETS: u16 = 273;
const TIFF_TAG_ORIENTATION: u16 = 274;
const TIFF_TAG_SAMPLES_PER_PIXEL: u16 = 277;
const TIFF_TAG_STRIP_BYTE_COUNTS: u16 = 279;
const TIFF_TAG_PLANAR_CONFIGURATION: u16 = 284;
const TIFF_TAG_SUB_IFDS: u16 = 330;
const TIFF_TAG_JPEG_OFFSET: u16 = 513;
const TIFF_TAG_JPEG_LENGTH: u16 = 514;
const TIFF_TAG_EXIF_IFD: u16 = 34665;
const TIFF_TAG_MAKER_NOTE: u16 = 37500;
const PANASONIC_TAG_JPEG_FROM_RAW: u16 = 46;

const OLYMPUS_TAG_CAMERA_SETTINGS: u16 = 0x2020;
const OLYMPUS_TAG_PREVIEW_IMAGE: u16 = 0x0280;
const OLYMPUS_TAG_PREVIEW_IMAGE_START: u16 = 0x0101;
const OLYMPUS_TAG_PREVIEW_IMAGE_LENGTH: u16 = 0x0102;

const TIFF_TYPE_SHORT: u16 = 3;
const TIFF_TYPE_LONG: u16 = 4;
const TIFF_TYPE_UNDEFINED: u16 = 7;
const TIFF_TYPE_IFD: u16 = 13;

const TIFF_COMPRESSION_NONE: u32 = 1;
const TIFF_COMPRESSION_OLD_JPEG: u32 = 6;
const TIFF_COMPRESSION_JPEG: u32 = 7;
const TIFF_PHOTOMETRIC_RGB: u32 = 2;
const TIFF_PHOTOMETRIC_CFA: u32 = 32803;
const TIFF_PHOTOMETRIC_LINEAR_RAW: u32 = 34892;

const FUJIFILM_RAF_MAGIC: &[u8; 16] = b"FUJIFILMCCD-RAW ";
const FUJIFILM_RAF_JPEG_POINTER_OFFSET: u64 = 84;
const CANON_CR3_METADATA_UUID: [u8; 16] = [
    0x85, 0xc0, 0xb6, 0x87, 0x82, 0x0f, 0x11, 0xe0, 0x81, 0x11, 0xf4, 0xce, 0x46, 0x2b, 0x6a, 0x48,
];
const CANON_CR3_PREVIEW_UUID: [u8; 16] = [
    0xea, 0xf4, 0x2b, 0x5e, 0x1c, 0x98, 0x4b, 0x88, 0xb9, 0xfb, 0xb7, 0xdc, 0x40, 0x6e, 0x4d, 0x16,
];

pub struct RawImagePreview {
    pub image: DynamicImage,
    pub orientation: Orientation,
}

pub fn is_raw_image_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            RAW_IMAGE_EXTENSIONS
                .iter()
                .any(|raw_extension| extension.eq_ignore_ascii_case(raw_extension))
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreviewData {
    Jpeg {
        offset: u64,
        length: u64,
    },
    Rgb {
        offset: u64,
        width: u32,
        height: u32,
    },
}

#[derive(Default)]
struct PreviewScan {
    previews: Vec<PreviewData>,
    orientation: Option<u8>,
}

struct SourceReader {
    file: File,
    length: u64,
}

impl SourceReader {
    fn open(path: &Path) -> Result<Self, String> {
        let file =
            File::open(path).map_err(|error| format!("Failed to open RAW image: {error}"))?;
        let length = file
            .metadata()
            .map_err(|error| format!("Failed to read RAW image metadata: {error}"))?
            .len();

        Ok(Self { file, length })
    }

    fn contains(&self, offset: u64, length: u64) -> bool {
        offset
            .checked_add(length)
            .is_some_and(|end| end <= self.length)
    }

    fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> Option<()> {
        if !self.contains(offset, buffer.len() as u64) {
            return None;
        }

        self.file.seek(SeekFrom::Start(offset)).ok()?;
        self.file.read_exact(buffer).ok()
    }

    fn read_vec(&mut self, offset: u64, length: u64) -> Option<Vec<u8>> {
        let mut buffer = vec![0; usize::try_from(length).ok()?];
        self.read_at(offset, &mut buffer)?;
        Some(buffer)
    }
}

#[derive(Clone, Copy)]
pub(crate) enum ByteOrder {
    Little,
    Big,
}

impl ByteOrder {
    pub(crate) fn from_marker(marker: &[u8]) -> Option<Self> {
        match marker {
            b"II" => Some(Self::Little),
            b"MM" => Some(Self::Big),
            _ => None,
        }
    }

    pub(crate) fn u16(self, bytes: &[u8]) -> u16 {
        let bytes = [bytes[0], bytes[1]];

        match self {
            Self::Little => u16::from_le_bytes(bytes),
            Self::Big => u16::from_be_bytes(bytes),
        }
    }

    pub(crate) fn u32(self, bytes: &[u8]) -> u32 {
        let bytes = [bytes[0], bytes[1], bytes[2], bytes[3]];

        match self {
            Self::Little => u32::from_le_bytes(bytes),
            Self::Big => u32::from_be_bytes(bytes),
        }
    }
}

struct TiffEntry {
    tag: u16,
    field_type: u16,
    count: u32,
    value: [u8; 4],
}

impl TiffEntry {
    fn single_value(&self, order: ByteOrder) -> Option<u32> {
        if self.count != 1 {
            return None;
        }

        match self.field_type {
            TIFF_TYPE_SHORT => Some(u32::from(order.u16(&self.value))),
            TIFF_TYPE_LONG | TIFF_TYPE_IFD => Some(order.u32(&self.value)),
            _ => None,
        }
    }

    fn pointer(&self, order: ByteOrder) -> u32 {
        order.u32(&self.value)
    }
}

struct TiffDirectory {
    entries: Vec<TiffEntry>,
    next_offset: u32,
}

fn read_tiff_directory(
    reader: &mut SourceReader,
    order: ByteOrder,
    position: u64,
) -> Option<TiffDirectory> {
    let mut count_bytes = [0; 2];
    reader.read_at(position, &mut count_bytes)?;
    let entry_count = usize::from(order.u16(&count_bytes));

    if entry_count == 0 || entry_count > MAX_TIFF_DIRECTORY_ENTRY_COUNT {
        return None;
    }

    let mut entry_bytes = vec![0; entry_count * 12 + 4];
    reader.read_at(position + 2, &mut entry_bytes)?;

    let entries = entry_bytes[..entry_count * 12]
        .chunks_exact(12)
        .map(|entry| TiffEntry {
            tag: order.u16(entry),
            field_type: order.u16(&entry[2..]),
            count: order.u32(&entry[4..]),
            value: [entry[8], entry[9], entry[10], entry[11]],
        })
        .collect();

    Some(TiffDirectory {
        entries,
        next_offset: order.u32(&entry_bytes[entry_count * 12..]),
    })
}

fn has_eight_bit_samples(
    reader: &mut SourceReader,
    order: ByteOrder,
    base: u64,
    entry: &TiffEntry,
) -> bool {
    if entry.field_type != TIFF_TYPE_SHORT {
        return false;
    }

    if entry.count == 1 {
        return order.u16(&entry.value) == 8;
    }

    if entry.count != 3 {
        return false;
    }

    let mut sample_bytes = [0; 6];

    if reader
        .read_at(base + u64::from(entry.pointer(order)), &mut sample_bytes)
        .is_none()
    {
        return false;
    }

    sample_bytes
        .chunks_exact(2)
        .all(|sample| order.u16(sample) == 8)
}

fn sub_directory_offsets(
    reader: &mut SourceReader,
    order: ByteOrder,
    base: u64,
    entry: &TiffEntry,
) -> Vec<u32> {
    if !matches!(entry.field_type, TIFF_TYPE_LONG | TIFF_TYPE_IFD) {
        return Vec::new();
    }

    if entry.count == 1 {
        return vec![entry.pointer(order)];
    }

    if entry.count == 0 || entry.count > MAX_SUB_DIRECTORY_COUNT {
        return Vec::new();
    }

    let mut offset_bytes = vec![0; entry.count as usize * 4];

    if reader
        .read_at(base + u64::from(entry.pointer(order)), &mut offset_bytes)
        .is_none()
    {
        return Vec::new();
    }

    offset_bytes
        .chunks_exact(4)
        .map(|offset| order.u32(offset))
        .collect()
}

fn scan_tiff(
    reader: &mut SourceReader,
    order: ByteOrder,
    base: u64,
    first_directory_offset: u32,
) -> PreviewScan {
    let mut scan = PreviewScan::default();
    let mut pending_offsets = vec![first_directory_offset];
    let mut visited_offsets = HashSet::new();
    let mut maker_note = None;

    while let Some(directory_offset) = pending_offsets.pop() {
        if visited_offsets.len() >= MAX_TIFF_DIRECTORY_COUNT {
            break;
        }

        if directory_offset == 0 || !visited_offsets.insert(directory_offset) {
            continue;
        }

        let is_first_directory = directory_offset == first_directory_offset;
        let Some(directory) =
            read_tiff_directory(reader, order, base + u64::from(directory_offset))
        else {
            continue;
        };

        let mut width = 0;
        let mut height = 0;
        let mut compression = 0;
        let mut photometric = 0;
        let mut samples_per_pixel = 1;
        let mut planar_configuration = 1;
        let mut eight_bit_samples = false;
        let mut strip_offset = None;
        let mut strip_length = None;
        let mut jpeg_offset = None;
        let mut jpeg_length = None;

        for entry in &directory.entries {
            match entry.tag {
                TIFF_TAG_SUB_IFDS => {
                    pending_offsets.extend(sub_directory_offsets(reader, order, base, entry));
                }
                TIFF_TAG_EXIF_IFD => {
                    if let Some(exif_offset) = entry.single_value(order) {
                        pending_offsets.push(exif_offset);
                    }
                }
                TIFF_TAG_MAKER_NOTE => {
                    if entry.count > 4 {
                        maker_note = Some((
                            base + u64::from(entry.pointer(order)),
                            u64::from(entry.count),
                        ));
                    }
                }
                PANASONIC_TAG_JPEG_FROM_RAW
                    if is_first_directory && entry.field_type == TIFF_TYPE_UNDEFINED =>
                {
                    scan.previews.push(PreviewData::Jpeg {
                        offset: base + u64::from(entry.pointer(order)),
                        length: u64::from(entry.count),
                    });
                }
                TIFF_TAG_ORIENTATION if is_first_directory => {
                    scan.orientation = entry
                        .single_value(order)
                        .and_then(|value| u8::try_from(value).ok())
                        .filter(|value| (1..=8).contains(value));
                }
                TIFF_TAG_BITS_PER_SAMPLE => {
                    eight_bit_samples = has_eight_bit_samples(reader, order, base, entry);
                }
                _ => {
                    let Some(value) = entry.single_value(order) else {
                        continue;
                    };

                    match entry.tag {
                        TIFF_TAG_IMAGE_WIDTH => width = value,
                        TIFF_TAG_IMAGE_HEIGHT => height = value,
                        TIFF_TAG_COMPRESSION => compression = value,
                        TIFF_TAG_PHOTOMETRIC => photometric = value,
                        TIFF_TAG_SAMPLES_PER_PIXEL => samples_per_pixel = value,
                        TIFF_TAG_PLANAR_CONFIGURATION => planar_configuration = value,
                        TIFF_TAG_STRIP_OFFSETS => strip_offset = Some(value),
                        TIFF_TAG_STRIP_BYTE_COUNTS => strip_length = Some(value),
                        TIFF_TAG_JPEG_OFFSET => jpeg_offset = Some(value),
                        TIFF_TAG_JPEG_LENGTH => jpeg_length = Some(value),
                        _ => {}
                    }
                }
            }
        }

        if let (Some(offset), Some(length)) = (jpeg_offset, jpeg_length) {
            scan.previews.push(PreviewData::Jpeg {
                offset: base + u64::from(offset),
                length: u64::from(length),
            });
        }

        if let (Some(offset), Some(length)) = (strip_offset, strip_length) {
            let is_raw_sensor_data = matches!(
                photometric,
                TIFF_PHOTOMETRIC_CFA | TIFF_PHOTOMETRIC_LINEAR_RAW
            );

            if matches!(
                compression,
                TIFF_COMPRESSION_OLD_JPEG | TIFF_COMPRESSION_JPEG
            ) && !is_raw_sensor_data
            {
                scan.previews.push(PreviewData::Jpeg {
                    offset: base + u64::from(offset),
                    length: u64::from(length),
                });
            }

            let is_plain_rgb = compression == TIFF_COMPRESSION_NONE
                && photometric == TIFF_PHOTOMETRIC_RGB
                && samples_per_pixel == 3
                && planar_configuration == 1
                && eight_bit_samples;

            if is_plain_rgb
                && u64::from(length) >= u64::from(width) * u64::from(height) * 3
                && width > 0
                && height > 0
            {
                scan.previews.push(PreviewData::Rgb {
                    offset: base + u64::from(offset),
                    width,
                    height,
                });
            }
        }

        pending_offsets.push(directory.next_offset);
    }

    if let Some((maker_note_offset, maker_note_length)) = maker_note {
        scan.previews.extend(scan_olympus_maker_note(
            reader,
            order,
            maker_note_offset,
            maker_note_length,
        ));
    }

    scan
}

fn scan_olympus_maker_note(
    reader: &mut SourceReader,
    file_order: ByteOrder,
    maker_note_offset: u64,
    maker_note_length: u64,
) -> Vec<PreviewData> {
    let mut header = [0; 16];

    if maker_note_length < header.len() as u64
        || reader.read_at(maker_note_offset, &mut header).is_none()
    {
        return Vec::new();
    }

    let layout = if header.starts_with(b"OLYMPUS\0") {
        ByteOrder::from_marker(&header[8..10]).map(|order| (order, maker_note_offset, 12))
    } else if header.starts_with(b"OM SYSTEM\0\0\0") {
        ByteOrder::from_marker(&header[12..14]).map(|order| (order, maker_note_offset, 16))
    } else if header.starts_with(b"OLYMP\0") {
        Some((file_order, 0, maker_note_offset + 8))
    } else {
        None
    };

    let Some((order, base, directory_offset)) = layout else {
        return Vec::new();
    };

    let Some(directory) = read_tiff_directory(reader, order, base + directory_offset) else {
        return Vec::new();
    };

    let mut previews = Vec::new();

    for entry in &directory.entries {
        match entry.tag {
            OLYMPUS_TAG_PREVIEW_IMAGE if entry.field_type == TIFF_TYPE_UNDEFINED => {
                previews.push(PreviewData::Jpeg {
                    offset: base + u64::from(entry.pointer(order)),
                    length: u64::from(entry.count),
                });
            }
            OLYMPUS_TAG_CAMERA_SETTINGS => {
                let settings_position = base + u64::from(entry.pointer(order));
                let Some(settings) = read_tiff_directory(reader, order, settings_position) else {
                    continue;
                };

                let find_value = |tag: u16| {
                    settings
                        .entries
                        .iter()
                        .find(|settings_entry| settings_entry.tag == tag)
                        .and_then(|settings_entry| settings_entry.single_value(order))
                };

                if let (Some(start), Some(length)) = (
                    find_value(OLYMPUS_TAG_PREVIEW_IMAGE_START),
                    find_value(OLYMPUS_TAG_PREVIEW_IMAGE_LENGTH),
                ) {
                    previews.push(PreviewData::Jpeg {
                        offset: base + u64::from(start),
                        length: u64::from(length),
                    });
                }
            }
            _ => {}
        }
    }

    previews
}

fn scan_tiff_file(reader: &mut SourceReader, header: &[u8; 16]) -> Option<PreviewScan> {
    let order = ByteOrder::from_marker(&header[..2])?;
    let magic = order.u16(&header[2..4]);
    let is_tiff_like =
        matches!(&header[2..4], b"RO" | b"RS" | b"OR") || matches!(magic, 0x2a | 0x55);

    if !is_tiff_like {
        return None;
    }

    Some(scan_tiff(reader, order, 0, order.u32(&header[4..8])))
}

fn scan_raf_file(reader: &mut SourceReader) -> Option<PreviewScan> {
    let mut pointer = [0; 8];
    reader.read_at(FUJIFILM_RAF_JPEG_POINTER_OFFSET, &mut pointer)?;

    Some(PreviewScan {
        previews: vec![PreviewData::Jpeg {
            offset: u64::from(u32::from_be_bytes([
                pointer[0], pointer[1], pointer[2], pointer[3],
            ])),
            length: u64::from(u32::from_be_bytes([
                pointer[4], pointer[5], pointer[6], pointer[7],
            ])),
        }],
        orientation: None,
    })
}

struct BmffBox {
    box_type: [u8; 4],
    content_start: u64,
    end: u64,
}

fn read_bmff_boxes(reader: &mut SourceReader, start: u64, end: u64) -> Vec<BmffBox> {
    let mut boxes = Vec::new();
    let mut position = start;

    while position + 8 <= end && boxes.len() < MAX_BMFF_BOX_COUNT {
        let mut header = [0; 8];

        if reader.read_at(position, &mut header).is_none() {
            break;
        }

        let declared_size = u64::from(u32::from_be_bytes([
            header[0], header[1], header[2], header[3],
        ]));
        let box_type = [header[4], header[5], header[6], header[7]];
        let (box_size, header_size) = match declared_size {
            0 => (end - position, 8),
            1 => {
                let mut large_size = [0; 8];

                if reader.read_at(position + 8, &mut large_size).is_none() {
                    break;
                }

                (u64::from_be_bytes(large_size), 16)
            }
            size => (size, 8),
        };

        let Some(box_end) = position.checked_add(box_size) else {
            break;
        };

        if box_size < header_size || box_end > end {
            break;
        }

        boxes.push(BmffBox {
            box_type,
            content_start: position + header_size,
            end: box_end,
        });
        position = box_end;
    }

    boxes
}

fn read_bmff_uuid(reader: &mut SourceReader, bmff_box: &BmffBox) -> Option<[u8; 16]> {
    let mut uuid = [0; 16];
    reader.read_at(bmff_box.content_start, &mut uuid)?;
    Some(uuid)
}

fn find_jpeg_start(reader: &mut SourceReader, start: u64, end: u64) -> Option<u64> {
    let search_length = (end.saturating_sub(start)).min(JPEG_START_SEARCH_BYTES as u64);
    let window = reader.read_vec(start, search_length)?;

    window
        .windows(3)
        .position(|bytes| bytes == [0xff, 0xd8, 0xff])
        .map(|index| start + index as u64)
}

fn jpeg_preview_in_range(reader: &mut SourceReader, start: u64, end: u64) -> Option<PreviewData> {
    let offset = find_jpeg_start(reader, start, end)?;

    Some(PreviewData::Jpeg {
        offset,
        length: end - offset,
    })
}

fn scan_cr3_file(reader: &mut SourceReader) -> PreviewScan {
    let mut scan = PreviewScan::default();
    let file_length = reader.length;

    for top_level_box in read_bmff_boxes(reader, 0, file_length) {
        match &top_level_box.box_type {
            b"moov" => {
                for movie_box in
                    read_bmff_boxes(reader, top_level_box.content_start, top_level_box.end)
                {
                    if &movie_box.box_type != b"uuid"
                        || read_bmff_uuid(reader, &movie_box) != Some(CANON_CR3_METADATA_UUID)
                    {
                        continue;
                    }

                    for canon_box in
                        read_bmff_boxes(reader, movie_box.content_start + 16, movie_box.end)
                    {
                        match &canon_box.box_type {
                            b"THMB" => {
                                if let Some(preview) = jpeg_preview_in_range(
                                    reader,
                                    canon_box.content_start,
                                    canon_box.end,
                                ) {
                                    scan.previews.push(preview);
                                }
                            }
                            b"CMT1" => {
                                scan.orientation = cr3_orientation(reader, &canon_box);
                            }
                            _ => {}
                        }
                    }
                }
            }
            b"uuid" => {
                if read_bmff_uuid(reader, &top_level_box) != Some(CANON_CR3_PREVIEW_UUID) {
                    continue;
                }

                let preview_box =
                    read_bmff_boxes(reader, top_level_box.content_start + 24, top_level_box.end)
                        .into_iter()
                        .find(|preview_box| &preview_box.box_type == b"PRVW");

                if let Some(preview_box) = preview_box {
                    if let Some(preview) =
                        jpeg_preview_in_range(reader, preview_box.content_start, preview_box.end)
                    {
                        scan.previews.push(preview);
                    }
                }
            }
            _ => {}
        }
    }

    scan
}

fn cr3_orientation(reader: &mut SourceReader, metadata_box: &BmffBox) -> Option<u8> {
    let mut header = [0; 8];
    reader.read_at(metadata_box.content_start, &mut header)?;
    let order = ByteOrder::from_marker(&header[..2])?;

    if order.u16(&header[2..4]) != 0x2a {
        return None;
    }

    let directory = read_tiff_directory(
        reader,
        order,
        metadata_box.content_start + u64::from(order.u32(&header[4..8])),
    )?;

    directory
        .entries
        .iter()
        .find(|entry| entry.tag == TIFF_TAG_ORIENTATION)
        .and_then(|entry| entry.single_value(order))
        .and_then(|value| u8::try_from(value).ok())
        .filter(|value| (1..=8).contains(value))
}

fn scan_raw_file(reader: &mut SourceReader) -> Result<PreviewScan, String> {
    let mut header = [0; 16];
    reader
        .read_at(0, &mut header)
        .ok_or_else(|| "RAW image is too small".to_string())?;

    if &header == FUJIFILM_RAF_MAGIC {
        return scan_raf_file(reader).ok_or_else(|| "RAF preview pointer is invalid".to_string());
    }

    if &header[4..8] == b"ftyp" && &header[8..12] == b"crx " {
        return Ok(scan_cr3_file(reader));
    }

    scan_tiff_file(reader, &header).ok_or_else(|| "RAW image format is not supported".to_string())
}

fn jpeg_frame_dimensions(
    reader: &mut SourceReader,
    offset: u64,
    length: u64,
) -> Option<(u32, u32)> {
    let end = offset.checked_add(length)?;
    let mut start_marker = [0; 2];
    reader.read_at(offset, &mut start_marker)?;

    if start_marker != [0xff, 0xd8] {
        return None;
    }

    let mut position = offset + 2;

    for _ in 0..MAX_JPEG_HEADER_SEGMENT_COUNT {
        let mut segment_header = [0; 4];

        if position + 4 > end {
            return None;
        }

        reader.read_at(position, &mut segment_header)?;

        if segment_header[0] != 0xff {
            return None;
        }

        let marker = segment_header[1];

        match marker {
            0xff => {
                position += 1;
                continue;
            }
            0x01 | 0xd0..=0xd7 => {
                position += 2;
                continue;
            }
            0xd9 | 0xda => return None,
            _ => {}
        }

        let segment_length = u64::from(u16::from_be_bytes([segment_header[2], segment_header[3]]));

        match marker {
            0xc0..=0xc2 => {
                let mut frame = [0; 5];
                reader.read_at(position + 4, &mut frame)?;
                let height = u32::from(u16::from_be_bytes([frame[1], frame[2]]));
                let width = u32::from(u16::from_be_bytes([frame[3], frame[4]]));

                return (width > 0 && height > 0).then_some((width, height));
            }
            0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => return None,
            _ => {}
        }

        position += 2 + segment_length;
    }

    None
}

fn preview_dimensions(reader: &mut SourceReader, preview: PreviewData) -> Option<(u32, u32)> {
    match preview {
        PreviewData::Jpeg { offset, length } => {
            if length < 4 || length > MAX_PREVIEW_BYTES || !reader.contains(offset, length) {
                return None;
            }

            jpeg_frame_dimensions(reader, offset, length)
        }
        PreviewData::Rgb {
            offset,
            width,
            height,
        } => {
            let length = u64::from(width) * u64::from(height) * 3;

            (length <= MAX_PREVIEW_BYTES && reader.contains(offset, length))
                .then_some((width, height))
        }
    }
}

fn order_previews_for_target(
    mut sized_previews: Vec<(PreviewData, u32, u32)>,
    target_dimension: u32,
) -> Vec<PreviewData> {
    sized_previews.sort_by_key(|(_, width, height)| u64::from(*width) * u64::from(*height));
    sized_previews.dedup_by_key(|(preview, _, _)| *preview);

    let (large_enough, too_small): (Vec<_>, Vec<_>) = sized_previews
        .into_iter()
        .partition(|(_, width, height)| (*width).max(*height) >= target_dimension);

    large_enough
        .into_iter()
        .chain(too_small.into_iter().rev())
        .map(|(preview, _, _)| preview)
        .collect()
}

fn decode_preview(
    reader: &mut SourceReader,
    preview: PreviewData,
    limits: &Limits,
) -> Option<(DynamicImage, Option<Orientation>)> {
    match preview {
        PreviewData::Jpeg { offset, length } => {
            let bytes = reader.read_vec(offset, length)?;
            let mut decoder = JpegDecoder::new(Cursor::new(bytes)).ok()?;
            decoder.set_limits(limits.clone()).ok()?;
            let embedded_orientation = decoder.orientation().ok();
            let image = DynamicImage::from_decoder(decoder).ok()?;

            Some((image, embedded_orientation))
        }
        PreviewData::Rgb {
            offset,
            width,
            height,
        } => {
            let pixels = reader.read_vec(offset, u64::from(width) * u64::from(height) * 3)?;
            let image = RgbImage::from_raw(width, height, pixels)?;

            Some((DynamicImage::ImageRgb8(image), None))
        }
    }
}

pub fn decode_raw_image_preview(
    path: &Path,
    target_dimension: u32,
    limits: &Limits,
    max_pixels: u64,
) -> Result<RawImagePreview, String> {
    let mut reader = SourceReader::open(path)?;
    let scan = scan_raw_file(&mut reader)?;

    let sized_previews = scan
        .previews
        .iter()
        .filter_map(|preview| {
            let (width, height) = preview_dimensions(&mut reader, *preview)?;
            (u64::from(width) * u64::from(height) <= max_pixels)
                .then_some((*preview, width, height))
        })
        .collect();

    for preview in order_previews_for_target(sized_previews, target_dimension) {
        if let Some((image, embedded_orientation)) = decode_preview(&mut reader, preview, limits) {
            let orientation = scan
                .orientation
                .and_then(Orientation::from_exif)
                .or(embedded_orientation)
                .unwrap_or(Orientation::NoTransforms);

            return Ok(RawImagePreview { image, orientation });
        }
    }

    Err("RAW image has no usable embedded preview".to_string())
}

#[cfg(test)]
pub(crate) mod test_files {
    use image::{ImageFormat, Rgb, RgbImage};
    use std::io::Cursor;
    use std::path::{Path, PathBuf};

    pub(crate) const PREVIEW_COLOR: Rgb<u8> = Rgb([200, 120, 40]);

    pub(crate) struct TestEntry {
        pub(crate) tag: u16,
        pub(crate) field_type: u16,
        pub(crate) count: u32,
        pub(crate) value: u32,
    }

    pub(crate) fn short_entry(tag: u16, value: u16) -> TestEntry {
        TestEntry {
            tag,
            field_type: 3,
            count: 1,
            value: u32::from(value),
        }
    }

    pub(crate) fn long_entry(tag: u16, value: u32) -> TestEntry {
        TestEntry {
            tag,
            field_type: 4,
            count: 1,
            value,
        }
    }

    pub(crate) fn jpeg_bytes(width: u32, height: u32) -> Vec<u8> {
        let image = RgbImage::from_pixel(width, height, PREVIEW_COLOR);
        let mut bytes = Vec::new();
        image
            .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Jpeg)
            .unwrap();
        bytes
    }

    pub(crate) fn with_exif_orientation(jpeg: &[u8], orientation: u16) -> Vec<u8> {
        let mut exif = b"Exif\0\0II*\0".to_vec();
        exif.extend_from_slice(&8u32.to_le_bytes());
        append_directory(&mut exif, &[short_entry(274, orientation)], 0);

        let mut bytes = jpeg[..2].to_vec();
        bytes.extend_from_slice(&[0xff, 0xe1]);
        bytes.extend_from_slice(&((exif.len() + 2) as u16).to_be_bytes());
        bytes.extend_from_slice(&exif);
        bytes.extend_from_slice(&jpeg[2..]);
        bytes
    }

    pub(crate) fn dng_with_jpeg_preview(width: u32, height: u32, orientation: u16) -> Vec<u8> {
        let mut buffer = tiff_header(b"II*\0");
        let preview_jpeg = jpeg_bytes(width, height);
        let preview_offset = append(&mut buffer, &preview_jpeg);
        let first_directory = append_directory(
            &mut buffer,
            &[
                short_entry(274, orientation),
                long_entry(513, preview_offset),
                long_entry(514, preview_jpeg.len() as u32),
            ],
            0,
        );
        set_first_directory(&mut buffer, first_directory);
        buffer
    }

    pub(crate) fn append(buffer: &mut Vec<u8>, bytes: &[u8]) -> u32 {
        let offset = buffer.len() as u32;
        buffer.extend_from_slice(bytes);
        offset
    }

    pub(crate) fn append_directory(
        buffer: &mut Vec<u8>,
        entries: &[TestEntry],
        next_offset: u32,
    ) -> u32 {
        let offset = buffer.len() as u32;
        buffer.extend_from_slice(&(entries.len() as u16).to_le_bytes());

        for entry in entries {
            buffer.extend_from_slice(&entry.tag.to_le_bytes());
            buffer.extend_from_slice(&entry.field_type.to_le_bytes());
            buffer.extend_from_slice(&entry.count.to_le_bytes());

            if entry.field_type == 3 && entry.count == 1 {
                buffer.extend_from_slice(&(entry.value as u16).to_le_bytes());
                buffer.extend_from_slice(&[0, 0]);
            } else {
                buffer.extend_from_slice(&entry.value.to_le_bytes());
            }
        }

        buffer.extend_from_slice(&next_offset.to_le_bytes());
        offset
    }

    pub(crate) fn tiff_header(magic: &[u8; 4]) -> Vec<u8> {
        let mut buffer = magic.to_vec();
        buffer.extend_from_slice(&[0; 4]);
        buffer
    }

    pub(crate) fn set_first_directory(buffer: &mut [u8], offset: u32) {
        buffer[4..8].copy_from_slice(&offset.to_le_bytes());
    }

    pub(crate) fn bmff_box(box_type: &[u8; 4], content: &[u8]) -> Vec<u8> {
        let mut bytes = ((content.len() + 8) as u32).to_be_bytes().to_vec();
        bytes.extend_from_slice(box_type);
        bytes.extend_from_slice(content);
        bytes
    }

    pub(crate) fn write_source(directory: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let path = directory.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }
}

#[cfg(test)]
mod tests {
    use super::test_files::{
        append, append_directory, bmff_box, jpeg_bytes, long_entry, set_first_directory,
        short_entry, tiff_header, with_exif_orientation, write_source, TestEntry,
    };
    use super::{
        decode_raw_image_preview, CANON_CR3_METADATA_UUID, CANON_CR3_PREVIEW_UUID,
        FUJIFILM_RAF_MAGIC,
    };
    use image::metadata::Orientation;
    use image::{Limits, Rgb};
    use std::path::Path;

    const TARGET_DIMENSION: u32 = 384;
    const MAX_PIXELS: u64 = 50_000_000;

    fn decode(path: &Path) -> Result<(u32, u32, Orientation), String> {
        decode_raw_image_preview(path, TARGET_DIMENSION, &Limits::default(), MAX_PIXELS).map(
            |preview| {
                (
                    preview.image.width(),
                    preview.image.height(),
                    preview.orientation,
                )
            },
        )
    }

    #[test]
    fn tiff_raw_uses_smallest_preview_that_covers_the_thumbnail() {
        let temp_dir = tempfile::tempdir().unwrap();
        let mut buffer = tiff_header(b"II*\0");
        let small_jpeg = jpeg_bytes(160, 120);
        let medium_jpeg = jpeg_bytes(600, 400);
        let large_jpeg = jpeg_bytes(1200, 800);
        let small_offset = append(&mut buffer, &small_jpeg);
        let medium_offset = append(&mut buffer, &medium_jpeg);
        let large_offset = append(&mut buffer, &large_jpeg);

        let medium_directory = append_directory(
            &mut buffer,
            &[
                short_entry(259, 7),
                short_entry(262, 6),
                long_entry(273, medium_offset),
                long_entry(279, medium_jpeg.len() as u32),
            ],
            0,
        );
        let large_directory = append_directory(
            &mut buffer,
            &[
                short_entry(259, 7),
                short_entry(262, 6),
                long_entry(273, large_offset),
                long_entry(279, large_jpeg.len() as u32),
            ],
            0,
        );
        let sub_directory_list = append(
            &mut buffer,
            &[
                large_directory.to_le_bytes(),
                medium_directory.to_le_bytes(),
            ]
            .concat(),
        );
        let first_directory = append_directory(
            &mut buffer,
            &[
                short_entry(274, 6),
                TestEntry {
                    tag: 330,
                    field_type: 4,
                    count: 2,
                    value: sub_directory_list,
                },
                long_entry(513, small_offset),
                long_entry(514, small_jpeg.len() as u32),
            ],
            0,
        );
        set_first_directory(&mut buffer, first_directory);

        let path = write_source(temp_dir.path(), "photo.dng", &buffer);

        assert_eq!(decode(&path).unwrap(), (600, 400, Orientation::Rotate90));
    }

    #[test]
    fn sensor_data_stored_as_jpeg_is_not_used_as_preview() {
        let temp_dir = tempfile::tempdir().unwrap();
        let mut buffer = tiff_header(b"II*\0");
        let thumbnail_jpeg = jpeg_bytes(160, 120);
        let sensor_jpeg = jpeg_bytes(800, 600);
        let thumbnail_offset = append(&mut buffer, &thumbnail_jpeg);
        let sensor_offset = append(&mut buffer, &sensor_jpeg);

        let sensor_directory = append_directory(
            &mut buffer,
            &[
                short_entry(259, 7),
                short_entry(262, 32803),
                long_entry(273, sensor_offset),
                long_entry(279, sensor_jpeg.len() as u32),
            ],
            0,
        );
        let first_directory = append_directory(
            &mut buffer,
            &[
                long_entry(330, sensor_directory),
                long_entry(513, thumbnail_offset),
                long_entry(514, thumbnail_jpeg.len() as u32),
            ],
            0,
        );
        set_first_directory(&mut buffer, first_directory);

        let path = write_source(temp_dir.path(), "photo.dng", &buffer);

        assert_eq!(
            decode(&path).unwrap(),
            (160, 120, Orientation::NoTransforms)
        );
    }

    #[test]
    fn orf_preview_is_read_from_olympus_maker_note() {
        let temp_dir = tempfile::tempdir().unwrap();
        let preview_jpeg = jpeg_bytes(640, 480);

        let mut maker_note = b"OLYMPUS\0II".to_vec();
        maker_note.extend_from_slice(&[3, 0]);
        let camera_settings_position = maker_note.len() as u32 + 2 + 12 + 4;
        append_directory(
            &mut maker_note,
            &[TestEntry {
                tag: 0x2020,
                field_type: 13,
                count: 1,
                value: camera_settings_position,
            }],
            0,
        );
        let preview_position = camera_settings_position + 2 + 2 * 12 + 4;
        append_directory(
            &mut maker_note,
            &[
                long_entry(0x0101, preview_position),
                long_entry(0x0102, preview_jpeg.len() as u32),
            ],
            0,
        );
        append(&mut maker_note, &preview_jpeg);

        let mut buffer = tiff_header(b"IIRO");
        let maker_note_offset = append(&mut buffer, &maker_note);
        let exif_directory = append_directory(
            &mut buffer,
            &[TestEntry {
                tag: 37500,
                field_type: 7,
                count: maker_note.len() as u32,
                value: maker_note_offset,
            }],
            0,
        );
        let first_directory = append_directory(
            &mut buffer,
            &[short_entry(274, 8), long_entry(34665, exif_directory)],
            0,
        );
        set_first_directory(&mut buffer, first_directory);

        let path = write_source(temp_dir.path(), "photo.orf", &buffer);

        assert_eq!(decode(&path).unwrap(), (640, 480, Orientation::Rotate270));
    }

    #[test]
    fn raf_preview_is_read_from_header_pointer() {
        let temp_dir = tempfile::tempdir().unwrap();
        let preview_jpeg = jpeg_bytes(480, 320);
        let mut buffer = FUJIFILM_RAF_MAGIC.to_vec();
        buffer.resize(100, 0);
        buffer[84..88].copy_from_slice(&100u32.to_be_bytes());
        buffer[88..92].copy_from_slice(&(preview_jpeg.len() as u32).to_be_bytes());
        buffer.extend_from_slice(&preview_jpeg);

        let path = write_source(temp_dir.path(), "photo.raf", &buffer);

        assert_eq!(
            decode(&path).unwrap(),
            (480, 320, Orientation::NoTransforms)
        );
    }

    #[test]
    fn embedded_jpeg_orientation_is_used_when_container_has_none() {
        let temp_dir = tempfile::tempdir().unwrap();
        let preview_jpeg = with_exif_orientation(&jpeg_bytes(480, 320), 6);
        let mut buffer = FUJIFILM_RAF_MAGIC.to_vec();
        buffer.resize(100, 0);
        buffer[84..88].copy_from_slice(&100u32.to_be_bytes());
        buffer[88..92].copy_from_slice(&(preview_jpeg.len() as u32).to_be_bytes());
        buffer.extend_from_slice(&preview_jpeg);

        let path = write_source(temp_dir.path(), "photo.raf", &buffer);

        assert_eq!(decode(&path).unwrap(), (480, 320, Orientation::Rotate90));
    }

    #[test]
    fn uncompressed_rgb_thumbnail_is_used_when_no_jpeg_preview_exists() {
        let temp_dir = tempfile::tempdir().unwrap();
        let (width, height) = (64u32, 48u32);
        let mut buffer = tiff_header(b"II*\0");
        let bits_offset = append(&mut buffer, &[8, 0, 8, 0, 8, 0]);
        let pixels = [10u8, 20, 30].repeat((width * height) as usize);
        let pixels_offset = append(&mut buffer, &pixels);
        let first_directory = append_directory(
            &mut buffer,
            &[
                long_entry(256, width),
                long_entry(257, height),
                TestEntry {
                    tag: 258,
                    field_type: 3,
                    count: 3,
                    value: bits_offset,
                },
                short_entry(259, 1),
                short_entry(262, 2),
                long_entry(273, pixels_offset),
                short_entry(274, 3),
                short_entry(277, 3),
                long_entry(279, pixels.len() as u32),
                short_entry(284, 1),
            ],
            0,
        );
        set_first_directory(&mut buffer, first_directory);

        let path = write_source(temp_dir.path(), "photo.dng", &buffer);
        let preview =
            decode_raw_image_preview(&path, TARGET_DIMENSION, &Limits::default(), MAX_PIXELS)
                .unwrap();
        let image = preview.image.to_rgb8();

        assert_eq!(image.dimensions(), (width, height));
        assert_eq!(*image.get_pixel(width - 1, height - 1), Rgb([10, 20, 30]));
        assert_eq!(preview.orientation, Orientation::Rotate180);
    }

    #[test]
    fn cr3_preview_and_orientation_are_read_from_canon_boxes() {
        let temp_dir = tempfile::tempdir().unwrap();

        let mut orientation_tiff = tiff_header(b"II*\0");
        let orientation_directory =
            append_directory(&mut orientation_tiff, &[short_entry(274, 6)], 0);
        set_first_directory(&mut orientation_tiff, orientation_directory);

        let mut thumbnail_content = vec![0; 16];
        thumbnail_content.extend_from_slice(&jpeg_bytes(160, 120));
        let mut metadata_content = CANON_CR3_METADATA_UUID.to_vec();
        metadata_content.extend_from_slice(&bmff_box(b"CMT1", &orientation_tiff));
        metadata_content.extend_from_slice(&bmff_box(b"THMB", &thumbnail_content));

        let mut preview_content = vec![0; 16];
        preview_content.extend_from_slice(&jpeg_bytes(720, 480));
        let mut preview_uuid_content = CANON_CR3_PREVIEW_UUID.to_vec();
        preview_uuid_content.extend_from_slice(&[0; 8]);
        preview_uuid_content.extend_from_slice(&bmff_box(b"PRVW", &preview_content));

        let mut file_type_content = b"crx ".to_vec();
        file_type_content.extend_from_slice(&[0, 0, 0, 1]);
        file_type_content.extend_from_slice(b"crx isom");

        let mut buffer = bmff_box(b"ftyp", &file_type_content);
        buffer.extend_from_slice(&bmff_box(b"moov", &bmff_box(b"uuid", &metadata_content)));
        buffer.extend_from_slice(&bmff_box(b"uuid", &preview_uuid_content));
        buffer.extend_from_slice(&bmff_box(b"mdat", &[0; 32]));

        let path = write_source(temp_dir.path(), "photo.cr3", &buffer);

        assert_eq!(decode(&path).unwrap(), (720, 480, Orientation::Rotate90));
    }

    #[test]
    fn malformed_tiff_with_directory_loop_and_bad_pointer_fails() {
        let temp_dir = tempfile::tempdir().unwrap();
        let mut buffer = tiff_header(b"II*\0");
        let first_directory = buffer.len() as u32;
        append_directory(
            &mut buffer,
            &[
                long_entry(330, first_directory),
                long_entry(513, 1_000_000),
                long_entry(514, 5000),
            ],
            first_directory,
        );
        set_first_directory(&mut buffer, first_directory);

        let path = write_source(temp_dir.path(), "photo.nef", &buffer);

        assert!(decode(&path).is_err());
    }
}
