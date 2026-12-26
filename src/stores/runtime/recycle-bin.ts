// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ArchiveRestoreIcon } from '@lucide/vue';
import { ref, shallowRef } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { refreshDirectories } from '@/composables/file-operation-undo';
import { notifyPathsMoved } from '@/composables/record-moved-paths';
import { i18n } from '@/localization';
import { DIR_CHANGE_EVENT, type DirChangePayload } from '@/modules/navigator/constants/dir-watcher';
import { useDeleteJobsStore } from '@/stores/runtime/delete-jobs';
import type { DirContents } from '@/types/dir-entry';
import { getParentDirectory } from '@/utils/normalize-path';
import { showOperationErrorToast, showOperationToast } from '@/utils/operation-toast';
import { isTrashedEntry, type TrashedDirEntry } from '@/utils/trash-entry';
import { RECYCLE_BIN_VIRTUAL_PATH } from '@/utils/virtual-path-constants';

interface RestoreReport {
  restored: {
    originalPath: string;
    restoredPath: string;
  }[];
  failed: {
    name: string;
    error: string;
  }[];
}

export interface RecycleBinDeletion {
  entries: TrashedDirEntry[];
  isWholeBin: boolean;
}

export const useRecycleBinStore = defineStore('recycle-bin', () => {
  const deleteJobsStore = useDeleteJobsStore();
  const pendingDeletion = shallowRef<RecycleBinDeletion | null>(null);
  const isEmpty = ref(false);
  let isTracking = false;

  async function updateIsEmpty() {
    try {
      isEmpty.value = await invoke<boolean>('is_recycle_bin_empty');
    }
    catch (error) {
      isEmpty.value = false;
      console.warn('Failed to check the recycle bin:', error);
    }
  }

  async function trackIsEmpty() {
    if (isTracking) {
      return;
    }

    isTracking = true;

    try {
      await listen<DirChangePayload>(DIR_CHANGE_EVENT, (event) => {
        if (event.payload.watchedPath === RECYCLE_BIN_VIRTUAL_PATH) {
          void updateIsEmpty();
        }
      });
      await invoke('watch_directory', { path: RECYCLE_BIN_VIRTUAL_PATH });
    }
    catch (error) {
      console.warn('Failed to watch the recycle bin:', error);
    }

    await updateIsEmpty();
  }

  function showError(titleKey: string, error: string) {
    showOperationErrorToast({
      title: i18n.global.t(titleKey),
      error,
      paths: [],
      duration: 5000,
    });
  }

  async function readItems(): Promise<TrashedDirEntry[]> {
    const contents = await invoke<DirContents>('read_recycle_bin');
    return contents.entries.filter(isTrashedEntry);
  }

  async function refreshAfterChange(entries: TrashedDirEntry[], changedDirectories: string[] = []) {
    const remainingPaths = new Set((await readItems()).map(entry => entry.path));
    await notifyPathsMoved(entries.map(entry => entry.path).filter(path => !remainingPaths.has(path)));
    await refreshDirectories([RECYCLE_BIN_VIRTUAL_PATH, ...changedDirectories]);
  }

  async function restore(entries: TrashedDirEntry[]) {
    if (entries.length === 0) {
      return;
    }

    let report: RestoreReport;

    try {
      report = await invoke<RestoreReport>('restore_recycle_bin_items', {
        itemIds: entries.map(entry => entry.trash_metadata.id),
      });
    }
    catch (error) {
      showError('recycleBin.restoreFailed', String(error));
      return;
    }

    const restoredPaths = report.restored.map(item => item.restoredPath);

    if (restoredPaths.length > 0) {
      showOperationToast({
        icon: ArchiveRestoreIcon,
        title: i18n.global.t('recycleBin.restoredNItems', restoredPaths.length),
        paths: { sources: restoredPaths },
        duration: 2500,
      });
    }

    if (report.failed.length > 0) {
      showError('recycleBin.restoreFailed', report.failed[0].error);
    }

    await refreshAfterChange(entries, restoredPaths.map(getParentDirectory));
  }

  function requestDelete(entries: TrashedDirEntry[]) {
    if (entries.length > 0) {
      pendingDeletion.value = {
        entries,
        isWholeBin: false,
      };
    }
  }

  async function requestEmpty() {
    try {
      const entries = await readItems();

      if (entries.length > 0) {
        pendingDeletion.value = {
          entries,
          isWholeBin: true,
        };
      }
    }
    catch (error) {
      showError('notifications.errorDeleteItems', String(error));
    }
  }

  function cancelDeletion() {
    pendingDeletion.value = null;
  }

  async function confirmDeletion() {
    const deletion = pendingDeletion.value;
    pendingDeletion.value = null;

    if (!deletion) {
      return;
    }

    const { entries, isWholeBin } = deletion;

    try {
      await deleteJobsStore.startRecycleBinJob(
        isWholeBin ? null : entries.map(entry => entry.trash_metadata.id),
        {
          paths: entries.map(entry => entry.path),
          sourceDisplayName: entries.length === 1
            ? entries[0].name
            : i18n.global.t('common.itemCount', { count: entries.length }),
        },
        {
          label: i18n.global.t('notifications.deletingItems'),
          displayPath: i18n.global.t('recycleBin.title'),
        },
      );
      await refreshAfterChange(entries);
    }
    catch (error) {
      showError('notifications.errorDeleteItems', String(error));
    }
  }

  return {
    pendingDeletion,
    isEmpty,
    trackIsEmpty,
    restore,
    requestDelete,
    requestEmpty,
    cancelDeletion,
    confirmDeletion,
  };
});
