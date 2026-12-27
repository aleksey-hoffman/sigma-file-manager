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
vi.mock('vue-i18n', async importOriginal => ({
  ...await importOriginal<object>(),
  useI18n: () => ({ t: (key: string) => key }),
}));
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
import { useTransferReviewStore } from '@/stores/runtime/transfer-review';
import { useCancelOperation } from '@/modules/status-center/use-cancel-operation';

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

describe('transfers that take turns', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    mocks.invoke.mockReset().mockResolvedValue(null);
  });

  async function startCopy(destination: string) {
    const callCount = mocks.invoke.mock.calls.length;
    const result = useCopyMoveJobsStore().startJob('copy', ['C:/a.bin'], destination, null, undefined, {
      label: 'Copying',
      displayPath: destination,
    });
    await vi.waitFor(() => expect(mocks.invoke.mock.calls.length).toBeGreaterThan(callCount));
    const { jobId } = mocks.invoke.mock.calls.at(-1)![1].request as { jobId: string };
    return {
      jobId,
      result,
    };
  }

  function sendQueue(version: number, jobs: [string, string][]) {
    mocks.listeners.get('copy-move-queue-changed')?.({
      payload: {
        version,
        jobs: jobs.map(([jobId, state]) => ({
          jobId,
          state,
        })),
      },
    });
  }

  function finish(jobId: string, payload: object) {
    mocks.listeners.get('copy-move-job-finished')?.({
      payload: {
        jobId,
        cancelled: false,
        success: false,
        error: null,
        ...payload,
      },
    });
  }

  function startRequests() {
    return mocks.invoke.mock.calls
      .filter(([command]) => command === 'start_copy_move_job')
      .map(([, args]) => args.request);
  }

  const newConflict = {
    destination_path: 'D:/a.bin',
    destination_version: 'v2',
  };

  it('shows them in the order of the queue and ignores old events', async () => {
    const statusCenterStore = useStatusCenterStore();
    const [first, second, third] = [await startCopy('D:/1'), await startCopy('D:/2'), await startCopy('D:/3')];

    sendQueue(2, [[first.jobId, 'running'], [third.jobId, 'waiting'], [second.jobId, 'held']]);
    sendQueue(1, [[first.jobId, 'paused']]);

    expect(statusCenterStore.activeOperations.map(({ id, status }) => [id, status])).toEqual([
      [first.jobId, 'in-progress'],
      [third.jobId, 'pending'],
      [second.jobId, 'paused'],
    ]);

    sendQueue(3, [[third.jobId, 'running'], [second.jobId, 'held']]);
    expect(statusCenterStore.getOperation(third.jobId)).toMatchObject({
      status: 'in-progress',
      queuePosition: undefined,
    });
    expect(statusCenterStore.getOperation(second.jobId)?.queuePosition).toBe(0);
  });

  it('asks about names that were taken while it waited, and goes on with the answer', async () => {
    const { jobId } = await startCopy('D:/');
    finish(jobId, { newConflicts: [newConflict] });
    expect(useTransferReviewStore().review?.conflicts).toEqual([newConflict]);
    expect(useStatusCenterStore().getOperation(jobId)?.status).toBe('pending');

    const answer = {
      ...newConflict,
      resolution: 'replace' as const,
    };
    useTransferReviewStore().answer({ perPathResolutions: [answer] });

    await vi.waitFor(() => expect(startRequests()).toHaveLength(2));
    expect(startRequests()[1]).toMatchObject({
      jobId,
      isAnswered: true,
      perPathResolutions: [answer],
    });
  });

  it('can be cancelled while a question is open', async () => {
    const { jobId, result } = await startCopy('D:/');
    finish(jobId, { newConflicts: [newConflict] });
    mocks.invoke.mockResolvedValue(false);

    await useCancelOperation().cancelOperation(useStatusCenterStore().getOperation(jobId)!);

    expect((await result).cancelled).toBe(true);
    expect(useTransferReviewStore().review).toBeNull();
    expect(useStatusCenterStore().getOperation(jobId)?.status).toBe('cancelled');
    expect(startRequests()).toHaveLength(1);
  });

  it('come back after the window was loaded again', async () => {
    mocks.invoke.mockResolvedValue([
      {
        jobId: 'running-job',
        state: 'paused',
        kind: 'copy',
        sourcePaths: ['C:/a.bin'],
        destinationPath: 'D:/backup',
      },
      {
        jobId: 'waiting-job',
        state: 'waiting',
        kind: 'move',
        sourcePaths: ['C:/b.bin'],
        destinationPath: 'D:/backup',
      },
    ]);

    await useCopyMoveJobsStore().showRunningJobs();

    expect(useStatusCenterStore().activeOperations).toMatchObject([
      {
        id: 'running-job',
        type: 'copy',
        status: 'paused',
        sourceDisplayName: 'a.bin',
      },
      {
        id: 'waiting-job',
        type: 'move',
        status: 'pending',
        queuePosition: 0,
      },
    ]);
  });

  it('leaves a transfer whose drive is gone to the interrupted ones', async () => {
    const { jobId, result } = await startCopy('D:/');
    mocks.invoke.mockResolvedValue([]);
    finish(jobId, {
      isInterrupted: true,
      error: 'D:/a.bin: gone',
    });

    expect((await result).success).toBe(false);
    expect(useStatusCenterStore().getOperation(jobId)).toBeUndefined();
    expect(mocks.invoke).toHaveBeenCalledWith('list_interrupted_transfers');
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
