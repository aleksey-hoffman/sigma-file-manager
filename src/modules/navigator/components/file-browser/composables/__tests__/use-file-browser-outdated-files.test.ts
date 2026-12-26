// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { computed, effectScope, shallowRef, type EffectScope } from 'vue';
import type { DirContents, DirEntry } from '@/types/dir-entry';
import type { FileBrowserVirtualRow } from '../use-file-browser-virtual-layout';

const invokeMock = vi.hoisted(() => vi.fn());

vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => invokeMock(...args),
}));

vi.mock('@/stores/runtime/platform', () => ({
  usePlatformStore: () => ({ isWindows: true }),
}));

vi.mock('../../utils/file-browser-virtual-rows', () => ({
  getVirtualRowEntries: (rows: unknown) => rows,
}));

import { useFileBrowserOutdatedFiles } from '../use-file-browser-outdated-files';

function createContents(folder: string): DirContents {
  const entries = ['changed.txt', 'other.txt'].map(name => ({
    name,
    path: `${folder}/${name}`,
    size: 1,
    modified_time: 1,
    is_file: true,
    is_dir: false,
    is_symlink: false,
  } as DirEntry));

  return {
    path: folder,
    entries,
  } as DirContents;
}

describe('useFileBrowserOutdatedFiles', () => {
  let scope: EffectScope;

  beforeEach(() => {
    vi.useFakeTimers();
    invokeMock.mockReset();
    scope = effectScope();
  });

  afterEach(() => {
    scope.stop();
    vi.useRealTimers();
  });

  function setup(contents: DirContents) {
    const dirContents = shallowRef<DirContents | null>(contents);
    const visibleRows = computed(() =>
      (dirContents.value?.entries ?? []) as unknown as FileBrowserVirtualRow[]);
    scope.run(() => useFileBrowserOutdatedFiles({
      enabled: true,
      dirContents,
      visibleRows,
    }));
    return dirContents;
  }

  it('corrects an outdated file and does not ask about the others again', async () => {
    invokeMock.mockResolvedValueOnce([{
      path: 'C:/work/changed.txt',
      size: 50,
      modified_time: 9,
    }]).mockResolvedValue([]);
    const dirContents = setup(createContents('C:/work'));

    await vi.runAllTimersAsync();

    expect(dirContents.value?.entries.map(entry => entry.size)).toEqual([50, 1]);
    expect(invokeMock.mock.calls.map(call => call[1].files.length)).toEqual([2, 1]);
  });

  it('drops an answer for a folder that is no longer shown', async () => {
    let answer: (details: unknown[]) => void = () => {};

    invokeMock.mockImplementationOnce(() => new Promise((resolve) => {
      answer = resolve;
    })).mockResolvedValue([]);
    const dirContents = setup(createContents('C:/work'));
    await vi.runAllTimersAsync();

    const nextContents = createContents('C:/next');
    dirContents.value = nextContents;
    answer([{
      path: 'C:/work/changed.txt',
      size: 50,
    }]);
    await vi.runAllTimersAsync();

    expect(dirContents.value).toBe(nextContents);
    expect(invokeMock.mock.lastCall?.[1].files[0].path).toBe('C:/next/changed.txt');
  });
});
