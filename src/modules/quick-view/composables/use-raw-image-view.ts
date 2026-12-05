// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  computed, ref, toValue, watch, type MaybeRefOrGetter,
} from 'vue';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { isRawImageExtension } from '@/modules/navigator/utils/resolve-image-display-src';
import { getFileExtension, isHttpOrHttpsUrl } from '@/stores/runtime/quick-view';

function isLocalRawImagePath(path: string | null | undefined): path is string {
  if (!path || isHttpOrHttpsUrl(path)) {
    return false;
  }

  return isRawImageExtension(getFileExtension(path));
}

export function useRawImageView(path: MaybeRefOrGetter<string | null | undefined>) {
  const viewSrc = ref('');
  const isLoading = ref(false);
  const hasFailed = ref(false);
  let requestSequence = 0;

  const isRawImage = computed(() => isLocalRawImagePath(toValue(path)));

  watch(
    () => toValue(path),
    async (currentPath) => {
      const requestId = ++requestSequence;
      viewSrc.value = '';
      hasFailed.value = false;
      isLoading.value = false;

      if (!isLocalRawImagePath(currentPath)) {
        return;
      }

      isLoading.value = true;

      try {
        const viewPath = await invoke<string>('generate_raw_image_view', { path: currentPath });

        if (requestId === requestSequence) {
          viewSrc.value = convertFileSrc(viewPath);
        }
      }
      catch {
        if (requestId === requestSequence) {
          hasFailed.value = true;
        }
      }
      finally {
        if (requestId === requestSequence) {
          isLoading.value = false;
        }
      }
    },
    { immediate: true },
  );

  return {
    isRawImage,
    viewSrc,
    isLoading,
    hasFailed,
  };
}
