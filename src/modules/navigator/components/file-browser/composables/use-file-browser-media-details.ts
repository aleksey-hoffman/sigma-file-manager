// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, ref, watch, type ComputedRef } from 'vue';
import type { DirEntry } from '@/types/dir-entry';
import type { ListSortColumn } from '@/types/user-settings';
import { useMediaDetailsStore, type MediaDetailsRequest } from '@/stores/runtime/media-details';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { isMediaListColumnId, MEDIA_LIST_COLUMN_IDS } from '@/utils/media-details';
import type { FileBrowserVirtualRow } from './use-file-browser-virtual-layout';
import { getVirtualRowEntries } from '../utils/file-browser-virtual-rows';
import { getFileBrowserListColumnSettings } from '../utils/file-browser-list-column-settings';

interface UseFileBrowserMediaDetailsOptions {
  currentPath: ComputedRef<string>;
  directoryEntries: ComputedRef<DirEntry[]>;
  visibleRows: ComputedRef<FileBrowserVirtualRow[]>;
  layout: () => 'list' | 'grid' | undefined;
  sortColumn: ComputedRef<ListSortColumn | null>;
}

const VISIBLE_REQUEST_DELAY_MS = 50;
const DIRECTORY_REQUEST_DELAY_MS = 250;
const DIRECTORY_BATCH_SIZE = 200;
const UNREACHABLE_DRIVE_MS = 5000;

export function useFileBrowserMediaDetails(options: UseFileBrowserMediaDetailsOptions) {
  const userSettingsStore = useUserSettingsStore();
  const mediaDetailsStore = useMediaDetailsStore();
  const isLoadingForSort = ref(false);

  const hasVisibleMediaColumn = computed(() => {
    if (options.layout() !== 'list') {
      return false;
    }

    const { visibility } = getFileBrowserListColumnSettings(
      userSettingsStore.userSettings.navigator,
      options.currentPath.value,
    );

    return MEDIA_LIST_COLUMN_IDS.some(columnId => visibility[columnId]);
  });
  const isSortedByMediaDetail = computed(() => {
    return options.layout() !== undefined && isMediaListColumnId(options.sortColumn.value);
  });

  watch([options.visibleRows, hasVisibleMediaColumn], ([visibleRows, isEnabled], _previous, onCleanup) => {
    if (!isEnabled) {
      return;
    }

    const entries = getVirtualRowEntries(visibleRows).filter(mediaDetailsStore.needsDetails);

    if (entries.length === 0) {
      return;
    }

    let request: MediaDetailsRequest | null = null;
    const timer = setTimeout(() => {
      request = mediaDetailsStore.requestDetails(entries, { isBackground: false });
    }, VISIBLE_REQUEST_DELAY_MS);

    onCleanup(() => {
      clearTimeout(timer);
      request?.cancel();
    });
  }, { immediate: true });

  watch([options.directoryEntries, isSortedByMediaDetail], ([entries, isEnabled], _previous, onCleanup) => {
    if (!isEnabled || entries.length === 0) {
      return;
    }

    if (!entries.some(mediaDetailsStore.needsDetails)) {
      mediaDetailsStore.setReadyForSorting(entries);
    }

    const release = mediaDetailsStore.retainDetails(entries);
    let request: MediaDetailsRequest | null = null;
    let isCancelled = false;

    async function loadDirectory() {
      const visiblePaths = new Set(getVirtualRowEntries(options.visibleRows.value).map(entry => entry.path));
      const pending = entries.filter(mediaDetailsStore.needsDetails);
      const prioritized = [
        ...pending.filter(entry => visiblePaths.has(entry.path)),
        ...pending.filter(entry => !visiblePaths.has(entry.path)),
      ];

      if (prioritized.length === 0) {
        return;
      }

      isLoadingForSort.value = true;

      for (let start = 0; start < prioritized.length; start += DIRECTORY_BATCH_SIZE) {
        const startedAt = Date.now();
        request = mediaDetailsStore.requestDetails(
          prioritized.slice(start, start + DIRECTORY_BATCH_SIZE),
          { isBackground: true },
        );
        const readFiles = await request.finished;

        if (isCancelled) {
          return;
        }

        if (readFiles === 0 && Date.now() - startedAt > UNREACHABLE_DRIVE_MS) {
          break;
        }
      }

      isLoadingForSort.value = false;
      mediaDetailsStore.refreshDisplay();
      mediaDetailsStore.setReadyForSorting(entries);
    }

    const timer = setTimeout(loadDirectory, DIRECTORY_REQUEST_DELAY_MS);

    onCleanup(() => {
      isCancelled = true;
      isLoadingForSort.value = false;
      clearTimeout(timer);
      request?.cancel();
      release();
    });
  }, { immediate: true });

  return {
    isMediaSortLoading: computed(() => isLoadingForSort.value),
  };
}
