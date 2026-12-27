// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Names of the codecs, the way people write them.

fn printable_fourcc(fourcc: &[u8]) -> Option<String> {
    let name = std::str::from_utf8(fourcc).ok()?.trim();
    let is_readable = !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_ascii_graphic() || character == ' ');
    is_readable.then(|| name.to_string())
}

pub fn video_codec_from_fourcc(fourcc: &[u8; 4]) -> Option<String> {
    let name = match &fourcc.map(|byte| byte.to_ascii_lowercase()) {
        b"avc1" | b"avc2" | b"avc3" | b"avc4" | b"h264" | b"x264" | b"davc" => "H.264",
        b"hvc1" | b"hev1" | b"hevc" | b"h265" | b"x265" | b"dvh1" | b"dvhe" => "HEVC (H.265)",
        b"vvc1" | b"vvi1" => "VVC (H.266)",
        b"av01" => "AV1",
        b"vp08" | b"vp80" => "VP8",
        b"vp09" | b"vp90" => "VP9",
        b"mp4v" | b"xvid" | b"divx" | b"dx50" | b"fmp4" | b"m4s2" | b"mp4s" => "MPEG-4",
        b"mp43" | b"div3" | b"div4" => "MS-MPEG-4",
        b"mpg2" | b"mp2v" | b"m2v1" | b"mx5p" | b"mx3p" => "MPEG-2",
        b"mpg1" | b"m1v " | b"mp1v" => "MPEG-1",
        b"apch" | b"apcn" | b"apcs" | b"apco" | b"ap4h" | b"ap4x" => "ProRes",
        b"mjpg" | b"jpeg" | b"mjpa" | b"mjpb" => "MJPEG",
        b"s263" | b"h263" => "H.263",
        b"dvc " | b"dvcp" | b"dvsd" | b"dv5n" | b"dvh5" => "DV",
        b"wmv1" | b"wmv2" | b"wmv3" | b"wvc1" => "WMV",
        b"flv1" => "Sorenson Spark",
        // Encrypted, the name of the real codec is deeper in the file.
        b"encv" | [0, 0, 0, 0] => return None,
        _ => return printable_fourcc(fourcc),
    };
    Some(name.to_string())
}

pub fn audio_codec_from_mp4(fourcc: &[u8; 4], object_type: Option<u8>) -> Option<String> {
    let name = match fourcc {
        b"mp4a" => match object_type {
            Some(0x69 | 0x6b) => "MP3",
            Some(0xa5) => "AC-3",
            Some(0xa6) => "E-AC-3",
            Some(0xa9 | 0xac) => "DTS",
            Some(0xad) => "Opus",
            Some(0xdd) => "Vorbis",
            _ => "AAC",
        },
        b".mp3" => "MP3",
        b"alac" => "ALAC",
        b"fLaC" => "FLAC",
        b"Opus" => "Opus",
        b"ac-3" => "AC-3",
        b"ec-3" => "E-AC-3",
        b"ac-4" => "AC-4",
        b"dtsc" | b"dtsh" | b"dtsl" | b"dtse" => "DTS",
        b"samr" | b"sawb" => "AMR",
        b"lpcm" | b"sowt" | b"twos" | b"in24" | b"in32" | b"fl32" | b"fl64" | b"raw " | b"ipcm" => {
            "PCM"
        }
        b"ulaw" => "µ-law",
        b"alaw" => "A-law",
        b"enca" => return None,
        _ => return printable_fourcc(fourcc),
    };
    Some(name.to_string())
}

pub fn wave_codec(format: u16) -> Option<String> {
    let name = match format {
        0x0001 | 0x0003 => "PCM",
        0x0002 | 0x0011 => "ADPCM",
        0x0006 => "A-law",
        0x0007 => "µ-law",
        0x0050 => "MP2",
        0x0055 => "MP3",
        0x00ff | 0x1600 | 0x706d => "AAC",
        0x0160..=0x0163 => "WMA",
        0x2000 => "AC-3",
        0x2001 => "DTS",
        0x566f | 0x674f..=0x6751 => "Vorbis",
        0xf1ac => "FLAC",
        _ => return None,
    };
    Some(name.to_string())
}

pub fn matroska_codec(id: &str) -> Option<String> {
    let name = match id {
        "V_MPEG4/ISO/AVC" => "H.264",
        "V_MPEGH/ISO/HEVC" => "HEVC (H.265)",
        "V_MPEGI/ISO/VVC" => "VVC (H.266)",
        "V_AV1" => "AV1",
        "V_VP8" => "VP8",
        "V_VP9" => "VP9",
        "V_MPEG1" => "MPEG-1",
        "V_MPEG2" => "MPEG-2",
        "V_THEORA" => "Theora",
        "V_PRORES" => "ProRes",
        "V_MJPEG" => "MJPEG",
        "V_FFV1" => "FFV1",
        "A_OPUS" => "Opus",
        "A_VORBIS" => "Vorbis",
        "A_FLAC" => "FLAC",
        "A_ALAC" => "ALAC",
        "A_EAC3" => "E-AC-3",
        "A_TRUEHD" => "TrueHD",
        "A_MPEG/L3" => "MP3",
        "A_MPEG/L2" => "MP2",
        _ if id.starts_with("V_MPEG4/ISO") => "MPEG-4",
        _ if id.starts_with("A_AAC") => "AAC",
        _ if id.starts_with("A_AC3") => "AC-3",
        _ if id.starts_with("A_DTS") => "DTS",
        _ if id.starts_with("A_PCM") => "PCM",
        _ => return super::text::clean_text(id.trim_start_matches("V_").trim_start_matches("A_")),
    };
    Some(name.to_string())
}
