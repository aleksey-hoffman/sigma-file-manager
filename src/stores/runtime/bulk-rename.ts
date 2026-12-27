// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ref, shallowRef } from 'vue';
import type { DirEntry } from '@/types/dir-entry';

export const useBulkRenameStore = defineStore('bulk-rename', () => {
  const isOpen = ref(false);
  const entries = shallowRef<DirEntry[]>([]);

  /** The counter follows the order of the entries. */
  function open(targetEntries: DirEntry[]) {
    entries.value = [...targetEntries];
    isOpen.value = true;
  }

  function close() {
    isOpen.value = false;
  }

  return {
    isOpen,
    entries,
    open,
    close,
  };
});
