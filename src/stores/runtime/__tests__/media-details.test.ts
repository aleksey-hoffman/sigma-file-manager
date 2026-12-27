// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { createPinia, setActivePinia } from 'pinia';
import type { DirEntry } from '@/types/dir-entry';

const invokeMock = vi.hoisted(() => vi.fn());

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));

import { useMediaDetailsStore } from '@/stores/runtime/media-details';

function createEntry(name: string, overrides: Partial<DirEntry> = {}): DirEntry {
  return {
    name,
    ext: name.split('.')[1] ?? null,
    path: `/photos/${name}`,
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

function createResult(camera: string | null, isRead = true) {
  return {
    isRead,
    details: camera ? { camera } : null,
  };
}

const photo = createEntry('a.jpg');

describe('media details store', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    invokeMock.mockReset();
    vi.useRealTimers();
  });

  it('reads a file again only after it has changed', async () => {
    const store = useMediaDetailsStore();
    invokeMock.mockResolvedValue([createResult('Canon')]);
    expect(store.getDetails(photo)).toBeUndefined();

    await store.requestDetails([photo, createEntry('notes.txt')], { isBackground: false }).finished;
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock.mock.calls[0][1].paths).toEqual(['/photos/a.jpg']);
    expect(store.getDetails(photo)?.camera).toBe('Canon');

    await store.requestDetails([photo], { isBackground: false }).finished;
    expect(invokeMock).toHaveBeenCalledTimes(1);

    const changedPhoto = createEntry('a.jpg', { modified_time: 2 });
    expect(store.getDetails(changedPhoto)?.camera).toBe('Canon');
    expect(store.needsDetails(changedPhoto)).toBe(true);
  });

  it('forgets the files that a cancelled request did not read', async () => {
    const store = useMediaDetailsStore();
    const otherPhoto = createEntry('b.jpg');
    let resolve!: (value: unknown) => void;
    invokeMock.mockReturnValueOnce(new Promise((resolvePromise) => {
      resolve = resolvePromise;
    })).mockResolvedValue(undefined);

    const request = store.requestDetails([photo, otherPhoto], { isBackground: true });
    request.cancel();
    expect(invokeMock).toHaveBeenLastCalledWith('cancel_media_details', {
      requestId: invokeMock.mock.calls[0][1].requestId,
    });

    resolve([createResult('Canon'), createResult(null, false)]);
    expect(await request.finished).toBe(1);
    expect(store.needsDetails(photo)).toBe(false);
    expect(store.needsDetails(otherPhoto)).toBe(true);
    expect(store.getDetails(otherPhoto)).toBeUndefined();
  });

  it('tries an unreadable file again after a while', async () => {
    vi.useFakeTimers();
    const store = useMediaDetailsStore();
    invokeMock.mockResolvedValue([createResult(null, false)]);

    await store.requestDetails([photo], { isBackground: false }).finished;
    expect(store.getDetails(photo)).toBeNull();
    expect(store.needsDetails(photo)).toBe(false);

    vi.advanceTimersByTime(20_000);
    expect(store.needsDetails(photo)).toBe(true);
  });

  it('does not sort by a part of the folder', async () => {
    const store = useMediaDetailsStore();
    invokeMock.mockResolvedValue([createResult('Canon')]);
    await store.requestDetails([photo], { isBackground: true }).finished;
    expect(store.getDetailsForSorting(photo)).toBeNull();

    const revision = store.sortRevision;
    store.setReadyForSorting([photo]);
    expect(store.getDetailsForSorting(photo)?.camera).toBe('Canon');
    expect(store.sortRevision).toBe(revision + 1);
  });

  it('keeps the details of a renamed file', async () => {
    const store = useMediaDetailsStore();
    invokeMock.mockResolvedValue([createResult('Canon')]);
    await store.requestDetails([photo], { isBackground: false }).finished;

    store.remapPaths([{
      from: '/photos/a.jpg',
      to: '/photos/c.jpg',
    }]);
    expect(store.getDetails(createEntry('c.jpg'))?.camera).toBe('Canon');
    expect(store.needsDetails(createEntry('c.jpg'))).toBe(false);
  });

  it('keeps a sorted folder that is larger than the cache', async () => {
    const store = useMediaDetailsStore();
    const photos = Array.from({ length: 21_000 }, (_, index) => createEntry(`${index}.jpg`));
    invokeMock.mockImplementation(async (_command, { paths }) => paths.map(() => createResult('Canon')));
    const release = store.retainDetails(photos);

    for (let start = 0; start < photos.length; start += 1000) {
      await store.requestDetails(photos.slice(start, start + 1000), { isBackground: true }).finished;
    }

    expect(store.needsDetails(photos[0])).toBe(false);
    release();
    expect(store.needsDetails(photos[0])).toBe(true);
    expect(store.needsDetails(photos[20_999])).toBe(false);
  });
});
