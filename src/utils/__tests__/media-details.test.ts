// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import type { DirEntry } from '@/types/dir-entry';
import type { MediaDetails } from '@/types/media-details';
import {
  canHaveMediaDetails,
  canHaveMediaDuration,
  formatMediaBitrate,
  formatMediaDuration,
  getMediaDetailRows,
  getMediaSortValue,
} from '@/utils/media-details';

function translate(key: string, values: Record<string, unknown> = {}): string {
  return [key.replace('mediaDetails.', '').replace('units.', ''), ...Object.values(values)].join(' ');
}

function createDetails(overrides: Partial<MediaDetails>): MediaDetails {
  return {
    kind: 'image',
    width: null,
    height: null,
    bitDepth: null,
    dpi: null,
    camera: null,
    lens: null,
    exposureTime: null,
    aperture: null,
    iso: null,
    focalLength: null,
    focalLength35mm: null,
    takenAt: null,
    location: null,
    duration: null,
    frameRate: null,
    videoCodec: null,
    audioCodec: null,
    bitrate: null,
    sampleRate: null,
    channels: null,
    title: null,
    artist: null,
    album: null,
    track: null,
    trackCount: null,
    year: null,
    ...overrides,
  };
}

function createEntry(name: string, overrides: Partial<DirEntry> = {}): DirEntry {
  return {
    name,
    ext: name.split('.')[1] ?? null,
    path: `/${name}`,
    size: 1,
    item_count: null,
    modified_time: 1,
    accessed_time: 0,
    created_time: 0,
    mime: null,
    is_file: true,
    is_dir: false,
    is_symlink: false,
    is_hidden: false,
    ...overrides,
  };
}

function getRows(details: Partial<MediaDetails>): string[] {
  return getMediaDetailRows(createDetails(details), 'en', translate)
    .map(row => 'parts' in row ? `${row.title}: ${row.parts.join(', ')}` : `${row.title}: date`);
}

describe('media details', () => {
  it('knows which files to read', () => {
    expect(canHaveMediaDetails(createEntry('a.HEIC'))).toBe(true);
    expect(canHaveMediaDetails(createEntry('a.mkv'))).toBe(true);
    expect(canHaveMediaDetails(createEntry('script.ts'))).toBe(false);
    expect(canHaveMediaDetails(createEntry('README'))).toBe(false);
    expect(canHaveMediaDetails(createEntry('photos.jpg', {
      is_file: false,
      is_dir: true,
    }))).toBe(false);
    expect(canHaveMediaDuration(createEntry('a.jpg'))).toBe(false);
    expect(canHaveMediaDuration(createEntry('a.mp3'))).toBe(true);
  });

  it('never reads a file that is only in the cloud', () => {
    expect(canHaveMediaDetails(createEntry('a.jpg', { is_online_only: true }))).toBe(false);
  });

  it('formats durations and bitrates', () => {
    expect(formatMediaDuration(0.2)).toBe('0:01');
    expect(formatMediaDuration(59.6)).toBe('1:00');
    expect(formatMediaDuration(3725)).toBe('1:02:05');
    expect(formatMediaBitrate(128_000, 'en', translate)).toBe('kbps 128');
    expect(formatMediaBitrate(1_740_000, 'de', translate)).toBe('mbps 1,7');
    expect(formatMediaBitrate(128_000, 'ch', translate)).toBe('kbps 128');
  });

  it('describes a photo', () => {
    expect(getRows({
      width: 4000,
      height: 3000,
      takenAt: '2024-05-01T10:20:30',
      camera: 'Canon EOS R6',
      exposureTime: 0.004,
      aperture: 2.8,
      iso: 400,
      focalLength: 50,
      focalLength35mm: 75,
      location: {
        latitude: 48.5,
        longitude: -2.25,
      },
    })).toEqual([
      'dimensions: 4000 × 3000, megapixels 12',
      'dateTaken: date',
      'camera: Canon EOS R6',
      'exposure: seconds 1/250, f/2.8, ISO\u00A0400',
      'focalLength: focalLengthWithEquivalent 50 75',
      'location: 48.50000, -2.25000',
    ]);
    expect(getRows({ exposureTime: 2.5 })).toEqual(['exposure: seconds 2.5']);
  });

  it('describes a song', () => {
    expect(getRows({
      kind: 'audio',
      title: 'Song',
      track: 3,
      trackCount: 12,
      duration: 200,
      channels: 6,
      sampleRate: 44100,
    })).toEqual(['title: Song', 'track: 3 / 12', 'duration: 3:20', 'sampleRate: kilohertz 44.1', 'channels: 5.1']);
  });

  it('has no rows without details', () => {
    expect(getRows({})).toEqual([]);
  });

  it('compares pictures by their area', () => {
    expect(getMediaSortValue(createDetails({
      width: 20,
      height: 10,
    }), 'dimensions')).toBe(200);
    expect(getMediaSortValue(null, 'camera')).toBeNull();
    expect(getMediaSortValue(createDetails({ takenAt: '2024-05-01T00:00:00Z' }), 'dateTaken'))
      .toBe(Date.UTC(2024, 4, 1));
  });
});
