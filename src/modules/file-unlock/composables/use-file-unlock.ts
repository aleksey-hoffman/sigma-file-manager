// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, markRaw, ref, type Ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { useI18n } from 'vue-i18n';
import { toast, ToastStatic, type ToastType } from '@/components/ui/toaster';
import type {
  LockingProcess,
  LockScanResult,
  ProcessActionOutcome,
  ProcessRef,
} from '@/modules/file-unlock/types';

export type ProcessAction = 'end' | 'close-handles';

function toProcessRef(process: LockingProcess): ProcessRef {
  return {
    pid: process.pid,
    startTime: process.startTime,
  };
}

export function useFileUnlock(paths: Ref<string[]>) {
  const { t } = useI18n();
  const result = ref<LockScanResult | null>(null);
  const isScanning = ref(false);
  const scanError = ref<string | null>(null);
  const busyActions = ref(new Map<number, ProcessAction>());
  let scanGeneration = 0;

  const isBusy = computed(() => busyActions.value.size > 0);

  function showToast(title: string, description = '', type: ToastType = 'warning') {
    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          type,
          title,
          description,
        },
      },
      duration: 6000,
    });
  }

  async function scan() {
    const generation = ++scanGeneration;
    isScanning.value = true;
    scanError.value = null;

    try {
      const scanResult = await invoke<LockScanResult>('find_locking_processes', { paths: paths.value });

      if (generation === scanGeneration) {
        result.value = scanResult;
      }
    }
    catch (error) {
      if (generation === scanGeneration) {
        scanError.value = String(error);
      }
    }
    finally {
      if (generation === scanGeneration) {
        isScanning.value = false;
      }
    }
  }

  function reset() {
    scanGeneration += 1;
    result.value = null;
    scanError.value = null;
    isScanning.value = false;
  }

  function reportOutcome(outcome: ProcessActionOutcome, process: LockingProcess, action: ProcessAction) {
    const name = process.name;

    switch (outcome.status) {
      case 'done':
      case 'exited':
      case 'cancelled':
        return;
      case 'needs-elevation':
        showToast(t('fileUnlock.needsElevation', { name }), t('fileUnlock.needsElevationDescription'));
        return;
      case 'protected':
        showToast(t('fileUnlock.protectedProcess', { name }));
        return;
      case 'nothing-to-close':
        showToast(t('fileUnlock.nothingToClose', { name }), t('fileUnlock.nothingToCloseDescription'));
        return;
      case 'failed':
        showToast(
          action === 'end'
            ? t('fileUnlock.endFailed', { name })
            : t('fileUnlock.closeHandlesFailed', { name }),
          outcome.message ?? '',
          'error',
        );
    }
  }

  function setBusy(processes: LockingProcess[], action: ProcessAction | null) {
    const nextBusyActions = new Map(busyActions.value);

    for (const process of processes) {
      if (action) {
        nextBusyActions.set(process.pid, action);
      }
      else {
        nextBusyActions.delete(process.pid);
      }
    }

    busyActions.value = nextBusyActions;
  }

  async function endProcesses(processes: LockingProcess[], elevated: boolean) {
    if (processes.length === 0) {
      return;
    }

    setBusy(processes, 'end');

    try {
      const outcomes = await invoke<ProcessActionOutcome[]>('end_locking_processes', {
        processes: processes.map(toProcessRef),
        elevated,
      });

      for (const outcome of outcomes) {
        const process = processes.find(candidate => candidate.pid === outcome.pid);

        if (process) {
          reportOutcome(outcome, process, 'end');
        }
      }
    }
    catch (error) {
      showToast(t('fileUnlock.endFailed', { name: processes.map(process => process.name).join(', ') }), String(error), 'error');
    }
    finally {
      setBusy(processes, null);
    }

    await scan();
  }

  async function closeHandles(process: LockingProcess) {
    setBusy([process], 'close-handles');

    try {
      const outcome = await invoke<ProcessActionOutcome>('close_locking_handles', {
        process: toProcessRef(process),
        paths: paths.value,
      });
      reportOutcome(outcome, process, 'close-handles');
    }
    catch (error) {
      showToast(t('fileUnlock.closeHandlesFailed', { name: process.name }), String(error), 'error');
    }
    finally {
      setBusy([process], null);
    }

    await scan();
  }

  return {
    result,
    isScanning,
    scanError,
    busyActions,
    isBusy,
    scan,
    reset,
    endProcesses,
    closeHandles,
  };
}
