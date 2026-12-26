// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { DirEntry } from '@/types/dir-entry';
import { RAW_IMAGE_EXTENSIONS } from '@/constants';
import { getPlatformInfo } from '@/utils/platform-info';

const ORIGINAL_ONLY_IMAGE_EXTENSIONS = new Set(['svg']);
const RAW_IMAGE_EXTENSION_SET = new Set(RAW_IMAGE_EXTENSIONS);
const TIFF_IMAGE_EXTENSIONS = new Set(['tif', 'tiff']);

export function shouldAlwaysUseOriginalImageEntry(entry: DirEntry): boolean {
  const extension = entry.ext?.toLowerCase();

  return extension ? ORIGINAL_ONLY_IMAGE_EXTENSIONS.has(extension) : false;
}

export function isRawImageExtension(extension: string | null | undefined): boolean {
  return extension ? RAW_IMAGE_EXTENSION_SET.has(extension.toLowerCase()) : false;
}

/** Formats that the webview cannot decode, so the backend converts them. WebKit on macOS decodes TIFF. */
export function needsConvertedImageView(extension: string | null | undefined): boolean {
  if (extension && TIFF_IMAGE_EXTENSIONS.has(extension.toLowerCase())) {
    return !getPlatformInfo().isMacos;
  }

  return isRawImageExtension(extension);
}

export function shouldUseImageThumbnail(entry: DirEntry, preferOriginal: boolean): boolean {
  if (needsConvertedImageView(entry.ext)) {
    return true;
  }

  return !preferOriginal && !shouldAlwaysUseOriginalImageEntry(entry);
}

export function resolveImageDisplaySrc(options: {
  entry: DirEntry;
  preferOriginal: boolean;
  originalSrc: string;
  maxDimension: number;
  getThumbnail: (entry: DirEntry, maxDimension: number) => string | undefined;
}): string | undefined {
  const {
    entry,
    preferOriginal,
    originalSrc,
    maxDimension,
    getThumbnail,
  } = options;

  if (!shouldUseImageThumbnail(entry, preferOriginal)) {
    return originalSrc;
  }

  return getThumbnail(entry, maxDimension);
}
