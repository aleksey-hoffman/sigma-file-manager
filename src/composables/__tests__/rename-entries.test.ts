// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { renameEntries } from '@/composables/rename-entries';

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  record: vi.fn(),
  createRecordStep: vi.fn((record, options) => ({
    ...record,
    ...options,
  })),
  recordRenamedPaths: vi.fn(),
  showOperationErrorToast: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));
vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));
vi.mock('@/composables/run-file-job', () => ({
  runFileJob: (_type: string, _title: string, start: (jobId: string) => unknown) => start('job'),
}));
vi.mock('@/composables/file-operation-undo', () => ({ createRecordStep: mocks.createRecordStep }));
vi.mock('@/composables/record-renamed-path', () => ({ recordRenamedPaths: mocks.recordRenamedPaths }));
vi.mock('@/stores/runtime/operation-history', () => ({
  useOperationHistoryStore: () => ({ record: mocks.record }),
}));
vi.mock('@/stores/runtime/failed-items', () => ({
  explainFailures: (items: { path: string }[], count: number) => ({
    items,
    count,
  }),
}));
vi.mock('@/utils/operation-toast', () => ({
  describeFailedItems: () => 'failed',
  showOperationErrorToast: mocks.showOperationErrorToast,
  summarizeMovedPaths: () => 'paths',
}));

const swap = [
  {
    path: '/a/1',
    newName: '2',
    version: 'x',
  },
  {
    path: '/a/2',
    newName: '1',
    version: 'y',
  },
];
const movedPaths = [
  {
    from: '/a/1',
    to: '/a/2',
  },
  {
    from: '/a/2',
    to: '/a/1',
  },
];

function answer(outcome: Record<string, unknown>) {
  mocks.invoke.mockResolvedValueOnce({
    cancelled: false,
    movedPaths: [],
    failures: [],
    failedCount: 0,
    undoId: null,
    ...outcome,
  });
}

beforeEach(() => vi.clearAllMocks());

describe('renameEntries', () => {
  it('records one undo step and one change of all paths', async () => {
    answer({
      movedPaths,
      undoId: 4,
    });
    await renameEntries(swap);

    expect(mocks.invoke).toHaveBeenCalledWith('rename_items', {
      items: swap,
      jobId: 'job',
    });
    expect(mocks.record).toHaveBeenCalledOnce();
    expect(mocks.record.mock.calls[0][0]).toMatchObject({
      recordId: 4,
      isRename: true,
    });
    expect(mocks.recordRenamedPaths).toHaveBeenCalledExactlyOnceWith(movedPaths);
    expect(mocks.showOperationErrorToast).not.toHaveBeenCalled();
  });

  it('can still undo the items that were renamed when others failed', async () => {
    answer({
      movedPaths: movedPaths.slice(0, 1),
      failures: [{ path: '/a/2' }],
      failedCount: 1,
      undoId: 5,
    });
    await renameEntries(swap);

    expect(mocks.record.mock.calls[0][0]).toMatchObject({ recordId: 5 });
    expect(mocks.showOperationErrorToast.mock.calls[0][0]).toMatchObject({
      paths: ['/a/2'],
      failedItems: { count: 1 },
    });
    expect(mocks.recordRenamedPaths).toHaveBeenCalledOnce();
  });

  it('records nothing when the whole operation failed', async () => {
    mocks.invoke.mockRejectedValueOnce('broken');
    await renameEntries(swap);

    expect(mocks.showOperationErrorToast.mock.calls[0][0]).toMatchObject({ error: 'broken' });
    expect(mocks.record).not.toHaveBeenCalled();
    expect(mocks.recordRenamedPaths).not.toHaveBeenCalled();
  });
});
