// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ref, shallowRef } from 'vue';

export interface FailedItem {
  path: string;
  reason: string;
}

export interface FailedItems {
  items: FailedItem[];
  /** Larger than the list when there were too many failures to keep them all. */
  count: number;
}

export const useFailedItemsStore = defineStore('failed-items', () => {
  const isOpen = ref(false);
  const failedItems = shallowRef<FailedItems>({
    items: [],
    count: 0,
  });

  function open(target: FailedItems) {
    failedItems.value = target;
    isOpen.value = true;
  }

  function close() {
    isOpen.value = false;
  }

  return {
    isOpen,
    failedItems,
    open,
    close,
  };
});
