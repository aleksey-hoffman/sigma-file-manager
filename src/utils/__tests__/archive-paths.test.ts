// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { beforeEach, describe, expect, it } from 'vitest';
import type { DirContents, DirEntry } from '@/types/dir-entry';
import {
  getContainingArchive,
  getFolderOnDisk,
  isArchiveEntry,
  isArchiveLocation,
  isInsideArchive,
  rememberArchiveListing,
} from '@/utils/archive-paths';
import { hasVirtualOrTrashedEntry, isActionBlockedByEntryPolicy } from '@/utils/entry-action-policy';
import { getKnownDirSizeBytes } from '@/utils/dir-size-display';

function listing(path: string, archivePath?: string): DirContents {
  return {
    path,
    entries: [],
    archive: archivePath
      ? {
          archivePath,
          innerPath: '',
          needsPassword: false,
        }
      : null,
  } as unknown as DirContents;
}

function entry(path: string, isDir = false): DirEntry {
  return {
    path,
    is_dir: isDir,
    is_file: !isDir,
    size: 7,
  } as DirEntry;
}

describe('paths inside of archives', () => {
  beforeEach(() => {
    rememberArchiveListing(listing('/files/photos.zip', '/files/photos.zip'));
  });

  it('knows an archive only after it was opened', () => {
    expect(isArchiveLocation('/files/other.zip')).toBe(false);
    expect(isInsideArchive('/files/other.zip/a.txt')).toBe(false);
    expect(isArchiveLocation('/files/photos.zip.d')).toBe(false);
  });

  it('tells the archive file from what is inside', () => {
    expect(isInsideArchive('/files/photos.zip')).toBe(false);
    expect(isArchiveLocation('/files/photos.zip')).toBe(true);
    expect(isInsideArchive('/files/photos.zip/2024')).toBe(true);
    expect(getContainingArchive('/files/photos.zip/2024/a.png')).toBe('/files/photos.zip');
    expect(isArchiveEntry(entry('/files/photos.zip'))).toBe(false);
    expect(isArchiveEntry(entry('/files/photos.zip', true))).toBe(true);
  });

  it('gives the folder of the archive to what needs a real folder', () => {
    expect(getFolderOnDisk('/files/photos.zip/2024')).toBe('/files');
    expect(getFolderOnDisk('/files/out')).toBe('/files/out');
  });

  it('forgets an archive that was replaced by a folder', () => {
    rememberArchiveListing(listing('/files/photos.zip'));
    expect(isArchiveLocation('/files/photos.zip/2024')).toBe(false);
  });

  it('allows reading and copying, but no changes', () => {
    const entries = [entry('/files/photos.zip/a.png')];

    for (const action of ['rename', 'cut', 'paste', 'delete', 'delete-permanently', 'toggle-favorite', 'edit-tags', 'share'] as const) {
      expect(isActionBlockedByEntryPolicy(action, entries, 'linux'), action).toBe(true);
    }

    for (const action of ['copy', 'open-with', 'quick-view', 'open-in-new-tab', 'copy-path'] as const) {
      expect(isActionBlockedByEntryPolicy(action, entries, 'linux'), action).toBe(false);
    }

    expect(isActionBlockedByEntryPolicy('delete', [entry('/files/photos.zip')], 'linux')).toBe(false);
    expect(hasVirtualOrTrashedEntry(entries)).toBe(true);
  });

  it('takes the size of a folder from the listing', () => {
    expect(getKnownDirSizeBytes(entry('/files/photos.zip/2024', true))).toBe(7);
    expect(getKnownDirSizeBytes(entry('/files/2024', true))).toBeNull();
  });
});
