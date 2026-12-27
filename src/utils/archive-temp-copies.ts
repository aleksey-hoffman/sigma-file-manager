// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { markRaw } from 'vue';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { i18n } from '@/localization';
import { useArchiveJobsStore } from '@/stores/runtime/archive-jobs';
import { useArchivePasswordStore } from '@/stores/runtime/archive-password';
import { getContainingArchive, isInsideArchive } from '@/utils/archive-paths';
import {
  getErrorText,
  isArchiveCancelledError,
  translateArchiveErrorMessage,
} from '@/utils/translate-archive-error-message';

export function showArchiveErrorToast(error: unknown): void {
  toast.custom(markRaw(ToastStatic), {
    componentProps: {
      data: {
        type: 'error',
        title: i18n.global.t('archive.operationErrorTitle'),
        description: translateArchiveErrorMessage(getErrorText(error)),
      },
    },
    duration: 5000,
  });
}

/**
 * Programs can't read files inside of an archive, so they get temporary copies. Other paths stay as
 * they are. Returns null when the user cancelled it or it failed, which the user was told about.
 */
export async function getPathsOnDisk(
  paths: string[],
  options: { readOnly: boolean } = { readOnly: true },
): Promise<string[] | null> {
  const pathsByArchive = new Map<string, string[]>();

  for (const path of paths) {
    const archivePath = isInsideArchive(path) ? getContainingArchive(path) : null;

    if (archivePath) {
      pathsByArchive.set(archivePath, [...(pathsByArchive.get(archivePath) ?? []), path]);
    }
  }

  if (pathsByArchive.size === 0) {
    return paths;
  }

  const copies = new Map<string, string>();

  try {
    for (const [archivePath, entryPaths] of pathsByArchive) {
      const copiedPaths = await useArchivePasswordStore().runUnlocked(
        archivePath,
        () => useArchiveJobsStore().copyEntriesToTemp(entryPaths, options.readOnly),
      );

      if (!copiedPaths) {
        return null;
      }

      entryPaths.forEach((path, index) => copies.set(path, copiedPaths[index]));
    }
  }
  catch (error) {
    if (!isArchiveCancelledError(error)) {
      showArchiveErrorToast(error);
    }

    return null;
  }

  return paths.map(path => copies.get(path) ?? path);
}
