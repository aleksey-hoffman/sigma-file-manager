// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { markRaw, type Component } from 'vue';
import { Undo2Icon } from '@lucide/vue';
import { invoke } from '@tauri-apps/api/core';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { i18n } from '@/localization';
import { useFailedItemsStore, type FailedItems } from '@/stores/runtime/failed-items';
import { useFileUnlockStore } from '@/stores/runtime/file-unlock';
import { usePlatformStore } from '@/stores/runtime/platform';
import { getPathLeafName } from '@/utils/normalize-path';
import { isAccessDeniedError, isFileInUseError } from '@/modules/file-unlock/utils/file-in-use-error';

export type UndoAction = () => Promise<void>;

export type OperationToastPaths = {
  sources: string[];
  destination?: string;
};

type LastUndo = {
  undo: UndoAction;
  toastId: string | number;
};

const UNDO_TOAST_DURATION_MS = 8000;
const ACTION_TOAST_DURATION_MS = 10000;

let lastUndo: LastUndo | null = null;
let runningUndoCount = 0;

async function runUndo(undo: UndoAction) {
  if (lastUndo?.undo === undo) {
    lastUndo = null;
  }

  runningUndoCount += 1;

  try {
    await undo();
  }
  catch (error) {
    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          type: 'error',
          title: i18n.global.t('notifications.undoFailed'),
          description: error instanceof Error ? error.message : String(error),
        },
      },
      duration: 5000,
    });
  }
  finally {
    runningUndoCount -= 1;
  }
}

export function undoLastOperation(): boolean {
  if (!lastUndo) {
    return false;
  }

  const { undo, toastId } = lastUndo;
  toast.dismiss(toastId);
  void runUndo(undo);
  return true;
}

export function showOperationToast(options: {
  title: string;
  icon?: Component;
  description?: string;
  paths?: OperationToastPaths;
  duration?: number;
  undo?: UndoAction | null;
  action?: {
    text: string;
    run: () => void;
  };
}) {
  const { title, icon, description = '', paths, undo, action } = options;

  const toastId = toast.custom(markRaw(ToastStatic), {
    componentProps: {
      data: {
        icon,
        title,
        description,
        paths,
        ...(undo && {
          actionIcon: Undo2Icon,
          actionText: i18n.global.t('notifications.undo'),
          onAction: () => {
            toast.dismiss(toastId);
            void runUndo(undo);
          },
        }),
        ...(action && {
          actionText: action.text,
          onAction: () => {
            toast.dismiss(toastId);
            action.run();
          },
        }),
      },
    },
    duration: undo ? UNDO_TOAST_DURATION_MS : options.duration,
  });

  if (undo && runningUndoCount === 0) {
    lastUndo = {
      undo,
      toastId,
    };
  }
}

type OperationErrorToastOptions = {
  title: string;
  error?: string | null;
  paths: string[];
  failedItems?: FailedItems;
  duration?: number;
};

type ToastAction = {
  text: string;
  run: () => void;
};

export function showOperationErrorToast(options: OperationErrorToastOptions) {
  const { error, paths, failedItems } = options;
  const errors = failedItems?.items.length ? failedItems.items.map(item => item.reason) : [error];

  if (paths.length === 0) {
    showErrorToast(options, false);
    return;
  }

  if (errors.some(isFileInUseError)) {
    showErrorToast(options, true);
    return;
  }

  // Windows reports renaming or moving a folder with an open file inside as access denied
  if (usePlatformStore().isWindows && errors.some(isAccessDeniedError)) {
    invoke<boolean[]>('paths_are_directories', { paths })
      .then(directoryFlags => directoryFlags.some(Boolean))
      .catch(() => false)
      .then(hasDirectory => showErrorToast(options, hasDirectory));
    return;
  }

  showErrorToast(options, false);
}

async function openExistingPathsInUnlockDialog(paths: string[]) {
  const existenceFlags = await Promise.all(
    paths.map(path => invoke<boolean>('path_exists', { path }).catch(() => true)),
  );
  const existingPaths = paths.filter((_path, index) => existenceFlags[index]);

  useFileUnlockStore().open(existingPaths.length > 0 ? existingPaths : paths);
}

function showErrorToast(options: OperationErrorToastOptions, canUnlock: boolean) {
  const { title, error, paths, failedItems } = options;
  const actions: ToastAction[] = [];

  if (failedItems && failedItems.count > 1) {
    actions.push({
      text: i18n.global.t('failedItems.show'),
      run: () => useFailedItemsStore().open(failedItems),
    });
  }

  if (canUnlock) {
    actions.push({
      text: i18n.global.t('fileUnlock.showProcesses'),
      run: () => void openExistingPathsInUnlockDialog(paths),
    });
  }

  const [action, secondaryAction] = actions;

  const toastId = toast.custom(markRaw(ToastStatic), {
    componentProps: {
      data: {
        type: 'error',
        title,
        description: error ?? '',
        ...(action && {
          actionText: action.text,
          onAction: () => {
            toast.dismiss(toastId);
            action.run();
          },
        }),
        ...(secondaryAction && {
          secondaryActionText: secondaryAction.text,
          onSecondaryAction: () => {
            toast.dismiss(toastId);
            secondaryAction.run();
          },
        }),
      },
    },
    duration: action ? ACTION_TOAST_DURATION_MS : options.duration,
  });
}

/** Tells what went wrong in one line. The dialog has the whole list. */
export function describeFailedItems(failedItems: FailedItems, error: string | null | undefined): string {
  const [firstItem] = failedItems.items;

  if (!firstItem) {
    return error ?? '';
  }

  const firstFailure = [getPathLeafName(firstItem.path), firstItem.reason].filter(Boolean).join(': ');

  return failedItems.count > 1
    ? `${i18n.global.t('failedItems.count', failedItems.count)} · ${firstFailure}`
    : firstFailure;
}
