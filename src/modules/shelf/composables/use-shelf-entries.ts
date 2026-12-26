// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, ref, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { useEventListener } from '@vueuse/core';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import type { DirEntry } from '@/types/dir-entry';
import type { ShelfItem } from '@/types/user-stats';
import { createPathDirEntry } from '@/utils/create-path-dir-entry';

const ENTRY_BATCH_SIZE = 8;

export type ShelfEntry = {
  path: string;
  entry: DirEntry;
  isMissing: boolean;
};

async function readShelfEntry(item: ShelfItem): Promise<ShelfEntry> {
  try {
    return {
      path: item.path,
      entry: await invoke<DirEntry>('get_dir_entry_with_timeout', { path: item.path }),
      isMissing: false,
    };
  }
  catch {
    // A drive that does not answer in time says nothing about the file.
    const exists = await invoke<boolean | null>('path_exists_with_timeout', { path: item.path }).catch(() => null);

    return {
      path: item.path,
      entry: createPathDirEntry(item.path, item.isFile),
      isMissing: exists === false,
    };
  }
}

export function useShelfEntries(isOpen: () => boolean) {
  const userStatsStore = useUserStatsStore();
  const readEntries = ref(new Map<string, ShelfEntry>());
  let latestReadId = 0;

  const shelfEntries = computed<ShelfEntry[]>(() => userStatsStore.shelf.map(item => (
    readEntries.value.get(item.path) ?? {
      path: item.path,
      entry: createPathDirEntry(item.path, item.isFile),
      isMissing: false,
    }
  )));

  async function refresh() {
    const readId = ++latestReadId;
    const items = [...userStatsStore.shelf];
    const paths = new Set(items.map(item => item.path));

    readEntries.value = new Map([...readEntries.value].filter(([path]) => paths.has(path)));

    for (let startIndex = 0; startIndex < items.length; startIndex += ENTRY_BATCH_SIZE) {
      const batch = await Promise.all(items.slice(startIndex, startIndex + ENTRY_BATCH_SIZE).map(readShelfEntry));

      if (readId !== latestReadId) {
        return;
      }

      for (const shelfEntry of batch) {
        readEntries.value.set(shelfEntry.path, shelfEntry);
      }
    }
  }

  watch([isOpen, () => userStatsStore.shelf.map(item => item.path).join('\n')], ([open]) => {
    if (open) {
      void refresh();
    }
  }, { immediate: true });

  useEventListener(window, 'focus', () => {
    if (isOpen()) {
      void refresh();
    }
  });

  return { shelfEntries };
}
