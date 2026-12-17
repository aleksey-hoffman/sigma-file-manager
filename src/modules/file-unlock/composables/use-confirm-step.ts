// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { onBeforeUnmount, ref } from 'vue';

const CONFIRM_WINDOW_MS = 4000;

export function useConfirmStep() {
  const armedKey = ref<string | null>(null);
  let disarmTimer: ReturnType<typeof setTimeout> | null = null;

  function disarm() {
    if (disarmTimer) {
      clearTimeout(disarmTimer);
      disarmTimer = null;
    }

    armedKey.value = null;
  }

  function confirmOrArm(key: string, run: () => void) {
    if (armedKey.value === key) {
      disarm();
      run();
      return;
    }

    disarm();
    armedKey.value = key;
    disarmTimer = setTimeout(disarm, CONFIRM_WINDOW_MS);
  }

  function isArmed(key: string) {
    return armedKey.value === key;
  }

  onBeforeUnmount(disarm);

  return {
    confirmOrArm,
    isArmed,
    disarm,
  };
}
