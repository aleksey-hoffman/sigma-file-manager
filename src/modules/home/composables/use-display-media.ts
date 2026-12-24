// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, watch } from 'vue';
import { useEventListener, useIntervalFn } from '@vueuse/core';
import { useBackgroundMediaStore } from '@/stores/runtime/background-media';
import { isBundledBackground } from '@/data/background-media';
import { useBackgroundMedia } from './use-background-media';
import type { MediaItem } from './use-background-media';

const MISSING_MEDIA_RETRY_MS = 60_000;

/**
 * What to show for the selected media. The bundled background stands in while the selected one
 * is downloading, can't be downloaded or can't be displayed. The saved selection stays as it is.
 */
export function useDisplayMedia(getSelectedItem: () => MediaItem | null) {
  const backgroundMediaStore = useBackgroundMediaStore();
  const {
    allMediaItems,
    getMediaAvailability,
    getMediaType,
    getMediaUrl,
    getPositionKey,
    isMediaReady,
    ensureMediaCached,
  } = useBackgroundMedia();

  const displayItem = computed((): MediaItem | null => {
    const selectedItem = getSelectedItem();

    if (!selectedItem || isMediaReady(selectedItem)) {
      return selectedItem;
    }

    // Until the cache has been read, a downloaded background looks like a missing one.
    if (!backgroundMediaStore.isCacheListed && getMediaAvailability(selectedItem) !== 'unavailable') {
      return null;
    }

    return allMediaItems.value.find(item => item.kind === 'builtin' && isBundledBackground(item.data)) ?? null;
  });

  const displayUrl = computed(() => (displayItem.value ? getMediaUrl(displayItem.value) : ''));
  const displayType = computed(() => (displayItem.value ? getMediaType(displayItem.value) : 'image'));

  function cacheSelectedItem() {
    const selectedItem = getSelectedItem();

    if (selectedItem) {
      void ensureMediaCached(selectedItem);
    }
  }

  watch(() => {
    const selectedItem = getSelectedItem();

    return selectedItem
      ? `${getPositionKey(selectedItem)}|${getMediaUrl(selectedItem)}|${isMediaReady(selectedItem)}|${backgroundMediaStore.isCacheListed}`
      : '';
  }, cacheSelectedItem, { immediate: true });

  watch(() => {
    const selectedItem = getSelectedItem();

    return selectedItem !== null && getMediaAvailability(selectedItem) === 'available';
  }, (isAvailable) => {
    if (isAvailable) {
      cacheSelectedItem();
    }
  });

  useIntervalFn(cacheSelectedItem, MISSING_MEDIA_RETRY_MS);

  useEventListener(window, 'online', () => {
    backgroundMediaStore.resetDownloadFailures();
    cacheSelectedItem();
  });

  return {
    displayItem,
    displayUrl,
    displayType,
    markMediaUnusable: backgroundMediaStore.markMediaUnusable,
  };
}
