// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ref } from 'vue';

export const useFileUnlockStore = defineStore('file-unlock', () => {
  const isOpen = ref(false);
  const paths = ref<string[]>([]);

  function open(targetPaths: string[]) {
    if (targetPaths.length === 0) {
      return;
    }

    paths.value = [...new Set(targetPaths)];
    isOpen.value = true;
  }

  function close() {
    isOpen.value = false;
  }

  return {
    isOpen,
    paths,
    open,
    close,
  };
});
