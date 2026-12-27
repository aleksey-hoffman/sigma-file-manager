// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ref, shallowRef } from 'vue';
import { i18n } from '@/localization';

export type FailureKind = 'changed' | 'missing' | 'placeTaken' | 'noRecycleBin' | 'throughLink' | 'nameTaken' | 'replaced' | 'swapFailed';

export interface FailedItem {
  path: string;
  reason: string;
  /** Set when the app, not the system, refused to touch the item. */
  kind?: FailureKind | null;
}

export interface FailedItems {
  items: FailedItem[];
  /** Larger than the list when there were too many failures to keep them all. */
  count: number;
  /** Set when administrator rights could help with some of the items. */
  retryAsAdministrator?: () => void;
}

export function explainFailures(items: FailedItem[], count: number): FailedItems {
  return {
    items: items.map(item => item.kind
      ? {
          ...item,
          reason: i18n.global.t(`failedItems.reasons.${item.kind}`),
        }
      : item),
    count,
  };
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
