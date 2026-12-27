// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { FILE_EXTENSIONS } from '@/constants';

export const FILE_KINDS = [
  'image',
  'video',
  'audio',
  'document',
  'archive',
  'code',
  'app',
  'font',
] as const;

export type FileKind = typeof FILE_KINDS[number];

/**
 * `FILE_EXTENSIONS` lists the images and videos the app can preview. A kind also covers
 * the formats it can only name.
 */
export const FILE_KIND_EXTENSIONS: Record<FileKind, readonly string[]> = {
  image: [
    ...FILE_EXTENSIONS.IMAGE,
    'heic', 'heif', 'avif', 'jfif', 'jxl', 'psd', 'ai', 'xcf', 'tga', 'cur', 'icns',
  ],
  video: [...FILE_EXTENSIONS.VIDEO, 'm2ts', 'mts', 'vob', '3gp', 'ogv'],
  audio: [...FILE_EXTENSIONS.AUDIO, 'aiff', 'aif', 'alac', 'ape', 'mid', 'midi', 'amr', 'mka'],
  document: [
    ...FILE_EXTENSIONS.DOCUMENT,
    'docm', 'dotx', 'xlsm', 'xlsb', 'pptm', 'ppsx', 'pps', 'tex', 'xps', 'djvu', 'mobi', 'azw3', 'fb2',
  ],
  archive: [...FILE_EXTENSIONS.ARCHIVE, 'tgz', 'tbz2', 'txz', 'zst', 'lz', 'lzma', 'lz4', 'cab'],
  code: [
    ...FILE_EXTENSIONS.CODE,
    'mjs', 'cjs', 'mts', 'cts', 'svelte', 'cc', 'cxx', 'hpp', 'hh', 'm', 'mm', 'dart', 'lua', 'pl', 'r',
    'scala', 'zig', 'ex', 'exs', 'erl', 'hs', 'clj', 'fs', 'vb', 'asm', 'ipynb', 'htm', 'psm1',
  ],
  app: ['exe', 'msi', 'msix', 'appx', 'appimage', 'deb', 'rpm', 'dmg', 'pkg', 'app', 'apk', 'bat', 'cmd', 'jar'],
  font: ['ttf', 'otf', 'ttc', 'woff', 'woff2', 'fon', 'eot'],
};
