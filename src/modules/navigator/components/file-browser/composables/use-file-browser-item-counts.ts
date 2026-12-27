// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, nextTick, watch, type ComputedRef } from 'vue';
import type { DirEntry } from '@/types/dir-entry';
import { useItemCountsStore } from '@/stores/runtime/item-counts';
import { getUncServerName } from '@/utils/virtual-path-constants';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import type { FileBrowserVirtualRow } from './use-file-browser-virtual-layout';
import { getVirtualRowEntries } from '../utils/file-browser-virtual-rows';
import { getNavigatorSortSettingsForLayout } from '@/modules/navigator/components/file-browser/utils/file-browser-sort-columns';
import { getFileBrowserListColumnSettings } from '../utils/file-browser-list-column-settings';
import { resolveNavigatorFolderSettings } from '@/modules/navigator/utils/resolve-navigator-folder-settings';
import { isArchiveLocation } from '@/utils/archive-paths';

interface UseFileBrowserItemCountsOptions {
  enabled: boolean;
  currentPath: ComputedRef<string>;
  directoryEntries: ComputedRef<DirEntry[]>;
  visibleRows: ComputedRef<FileBrowserVirtualRow[]>;
  layout: () => 'list' | 'grid' | undefined;
}

const VISIBLE_ITEM_COUNT_REQUEST_DELAY_MS = 50;
const DIRECTORY_ITEM_COUNT_REQUEST_DELAY_MS = 250;
const DIRECTORY_ITEM_COUNT_BATCH_SIZE = 300;
const SORT_ITEM_COUNT_REVISION_DEBOUNCE_MS = 250;

export function useFileBrowserItemCounts(options: UseFileBrowserItemCountsOptions): void {
  const userSettingsStore = useUserSettingsStore();
  const itemCountsStore = useItemCountsStore();
  let hydrationGeneration = 0;

  const appliedFolderSettings = computed(() => resolveNavigatorFolderSettings(
    userSettingsStore.userSettings.navigator,
    options.currentPath.value,
  ));
  const shouldHydrateItemCounts = computed(() => {
    if (getUncServerName(options.currentPath.value) || isArchiveLocation(options.currentPath.value)) {
      return false;
    }

    const columnVisibility = getFileBrowserListColumnSettings(
      userSettingsStore.userSettings.navigator,
      options.currentPath.value,
    ).visibility;
    const activeSortColumn = getNavigatorSortSettingsForLayout(
      appliedFolderSettings.value,
      options.layout(),
    ).column;

    return options.layout() === 'grid'
      || columnVisibility.items
      || activeSortColumn === 'items';
  });
  const shouldHydrateDirectoryItemCountsForSort = computed(() => {
    const activeSortColumn = getNavigatorSortSettingsForLayout(
      appliedFolderSettings.value,
      options.layout(),
    ).column;

    return (options.layout() === 'list' || options.layout() === 'grid')
      && activeSortColumn === 'items';
  });
  const showHiddenFiles = computed(() => appliedFolderSettings.value.showHiddenFiles);
  const itemCountRequestOptions = computed(() => ({
    includeHiddenFiles: showHiddenFiles.value,
  }));

  if (!options.enabled) {
    return;
  }

  watch(
    [
      options.visibleRows,
      shouldHydrateItemCounts,
      options.currentPath,
      showHiddenFiles,
    ],
    ([visibleRows, shouldHydrate], _previousValue, onCleanup) => {
      if (!shouldHydrate || !options.currentPath.value) {
        return;
      }

      const visiblePaths = getVirtualRowEntries(visibleRows)
        .filter(entry => entry.is_dir)
        .map(entry => entry.path);

      if (visiblePaths.length === 0) {
        return;
      }

      const release = itemCountsStore.retainCounts(visiblePaths, showHiddenFiles.value);
      const timer = setTimeout(() => {
        itemCountsStore.requestItemCountsBatch(visiblePaths, itemCountRequestOptions.value);
      }, VISIBLE_ITEM_COUNT_REQUEST_DELAY_MS);

      onCleanup(() => {
        release();
        clearTimeout(timer);
      });
    },
    { immediate: true },
  );

  watch(
    [
      options.directoryEntries,
      shouldHydrateItemCounts,
      shouldHydrateDirectoryItemCountsForSort,
      options.currentPath,
      showHiddenFiles,
    ],
    ([entries, shouldHydrate, shouldHydrateForSort], _previousValue, onCleanup) => {
      const generation = ++hydrationGeneration;

      if (!shouldHydrate || !shouldHydrateForSort || !options.currentPath.value || entries.length === 0) {
        return;
      }

      const paths = entries.filter(entry => entry.is_dir).map(entry => entry.path);
      const release = itemCountsStore.retainCounts(paths, showHiddenFiles.value);
      let isCancelled = false;
      let sortRevisionTimer: ReturnType<typeof setTimeout> | null = null;

      function scheduleSortRevision() {
        if (!shouldHydrateForSort || sortRevisionTimer) {
          return;
        }

        sortRevisionTimer = setTimeout(() => {
          sortRevisionTimer = null;

          if (!isCancelled && generation === hydrationGeneration) {
            itemCountsStore.refreshSortRevision();
          }
        }, SORT_ITEM_COUNT_REVISION_DEBOUNCE_MS);
      }

      function flushSortRevision() {
        if (!shouldHydrateForSort) {
          return;
        }

        if (sortRevisionTimer) {
          clearTimeout(sortRevisionTimer);
          sortRevisionTimer = null;
        }

        if (!isCancelled && generation === hydrationGeneration) {
          itemCountsStore.refreshSortRevision();
        }
      }

      const timer = setTimeout(async () => {
        const pathsNeedingItemCounts = getPrioritizedItemCountPaths(
          paths,
          getVirtualRowEntries(options.visibleRows.value).map(entry => entry.path),
          path => itemCountsStore.hasSufficientItemCount(path, showHiddenFiles.value),
        );

        for (
          let startIndex = 0;
          startIndex < pathsNeedingItemCounts.length;
          startIndex += DIRECTORY_ITEM_COUNT_BATCH_SIZE
        ) {
          if (isCancelled || generation !== hydrationGeneration) {
            return;
          }

          const didUpdateItemCounts = await itemCountsStore.requestItemCountsBatch(
            pathsNeedingItemCounts.slice(startIndex, startIndex + DIRECTORY_ITEM_COUNT_BATCH_SIZE),
            itemCountRequestOptions.value,
          );

          if (didUpdateItemCounts) {
            scheduleSortRevision();
          }

          await nextTick();
        }

        flushSortRevision();
      }, DIRECTORY_ITEM_COUNT_REQUEST_DELAY_MS);

      onCleanup(() => {
        release();
        isCancelled = true;
        clearTimeout(timer);

        if (sortRevisionTimer) {
          clearTimeout(sortRevisionTimer);
          sortRevisionTimer = null;
        }
      });
    },
    { immediate: true },
  );
}

function getPrioritizedItemCountPaths(
  paths: string[],
  visiblePaths: string[],
  hasSufficientItemCount: (path: string) => boolean,
): string[] {
  const visiblePathSet = new Set(visiblePaths);
  const visiblePathsNeedingItemCounts: string[] = [];
  const backgroundPathsNeedingItemCounts: string[] = [];

  for (const path of paths) {
    if (hasSufficientItemCount(path)) {
      continue;
    }

    if (visiblePathSet.has(path)) {
      visiblePathsNeedingItemCounts.push(path);
    }
    else {
      backgroundPathsNeedingItemCounts.push(path);
    }
  }

  return [
    ...visiblePathsNeedingItemCounts,
    ...backgroundPathsNeedingItemCounts,
  ];
}
