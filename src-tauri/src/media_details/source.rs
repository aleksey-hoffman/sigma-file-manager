// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Reads the headers of a media file that may be damaged or made to cause harm.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const WINDOW_BYTES: usize = 8 * 1024;
const MAX_READ_BYTES: u64 = 8 * 1024 * 1024;
const MAX_BLOCK_BYTES: usize = 512 * 1024;
const READ_TIME_LIMIT: Duration = Duration::from_secs(4);

trait ReadAndSeek: Read + Seek {}
impl<T: Read + Seek> ReadAndSeek for T {}

pub struct MediaSource {
    input: Box<dyn ReadAndSeek>,
    length: u64,
    window: Vec<u8>,
    window_start: u64,
    remaining_bytes: u64,
    deadline: Instant,
    is_cancelled: Arc<AtomicBool>,
    failed: bool,
}

impl MediaSource {
    pub fn open(path: &Path, length: u64, is_cancelled: Arc<AtomicBool>) -> Option<Self> {
        let file = File::open(path).ok()?;
        Some(Self::new(Box::new(file), length, is_cancelled))
    }

    fn new(input: Box<dyn ReadAndSeek>, length: u64, is_cancelled: Arc<AtomicBool>) -> Self {
        Self {
            input,
            length,
            window: Vec::new(),
            window_start: 0,
            remaining_bytes: MAX_READ_BYTES,
            deadline: Instant::now() + READ_TIME_LIMIT,
            is_cancelled,
            failed: false,
        }
    }

    #[cfg(test)]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self::new(
            Box::new(std::io::Cursor::new(bytes.to_vec())),
            bytes.len() as u64,
            Arc::default(),
        )
    }

    pub fn length(&self) -> u64 {
        self.length
    }

    /// The drive failed, the time was up or the request was cancelled, so it's worth trying later.
    pub fn failed(&self) -> bool {
        self.failed
    }

    pub fn read_at(&mut self, offset: u64, buffer: &mut [u8]) -> Option<()> {
        let end = offset.checked_add(buffer.len() as u64)?;

        if end > self.length {
            return None;
        }

        if buffer.len() > WINDOW_BYTES {
            return self.read_from_input(offset, buffer);
        }

        let window_end = self.window_start + self.window.len() as u64;

        if offset < self.window_start || end > window_end {
            let window_length = (self.length - offset).min(WINDOW_BYTES as u64) as usize;
            let mut window = std::mem::take(&mut self.window);
            window.resize(window_length, 0);
            self.read_from_input(offset, &mut window)?;
            self.window = window;
            self.window_start = offset;
        }

        let start = (offset - self.window_start) as usize;
        buffer.copy_from_slice(&self.window[start..start + buffer.len()]);
        Some(())
    }

    fn read_from_input(&mut self, offset: u64, buffer: &mut [u8]) -> Option<()> {
        if self.failed
            || self.is_cancelled.load(Ordering::Relaxed)
            || Instant::now() > self.deadline
        {
            self.failed = true;
            return None;
        }

        self.remaining_bytes = self.remaining_bytes.checked_sub(buffer.len() as u64)?;
        let result = self
            .input
            .seek(SeekFrom::Start(offset))
            .and_then(|_| self.input.read_exact(buffer));

        if result.is_err() {
            self.failed = true;
        }

        result.ok()
    }

    pub fn read_array<const LENGTH: usize>(&mut self, offset: u64) -> Option<[u8; LENGTH]> {
        let mut bytes = [0; LENGTH];
        self.read_at(offset, &mut bytes)?;
        Some(bytes)
    }

    pub fn read_vec(&mut self, offset: u64, length: usize) -> Option<Vec<u8>> {
        if length > MAX_BLOCK_BYTES || offset.checked_add(length as u64)? > self.length {
            return None;
        }

        let mut bytes = vec![0; length];
        self.read_at(offset, &mut bytes)?;
        Some(bytes)
    }

    /// Reads less when the file or the limit ends earlier.
    pub fn read_up_to(&mut self, offset: u64, length: u64) -> Option<Vec<u8>> {
        let available = self.length.checked_sub(offset)?;
        let length = length.min(available).min(MAX_BLOCK_BYTES as u64);
        self.read_vec(offset, length as usize)
    }
}

pub fn be_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    let bytes = bytes.get(offset..offset.checked_add(2)?)?;
    Some(u16::from_be_bytes(bytes.try_into().ok()?))
}

pub fn be_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let bytes = bytes.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_be_bytes(bytes.try_into().ok()?))
}

pub fn be_u64(bytes: &[u8], offset: usize) -> Option<u64> {
    let bytes = bytes.get(offset..offset.checked_add(8)?)?;
    Some(u64::from_be_bytes(bytes.try_into().ok()?))
}

pub fn le_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    be_u16(bytes, offset).map(u16::swap_bytes)
}

pub fn le_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    be_u32(bytes, offset).map(u32::swap_bytes)
}

pub fn le_u64(bytes: &[u8], offset: usize) -> Option<u64> {
    be_u64(bytes, offset).map(u64::swap_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_across_the_window_and_stops_at_the_end() {
        let bytes: Vec<u8> = (0..20_000u32).map(|index| index as u8).collect();
        let mut source = MediaSource::from_bytes(&bytes);

        assert_eq!(source.read_array::<4>(8190), Some([254, 255, 0, 1]));
        assert_eq!(source.read_vec(100, 9000).unwrap(), &bytes[100..9100]);
        assert_eq!(source.read_array::<4>(19_998), None);
        assert_eq!(source.read_array::<4>(u64::MAX), None);
        assert_eq!(source.read_up_to(19_990, 500).unwrap().len(), 10);
        assert!(!source.failed());
    }

    #[test]
    fn stops_after_the_byte_budget() {
        let mut source = MediaSource::from_bytes(&vec![0; 1024 * 1024]);
        let reads = (0..1000)
            .take_while(|_| source.read_vec(0, MAX_BLOCK_BYTES).is_some())
            .count();
        assert_eq!(reads as u64, MAX_READ_BYTES / MAX_BLOCK_BYTES as u64);
        assert!(source.read_vec(0, MAX_BLOCK_BYTES + 1).is_none());
    }

    #[test]
    fn a_cancelled_read_counts_as_failed() {
        let mut source = MediaSource::from_bytes(&[1, 2, 3, 4]);
        source.is_cancelled.store(true, Ordering::Relaxed);
        assert_eq!(source.read_array::<2>(0), None);
        assert!(source.failed());
    }
}
