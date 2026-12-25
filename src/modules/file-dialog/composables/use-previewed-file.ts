// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { shallowRef, watch } from 'vue';
import { useEventListener, useTimeoutFn } from '@vueuse/core';
import { UI_CONSTANTS } from '@/constants';
import type { DirEntry } from '@/types/dir-entry';

/**
 * The preview takes space from the files, so they move when it opens or closes. That waits until no
 * double click or drag can be in progress: the pointer would end up on another file.
 */
export function usePreviewedFile(
  selectedFile: () => DirEntry | undefined,
  currentPath: () => string,
) {
  const previewedFile = shallowRef<DirEntry>();
  let isPointerDown = false;

  function showSelectedFile() {
    stop();
    previewedFile.value = selectedFile();
  }

  const { start, stop } = useTimeoutFn(() => {
    if (!isPointerDown) {
      showSelectedFile();
    }
  }, UI_CONSTANTS.DOUBLE_CLICK_DELAY, { immediate: false });

  useEventListener(window, 'pointerdown', () => {
    isPointerDown = true;
  }, { capture: true });

  useEventListener(window, ['pointerup', 'pointercancel', 'blur'], () => {
    isPointerDown = false;

    if (!!selectedFile() !== !!previewedFile.value) {
      start();
    }
  }, { capture: true });

  watch(selectedFile, (file) => {
    if (file && previewedFile.value) {
      showSelectedFile();
    }
    else {
      start();
    }
  });

  watch(currentPath, showSelectedFile);

  return previewedFile;
}
