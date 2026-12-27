// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { computed, ref, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { PauseIcon, PlayIcon } from '@lucide/vue';
import { toast } from '@/components/ui/toaster';
import { i18n } from '@/localization';
import { sharedDrives } from '@/modules/home/composables/use-drives';
import { useCopyMoveJobsStore, type JobRequest } from '@/stores/runtime/copy-move-jobs';
import { useStatusCenterStore } from '@/stores/runtime/status-center';
import { sourceDisplayNameFromPaths } from '@/utils/source-display-name';
import { showOperationErrorToast, showOperationToast } from '@/utils/operation-toast';

const STARTUP_TOAST_DURATION_MS = 20000;

/** Stopped in the middle because the app, the computer or a drive did. */
export interface InterruptedTransfer {
  id: string;
  request: JobRequest;
  createdAt: number;
  hasStarted: boolean;
  processedBytes: number;
  processedCount: number;
  totalBytes: number | null;
  totalCount: number | null;
  /** A folder that can't be reached now. */
  missingPath: string | null;
}

export const useInterruptedTransfersStore = defineStore('interrupted-transfers', () => {
  const transfers = ref<InterruptedTransfer[]>([]);
  const busyIds = ref(new Set<string>());
  const isAnyMissing = computed(() => transfers.value.some(transfer => transfer.missingPath));
  let lastRefresh = 0;

  async function refresh() {
    lastRefresh += 1;
    const refreshNumber = lastRefresh;
    const found = await invoke<InterruptedTransfer[]>('list_interrupted_transfers');

    if (refreshNumber === lastRefresh) {
      transfers.value = found;
    }
  }

  function remove(id: string) {
    lastRefresh += 1;
    transfers.value = transfers.value.filter(transfer => transfer.id !== id);
  }

  function showFailure(transfer: InterruptedTransfer, error: unknown) {
    showOperationErrorToast({
      title: i18n.global.t(
        transfer.request.kind === 'move' ? 'fileBrowser.moveFailed' : 'fileBrowser.copyFailed',
      ),
      error: error === 'in-use' ? i18n.global.t('interruptedTransfers.inUse') : String(error),
      paths: [],
    });
  }

  async function continueTransfer(transfer: InterruptedTransfer) {
    if (busyIds.value.has(transfer.id)) {
      return;
    }

    remove(transfer.id);

    try {
      await useCopyMoveJobsStore().continueJob(transfer.request);
    }
    catch (error) {
      // Another window finished it.
      if (error !== 'gone') {
        showFailure(transfer, error);
      }
    }

    // It is still there when its drive was lost again or a question was not answered.
    await refresh();
  }

  async function discard(transfer: InterruptedTransfer) {
    if (busyIds.value.has(transfer.id)) {
      return;
    }

    busyIds.value.add(transfer.id);

    try {
      await invoke('discard_interrupted_transfer', { id: transfer.id });
      remove(transfer.id);
    }
    catch (error) {
      showFailure(transfer, error);
      await refresh();
    }
    finally {
      busyIds.value.delete(transfer.id);
    }
  }

  function showToast() {
    const [transfer] = transfers.value;

    if (!transfer) {
      return;
    }

    const isSingle = transfers.value.length === 1;
    const canContinue = isSingle && !transfer.missingPath;
    const title = isSingle
      ? i18n.global.t(transfer.request.kind === 'move'
          ? 'interruptedTransfers.moveInterrupted'
          : 'interruptedTransfers.copyInterrupted')
      : i18n.global.t('interruptedTransfers.several');

    const toastId = showOperationToast({
      icon: PauseIcon,
      title,
      subtitle: isSingle ? sourceDisplayNameFromPaths(transfer.request.sourcePaths) : undefined,
      description: transfer.missingPath && isSingle
        ? i18n.global.t('interruptedTransfers.notAvailable', { path: transfer.missingPath })
        : i18n.global.t('interruptedTransfers.description'),
      duration: STARTUP_TOAST_DURATION_MS,
      action: canContinue
        ? {
            icon: PlayIcon,
            text: i18n.global.t('interruptedTransfers.continue'),
            run: () => void continueTransfer(transfer),
          }
        : {
            text: i18n.global.t('interruptedTransfers.show'),
            run: () => useStatusCenterStore().setOpen(true),
          },
    });
    const stopWatching = watch(transfers, () => {
      toast.dismiss(toastId);
      stopWatching();
    });
  }

  /** Offers what was left by an earlier run of the app, and notices when a drive is back. */
  async function init() {
    await refresh();
    showToast();

    watch(() => sharedDrives.value.map(drive => drive.path).join('\n'), () => {
      if (transfers.value.length > 0) {
        void refresh();
      }
    });
  }

  return {
    transfers,
    busyIds,
    isAnyMissing,
    init,
    refresh,
    continueTransfer,
    discard,
  };
});
