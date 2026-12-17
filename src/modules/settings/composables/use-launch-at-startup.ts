// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed } from 'vue';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { applyLaunchAtStartupPreference } from '@/utils/autostart-sync';

export function useLaunchAtStartup() {
  const userSettingsStore = useUserSettingsStore();

  const launchAtStartup = computed(() => userSettingsStore.userSettings.launchAtStartup);
  const launchAtStartupHidden = computed(() => userSettingsStore.userSettings.launchAtStartupHidden);

  async function setLaunchAtStartup(enabled: boolean) {
    try {
      await applyLaunchAtStartupPreference(enabled);
      await userSettingsStore.set('launchAtStartup', enabled);

      if (!enabled && launchAtStartupHidden.value) {
        await userSettingsStore.set('launchAtStartupHidden', false);
      }
    }
    catch (error) {
      console.error('Failed to update launch at startup:', error);
    }
  }

  async function setLaunchAtStartupHidden(enabled: boolean) {
    await userSettingsStore.set('launchAtStartupHidden', enabled);
  }

  return {
    launchAtStartup,
    launchAtStartupHidden,
    setLaunchAtStartup,
    setLaunchAtStartupHidden,
  };
}
