// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { ensureCompressExtension, getArchiveNameStem, isArchiveFileName } from '../archive-name';

describe('archive names', () => {
  it('recognises archives by the whole extension', () => {
    for (const name of ['a.zip', 'A.ZIP', 'a.7z', 'a.rar', 'a.tar', 'a.tar.gz', 'a.tgz', 'a.tar.zst', 'notes.txt.gz']) {
      expect(isArchiveFileName(name), name).toBe(true);
    }
  });

  it('leaves documents that are zip files inside to their own programs', () => {
    for (const name of ['a.docx', 'a.xlsx', 'a.jar', 'a.apk', 'a.epub', 'zip', '.zip', 'a.zip.txt']) {
      expect(isArchiveFileName(name), name).toBe(false);
    }
  });

  it('removes the whole extension', () => {
    expect(getArchiveNameStem('photos.tar.gz')).toBe('photos');
    expect(getArchiveNameStem('photos.v2.TGZ')).toBe('photos.v2');
    expect(getArchiveNameStem('notes.txt.gz')).toBe('notes.txt');
    expect(getArchiveNameStem('photos')).toBe('photos');
  });

  it('saves a name without a known extension as zip', () => {
    expect(ensureCompressExtension('/a/photos')).toBe('/a/photos.zip');
    expect(ensureCompressExtension('/a/photos.v2')).toBe('/a/photos.v2.zip');
    expect(ensureCompressExtension('/a/photos.TAR.GZ')).toBe('/a/photos.TAR.GZ');
    expect(ensureCompressExtension('/a/photos.7z')).toBe('/a/photos.7z');
  });
});
