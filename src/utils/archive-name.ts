// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

/** Longer extensions come first, so `photos.tar.gz` isn't taken for a compressed `photos.tar`. */
const ARCHIVE_EXTENSIONS = [
  'tar.gz',
  'tar.bz2',
  'tar.xz',
  'tar.zst',
  'tgz',
  'tbz2',
  'tbz',
  'txz',
  'tzst',
  'tar',
  'zip',
  '7z',
  'rar',
  'gz',
  'bz2',
  'xz',
  'zst',
];

export type CompressFormat = 'zip' | '7z' | 'tar.gz';

/** In the order in which they are offered. */
export const COMPRESS_FORMATS: CompressFormat[] = ['zip', '7z', 'tar.gz'];

function findArchiveExtension(name: string): string | undefined {
  const lowerCaseName = name.toLowerCase();

  return ARCHIVE_EXTENSIONS.find(extension => (
    lowerCaseName.length > extension.length + 1 && lowerCaseName.endsWith(`.${extension}`)
  ));
}

/** Documents like docx, jar or epub are zip files too, but they have a program of their own. */
export function isArchiveFileName(name: string): boolean {
  return findArchiveExtension(name) !== undefined;
}

export function getArchiveNameStem(name: string): string {
  const extension = findArchiveExtension(name);
  return extension ? name.slice(0, -extension.length - 1) : name;
}

/** An archive that is saved under a name without a known extension becomes a zip. */
export function ensureCompressExtension(path: string): string {
  const isKnown = [...COMPRESS_FORMATS, 'tgz'].some(extension => path.toLowerCase().endsWith(`.${extension}`));
  return isKnown ? path : `${path}.zip`;
}
