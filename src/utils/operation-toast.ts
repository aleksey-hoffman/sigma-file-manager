// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { markRaw, type Component } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { i18n } from '@/localization';
import type { MovedPathPair } from '@/stores/runtime/clipboard';
import { useFailedItemsStore, type FailedItems } from '@/stores/runtime/failed-items';
import { useFileUnlockStore } from '@/stores/runtime/file-unlock';
import { usePlatformStore } from '@/stores/runtime/platform';
import { getParentDirectory, getPathLeafName } from '@/utils/normalize-path';
import { isAccessDeniedError, isFileInUseError } from '@/modules/file-unlock/utils/file-in-use-error';

export type OperationToastPaths = {
  sources: string[];
  destination?: string;
};

type ToastAction = {
  icon?: Component;
  text: string;
  run: () => void;
};

export type OperationToastOptions = {
  title: string;
  subtitle?: string;
  icon?: Component;
  description?: string;
  paths?: OperationToastPaths;
  duration?: number;
  action?: ToastAction;
};

const ACTION_TOAST_DURATION_MS = 10000;

export function showOperationToast(options: OperationToastOptions): string | number {
  const { title, subtitle, icon, description = '', paths, action } = options;

  const toastId = toast.custom(markRaw(ToastStatic), {
    componentProps: {
      data: {
        icon,
        title,
        subtitle,
        description,
        paths,
        ...(action && {
          actionIcon: action.icon,
          actionText: action.text,
          onAction: () => {
            toast.dismiss(toastId);
            action.run();
          },
        }),
      },
    },
    duration: options.duration,
  });

  return toastId;
}

export function summarizeMovedPaths(movedPaths: MovedPathPair[]): OperationToastPaths | undefined {
  if (movedPaths.length === 0) {
    return undefined;
  }

  const folders = new Set(movedPaths.map(movedPath => getParentDirectory(movedPath.to)));
  const [folder] = folders;

  return {
    sources: movedPaths.map(movedPath => movedPath.displayFrom ?? movedPath.from),
    destination: movedPaths.length === 1
      ? movedPaths[0].to
      : folders.size === 1 ? folder : undefined,
  };
}

type OperationErrorToastOptions = {
  title: string;
  error?: string | null;
  paths: string[];
  failedItems?: FailedItems;
  duration?: number;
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

  if (failedItems?.retryAsAdministrator) {
    actions.push({
      text: i18n.global.t('failedItems.retryAsAdministrator'),
      run: failedItems.retryAsAdministrator,
    });
  }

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

  // The toast has room for two. The dialog of the failed items can also retry.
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
