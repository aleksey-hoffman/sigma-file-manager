// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import {
  computed, effectScope, nextTick, ref, type EffectScope,
} from 'vue';
import { createPinia, setActivePinia } from 'pinia';
import type { DirEntry } from '@/types/dir-entry';
import type { ListSortColumn } from '@/types/user-settings';

const invokeMock = vi.hoisted(() => vi.fn());
const visibility = vi.hoisted(() => ({ duration: true }));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));
vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({ userSettings: { navigator: {} } }),
}));
vi.mock('../../utils/file-browser-list-column-settings', () => ({
  getFileBrowserListColumnSettings: () => ({ visibility }),
}));
vi.mock('../../utils/file-browser-virtual-rows', () => ({
  getVirtualRowEntries: (rows: unknown) => rows,
}));

import { useMediaDetailsStore } from '@/stores/runtime/media-details';
import { useFileBrowserMediaDetails } from '../use-file-browser-media-details';

function createEntries(count: number, folder = 'music'): DirEntry[] {
  return Array.from({ length: count }, (_, index) => ({
    name: `${index}.mp3`,
    ext: 'mp3',
    path: `/${folder}/${index}.mp3`,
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
  }));
}

describe('useFileBrowserMediaDetails', () => {
  let scope: EffectScope;

  function getRequests() {
    return invokeMock.mock.calls.filter(call => call[0] === 'get_media_details').map(call => call[1]);
  }

  function setup(entries: DirEntry[], visibleCount: number, sort: ListSortColumn = 'name') {
    const directoryEntries = ref(entries);
    const visibleEntries = ref(entries.slice(0, visibleCount));
    const sortColumn = ref<ListSortColumn>(sort);
    const result = scope.run(() => useFileBrowserMediaDetails({
      currentPath: computed(() => '/music'),
      directoryEntries: computed(() => directoryEntries.value),
      visibleRows: computed(() => visibleEntries.value as never),
      layout: () => 'list',
      sortColumn: computed(() => sortColumn.value),
    }))!;

    return {
      ...result,
      directoryEntries,
      visibleEntries,
      sortColumn,
    };
  }

  beforeEach(() => {
    vi.useFakeTimers();
    setActivePinia(createPinia());
    visibility.duration = true;
    scope = effectScope();
    invokeMock.mockReset();
    invokeMock.mockImplementation(async (_command, { paths }) => paths?.map(() => ({
      isRead: true,
      details: { duration: 1 },
    })));
  });

  afterEach(() => {
    scope.stop();
    vi.useRealTimers();
  });

  it('reads only the visible files', async () => {
    setup(createEntries(1000), 20);
    await vi.advanceTimersByTimeAsync(1000);
    expect(getRequests().map(request => [request.paths.length, request.isBackground])).toEqual([[20, false]]);
  });

  it('reads nothing while the columns are hidden', async () => {
    visibility.duration = false;
    setup(createEntries(10), 10);
    await vi.advanceTimersByTimeAsync(1000);
    expect(invokeMock).not.toHaveBeenCalled();
  });

  it('reads the whole folder to sort it, and applies it at once', async () => {
    const entries = createEntries(450);
    const store = useMediaDetailsStore();
    const { isMediaSortLoading, sortColumn } = setup(entries, 20);
    await vi.advanceTimersByTimeAsync(1000);

    const revision = store.sortRevision;
    sortColumn.value = 'duration';
    await nextTick();
    expect(isMediaSortLoading.value).toBe(false);
    await vi.advanceTimersByTimeAsync(1000);

    expect(getRequests().slice(1).map(request => request.paths.length)).toEqual([200, 200, 30]);
    expect(isMediaSortLoading.value).toBe(false);
    expect(store.sortRevision).toBe(revision + 1);
    expect(store.getDetailsForSorting(entries[449])).not.toBeNull();
  });

  it('stops when the folder is left', async () => {
    invokeMock.mockImplementation(() => new Promise(() => undefined));
    const { directoryEntries, isMediaSortLoading } = setup(createEntries(1000), 0, 'duration');
    await vi.advanceTimersByTimeAsync(300);
    expect(isMediaSortLoading.value).toBe(true);

    directoryEntries.value = [];
    await vi.advanceTimersByTimeAsync(1000);
    expect(isMediaSortLoading.value).toBe(false);
    expect(getRequests()).toHaveLength(1);
    expect(invokeMock).toHaveBeenLastCalledWith('cancel_media_details', { requestId: getRequests()[0].requestId });
  });

  it('gives up on a drive that does not answer', async () => {
    invokeMock.mockImplementation((_command, { paths }) => new Promise((resolve) => {
      setTimeout(() => resolve(paths?.map(() => ({
        isRead: false,
        details: null,
      }))), 8000);
    }));
    const { isMediaSortLoading } = setup(createEntries(1000), 0, 'duration');
    await vi.advanceTimersByTimeAsync(30_000);
    expect(getRequests()).toHaveLength(1);
    expect(isMediaSortLoading.value).toBe(false);
  });
});
