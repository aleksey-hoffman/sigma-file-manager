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

import { useCopyMoveJobsStore } from '@/stores/runtime/copy-move-jobs';
import { useMissingSpaceStore } from '@/stores/runtime/missing-space';
import { useStatusCenterStore } from '@/stores/runtime/status-center';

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

describe('a copy that needs administrator rights', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    mocks.invoke.mockReset().mockResolvedValue(null);
  });

  function answerRetry(answer: Record<string, unknown>) {
    mocks.invoke.mockImplementation((command: string) =>
      Promise.resolve(command === 'retry_as_administrator' ? answer : null));
  }

  function retryCalls() {
    return mocks.invoke.mock.calls.filter(([command]) => command === 'retry_as_administrator');
  }

  async function startDeniedCopy() {
    const result = useCopyMoveJobsStore().startJob('copy', ['C:/file.txt'], 'C:/Program Files', null, undefined, {
      label: 'Copying',
      displayPath: 'C:/Program Files',
    });
    await vi.waitFor(() => expect(mocks.invoke).toHaveBeenCalled());
    const { jobId } = mocks.invoke.mock.calls[0][1].request;
    mocks.listeners.get('copy-move-job-finished')?.({
      payload: {
        jobId,
        cancelled: false,
        success: false,
        error: 'Access denied',
        failedCount: 1,
        failures: [{
          path: 'C:/file.txt',
          reason: 'Access denied',
        }],
        administratorRetryId: 7,
      },
    });
    await result;
    return () => useStatusCenterStore().getOperation(jobId)?.failedItems?.retryAsAdministrator;
  }

  it('can be tried again after the user declined the prompt', async () => {
    const getRetry = await startDeniedCopy();
    answerRetry({
      cancelled: true,
      success: false,
      error: null,
      copiedCount: null,
    });

    getRetry()?.();
    getRetry()?.();
    await vi.waitFor(() => expect(useStatusCenterStore().operations).toHaveLength(1));
    expect(retryCalls()).toHaveLength(1);
    expect(retryCalls()[0][1]).toMatchObject({ retryId: 7 });

    getRetry()?.();
    expect(retryCalls()).toHaveLength(2);
  });

  it('is offered only until the items were tried', async () => {
    const getRetry = await startDeniedCopy();
    answerRetry({
      cancelled: false,
      success: true,
      error: null,
      copiedCount: 1,
      failures: [],
    });

    getRetry()?.();

    await vi.waitFor(() => expect(getRetry()).toBeUndefined());
    expect([...useStatusCenterStore().operations.values()].map(operation => operation.status).sort())
      .toEqual(['completed', 'error']);
  });
});
