// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { Router } from 'vue-router';
import { until } from '@vueuse/core';
import { invoke } from '@tauri-apps/api/core';
import { TauriEvent, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { useStatusCenterStore } from '@/stores/runtime/status-center';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useWorkspacesStore } from '@/stores/storage/workspaces';

export async function quitAfterFileOperations() {
  const statusCenterStore = useStatusCenterStore();
  await until(() => statusCenterStore.isChangingFiles).toBe(false);
  await useWorkspacesStore().saveWorkspaces();
  await invoke('quit_after_main_window_closed');
}

/** The backend hides the main window when it is closed; the rest of the close behavior is here. */
export function useMainWindowClose(router: Pick<Router, 'push'>) {
  const userSettingsStore = useUserSettingsStore();
  const workspacesStore = useWorkspacesStore();
  let closeRequestedUnlisten: UnlistenFn | null = null;
  let tabsReset: Promise<void> = Promise.resolve();

  async function resetTabs() {
    await workspacesStore.startWithDefaultTab();

    const { startupPage } = userSettingsStore.userSettings;

    if (startupPage !== 'last') {
      await router.push({ name: startupPage });
    }
  }

  function handleMainWindowClosed() {
    const { startupTabs, windowCloseBehavior } = userSettingsStore.userSettings;

    if (windowCloseBehavior === 'quitApp') {
      quitAfterFileOperations().catch((error: unknown) => {
        console.error('Failed to quit after closing the window:', error);
      });
      return;
    }

    if (startupTabs === 'defaultTab') {
      tabsReset = resetTabs().catch((error: unknown) => {
        console.error('Failed to reset tabs after closing the window:', error);
      });
    }
  }

  async function listenForMainWindowClose() {
    closeRequestedUnlisten = await getCurrentWindow().listen(
      TauriEvent.WINDOW_CLOSE_REQUESTED,
      handleMainWindowClosed,
    );
  }

  function stopListeningForMainWindowClose() {
    closeRequestedUnlisten?.();
    closeRequestedUnlisten = null;
  }

  return {
    listenForMainWindowClose,
    stopListeningForMainWindowClose,
    whenTabsReset: () => tabsReset,
  };
}
