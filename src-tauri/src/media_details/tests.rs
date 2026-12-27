// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! The files are built here, as small as the formats allow. They have headers but no pictures or sound.

use super::*;

fn details_of(bytes: &[u8], extension: &str) -> Option<MediaDetails> {
    let path = format!("file.{extension}");
    let mut source = MediaSource::from_bytes(bytes);
    parse(&mut source, extension, is_raw_image_path(Path::new(&path)))
}

fn size(details: &MediaDetails) -> (u32, u32) {
    (details.width.unwrap(), details.height.unwrap())
}

fn rounded(number: Option<f64>) -> f64 {
    (number.unwrap() * 100.0).round() / 100.0
}

mod tiff {
    #[derive(Clone)]
    pub enum Value {
        Short(Vec<u16>),
        Long(Vec<u32>),
        Rational(Vec<(u32, u32)>),
        Text(&'static str),
        Directory(Vec<(u16, Value)>),
    }

    pub fn short(value: u16) -> Value {
        Value::Short(vec![value])
    }

    fn push_directory(bytes: &mut Vec<u8>, entries: &[(u16, Value)]) -> u32 {
        let encoded: Vec<(u16, u16, u32, Vec<u8>)> = entries
            .iter()
            .map(|(tag, value)| {
                let (field_type, count, content) = match value {
                    Value::Short(values) => (
                        3,
                        values.len(),
                        values
                            .iter()
                            .flat_map(|value| value.to_le_bytes())
                            .collect(),
                    ),
                    Value::Long(values) => (
                        4,
                        values.len(),
                        values
                            .iter()
                            .flat_map(|value| value.to_le_bytes())
                            .collect(),
                    ),
                    Value::Rational(values) => (
                        5,
                        values.len(),
                        values
                            .iter()
                            .flat_map(|(top, bottom)| {
                                [top.to_le_bytes(), bottom.to_le_bytes()].concat()
                            })
                            .collect(),
                    ),
                    Value::Text(text) => (2, text.len() + 1, [text.as_bytes(), &[0]].concat()),
                    Value::Directory(entries) => {
                        (4, 1, push_directory(bytes, entries).to_le_bytes().to_vec())
                    }
                };
                (*tag, field_type, count as u32, content)
            })
            .collect();
        let placed: Vec<_> = encoded
            .into_iter()
            .map(|(tag, field_type, count, mut content)| {
                if content.len() > 4 {
                    let offset = bytes.len() as u32;
                    bytes.append(&mut content);
                    content = offset.to_le_bytes().to_vec();
                }

                content.resize(4, 0);
                (tag, field_type, count, content)
            })
            .collect();
        let offset = bytes.len() as u32;
        bytes.extend((placed.len() as u16).to_le_bytes());

        for (tag, field_type, count, content) in placed {
            bytes.extend(tag.to_le_bytes());
            bytes.extend((field_type as u16).to_le_bytes());
            bytes.extend(count.to_le_bytes());
            bytes.extend(content);
        }

        bytes.extend([0; 4]);
        offset
    }

    pub fn file(entries: &[(u16, Value)]) -> Vec<u8> {
        let mut bytes = b"II*\0\0\0\0\0".to_vec();
        let offset = push_directory(&mut bytes, entries);
        bytes[4..8].copy_from_slice(&offset.to_le_bytes());
        bytes
    }
}

use tiff::{short, Value};

fn photo_entries(orientation: u16) -> Vec<(u16, Value)> {
    vec![
        (0x010f, Value::Text("Canon")),
        (0x0110, Value::Text("Canon EOS R6")),
        (0x0112, short(orientation)),
        (0x011a, Value::Rational(vec![(300, 1)])),
        (
            0x8769,
            Value::Directory(vec![
                (0x829a, Value::Rational(vec![(1, 250)])),
                (0x829d, Value::Rational(vec![(28, 10)])),
                (0x8827, short(400)),
                (0x9003, Value::Text("2024:05:01 10:20:30")),
                (0x920a, Value::Rational(vec![(50, 1)])),
                (0xa405, short(75)),
                (0xa434, Value::Text("RF50mm F1.8")),
            ]),
        ),
        (
            0x8825,
            Value::Directory(vec![
                (1, Value::Text("N")),
                (2, Value::Rational(vec![(48, 1), (30, 1), (0, 1)])),
                (3, Value::Text("W")),
                (4, Value::Rational(vec![(2, 1), (15, 1), (0, 1)])),
            ]),
        ),
    ]
}

fn assert_photo_details(details: &MediaDetails) {
    assert_eq!(details.camera.as_deref(), Some("Canon EOS R6"));
    assert_eq!(details.lens.as_deref(), Some("RF50mm F1.8"));
    assert_eq!(details.exposure_time, Some(0.004));
    assert_eq!(details.aperture, Some(2.8));
    assert_eq!(
        (details.iso, details.focal_length_35mm),
        (Some(400), Some(75))
    );
    assert_eq!(details.focal_length, Some(50.0));
    assert_eq!(details.taken_at.as_deref(), Some("2024-05-01T10:20:30"));
    assert_eq!(details.location, GpsLocation::new(48.5, -2.25));
}

fn jpeg_segment(marker: u8, content: &[u8]) -> Vec<u8> {
    let length = (content.len() as u16 + 2).to_be_bytes();
    [&[0xff, marker], length.as_slice(), content].concat()
}

fn jpeg(width: u16, height: u16, orientation: u16) -> Vec<u8> {
    let exif = [
        b"Exif\0\0".as_slice(),
        &tiff::file(&photo_entries(orientation)),
    ]
    .concat();
    let [height_high, height_low] = height.to_be_bytes();
    let [width_high, width_low] = width.to_be_bytes();
    let frame = [8, height_high, height_low, width_high, width_low, 3];
    [
        vec![0xff, 0xd8],
        jpeg_segment(0xe0, b"JFIF\0\x01\x01\x01\0\x60\0\x60\0\0"),
        jpeg_segment(0xe1, &exif),
        jpeg_segment(0xc2, &frame),
    ]
    .concat()
}

fn png_chunk(name: &[u8; 4], content: &[u8]) -> Vec<u8> {
    let length = (content.len() as u32).to_be_bytes();
    [length.as_slice(), name, content, &[0; 4]].concat()
}

fn png() -> Vec<u8> {
    let header = [0, 0, 1, 0, 0, 0, 0, 200, 8, 6, 0, 0, 0];
    [
        b"\x89PNG\r\n\x1a\n".to_vec(),
        png_chunk(b"IHDR", &header),
        png_chunk(b"pHYs", &[0, 0, 0x0b, 0x13, 0, 0, 0x0b, 0x13, 1]),
        png_chunk(b"eXIf", &tiff::file(&photo_entries(6))),
        png_chunk(b"IDAT", &[]),
    ]
    .concat()
}

fn webp() -> Vec<u8> {
    let exif = tiff::file(&photo_entries(8));
    [
        b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\x08\0\0\0\x1f\x03\0\x57\x02\0".as_slice(),
        b"EXIF",
        &(exif.len() as u32).to_le_bytes(),
        &exif,
    ]
    .concat()
}

fn boxed(kind: &[u8; 4], content: &[u8]) -> Vec<u8> {
    let length = (content.len() as u32 + 8).to_be_bytes();
    [length.as_slice(), kind, content].concat()
}

fn numbers(values: &[u32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_be_bytes())
        .collect()
}

fn heic() -> Vec<u8> {
    let exif = [
        numbers(&[6]),
        b"Exif\0\0".to_vec(),
        tiff::file(&photo_entries(6)),
    ]
    .concat();
    let entry = |item: u16, kind: &[u8; 4]| {
        boxed(
            b"infe",
            &[
                &[2, 0, 0, 0],
                item.to_be_bytes().as_slice(),
                &[0, 0],
                kind,
                &[0],
            ]
            .concat(),
        )
    };
    let properties = [
        boxed(b"ispe", &numbers(&[0, 160, 120])),
        boxed(b"ispe", &numbers(&[0, 4032, 3024])),
        boxed(b"irot", &[3]),
        boxed(b"pixi", &[0, 0, 0, 0, 3, 8, 8, 8]),
    ]
    .concat();
    let associations = [
        numbers(&[0, 2]),
        vec![0, 1, 1, 1],
        vec![0, 2, 3, 0x82, 0x83, 4],
    ]
    .concat();
    let file_type = boxed(b"ftyp", b"heic\0\0\0\0mif1heic");
    let build = |exif_position: u32| {
        let locations = [
            &[0, 0, 0, 0, 0x44, 0, 0, 1, 0, 3, 0, 0, 0, 1],
            numbers(&[exif_position, exif.len() as u32]).as_slice(),
        ]
        .concat();
        boxed(
            b"meta",
            &[
                vec![0; 4],
                boxed(b"pitm", &[0, 0, 0, 0, 0, 2]),
                boxed(b"iloc", &locations),
                boxed(
                    b"iinf",
                    &[
                        vec![0, 0, 0, 0, 0, 3],
                        entry(1, b"hvc1"),
                        entry(2, b"grid"),
                        entry(3, b"Exif"),
                    ]
                    .concat(),
                ),
                boxed(
                    b"iprp",
                    &[boxed(b"ipco", &properties), boxed(b"ipma", &associations)].concat(),
                ),
            ]
            .concat(),
        )
    };
    let exif_position = file_type.len() + build(0).len() + 8;
    [
        file_type,
        build(exif_position as u32),
        boxed(b"mdat", &exif),
    ]
    .concat()
}

fn cr3() -> Vec<u8> {
    let camera = tiff::file(&photo_entries(8)[..4]);
    let Value::Directory(mut settings) = photo_entries(1)[4].1.clone() else {
        unreachable!()
    };
    settings.push((0xa002, short(6000)));
    settings.push((0xa003, short(4000)));
    let Value::Directory(location) = photo_entries(1)[5].1.clone() else {
        unreachable!()
    };
    let canon = [
        [
            0x85, 0xc0, 0xb6, 0x87, 0x82, 0x0f, 0x11, 0xe0, 0x81, 0x11, 0xf4, 0xce, 0x46, 0x2b,
            0x6a, 0x48,
        ]
        .to_vec(),
        boxed(b"CMT1", &camera),
        boxed(b"CMT2", &tiff::file(&settings)),
        boxed(b"CMT4", &tiff::file(&location)),
    ]
    .concat();
    [
        boxed(b"ftyp", b"crx \0\0\0\x01crx isom"),
        boxed(b"moov", &boxed(b"uuid", &canon)),
    ]
    .concat()
}

fn track(
    handler: &[u8; 4],
    id: u32,
    matrix: [i32; 4],
    description: Vec<u8>,
    samples: u32,
) -> Vec<u8> {
    let one = 0x10000;
    let matrix = matrix.map(|value| (value * one) as u32);
    let track_header = [
        numbers(&[0, 0, 0, id, 0, 0, 0, 0, 0, 0]),
        numbers(&[
            matrix[0],
            matrix[1],
            0,
            matrix[2],
            matrix[3],
            0,
            0,
            0,
            0x4000_0000,
            0,
            0,
        ]),
    ]
    .concat();
    let media_header = numbers(&[0, 0, 0, 30000, 300_300, 0]);
    let table = [
        boxed(b"stsd", &[numbers(&[0, 1]), description].concat()),
        boxed(b"stsz", &numbers(&[0, 0, samples])),
    ]
    .concat();
    let media = [
        boxed(b"mdhd", &media_header),
        boxed(
            b"hdlr",
            &[numbers(&[0, 0]), handler.to_vec(), vec![0; 13]].concat(),
        ),
        boxed(b"minf", &boxed(b"stbl", &table)),
    ]
    .concat();
    boxed(
        b"trak",
        &[boxed(b"tkhd", &track_header), boxed(b"mdia", &media)].concat(),
    )
}

fn video_description() -> Vec<u8> {
    let mut content = vec![0; 78];
    content[24..28].copy_from_slice(&[0x07, 0x80, 0x04, 0x38]);
    boxed(b"hvc1", &content)
}

fn audio_description() -> Vec<u8> {
    let mut content = vec![0; 28];
    content[16..20].copy_from_slice(&[0, 2, 0, 16]);
    content[24..28].copy_from_slice(&(48000u32 << 16).to_be_bytes());
    let decoder = [0, 0, 0, 0, 3, 25, 0, 1, 0, 4, 17, 0x40, 0x15];
    content.extend(boxed(b"esds", &decoder));
    boxed(b"mp4a", &content)
}

fn phone_metadata() -> Vec<u8> {
    let keys = [
        "com.apple.quicktime.make",
        "com.apple.quicktime.model",
        "com.apple.quicktime.creationdate",
        "com.apple.quicktime.location.ISO6709",
    ];
    let values = [
        "Apple",
        "iPhone 15",
        "2024-05-01T10:20:30+0200",
        "+48.5000-002.2500/",
    ];
    let key_boxes: Vec<u8> = keys
        .iter()
        .flat_map(|key| boxed(b"mdta", key.as_bytes()))
        .collect();
    let items: Vec<u8> = (1u32..)
        .zip(values)
        .flat_map(|(index, value)| {
            let data = [numbers(&[1, 0]), value.as_bytes().to_vec()].concat();
            boxed(&index.to_be_bytes(), &boxed(b"data", &data))
        })
        .collect();
    boxed(
        b"meta",
        &[
            boxed(b"hdlr", &[0; 25]),
            boxed(b"keys", &[numbers(&[0, 4]), key_boxes].concat()),
            boxed(b"ilst", &items),
        ]
        .concat(),
    )
}

/// A phone held upright records a sideways video and writes its index at the end.
fn phone_video() -> Vec<u8> {
    let movie_header = numbers(&[0, 3_600_000_000, 0, 1000, 10_010]);
    let movie = [
        boxed(b"mvhd", &movie_header),
        track(b"vide", 1, [0, 1, -1, 0], video_description(), 300),
        track(b"soun", 2, [1, 0, 0, 1], audio_description(), 400),
        phone_metadata(),
    ]
    .concat();
    [
        boxed(b"ftyp", b"qt  \0\0\0\0"),
        boxed(b"mdat", &[0; 10_010]),
        boxed(b"moov", &movie),
    ]
    .concat()
}

fn itunes_song() -> Vec<u8> {
    let item = |kind: &[u8; 4], value: &[u8]| {
        boxed(
            kind,
            &boxed(b"data", &[numbers(&[1, 0]), value.to_vec()].concat()),
        )
    };
    let list = [
        item(b"\xa9nam", "Písnička".as_bytes()),
        item(b"\xa9ART", b"Singer"),
        item(b"\xa9alb", b"Album"),
        item(b"\xa9day", b"2019-02-03"),
        item(b"trkn", &[0, 0, 0, 3, 0, 12, 0, 0]),
    ]
    .concat();
    let metadata = [vec![0; 4], boxed(b"hdlr", &[0; 25]), boxed(b"ilst", &list)].concat();
    let movie = [
        boxed(b"mvhd", &numbers(&[0, 0, 0, 1000, 10_010])),
        track(b"soun", 1, [1, 0, 0, 1], audio_description(), 400),
        boxed(b"udta", &boxed(b"meta", &metadata)),
    ]
    .concat();
    [
        boxed(b"ftyp", b"M4A \0\0\0\0"),
        boxed(b"moov", &movie),
        boxed(b"mdat", &[0; 10_010]),
    ]
    .concat()
}

fn fragmented_video() -> Vec<u8> {
    let mut description = track(b"vide", 1, [1, 0, 0, 1], video_description(), 0);
    let duration = description
        .windows(4)
        .position(|bytes| bytes == 300_300u32.to_be_bytes())
        .unwrap();
    description[duration..duration + 4].fill(0);
    let movie = [
        boxed(b"mvhd", &numbers(&[0, 0, 0, 1000, 0])),
        description,
        boxed(b"mvex", &boxed(b"trex", &numbers(&[0, 1, 1, 0, 0, 0]))),
    ]
    .concat();
    let fragment = |start: u32| {
        let run = boxed(b"trun", &numbers(&[1, 30, 0]));
        let part = [
            boxed(b"tfhd", &numbers(&[8, 1, 1001])),
            boxed(b"tfdt", &numbers(&[0, start])),
            run,
        ]
        .concat();
        boxed(b"moof", &boxed(b"traf", &part))
    };
    [
        boxed(b"ftyp", b"iso5\0\0\0\0"),
        boxed(b"moov", &movie),
        fragment(0),
        boxed(b"mdat", &[0; 100]),
        fragment(30030),
        boxed(b"mdat", &[0; 100]),
    ]
    .concat()
}

fn element(id: u32, content: &[u8]) -> Vec<u8> {
    let id: Vec<u8> = id
        .to_be_bytes()
        .into_iter()
        .skip_while(|byte| *byte == 0)
        .collect();
    let length = (content.len() as u32 | 0x1000_0000).to_be_bytes();
    [id.as_slice(), &length, content].concat()
}

fn matroska() -> Vec<u8> {
    let info = [
        element(0x2ad7b1, &[0x0f, 0x42, 0x40]),
        element(0x4489, &12_500f64.to_be_bytes()),
        element(0x7ba9, b"Holiday"),
    ]
    .concat();
    let video = [
        element(0xb0, &[0x07, 0x80]),
        element(0xba, &[0x04, 0x38]),
        element(0x7670, &element(0x7675, &(-90f32).to_be_bytes())),
    ]
    .concat();
    let sound = [element(0xb5, &48000f32.to_be_bytes()), element(0x9f, &[6])].concat();
    let tracks = [
        element(
            0xae,
            &[
                element(0x83, &[1]),
                element(0x86, b"V_VP9"),
                element(0x23e383, &20_000_000u32.to_be_bytes()),
                element(0xe0, &video),
            ]
            .concat(),
        ),
        element(
            0xae,
            &[
                element(0x83, &[2]),
                element(0x86, b"A_OPUS"),
                element(0xe1, &sound),
            ]
            .concat(),
        ),
    ]
    .concat();
    let tag = element(
        0x7373,
        &element(
            0x67c8,
            &[element(0x45a3, b"ARTIST"), element(0x4487, b"Me")].concat(),
        ),
    );
    let before_tags = |tags_position: u32| {
        let seek = [
            element(0x53ab, &0x1254_c367u32.to_be_bytes()),
            element(0x53ac, &tags_position.to_be_bytes()),
        ]
        .concat();
        [
            element(0x114d_9b74, &element(0x4dbb, &seek)),
            element(0x1549_a966, &info),
            element(0x1654_ae6b, &tracks),
            element(0x1f43_b675, &[0; 500]),
        ]
        .concat()
    };
    let tags_position = before_tags(0).len() as u32;
    let segment = [before_tags(tags_position), element(0x1254_c367, &tag)].concat();
    [element(0x1a45_dfa3, &[]), element(0x1853_8067, &segment)].concat()
}

fn chunk(name: &[u8; 4], content: &[u8]) -> Vec<u8> {
    let padding = vec![0; content.len() % 2];
    let length = (content.len() as u32).to_le_bytes();
    [name.as_slice(), &length, content, &padding].concat()
}

fn wave_format(codec: u16, channels: u16, sample_rate: u32, bytes_per_second: u32) -> Vec<u8> {
    [
        codec.to_le_bytes().to_vec(),
        channels.to_le_bytes().to_vec(),
        sample_rate.to_le_bytes().to_vec(),
        bytes_per_second.to_le_bytes().to_vec(),
        vec![4, 0, 16, 0],
    ]
    .concat()
}

fn wave() -> Vec<u8> {
    let info = [
        b"INFO".to_vec(),
        chunk(b"INAM", b"Take 1\0"),
        chunk(b"IART", b"Band\0"),
    ]
    .concat();
    [
        b"RIFF\0\0\0\0WAVE".to_vec(),
        chunk(b"fmt ", &wave_format(1, 2, 8000, 32000)),
        chunk(b"LIST", &info),
        chunk(b"data", &[0; 16000]),
    ]
    .concat()
}

fn avi() -> Vec<u8> {
    let words = |values: &[u32]| -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_le_bytes())
            .collect()
    };
    let video = [
        b"strl".to_vec(),
        chunk(
            b"strh",
            &[b"vidsXVID".to_vec(), words(&[0, 0, 0, 1, 25, 0, 250])].concat(),
        ),
        chunk(
            b"strf",
            &[words(&[40, 640, 480, 0]), b"XVID".to_vec()].concat(),
        ),
    ]
    .concat();
    let sound = [
        b"strl".to_vec(),
        chunk(
            b"strh",
            &[b"auds\0\0\0\0".to_vec(), words(&[0; 7])].concat(),
        ),
        chunk(b"strf", &wave_format(0x55, 2, 44100, 16000)),
    ]
    .concat();
    let header = [
        b"hdrl".to_vec(),
        chunk(b"avih", &words(&[40_000, 0, 0, 0, 250, 0, 2, 0, 640, 480])),
        chunk(b"LIST", &video),
        chunk(b"LIST", &sound),
    ]
    .concat();
    [
        b"RIFF\0\0\0\0AVI ".to_vec(),
        chunk(b"LIST", &header),
        chunk(b"LIST", &[b"movi".to_vec(), vec![0; 1000]].concat()),
    ]
    .concat()
}

fn id3_frame(name: &[u8; 4], encoding: u8, text: &[u8]) -> Vec<u8> {
    let length = (text.len() as u32 + 1).to_be_bytes();
    [name.as_slice(), &length, &[0, 0, encoding], text].concat()
}

fn id3_tag() -> Vec<u8> {
    let title: Vec<u8> = [0xff, 0xfe]
        .into_iter()
        .chain("Píseň".encode_utf16().flat_map(u16::to_le_bytes))
        .collect();
    let frames = [
        id3_frame(b"APIC", 0, &[7; 300]),
        id3_frame(b"TIT2", 1, &title),
        id3_frame(b"TPE1", 0, b"Beyonc\xe9"),
        id3_frame(b"TALB", 3, "Älbum".as_bytes()),
        id3_frame(b"TRCK", 0, b"4/10"),
        id3_frame(b"TYER", 0, b"2003"),
        vec![0; 20],
    ]
    .concat();
    let length = frames.len() as u32;
    let length = [0, 0, (length >> 7) as u8, (length & 0x7f) as u8];
    [b"ID3\x03\0\0".as_slice(), &length, &frames].concat()
}

const MP3_FRAME: [u8; 4] = [0xff, 0xfb, 0x90, 0x64];

fn mp3(variable_bitrate_header: Option<&[u8]>) -> Vec<u8> {
    let mut frames = Vec::new();

    for index in 0..20 {
        let mut frame = MP3_FRAME.to_vec();
        frame.resize(417, 0);

        if let (0, Some(header)) = (index, variable_bitrate_header) {
            frame[36..36 + header.len()].copy_from_slice(header);
        }

        frames.extend(frame);
    }

    [id3_tag(), frames].concat()
}

fn comments(lines: &[&str]) -> Vec<u8> {
    let text = |text: &str| {
        [
            (text.len() as u32).to_le_bytes().as_slice(),
            text.as_bytes(),
        ]
        .concat()
    };
    [
        text("encoder"),
        (lines.len() as u32).to_le_bytes().to_vec(),
        lines.iter().flat_map(|line| text(line)).collect(),
    ]
    .concat()
}

const SONG_COMMENTS: [&str; 5] = [
    "TITLE=Song",
    "artist=First",
    "ARTIST=Second",
    "TRACKNUMBER=07",
    "DATE=1999",
];

fn flac() -> Vec<u8> {
    let mut info = vec![0; 34];
    let packed = 96000u64 << 44 | 1 << 41 | 23 << 36 | 960_000;
    info[10..18].copy_from_slice(&packed.to_be_bytes());
    let comments = comments(&SONG_COMMENTS);
    [
        b"fLaC\0\0\0\x22".as_slice(),
        &info,
        &[0x84, 0, 0, comments.len() as u8],
        &comments,
        &[0; 1000],
    ]
    .concat()
}

fn ogg_page(flags: u8, position: u64, content: &[u8]) -> Vec<u8> {
    let mut lengths = vec![255; content.len() / 255];
    lengths.push((content.len() % 255) as u8);
    [
        b"OggS\0".as_slice(),
        &[flags],
        &position.to_le_bytes(),
        &7u32.to_le_bytes(),
        &[0; 8],
        &[lengths.len() as u8],
        &lengths,
        content,
    ]
    .concat()
}

fn opus() -> Vec<u8> {
    let head = b"OpusHead\x01\x02\x38\x01\x44\xac\0\0\0\0\0";
    let tags = [b"OpusTags".to_vec(), comments(&SONG_COMMENTS)].concat();
    [
        ogg_page(2, 0, head),
        ogg_page(0, 0, &tags),
        ogg_page(4, 48000 * 5 + 312, &[1; 600]),
    ]
    .concat()
}

fn dng() -> Vec<u8> {
    let sensor = vec![
        (0x0100, Value::Long(vec![6048])),
        (0x0101, Value::Long(vec![4024])),
        (0xc620, Value::Rational(vec![(6000, 1), (4000, 1)])),
    ];
    let mut entries = photo_entries(6);
    entries.push((0x0100, short(256)));
    entries.push((0x0101, short(171)));
    entries.push((0x014a, Value::Directory(sensor)));
    tiff::file(&entries)
}

fn fujifilm_raw() -> Vec<u8> {
    let photo = jpeg(1920, 1280, 6);
    let mut bytes = vec![0; 100];
    bytes[..16].copy_from_slice(b"FUJIFILMCCD-RAW ");
    let table_position = 100 + photo.len() as u32;
    bytes[84..100].copy_from_slice(&numbers(&[100, photo.len() as u32, table_position, 20]));
    bytes.extend(photo);
    bytes.extend(numbers(&[2]));
    bytes.extend([0x01, 0x00, 0, 4, 0x10, 0, 0x18, 0]);
    bytes.extend([0x01, 0x11, 0, 4, 0x0f, 0xa0, 0x17, 0x70]);
    bytes
}

fn samples() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("jpg", jpeg(4000, 3000, 6)),
        ("png", png()),
        ("webp", webp()),
        ("heic", heic()),
        ("cr3", cr3()),
        ("dng", dng()),
        ("raf", fujifilm_raw()),
        ("mov", phone_video()),
        ("mp4", fragmented_video()),
        ("m4a", itunes_song()),
        ("mkv", matroska()),
        ("avi", avi()),
        ("wav", wave()),
        ("mp3", mp3(None)),
        ("flac", flac()),
        ("opus", opus()),
        ("svg", b"<svg width='10mm' viewBox='0 0 2 1'>".to_vec()),
    ]
}

#[test]
fn a_photo_has_the_size_that_people_see() {
    let details = details_of(&jpeg(4000, 3000, 1), "jpg").unwrap();
    assert_eq!(size(&details), (4000, 3000));
    assert_eq!((details.bit_depth, details.dpi), (Some(24), Some(300.0)));
    assert_photo_details(&details);

    let sideways = details_of(&jpeg(4000, 3000, 6), "jpg").unwrap();
    assert_eq!(size(&sideways), (3000, 4000));
}

#[test]
fn png_and_webp_photos_keep_their_camera() {
    let details = details_of(&png(), "png").unwrap();
    assert_eq!(size(&details), (200, 256));
    assert_eq!(details.bit_depth, Some(32));
    assert_eq!(rounded(details.dpi), 72.01);
    assert_photo_details(&details);

    let details = details_of(&webp(), "webp").unwrap();
    assert_eq!(size(&details), (600, 800));
    assert_photo_details(&details);
}

#[test]
fn a_heic_photo_has_the_size_and_rotation_of_its_main_picture() {
    let details = details_of(&heic(), "heic").unwrap();
    assert_eq!(size(&details), (3024, 4032));
    assert_eq!(details.bit_depth, Some(24));
    assert_photo_details(&details);
}

#[test]
fn raw_photos_have_the_size_of_the_photo_instead_of_a_preview() {
    let details = details_of(&cr3(), "cr3").unwrap();
    assert_eq!(size(&details), (4000, 6000));
    assert_photo_details(&details);

    let details = details_of(&dng(), "dng").unwrap();
    assert_eq!(size(&details), (4000, 6000));
    assert_photo_details(&details);

    let details = details_of(&fujifilm_raw(), "raf").unwrap();
    assert_eq!(size(&details), (4000, 6000));
    assert_photo_details(&details);
}

#[test]
fn simple_pictures_have_a_size() {
    let gif = b"GIF89a\x40\x01\xc8\0\xf7\0\0";
    assert_eq!(size(&details_of(gif, "gif").unwrap()), (320, 200));

    let mut bitmap = vec![0; 54];
    bitmap[..2].copy_from_slice(b"BM");
    bitmap[14] = 40;
    bitmap[18..22].copy_from_slice(&50i32.to_le_bytes());
    bitmap[22..26].copy_from_slice(&(-30i32).to_le_bytes());
    bitmap[28] = 24;
    assert_eq!(size(&details_of(&bitmap, "bmp").unwrap()), (50, 30));

    let mut icon = b"\0\0\x01\0\x02\0".to_vec();
    icon.extend([[16, 16].as_slice(), &[0; 14], &[0, 0], &[0; 14]].concat());
    assert_eq!(size(&details_of(&icon, "ico").unwrap()), (256, 256));
}

#[test]
fn a_drawing_has_the_size_it_asks_for() {
    let svg_size = |text: &str| details_of(text.as_bytes(), "svg").map(|details| size(&details));
    assert_eq!(
        svg_size("<svg width='10mm' height=\"5mm\">"),
        Some((38, 19))
    );
    assert_eq!(
        svg_size("<?xml?><svg viewBox='0 0 24 12' width='48'/>"),
        Some((48, 24))
    );
    assert_eq!(svg_size("<svg\n viewBox='0,0,24,12'>"), Some((24, 12)));
    assert_eq!(svg_size("<svg width='100%' height='100%'>"), None);
    assert_eq!(svg_size("<svg width='é' height='1'>"), None);
    assert_eq!(svg_size("no drawing"), None);
}

#[test]
fn a_phone_video_is_upright_and_says_where_it_was_recorded() {
    let details = details_of(&phone_video(), "mov").unwrap();
    assert_eq!(details.kind, MediaKind::Video);
    assert_eq!(size(&details), (1080, 1920));
    assert_eq!(rounded(details.duration), 10.01);
    assert_eq!(rounded(details.frame_rate), 29.97);
    assert_eq!(details.video_codec.as_deref(), Some("HEVC (H.265)"));
    assert_eq!(details.audio_codec.as_deref(), Some("AAC"));
    assert_eq!(details.bitrate, Some(8000));
    assert_eq!(
        (details.sample_rate, details.channels),
        (Some(48000), Some(2))
    );
    assert_eq!(details.camera.as_deref(), Some("Apple iPhone 15"));
    assert_eq!(details.taken_at.as_deref(), Some("2024-05-01T10:20:30"));
    assert_eq!(details.location, GpsLocation::new(48.5, -2.25));
}

#[test]
fn a_video_in_pieces_has_the_length_of_all_of_them() {
    let details = details_of(&fragmented_video(), "mp4").unwrap();
    assert_eq!(rounded(details.duration), 2.0);
    assert_eq!(rounded(details.frame_rate), 29.97);
}

#[test]
fn a_song_from_a_store_has_its_tags() {
    let details = details_of(&itunes_song(), "m4a").unwrap();
    assert_eq!(details.kind, MediaKind::Audio);
    assert_eq!(details.title.as_deref(), Some("Písnička"));
    assert_eq!(details.artist.as_deref(), Some("Singer"));
    assert_eq!(details.album.as_deref(), Some("Album"));
    assert_eq!((details.track, details.track_count), (Some(3), Some(12)));
    assert_eq!(details.year, Some(2019));
    assert_eq!(details.taken_at, None);
}

#[test]
fn a_matroska_video_finds_the_tags_after_the_recording() {
    let details = details_of(&matroska(), "mkv").unwrap();
    assert_eq!(size(&details), (1080, 1920));
    assert_eq!(details.duration, Some(12.5));
    assert_eq!(details.frame_rate, Some(50.0));
    assert_eq!(details.video_codec.as_deref(), Some("VP9"));
    assert_eq!(details.audio_codec.as_deref(), Some("Opus"));
    assert_eq!(details.channels, Some(6));
    assert_eq!(details.title.as_deref(), Some("Holiday"));
    assert_eq!(details.artist.as_deref(), Some("Me"));
}

#[test]
fn an_avi_video_has_its_streams() {
    let details = details_of(&avi(), "avi").unwrap();
    assert_eq!(size(&details), (640, 480));
    assert_eq!(
        (details.duration, details.frame_rate),
        (Some(10.0), Some(25.0))
    );
    assert_eq!(details.video_codec.as_deref(), Some("MPEG-4"));
    assert_eq!(details.audio_codec.as_deref(), Some("MP3"));
}

#[test]
fn a_recording_has_its_length() {
    let details = details_of(&wave(), "wav").unwrap();
    assert_eq!(
        (details.duration, details.bitrate),
        (Some(0.5), Some(256_000))
    );
    assert_eq!(details.audio_codec.as_deref(), Some("PCM"));
    assert_eq!(details.title.as_deref(), Some("Take 1"));
    assert_eq!(details.artist.as_deref(), Some("Band"));
}

#[test]
fn an_mp3_song_has_its_tags_and_length() {
    let details = details_of(&mp3(None), "mp3").unwrap();
    assert_eq!(details.title.as_deref(), Some("Píseň"));
    assert_eq!(details.artist.as_deref(), Some("Beyoncé"));
    assert_eq!(details.album.as_deref(), Some("Älbum"));
    assert_eq!((details.track, details.track_count), (Some(4), Some(10)));
    assert_eq!(details.year, Some(2003));
    assert_eq!(details.bitrate, Some(128_000));
    assert_eq!(rounded(details.duration), 0.52);
}

#[test]
fn a_variable_bitrate_uses_the_number_of_frames() {
    let xing = [b"Xing".to_vec(), numbers(&[3, 1000, 8340])].concat();
    let details = details_of(&mp3(Some(&xing)), "mp3").unwrap();
    assert_eq!(rounded(details.duration), 26.12);
    assert_eq!(details.bitrate, Some(2554));

    let fraunhofer = [b"VBRI".to_vec(), vec![0; 6], numbers(&[8340, 1000])].concat();
    let details = details_of(&mp3(Some(&fraunhofer)), "mp3").unwrap();
    assert_eq!(rounded(details.duration), 26.12);
}

#[test]
fn flac_and_opus_have_comments() {
    let details = details_of(&flac(), "flac").unwrap();
    assert_eq!(
        (details.duration, details.sample_rate),
        (Some(10.0), Some(96000))
    );
    assert_eq!(details.channels, Some(2));
    assert_eq!(details.artist.as_deref(), Some("First, Second"));
    assert_eq!((details.track, details.year), (Some(7), Some(1999)));

    let details = details_of(&opus(), "opus").unwrap();
    assert_eq!((details.duration, details.channels), (Some(5.0), Some(2)));
    assert_eq!(details.title.as_deref(), Some("Song"));
}

#[test]
fn a_shortened_file_is_never_a_problem() {
    for (extension, bytes) in samples() {
        assert!(details_of(&bytes, extension).is_some(), "{extension}");

        for length in 0..bytes.len() {
            details_of(&bytes[..length], extension);
        }
    }
}

#[test]
fn a_damaged_file_is_never_a_problem() {
    let mut random = 0x2545_f491_4f6c_dd1du64;
    let mut next = move || {
        random ^= random << 13;
        random ^= random >> 7;
        random ^= random << 17;
        random
    };

    for (extension, bytes) in samples() {
        let header_length = bytes.len().min(1500) as u64;

        for _ in 0..3000 {
            let mut damaged = bytes.clone();

            for _ in 0..1 + next() % 4 {
                let position = (next() % header_length) as usize;
                damaged[position] = [0, 0xff, 0x7f, 0x80, next() as u8][(next() % 5) as usize];
            }

            details_of(&damaged, extension);
        }
    }
}

#[test]
fn files_that_only_look_like_media_have_no_details() {
    assert_eq!(details_of(b"", "png"), None);
    assert_eq!(details_of(b"hello", "mp3"), None);
    assert_eq!(details_of(&[0xff; 5000], "mp3"), None);
    assert_eq!(details_of(b"\0\0\0\x08ftyp", "mp4"), None);
    assert_eq!(details_of(b"BMW is a car company in Germany", "txt"), None);
}

#[test]
fn a_folder_or_a_missing_file_is_not_read() {
    let temp_dir = tempfile::tempdir().unwrap();
    let missing = temp_dir.path().join("missing.jpg");
    assert_eq!(
        read_details(temp_dir.path(), &Arc::default()),
        MediaDetailsResult::UNREAD
    );
    assert_eq!(
        read_details(&missing, &Arc::default()),
        MediaDetailsResult::UNREAD
    );
}

#[cfg(unix)]
#[test]
fn a_pipe_does_not_wait_for_a_writer() {
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("pipe.jpg");
    let c_path = std::ffi::CString::new(path.to_str().unwrap()).unwrap();
    assert_eq!(unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) }, 0);
    assert_eq!(
        read_details(&path, &Arc::default()),
        MediaDetailsResult::UNREAD
    );
}

#[test]
fn a_file_on_a_drive_is_read() {
    let temp_dir = tempfile::tempdir().unwrap();
    let path = temp_dir.path().join("PHOTO.JPG");
    std::fs::write(&path, jpeg(40, 30, 1)).unwrap();
    let result = read_details(&path, &Arc::default());
    assert!(result.is_read);
    assert_eq!(size(&result.details.unwrap()), (40, 30));
}

#[test]
fn turns_seconds_into_a_date() {
    let date = |seconds| utc_date_from_unix_seconds(seconds).unwrap();
    assert_eq!(date(0), "1970-01-01T00:00:00Z");
    assert_eq!(date(1_709_210_096), "2024-02-29T12:34:56Z");
    assert_eq!(date(4_102_444_799), "2099-12-31T23:59:59Z");
    assert_eq!(utc_date_from_unix_seconds(i64::MAX), None);
}
