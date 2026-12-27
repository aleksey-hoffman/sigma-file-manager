// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { FILE_EXTENSIONS } from '@/constants';
import type { DirEntry } from '@/types/dir-entry';
import { isInsideArchive } from '@/utils/archive-paths';
import type { MediaDetails } from '@/types/media-details';
import type { MediaListColumnId } from '@/types/user-settings';
import { getNumberFormatLocale } from '@/utils/date-time';

type Translate = (key: string, values?: Record<string, unknown>) => string;

export type MediaDetailRow = {
  title: string;
  /** Kept apart, because a row with units in a right-to-left language would mix up their order. */
  parts: string[];
  isLeftToRight?: boolean;
} | {
  title: string;
  dateTimestamp: number;
};

export const MEDIA_LIST_COLUMN_IDS: readonly MediaListColumnId[] = [
  'dimensions',
  'duration',
  'dateTaken',
  'camera',
  'artist',
  'album',
  'bitrate',
];

// Windows knows more formats than the app reads itself. The rest of them only costs a look at the first bytes.
const TIMED_MEDIA_EXTENSIONS = new Set([
  ...FILE_EXTENSIONS.VIDEO,
  ...FILE_EXTENSIONS.AUDIO,
  '3g2', '3gp', 'asf', 'divx', 'f4v', 'm2ts', 'mts', 'ogv', 'qt', 'vob',
  'aif', 'aifc', 'aiff', 'alac', 'm4b', 'm4r', 'mka', 'mp2', 'oga', 'spx', 'wave',
]);
const PICTURE_EXTENSIONS = new Set([
  ...FILE_EXTENSIONS.IMAGE,
  'avif', 'dib', 'heic', 'heif', 'hif', 'jfif', 'jpe', 'pef', 'psb', 'psd',
]);

export function isMediaListColumnId(columnId: string | null): columnId is MediaListColumnId {
  return MEDIA_LIST_COLUMN_IDS.some(mediaColumnId => mediaColumnId === columnId);
}

function hasReadableExtension(entry: DirEntry, extensions: Set<string>): boolean {
  return entry.is_file
    && !entry.is_online_only
    && entry.ext !== null
    && extensions.has(entry.ext.toLowerCase())
    && !isInsideArchive(entry.path);
}

export function canHaveMediaDuration(entry: DirEntry): boolean {
  return hasReadableExtension(entry, TIMED_MEDIA_EXTENSIONS);
}

export function canHaveMediaDetails(entry: DirEntry): boolean {
  return canHaveMediaDuration(entry) || hasReadableExtension(entry, PICTURE_EXTENSIONS);
}

export function getMediaDateTimestamp(details: MediaDetails): number {
  return details.takenAt ? Date.parse(details.takenAt) || 0 : 0;
}

function getArea(details: MediaDetails): number | null {
  return details.width && details.height ? details.width * details.height : null;
}

export function getMediaSortValue(
  details: MediaDetails | null | undefined,
  column: MediaListColumnId,
): number | string | null {
  if (!details) {
    return null;
  }

  switch (column) {
    case 'dimensions':
      return getArea(details);
    case 'dateTaken':
      return getMediaDateTimestamp(details) || null;
    default:
      return details[column];
  }
}

function formatNumber(value: number, locale: string, maximumFractionDigits = 0): string {
  return new Intl.NumberFormat(getNumberFormatLocale(locale), {
    maximumFractionDigits,
    numberingSystem: 'latn',
    useGrouping: false,
  }).format(value);
}

function toTwoDigits(value: number): string {
  return String(value).padStart(2, '0');
}

export function formatMediaDuration(seconds: number): string {
  const totalSeconds = Math.max(seconds > 0 ? 1 : 0, Math.round(seconds));
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor(totalSeconds % 3600 / 60);

  return hours > 0
    ? `${hours}:${toTwoDigits(minutes)}:${toTwoDigits(totalSeconds % 60)}`
    : `${minutes}:${toTwoDigits(totalSeconds % 60)}`;
}

export function formatMediaDimensions(details: MediaDetails): string | null {
  return details.width && details.height ? `${details.width} × ${details.height}` : null;
}

export function formatMediaBitrate(bitsPerSecond: number, locale: string, translate: Translate): string {
  return bitsPerSecond >= 1_000_000
    ? translate('mediaDetails.units.mbps', { value: formatNumber(bitsPerSecond / 1_000_000, locale, 1) })
    : translate('mediaDetails.units.kbps', { value: formatNumber(Math.max(bitsPerSecond / 1000, 1), locale) });
}

function formatMegapixels(details: MediaDetails, locale: string, translate: Translate): string | null {
  const megapixels = (getArea(details) ?? 0) / 1_000_000;

  return megapixels >= 0.1
    ? translate('mediaDetails.units.megapixels', {
        value: formatNumber(megapixels, locale, megapixels < 10 ? 1 : 0),
      })
    : null;
}

function getExposureParts(details: MediaDetails, locale: string, translate: Translate): string[] {
  const { exposureTime, aperture, iso } = details;
  const parts: string[] = [];

  if (exposureTime) {
    const value = exposureTime < 0.3
      ? `1/${Math.round(1 / exposureTime)}`
      : formatNumber(exposureTime, locale, 1);

    parts.push(translate('mediaDetails.units.seconds', { value }));
  }

  if (aperture) {
    parts.push(`f/${formatNumber(aperture, locale, 1)}`);
  }

  if (iso) {
    parts.push(`ISO\u00A0${iso}`);
  }

  return parts;
}

function formatFocalLength(details: MediaDetails, locale: string, translate: Translate): string | null {
  const { focalLength, focalLength35mm } = details;

  if (!focalLength) {
    return null;
  }

  const value = formatNumber(focalLength, locale, 1);

  return focalLength35mm && Math.abs(focalLength35mm - focalLength) >= 1
    ? translate('mediaDetails.focalLengthWithEquivalent', {
        value,
        equivalent: formatNumber(focalLength35mm, locale),
      })
    : translate('mediaDetails.units.millimeters', { value });
}

function formatChannels(channels: number, locale: string, translate: Translate): string {
  switch (channels) {
    case 1:
      return translate('mediaDetails.mono');
    case 2:
      return translate('mediaDetails.stereo');
    case 6:
      return '5.1';
    case 8:
      return '7.1';
    default:
      return formatNumber(channels, locale);
  }
}

export function getMediaColumnText(
  details: MediaDetails | null | undefined,
  column: Exclude<MediaListColumnId, 'dateTaken'>,
  locale: string,
  translate: Translate,
): string | null {
  if (!details) {
    return null;
  }

  switch (column) {
    case 'dimensions':
      return formatMediaDimensions(details);
    case 'duration':
      return details.duration === null ? null : formatMediaDuration(details.duration);
    case 'bitrate':
      return details.bitrate === null ? null : formatMediaBitrate(details.bitrate, locale, translate);
    default:
      return details[column];
  }
}

/** The details in the order that makes sense for the kind of file. */
export function getMediaDetailRows(details: MediaDetails, locale: string, translate: Translate): MediaDetailRow[] {
  const rows: MediaDetailRow[] = [];
  const isImage = details.kind === 'image';
  const dateTimestamp = getMediaDateTimestamp(details);

  function addText(key: string, ...values: Array<string | null>) {
    const parts = values.filter(value => value !== null);

    if (parts.length > 0) {
      rows.push({
        title: translate(`mediaDetails.${key}`),
        parts,
      });
    }
  }

  function addTechnicalText(key: string, value: string | null) {
    if (value) {
      rows.push({
        title: translate(`mediaDetails.${key}`),
        parts: [value],
        isLeftToRight: true,
      });
    }
  }

  addText('title', details.title);
  addText('artist', details.artist);
  addText('album', details.album);
  addTechnicalText('track', details.track
    ? [details.track, details.trackCount].filter(Boolean).join(' / ')
    : null);
  addTechnicalText('year', details.year ? String(details.year) : null);
  addTechnicalText('duration', details.duration === null ? null : formatMediaDuration(details.duration));
  addText(
    'dimensions',
    formatMediaDimensions(details),
    isImage ? formatMegapixels(details, locale, translate) : null,
  );

  if (dateTimestamp) {
    rows.push({
      title: translate('mediaDetails.dateTaken'),
      dateTimestamp,
    });
  }

  addText('camera', details.camera);
  addText('lens', details.lens);
  addText('exposure', ...getExposureParts(details, locale, translate));
  addText('focalLength', formatFocalLength(details, locale, translate));
  addTechnicalText('location', details.location
    ? `${details.location.latitude.toFixed(5)}, ${details.location.longitude.toFixed(5)}`
    : null);
  addText('frameRate', details.frameRate
    ? translate('mediaDetails.units.framesPerSecond', { value: formatNumber(details.frameRate, locale, 2) })
    : null);
  addTechnicalText('videoCodec', details.videoCodec);
  addTechnicalText('audioCodec', details.audioCodec);
  addText('bitrate', details.bitrate ? formatMediaBitrate(details.bitrate, locale, translate) : null);
  addText('sampleRate', details.sampleRate
    ? translate('mediaDetails.units.kilohertz', { value: formatNumber(details.sampleRate / 1000, locale, 1) })
    : null);
  addText('channels', details.channels ? formatChannels(details.channels, locale, translate) : null);
  addText('colorDepth', details.bitDepth
    ? translate('mediaDetails.units.bits', { value: formatNumber(details.bitDepth, locale) })
    : null);
  addText('resolution', details.dpi
    ? translate('mediaDetails.units.dpi', { value: formatNumber(details.dpi, locale) })
    : null);

  return rows;
}
