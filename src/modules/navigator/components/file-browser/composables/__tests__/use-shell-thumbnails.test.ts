// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import type { DirEntry } from '@/types/dir-entry';

const mockInvoke = vi.hoisted(() => vi.fn());

vi.mock('@tauri-apps/api/core', () => ({
  convertFileSrc: (path: string) => `asset://${path}`,
  invoke: (...args: unknown[]) => mockInvoke(...args),
}));

import { useShellThumbnails } from '../use-shell-thumbnails';

type FinishThumbnail = (thumbnailPath: string) => void;

const finishThumbnailByPath = new Map<string, FinishThumbnail>();

function createEntry(fileName: string): DirEntry {
  return {
    name: fileName,
    ext: fileName.split('.').pop() ?? null,
    path: `C:/files/${fileName}`,
    size: 4096,
    item_count: null,
    modified_time: 123,
    accessed_time: 123,
    created_time: 123,
    mime: null,
    is_file: true,
    is_dir: false,
    is_symlink: false,
    is_hidden: false,
  };
}

async function finishThumbnail(entry: DirEntry): Promise<void> {
  await vi.waitFor(() => expect(finishThumbnailByPath.has(entry.path)).toBe(true));
  finishThumbnailByPath.get(entry.path)?.(`${entry.path}.png`);
}

beforeEach(() => {
  finishThumbnailByPath.clear();
  mockInvoke.mockReset();
  mockInvoke.mockImplementation((command: string, args: {
    path: string;
    extension: string;
  }) => command === 'has_shell_thumbnail_handler'
    ? Promise.resolve(args.extension !== 'txt')
    : new Promise<string>(resolve => finishThumbnailByPath.set(args.path, resolve)));
});

describe('useShellThumbnails', () => {
  it('gets past files without a thumbnail handler to the ones that have it', async () => {
    const { getShellThumbnail } = useShellThumbnails();
    const textEntries = ['1.txt', '2.txt', '3.txt'].map(createEntry);
    const photo = createEntry('photo.heic');

    [...textEntries, photo].forEach(getShellThumbnail);
    await finishThumbnail(photo);

    await vi.waitFor(() => expect(getShellThumbnail(photo)).toBe('asset://C:/files/photo.heic.png'));
    expect([...finishThumbnailByPath.keys()]).toEqual([photo.path]);
  });

  it('does not request thumbnails of cards that left the view while waiting', async () => {
    const { getShellThumbnail, cancelShellThumbnail } = useShellThumbnails();
    const entries = ['1.psd', '2.psd', '3.psd', '4.psd'].map(createEntry);

    entries.forEach(getShellThumbnail);
    cancelShellThumbnail(entries[2]);
    await finishThumbnail(entries[0]);
    await finishThumbnail(entries[1]);
    await finishThumbnail(entries[3]);

    expect(finishThumbnailByPath.has(entries[2].path)).toBe(false);
  });

  it('loads the next folder while the previous one still waits for slow handlers', async () => {
    const { getShellThumbnail, clearThumbnails } = useShellThumbnails();
    const slowEntries = ['1.psd', '2.psd'].map(createEntry);
    const nextEntry = createEntry('next.psd');

    slowEntries.forEach(getShellThumbnail);
    await vi.waitFor(() => expect(finishThumbnailByPath.size).toBe(2));
    clearThumbnails();
    getShellThumbnail(nextEntry);
    await finishThumbnail(nextEntry);

    await vi.waitFor(() => expect(getShellThumbnail(nextEntry)).toBe('asset://C:/files/next.psd.png'));
  });
});
