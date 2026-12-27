// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, watch } from 'vue';
import type { DirEntry } from '@/types/dir-entry';
import { useMediaDetailsStore } from '@/stores/runtime/media-details';
import { isolateLeftToRight } from '@/utils/bidi';
import { canHaveMediaDuration, formatMediaDuration } from '@/utils/media-details';

const REQUEST_DELAY_MS = 300;
const MAX_FILES = 1000;

/** How long the selected songs and videos play together, null until all of them are known. */
export function useSelectionDuration(getSelectedEntries: () => DirEntry[]) {
  const mediaDetailsStore = useMediaDetailsStore();
  const timedEntries = computed(() => {
    const entries = getSelectedEntries().filter(canHaveMediaDuration);
    return entries.length > 1 && entries.length <= MAX_FILES ? entries : [];
  });

  watch(timedEntries, (entries, _previous, onCleanup) => {
    if (!entries.some(mediaDetailsStore.needsDetails)) {
      return;
    }

    let cancelRequest: (() => void) | null = null;
    const timer = setTimeout(async () => {
      const request = mediaDetailsStore.requestDetails(entries, { isBackground: true });
      cancelRequest = request.cancel;
      await request.finished;
      mediaDetailsStore.refreshDisplay();
    }, REQUEST_DELAY_MS);

    onCleanup(() => {
      clearTimeout(timer);
      cancelRequest?.();
    });
  }, { immediate: true });

  return computed(() => {
    let totalSeconds = 0;

    for (const entry of timedEntries.value) {
      const duration = mediaDetailsStore.getDetails(entry)?.duration;

      if (!duration) return null;
      totalSeconds += duration;
    }

    return totalSeconds > 0 ? isolateLeftToRight(formatMediaDuration(totalSeconds)) : null;
  });
}
