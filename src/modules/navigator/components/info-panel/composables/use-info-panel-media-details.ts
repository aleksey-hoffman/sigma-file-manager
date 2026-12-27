// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, ref, watch } from 'vue';
import type { DirEntry } from '@/types/dir-entry';
import type { MediaDetails } from '@/types/media-details';
import { useMediaDetailsStore } from '@/stores/runtime/media-details';

const LOADING_STATE_DELAY_MS = 150;

/** The details of the selected file, null when it has none and undefined while a slow file is being read. */
export function useInfoPanelMediaDetails(getEntry: () => DirEntry | null) {
  const mediaDetailsStore = useMediaDetailsStore();
  const shownDetails = ref<MediaDetails | null | undefined>(null);
  const currentDetails = computed(() => {
    const entry = getEntry();
    return entry ? mediaDetailsStore.getDetails(entry) : null;
  });

  // Reading takes a few milliseconds. The details of the previous file stay for that long,
  // because an empty section in between would make the panel flicker and lose its scroll position.
  watch([currentDetails, () => getEntry()?.path], ([details], _previous, onCleanup) => {
    if (details !== undefined) {
      shownDetails.value = details;
      return;
    }

    const timer = setTimeout(() => {
      shownDetails.value = undefined;
    }, LOADING_STATE_DELAY_MS);

    onCleanup(() => clearTimeout(timer));
  }, { immediate: true });

  watch(() => {
    const entry = getEntry();
    return entry && [entry.path, entry.size, entry.modified_time].join('|');
  }, (_key, _previous, onCleanup) => {
    const entry = getEntry();

    if (!entry || !mediaDetailsStore.needsDetails(entry)) {
      return;
    }

    const request = mediaDetailsStore.requestDetails([entry], { isBackground: false });
    onCleanup(request.cancel);
  }, { immediate: true });

  return shownDetails;
}
