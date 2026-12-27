// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { shallowRef } from 'vue';
import { Redo2Icon, Undo2Icon } from '@lucide/vue';
import { toast } from '@/components/ui/toaster';
import { i18n } from '@/localization';
import type { FailedItems } from '@/stores/runtime/failed-items';
import {
  describeFailedItems,
  showOperationErrorToast,
  showOperationToast,
  type OperationToastOptions,
  type OperationToastPaths,
} from '@/utils/operation-toast';

const MAX_STEPS = 100;
const ACTION_TOAST_DURATION_MS = 8000;

export type HistoryDirection = 'undo' | 'redo';

export interface HistoryStepResult {
  isCancelled?: boolean;
  /** Takes back what this step did. Missing when it did nothing. */
  reverse?: HistoryStep | null;
  /** What is left to do after a cancel, or everything when nothing could be done. */
  remaining?: HistoryStep | null;
  paths?: OperationToastPaths;
  note?: string;
  failedItems?: FailedItems;
}

export interface HistoryStep {
  /** Names the operation of the user, like "Moved 3 items", for undo and for redo. */
  title: string;
  run: (direction: HistoryDirection) => Promise<HistoryStepResult>;
}

interface HistoryEntry {
  step: HistoryStep;
  toastId?: string | number;
  hasFailed?: boolean;
}

const DIRECTIONS = {
  undo: {
    opposite: 'redo',
    icon: Undo2Icon,
    actionKey: 'notifications.undo',
    doneKey: 'notifications.undone',
    failedKey: 'notifications.undoFailed',
    incompleteKey: 'notifications.undoIncomplete',
    emptyKey: 'notifications.nothingToUndo',
  },
  redo: {
    opposite: 'undo',
    icon: Redo2Icon,
    actionKey: 'notifications.redo',
    doneKey: 'notifications.redone',
    failedKey: 'notifications.redoFailed',
    incompleteKey: 'notifications.redoIncomplete',
    emptyKey: 'notifications.nothingToRedo',
  },
} as const;

/** An item that changed or is gone will not come back by trying again. */
function canSucceedLater(failedItems: FailedItems | undefined): boolean {
  return failedItems?.items.some(item => !item.kind || item.kind === 'placeTaken') ?? false;
}

export const useOperationHistoryStore = defineStore('operation-history', () => {
  const entries = {
    undo: shallowRef<HistoryEntry[]>([]),
    redo: shallowRef<HistoryEntry[]>([]),
  };
  let queue: Promise<void> = Promise.resolve();
  let emptyToastId: string | number | undefined;

  function push(direction: HistoryDirection, entry: HistoryEntry) {
    entries[direction].value = [...entries[direction].value, entry].slice(-MAX_STEPS);
  }

  function dismissToast(entry: HistoryEntry) {
    if (entry.toastId !== undefined) {
      toast.dismiss(entry.toastId);
    }
  }

  function showStepToast(direction: HistoryDirection, entry: HistoryEntry, options: OperationToastOptions) {
    const { icon, actionKey } = DIRECTIONS[direction];

    entry.toastId = showOperationToast({
      ...options,
      duration: ACTION_TOAST_DURATION_MS,
      action: {
        icon,
        text: i18n.global.t(actionKey),
        run: () => void enqueue(direction, entry),
      },
    });
  }

  /** Remembers an operation the user has just done, and shows its toast with an undo button. */
  function record(step: HistoryStep | null | undefined, toastOptions?: OperationToastOptions) {
    if (step) {
      const entry: HistoryEntry = { step };
      entries.redo.value.forEach(dismissToast);
      entries.redo.value = [];
      push('undo', entry);

      if (toastOptions) {
        showStepToast('undo', entry, toastOptions);
      }
    }
    else if (toastOptions) {
      showOperationToast(toastOptions);
    }
  }

  function showFailure(direction: HistoryDirection, isIncomplete: boolean, failedItems?: FailedItems, error?: string) {
    const { failedKey, incompleteKey } = DIRECTIONS[direction];

    showOperationErrorToast({
      title: i18n.global.t(isIncomplete ? incompleteKey : failedKey),
      error: failedItems ? describeFailedItems(failedItems, error) : error,
      paths: failedItems?.items.map(item => item.path).filter(Boolean) ?? [],
      failedItems,
      duration: ACTION_TOAST_DURATION_MS,
    });
  }

  async function runEntry(direction: HistoryDirection, entry: HistoryEntry) {
    const { opposite, icon, doneKey } = DIRECTIONS[direction];
    let result: HistoryStepResult;

    try {
      result = await entry.step.run(direction);
    }
    catch (error) {
      showFailure(direction, false, undefined, error instanceof Error ? error.message : String(error));
      return;
    }

    const { reverse, remaining, failedItems } = result;
    const hasFailures = (failedItems?.count ?? 0) > 0;
    const reverseEntry: HistoryEntry | null = reverse ? { step: reverse } : null;

    if (reverseEntry) {
      push(opposite, reverseEntry);
    }

    // An entry that fails again would only stand in the way of the older ones.
    if (remaining && (result.isCancelled || (!entry.hasFailed && canSucceedLater(failedItems)))) {
      push(direction, {
        step: remaining,
        hasFailed: hasFailures,
      });
    }

    if (hasFailures) {
      showFailure(direction, reverseEntry !== null, failedItems);
      return;
    }

    if (result.isCancelled && !reverseEntry) {
      return;
    }

    const toastOptions: OperationToastOptions = {
      icon,
      title: i18n.global.t(result.isCancelled ? 'statusCenter.operationStatusShort.cancelled' : doneKey),
      subtitle: entry.step.title,
      description: result.note,
      paths: result.paths,
    };

    if (reverseEntry) {
      showStepToast(opposite, reverseEntry, toastOptions);
    }
    else {
      showOperationToast(toastOptions);
    }
  }

  function enqueue(direction: HistoryDirection, chosenEntry?: HistoryEntry): Promise<void> {
    queue = queue.then(async () => {
      const entry = chosenEntry ?? entries[direction].value.at(-1);

      if (!entry) {
        if (emptyToastId !== undefined) {
          toast.dismiss(emptyToastId);
        }

        emptyToastId = showOperationToast({
          icon: DIRECTIONS[direction].icon,
          title: i18n.global.t(DIRECTIONS[direction].emptyKey),
          duration: 2500,
        });
        return;
      }

      if (entries[direction].value.includes(entry)) {
        entries[direction].value = entries[direction].value.filter(other => other !== entry);
        dismissToast(entry);
        await runEntry(direction, entry);
      }
    });
    return queue;
  }

  /** For a dialog that is large enough to end up below the toasts. The operations can still be undone. */
  function hideToasts() {
    entries.undo.value.forEach(dismissToast);
    entries.redo.value.forEach(dismissToast);
  }

  return {
    record,
    hideToasts,
    undo: () => enqueue('undo'),
    redo: () => enqueue('redo'),
  };
});
