// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { onScopeDispose, ref } from 'vue';
import { i18n } from '@/localization';
import { useDeleteJobsStore } from '@/stores/runtime/delete-jobs';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { showOperationErrorToast } from '@/utils/operation-toast';
import { planDeleteJobs } from '@/utils/recycle-bin-delete';

export function useDeleteConfirm() {
  const userStats = useUserStatsStore();
  const deleteJobsStore = useDeleteJobsStore();
  const isOpen = ref(false);
  const pendingPaths = ref<string[]>([]);
  const isProtected = ref(false);
  const isTrashUnavailable = ref(false);
  let pendingResolve: ((confirmed: boolean) => void) | null = null;
  let planning = false;
  let disposed = false;

  function requestConfirm(
    paths: string[],
    reason: {
      protectedItems?: boolean;
      trashUnavailable?: boolean;
    },
  ): Promise<boolean> {
    if (disposed) {
      if (reason.trashUnavailable) {
        showOperationErrorToast({
          title: i18n.global.t('notifications.errorTrashItems'),
          error: i18n.global.t('fileBrowser.deleteDialog.trashUnavailable'),
          paths,
        });
      }

      return Promise.resolve(false);
    }

    pendingPaths.value = paths;
    isProtected.value = reason.protectedItems ?? false;
    isTrashUnavailable.value = reason.trashUnavailable ?? false;
    return new Promise((resolve) => {
      pendingResolve = resolve;
      isOpen.value = true;
    });
  }

  async function planDeletion(entries: { path: string }[], useTrash: boolean) {
    if (planning || disposed || !entries.length) return null;

    planning = true;

    try {
      // Selection can change while either dialog is open.
      const paths = entries.map(entry => entry.path);
      const protectedPaths = userStats.getProtectedPaths(paths);

      if (protectedPaths.length && !await requestConfirm(protectedPaths, { protectedItems: true })) {
        return null;
      }

      return await planDeleteJobs({
        entries: paths.map(path => ({ path })),
        useTrash,
        requestPermanentConfirm: pending => requestConfirm(
          pending.map(entry => entry.path),
          { trashUnavailable: useTrash },
        ),
        listRecycleBinUnavailablePaths: deleteJobsStore.checkTrash,
      });
    }
    finally {
      planning = false;
    }
  }

  function finish(confirmed: boolean) {
    isOpen.value = false;
    pendingResolve?.(confirmed);
    pendingResolve = null;
  }

  function handleOpenChange(open: boolean) {
    if (!open) finish(false);
  }

  onScopeDispose(() => {
    disposed = true;
    finish(false);
  });

  return {
    isOpen,
    pendingPaths,
    isProtected,
    isTrashUnavailable,
    planDeletion,
    handleConfirm: () => finish(true),
    handleOpenChange,
  };
}
