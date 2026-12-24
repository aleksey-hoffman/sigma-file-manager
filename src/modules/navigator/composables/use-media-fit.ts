// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed } from 'vue';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import type { MediaFit } from '@/types/user-settings';

export const MEDIA_FITS: MediaFit[] = ['cover', 'contain'];

export function useMediaFit(settingPath: 'navigator.infoPanel.mediaFit' | 'navigator.gridThumbnailFit') {
  const userSettingsStore = useUserSettingsStore();

  const mediaFit = computed<MediaFit>({
    get: () => {
      const { navigator } = userSettingsStore.userSettings;
      const storedFit = settingPath === 'navigator.gridThumbnailFit'
        ? navigator.gridThumbnailFit
        : navigator.infoPanel.mediaFit;

      return storedFit === 'contain' ? 'contain' : 'cover';
    },
    set: (value) => {
      void userSettingsStore.set(settingPath, value);
    },
  });

  const alternativeMediaFit = computed<MediaFit>(
    () => mediaFit.value === 'contain' ? 'cover' : 'contain',
  );

  function toggleMediaFit(): void {
    mediaFit.value = alternativeMediaFit.value;
  }

  return {
    mediaFit,
    alternativeMediaFit,
    toggleMediaFit,
  };
}
