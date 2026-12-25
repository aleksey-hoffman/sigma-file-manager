// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, shallowRef, watch, type Ref } from 'vue';
import { useDebounceFn } from '@vueuse/core';
import normalizePath from '@/utils/normalize-path';
import { getFreePath, isDirectory, pathExists } from '../api';

const CHECK_DELAY_MS = 150;
const MIN_NOTICE_TIME_MS = 600;

interface NameConflict {
  path: string;
  freePath: string;
  shownAt: number;
}

/** Tells while the user types that saving to `targetPath` would replace a file. */
export function useNameConflict(targetPath: Readonly<Ref<string | null>>) {
  const foundConflict = shallowRef<NameConflict | null>(null);
  let latestCheckId = 0;
  let windowShownAt = Infinity;
  const nameConflict = computed(() => (
    foundConflict.value?.path === targetPath.value ? foundConflict.value : null
  ));

  async function checkNameConflict() {
    const checkedPath = targetPath.value;
    const checkId = ++latestCheckId;

    if (!checkedPath) {
      foundConflict.value = null;
      return;
    }

    const isTaken = await pathExists(checkedPath) && !await isDirectory(checkedPath);
    const freePath = isTaken
      ? normalizePath(await getFreePath(checkedPath))
      : null;

    if (checkId !== latestCheckId) {
      return;
    }

    if (freePath === null) {
      foundConflict.value = null;
    }
    else if (foundConflict.value?.path !== checkedPath) {
      foundConflict.value = {
        path: checkedPath,
        freePath,
        shownAt: performance.now(),
      };
    }
  }

  const checkNameConflictSoon = useDebounceFn(checkNameConflict, CHECK_DELAY_MS);

  watch(targetPath, () => void checkNameConflictSoon());

  /** A notice that has only just appeared was not read yet, so it can't be taken as an answer. */
  function wasConflictNoticed(): boolean {
    return nameConflict.value !== null
      && performance.now() - Math.max(nameConflict.value.shownAt, windowShownAt) >= MIN_NOTICE_TIME_MS;
  }

  function setWindowShown(isShown: boolean) {
    windowShownAt = isShown ? performance.now() : Infinity;
  }

  return {
    nameConflict,
    checkNameConflict,
    wasConflictNoticed,
    setWindowShown,
  };
}
