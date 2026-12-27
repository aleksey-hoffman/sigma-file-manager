// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { createPinia, setActivePinia } from 'pinia';
import type { DirEntry } from '@/types/dir-entry';

const invokeMock = vi.hoisted(() => vi.fn());

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));

import { useItemCountsStore } from '@/stores/runtime/item-counts';

function createEntry(overrides: Partial<DirEntry>): DirEntry {
  return {
    name: 'item',
    ext: null,
    path: '/item',
    size: 0,
    item_count: null,
    modified_time: 0,
    accessed_time: 0,
    created_time: 0,
    mime: null,
    is_file: false,
    is_dir: true,
    is_symlink: false,
    is_hidden: false,
    ...overrides,
  };
}

function createDeferred<T>() {
  let resolvePromise!: (value: T) => void;
  const promise = new Promise<T>((resolve) => {
    resolvePromise = resolve;
  });

  return {
    promise,
    resolve: resolvePromise,
  };
}

describe('item counts store', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    invokeMock.mockReset();
  });

  afterEach(() => {
    useItemCountsStore().clear();
    vi.useRealTimers();
  });

  it('loads item counts once and merges them into directory entries', async () => {
    invokeMock.mockResolvedValueOnce([
      {
        path: '/folder',
        item_count: 3,
      },
    ]);
    const store = useItemCountsStore();

    await store.requestItemCountsBatch(['/folder', '/folder']);

    expect(invokeMock).toHaveBeenCalledExactlyOnceWith('get_dir_item_counts_batch', {
      paths: ['/folder'],
      options: {
        includeHidden: false,
      },
    });
    expect(store.getItemCount('/folder')).toBe(3);
    expect(store.mergeEntry(createEntry({ path: '/folder' }))).toMatchObject({
      item_count: 3,
    });
  });

  it('moves cached counts onto a renamed path and its children', () => {
    const store = useItemCountsStore();

    store.primeItemCounts([
      createEntry({
        path: '/tmp/notes',
        item_count: 4,
      }),
      createEntry({
        path: '/tmp/notes/nested',
        item_count: 2,
      }),
    ], { includeHiddenFiles: false });

    store.remapPaths([{
      from: '/tmp/notes',
      to: '/tmp/Notes',
    }]);

    expect(store.getItemCount('/tmp/notes')).toBeUndefined();
    expect(store.getItemCount('/tmp/Notes')).toBe(4);
    expect(store.getItemCount('/tmp/Notes/nested')).toBe(2);
  });

  it('primes item counts from directory entries', async () => {
    const store = useItemCountsStore();

    store.primeItemCounts([
      createEntry({
        path: '/folder',
        item_count: 7,
      }),
    ], { includeHiddenFiles: false });

    expect(store.getItemCount('/folder')).toBe(7);

    await store.requestItemCountsBatch(['/folder'], { includeHiddenFiles: false });

    expect(invokeMock).not.toHaveBeenCalled();
  });

  it('does not duplicate healthy loading requests', async () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date('2026-01-01T00:00:00.000Z'));
    const request = createDeferred<unknown[]>();
    invokeMock.mockReturnValueOnce(request.promise);
    const store = useItemCountsStore();

    const firstRequestPromise = store.requestItemCountsBatch(['/folder']);
    await store.requestItemCountsBatch(['/folder']);

    expect(invokeMock).toHaveBeenCalledTimes(1);

    request.resolve([]);
    await firstRequestPromise;
  });

  it('retries loading requests that stay pending too long', async () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date('2026-01-01T00:00:00.000Z'));
    const firstRequest = createDeferred<unknown[]>();
    invokeMock
      .mockReturnValueOnce(firstRequest.promise)
      .mockResolvedValueOnce([
        {
          path: '/folder',
          item_count: 4,
        },
      ]);
    const store = useItemCountsStore();

    const firstRequestPromise = store.requestItemCountsBatch(['/folder']);
    vi.advanceTimersByTime(15000);
    await store.requestItemCountsBatch(['/folder']);

    expect(invokeMock).toHaveBeenCalledTimes(2);
    expect(store.getItemCount('/folder')).toBe(4);

    firstRequest.resolve([]);
    await firstRequestPromise;
  });

  it('isolates counts for panes with different hidden-file visibility', async () => {
    invokeMock
      .mockResolvedValueOnce([
        {
          path: '/folder',
          item_count: 2,
        },
      ])
      .mockResolvedValueOnce([
        {
          path: '/folder',
          item_count: 5,
        },
      ]);
    const store = useItemCountsStore();

    await store.requestItemCountsBatch(['/folder'], { includeHiddenFiles: false });
    expect(store.getItemCount('/folder')).toBe(2);

    await store.requestItemCountsBatch(['/folder'], { includeHiddenFiles: true });
    expect(invokeMock).toHaveBeenLastCalledWith('get_dir_item_counts_batch', {
      paths: ['/folder'],
      options: {
        includeHidden: true,
      },
    });
    expect(store.getItemCount('/folder', true)).toBe(5);
    expect(store.getItemCount('/folder', false)).toBe(2);
  });

  it('retains the first sorted row while a second pane loads another large folder', () => {
    const store = useItemCountsStore();
    const release = store.retainCounts(['/first'], false);
    store.primeItemCounts([createEntry({
      path: '/first',
      item_count: 21,
    })]);
    store.primeItemCounts(Array.from({ length: 5100 }, (_, index) =>
      createEntry({
        path: '/other/' + index,
        item_count: 1,
      })));
    expect(store.getItemCount('/first', false)).toBe(21);
    release();
    expect(store.getItemCount('/first', false)).toBeUndefined();
  });

  it('invalidates selected paths', async () => {
    invokeMock
      .mockResolvedValueOnce([
        {
          path: '/folder',
          item_count: 2,
        },
      ])
      .mockResolvedValueOnce([
        {
          path: '/folder',
          item_count: 5,
        },
      ]);
    const store = useItemCountsStore();

    await store.requestItemCountsBatch(['/folder']);
    expect(store.getItemCount('/folder')).toBe(2);

    store.invalidate(['/folder']);
    await store.requestItemCountsBatch(['/folder']);

    expect(store.getItemCount('/folder')).toBe(5);
  });

  it('keeps showing the last count while an invalidated path is refetched', async () => {
    const refetchRequest = createDeferred<unknown[]>();
    invokeMock
      .mockResolvedValueOnce([
        {
          path: '/folder',
          item_count: 2,
        },
      ])
      .mockReturnValueOnce(refetchRequest.promise);
    const store = useItemCountsStore();

    await store.requestItemCountsBatch(['/folder']);
    store.invalidate(['/folder']);

    expect(store.getItemCount('/folder')).toBe(2);
    expect(store.hasSufficientItemCount('/folder')).toBe(false);

    const refetchPromise = store.requestItemCountsBatch(['/folder']);

    expect(invokeMock).toHaveBeenCalledTimes(2);
    expect(store.getItemCount('/folder')).toBe(2);

    refetchRequest.resolve([
      {
        path: '/folder',
        item_count: 5,
      },
    ]);
    await refetchPromise;

    expect(store.getItemCount('/folder')).toBe(5);
  });

  it('ignores a response that started before the path was invalidated', async () => {
    const outdatedRequest = createDeferred<unknown[]>();
    invokeMock
      .mockResolvedValueOnce([
        {
          path: '/folder',
          item_count: 2,
        },
      ])
      .mockReturnValueOnce(outdatedRequest.promise)
      .mockResolvedValueOnce([
        {
          path: '/folder',
          item_count: 6,
        },
      ]);
    const store = useItemCountsStore();

    await store.requestItemCountsBatch(['/folder']);
    store.invalidate(['/folder']);
    const outdatedPromise = store.requestItemCountsBatch(['/folder']);
    store.invalidate(['/folder']);
    await store.requestItemCountsBatch(['/folder']);

    outdatedRequest.resolve([
      {
        path: '/folder',
        item_count: 4,
      },
    ]);
    await outdatedPromise;

    expect(store.getItemCount('/folder')).toBe(6);
  });
});
