// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ref } from 'vue';
import { i18n } from '@/localization';
import { useClipboardStore } from '@/stores/runtime/clipboard';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import type { DirEntry } from '@/types/dir-entry';
import { resolveSourcePathIsDir } from '@/utils/copy-move-operation';
import { hasVirtualOrTrashedEntry } from '@/utils/entry-action-policy';
import { arePathsEquivalent } from '@/utils/file-operation-paths';
import { useOperationHistoryStore, type HistoryStep } from '@/stores/runtime/operation-history';
import { showOperationToast } from '@/utils/operation-toast';

const TOAST_DURATION_MS = 2500;

export const useShelfStore = defineStore('shelf', () => {
  const clipboardStore = useClipboardStore();
  const userStatsStore = useUserStatsStore();
  const isPanelOpen = ref(false);

  function canAdd(entries: DirEntry[]): boolean {
    return entries.length > 0
      && !hasVirtualOrTrashedEntry(entries)
      && !entries.some(entry => isTemporaryClipboardImage(entry.path));
  }

  /** The next copied image replaces this file. */
  function isTemporaryClipboardImage(path: string): boolean {
    const imagePath = clipboardStore.clipboardImage?.tempPath;
    return imagePath ? arePathsEquivalent(path, imagePath) : false;
  }

  function areAllOnShelf(entries: DirEntry[]): boolean {
    return entries.every(entry => userStatsStore.isOnShelf(entry.path));
  }

  async function add(items: {
    path: string;
    isFile: boolean;
  }[]): Promise<number> {
    const addedAt = Date.now();
    return await userStatsStore.addToShelf(items.map(({ path, isFile }) => ({
      path,
      isFile,
      addedAt,
    })));
  }

  async function addEntries(entries: DirEntry[]): Promise<number> {
    if (!canAdd(entries)) {
      return 0;
    }

    return await add(entries.map(entry => ({
      path: entry.path,
      isFile: entry.is_file,
    })));
  }

  async function addPaths(paths: string[]): Promise<number> {
    const pathIsDir = await resolveSourcePathIsDir(paths);

    return await add(paths.map((path, pathIndex) => ({
      path,
      isFile: !pathIsDir[pathIndex],
    })));
  }

  async function addEntriesWithToast(entries: DirEntry[]) {
    const addedCount = await addEntries(entries);

    if (addedCount > 0) {
      showOperationToast({
        title: i18n.global.t('shelf.addedItems', addedCount),
        duration: TOAST_DURATION_MS,
      });
    }
  }

  async function removeWithUndo(paths: string[]) {
    const removedItems = await userStatsStore.removeFromShelf(paths);

    if (removedItems.length > 0) {
      const title = i18n.global.t('shelf.removedItems', removedItems.length);
      const putBack: HistoryStep = {
        title,
        run: async () => {
          await userStatsStore.addToShelf(removedItems);
          return { reverse: removeAgain };
        },
      };
      const removeAgain: HistoryStep = {
        title,
        run: async () => {
          await userStatsStore.removeFromShelf(removedItems.map(item => item.path));
          return { reverse: putBack };
        },
      };
      useOperationHistoryStore().record(putBack, { title });
    }
  }

  async function toggleEntries(entries: DirEntry[]) {
    if (!canAdd(entries)) {
      return;
    }

    if (areAllOnShelf(entries)) {
      await removeWithUndo(entries.map(entry => entry.path));
    }
    else {
      await addEntriesWithToast(entries);
    }
  }

  function togglePanel() {
    isPanelOpen.value = !isPanelOpen.value;
  }

  return {
    isPanelOpen,
    canAdd,
    areAllOnShelf,
    addEntries,
    addPaths,
    addEntriesWithToast,
    removeWithUndo,
    toggleEntries,
    togglePanel,
  };
});
