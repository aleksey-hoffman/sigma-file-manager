// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { createPinia, setActivePinia } from 'pinia';
import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  listeners: new Map<string, (event: { payload: unknown }) => void>(),
}));

vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: (name: string, handler: (event: { payload: unknown }) => void) => {
    mocks.listeners.set(name, handler);
    return Promise.resolve(() => {});
  },
}));

import { getMovedPathsForToast, useCopyMoveJobsStore } from '@/stores/runtime/copy-move-jobs';
import { useMissingSpaceStore } from '@/stores/runtime/missing-space';

describe('a copy that does not fit', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    mocks.invoke.mockReset().mockResolvedValue(null);
  });

  async function startRefusedCopy() {
    const result = useCopyMoveJobsStore().startJob('copy', ['C:/huge.bin'], 'D:/', null, undefined, {
      label: 'Copying',
      displayPath: 'D:',
    });
    await vi.waitFor(() => expect(mocks.invoke).toHaveBeenCalledTimes(1));
    const { jobId } = mocks.invoke.mock.calls[0][1].request;
    mocks.listeners.get('copy-move-job-finished')?.({
      payload: {
        jobId,
        cancelled: false,
        success: false,
        error: 'Not enough free space at the destination',
        missingSpace: {
          requiredBytes: 100,
          availableBytes: 10,
          canIgnore: true,
        },
      },
    });

    return {
      result,
      jobId,
    };
  }

  it('starts again without the check when the user wants to continue', async () => {
    const { jobId } = await startRefusedCopy();
    expect(useMissingSpaceStore().question).toMatchObject({
      requiredBytes: 100,
      availableBytes: 10,
    });

    useMissingSpaceStore().answer(true);

    await vi.waitFor(() => expect(mocks.invoke).toHaveBeenCalledTimes(2));
    expect(mocks.invoke.mock.calls[1][1].request).toMatchObject({
      jobId,
      sourcePaths: ['C:/huge.bin'],
      ignoreFreeSpace: true,
    });
  });

  it('ends without copying when the user does not', async () => {
    const { result } = await startRefusedCopy();
    useMissingSpaceStore().answer(false);

    expect((await result).success).toBe(false);
    expect(mocks.invoke).toHaveBeenCalledTimes(1);
    expect(useMissingSpaceStore().question).toBeNull();
  });
});

describe('getMovedPathsForToast', () => {
  it('shows the full new path of a single moved item', () => {
    expect(getMovedPathsForToast([{
      from: 'C:/one/a.txt',
      to: 'C:/two/a (1).txt',
    }])).toEqual({
      sources: ['C:/one/a.txt'],
      destination: 'C:/two/a (1).txt',
    });
  });

  it('shows the destination folder of several moved items', () => {
    expect(getMovedPathsForToast([
      {
        from: 'C:/one/a.txt',
        to: 'C:/target/a.txt',
      },
      {
        from: 'C:/two/b.txt',
        to: 'C:/target/b.txt',
      },
    ])).toEqual({
      sources: ['C:/one/a.txt', 'C:/two/b.txt'],
      destination: 'C:/target',
    });
  });

  it('shows nothing when no item was moved', () => {
    expect(getMovedPathsForToast([])).toBeUndefined();
  });
});
