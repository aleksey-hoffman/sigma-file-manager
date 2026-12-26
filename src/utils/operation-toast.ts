// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { markRaw, type Component } from 'vue';
import { Undo2Icon } from '@lucide/vue';
import { invoke } from '@tauri-apps/api/core';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { i18n } from '@/localization';
import { useFileUnlockStore } from '@/stores/runtime/file-unlock';
import { usePlatformStore } from '@/stores/runtime/platform';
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
const IN_USE_TOAST_DURATION_MS = 10000;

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
  duration?: number;
};

export function showOperationErrorToast(options: OperationErrorToastOptions) {
  const { error, paths } = options;

  if (paths.length === 0) {
    showErrorToast(options, false);
    return;
  }

  if (isFileInUseError(error)) {
    showErrorToast(options, true);
    return;
  }

  // Windows reports renaming or moving a folder with an open file inside as access denied
  if (usePlatformStore().isWindows && isAccessDeniedError(error)) {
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
  const { title, error, paths } = options;

  const toastId = toast.custom(markRaw(ToastStatic), {
    componentProps: {
      data: {
        type: 'error',
        title,
        description: error ?? '',
        ...(canUnlock && {
          actionText: i18n.global.t('fileUnlock.showProcesses'),
          onAction: () => {
            toast.dismiss(toastId);
            void openExistingPathsInUnlockDialog(paths);
          },
        }),
      },
    },
    duration: canUnlock ? IN_USE_TOAST_DURATION_MS : options.duration,
  });
}
