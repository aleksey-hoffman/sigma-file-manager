// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { flushPromises } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  continueJob: vi.fn(),
  showToast: vi.fn(),
  showError: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));
vi.mock('@/stores/runtime/copy-move-jobs', () => ({
  useCopyMoveJobsStore: () => ({ continueJob: mocks.continueJob }),
}));
vi.mock('@/utils/operation-toast', () => ({
  showOperationToast: mocks.showToast,
  showOperationErrorToast: mocks.showError,
}));

import { sharedDrives } from '@/modules/home/composables/use-drives';
import { useInterruptedTransfersStore, type InterruptedTransfer } from '@/stores/runtime/interrupted-transfers';
import { useStatusCenterStore } from '@/stores/runtime/status-center';

function transfer(id: string, missingPath: string | null = null): InterruptedTransfer {
  return {
    id,
    request: {
      kind: 'copy',
      sourcePaths: ['C:/a.bin'],
      destinationPath: 'D:/',
      conflictResolution: null,
      perPathResolutions: null,
      resumeId: id,
    },
    createdAt: 1,
    hasStarted: true,
    processedBytes: 1,
    processedCount: 0,
    totalBytes: 2,
    totalCount: 1,
    missingPath,
  };
}

describe('interrupted transfers', () => {
  let found: InterruptedTransfer[];

  beforeEach(() => {
    setActivePinia(createPinia());
    found = [transfer('one')];
    mocks.invoke.mockReset().mockImplementation(
      async (command: string) => command === 'list_interrupted_transfers' ? found : null,
    );
    mocks.continueJob.mockReset().mockResolvedValue({ success: true });
    mocks.showToast.mockReset();
    mocks.showError.mockReset();
    sharedDrives.value = [];
  });

  it('offers to continue the only one from the toast', async () => {
    const store = useInterruptedTransfersStore();
    await store.init();

    const { action } = mocks.showToast.mock.calls[0]![0];
    found = [];
    action.run();
    await flushPromises();

    expect(mocks.continueJob).toHaveBeenCalledWith(transfer('one').request);
    expect(store.transfers).toEqual([]);
  });

  it('only shows the list when a drive is missing, and looks again when the drives change', async () => {
    found = [transfer('one', 'D:/')];
    const store = useInterruptedTransfersStore();
    await store.init();

    mocks.showToast.mock.calls[0]![0].action.run();
    expect(mocks.continueJob).not.toHaveBeenCalled();
    expect(useStatusCenterStore().isOpen).toBe(true);
    expect(store.isAnyMissing).toBe(true);

    found = [transfer('one')];
    sharedDrives.value = [{ path: 'D:/' }] as typeof sharedDrives.value;
    await flushPromises();
    expect(store.isAnyMissing).toBe(false);
  });

  it('says nothing when there is nothing to continue', async () => {
    found = [];
    await useInterruptedTransfersStore().init();
    expect(mocks.showToast).not.toHaveBeenCalled();
  });

  it('keeps a transfer that another instance is working on, and explains it', async () => {
    const store = useInterruptedTransfersStore();
    await store.refresh();
    mocks.continueJob.mockRejectedValue('in-use');

    await store.continueTransfer(store.transfers[0]!);

    expect(mocks.showError).toHaveBeenCalledOnce();
    expect(store.transfers).toHaveLength(1);
  });

  it('discards a transfer', async () => {
    const store = useInterruptedTransfersStore();
    await store.refresh();
    await store.discard(store.transfers[0]!);
    expect(mocks.invoke).toHaveBeenCalledWith('discard_interrupted_transfer', { id: 'one' });
    expect(store.transfers).toEqual([]);
  });
});
