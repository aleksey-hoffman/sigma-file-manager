// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it, vi } from 'vitest';
import type { DirEntry } from '@/types/dir-entry';
import {
  getFileBrowserEntryOrder,
  getFileBrowserEntrySections,
  groupFileBrowserEntries,
} from '../file-browser-entry-groups';
import { sortFileBrowserEntries } from '../utils/file-browser-sort';

function createEntry(name: string, overrides: Partial<DirEntry> = {}): DirEntry {
  const isDirectory = overrides.is_dir ?? false;

  return {
    name,
    ext: null,
    path: `C:/items/${name}`,
    size: 0,
    item_count: null,
    modified_time: 0,
    accessed_time: 0,
    created_time: 0,
    mime: null,
    is_file: !isDirectory,
    is_dir: isDirectory,
    is_symlink: false,
    is_hidden: false,
    ...overrides,
  };
}

describe('file browser entry groups', () => {
  it('groups entries in the same order used by the grid view', () => {
    const entries = [
      createEntry('archive.zip', { ext: 'zip' }),
      createEntry('photo.png', { ext: 'png' }),
      createEntry('clips', {
        is_dir: true,
        is_file: false,
      }),
      createEntry('movie.mp4', { ext: 'mp4' }),
      createEntry('notes.txt', { ext: 'txt' }),
      createEntry('screenshot.JPG', { ext: 'JPG' }),
    ];

    const groupedEntries = groupFileBrowserEntries(entries);

    expect(groupedEntries.dirs.map(entry => entry.name)).toEqual(['clips']);
    expect(groupedEntries.images.map(entry => entry.name)).toEqual(['photo.png', 'screenshot.JPG']);
    expect(groupedEntries.videos.map(entry => entry.name)).toEqual(['movie.mp4']);
    expect(groupedEntries.others.map(entry => entry.name)).toEqual(['archive.zip', 'notes.txt']);
  });

  it('returns the flattened visual order for grid range selection', () => {
    const entries = [
      createEntry('document.pdf', { ext: 'pdf' }),
      createEntry('image.webp', { ext: 'webp' }),
      createEntry('folder', {
        is_dir: true,
        is_file: false,
      }),
      createEntry('video.webm', { ext: 'webm' }),
      createEntry('readme.md', { ext: 'md' }),
    ];

    expect(getFileBrowserEntryOrder(entries, 'kind').map(entry => entry.name)).toEqual([
      'folder',
      'image.webp',
      'video.webm',
      'document.pdf',
      'readme.md',
    ]);
  });

  it('sorts entries within each grid section group', () => {
    const entries = [
      createEntry('zebra.png', { ext: 'png' }),
      createEntry('alpha.png', { ext: 'png' }),
      createEntry('folder-b', {
        is_dir: true,
        is_file: false,
      }),
      createEntry('folder-a', {
        is_dir: true,
        is_file: false,
      }),
      createEntry('notes.txt', { ext: 'txt' }),
    ];
    const sortedEntries = sortFileBrowserEntries(entries, 'name', 'asc');
    const groupedEntries = groupFileBrowserEntries(sortedEntries);

    expect(groupedEntries.dirs.map(entry => entry.name)).toEqual(['folder-a', 'folder-b']);
    expect(groupedEntries.images.map(entry => entry.name)).toEqual(['alpha.png', 'zebra.png']);
    expect(groupedEntries.others.map(entry => entry.name)).toEqual(['notes.txt']);
  });

  it('uses section grouping order instead of flat sorted order for grid navigation', () => {
    const sortedEntries = sortFileBrowserEntries([
      createEntry('photo.png', { ext: 'png' }),
      createEntry('clips', {
        is_dir: true,
        is_file: false,
      }),
      createEntry('notes.txt', { ext: 'txt' }),
    ], 'name', 'asc');

    expect(sortedEntries.map(entry => entry.name)).toEqual(['clips', 'notes.txt', 'photo.png']);
    expect(getFileBrowserEntryOrder(sortedEntries, 'kind').map(entry => entry.name)).toEqual([
      'clips',
      'photo.png',
      'notes.txt',
    ]);
  });

  it('keeps sorted order when grouping is none', () => {
    const entries = [
      createEntry('notes.txt', { ext: 'txt' }),
      createEntry('clips', {
        is_dir: true,
        is_file: false,
      }),
      createEntry('photo.png', { ext: 'png' }),
    ];

    expect(getFileBrowserEntryOrder(entries, 'none').map(entry => entry.name)).toEqual([
      'notes.txt',
      'clips',
      'photo.png',
    ]);
  });

  it('uses kind groups for list and grid', () => {
    const entries = [
      createEntry('photo.png', { ext: 'png' }),
      createEntry('clips', {
        is_dir: true,
        is_file: false,
      }),
      createEntry('notes.txt', { ext: 'txt' }),
    ];

    expect(getFileBrowserEntryOrder(entries, 'kind').map(entry => entry.name)).toEqual([
      'clips',
      'photo.png',
      'notes.txt',
    ]);
    expect(getFileBrowserEntryOrder(entries, 'kind').map(entry => entry.name)).toEqual([
      'clips',
      'photo.png',
      'notes.txt',
    ]);
  });

  it('starts the week at local midnight even if the clocks change later in the week', () => {
    vi.stubEnv('TZ', 'Asia/Jerusalem');

    try {
      // The offset changed from +02 to +03 on Friday, March 27.
      const now = Date.parse('2026-03-28T12:00:00+03:00');
      const monday = Date.parse('2026-03-23T00:00:00+02:00');
      const sundayFile = createEntry('sunday', { modified_time: monday - 1 });
      const mondayFile = createEntry('monday', { modified_time: monday });
      const sections = getFileBrowserEntrySections([sundayFile, mondayFile], 'modified', { now });

      expect(sections.map(section => [section.id, section.entries])).toEqual([
        ['thisWeek', [mondayFile]],
        ['thisMonth', [sundayFile]],
      ]);
    }
    finally {
      vi.unstubAllEnvs();
    }
  });

  it('puts directories first inside each modified section', () => {
    const now = new Date(2026, 5, 10, 15).getTime();
    const entries = [
      createEntry('notes.txt', {
        ext: 'txt',
        modified_time: new Date(2026, 5, 10, 9).getTime(),
      }),
      createEntry('docs', {
        is_dir: true,
        is_file: false,
        modified_time: new Date(2026, 5, 10, 8).getTime(),
      }),
      createEntry('archive.zip', {
        ext: 'zip',
        modified_time: new Date(2026, 4, 2, 8).getTime(),
      }),
      createEntry('1-readme.txt', { ext: 'txt' }),
      createEntry('clips', {
        is_dir: true,
        is_file: false,
      }),
      createEntry('photo.png', { ext: 'png' }),
    ];

    expect(getFileBrowserEntrySections(entries, 'modified', { now }).map(section => ({
      id: section.id,
      names: section.entries.map(entry => entry.name),
    }))).toEqual([
      {
        id: 'today',
        names: ['docs', 'notes.txt'],
      },
      {
        id: 'older',
        names: ['clips', 'archive.zip', '1-readme.txt', 'photo.png'],
      },
    ]);
  });
});
