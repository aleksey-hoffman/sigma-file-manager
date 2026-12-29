// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { flushPromises } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';
import type { StartupPage, StartupTabs, WindowCloseBehavior } from '@/types/user-settings';

const {
  invokeMock,
  routerPushMock,
  saveWorkspacesMock,
  startWithDefaultTabMock,
  userSettingsMock,
  windowListenMock,
} = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  routerPushMock: vi.fn(),
  saveWorkspacesMock: vi.fn(),
  startWithDefaultTabMock: vi.fn(),
  userSettingsMock: {
    startupPage: 'home' as StartupPage,
    startupTabs: 'previousTabs' as StartupTabs,
    windowCloseBehavior: 'keepRunning' as WindowCloseBehavior,
  },
  windowListenMock: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({
    listen: windowListenMock,
  }),
}));

vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({
    userSettings: userSettingsMock,
  }),
}));

vi.mock('@/stores/storage/workspaces', () => ({
  useWorkspacesStore: () => ({
    saveWorkspaces: saveWorkspacesMock,
    startWithDefaultTab: startWithDefaultTabMock,
  }),
}));

import { useMainWindowClose } from '@/composables/use-main-window-close';
import { useStatusCenterStore } from '@/stores/runtime/status-center';

async function closeMainWindow() {
  const mainWindowClose = useMainWindowClose({ push: routerPushMock });
  await mainWindowClose.listenForMainWindowClose();
  const [closeEvent, handleClose] = windowListenMock.mock.calls[0]!;
  expect(closeEvent).toBe('tauri://close-requested');
  handleClose();
  return mainWindowClose;
}

describe('useMainWindowClose', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    invokeMock.mockReset().mockResolvedValue(undefined);
    routerPushMock.mockReset().mockResolvedValue(undefined);
    saveWorkspacesMock.mockReset().mockResolvedValue(undefined);
    startWithDefaultTabMock.mockReset().mockResolvedValue(undefined);
    windowListenMock.mockReset().mockResolvedValue(vi.fn());
    userSettingsMock.startupPage = 'home';
    userSettingsMock.startupTabs = 'previousTabs';
    userSettingsMock.windowCloseBehavior = 'keepRunning';
  });

  it('keeps the app and its tabs by default', async () => {
    await closeMainWindow();
    await flushPromises();

    expect(invokeMock).not.toHaveBeenCalled();
    expect(startWithDefaultTabMock).not.toHaveBeenCalled();
    expect(routerPushMock).not.toHaveBeenCalled();
  });

  it('resets the tabs and shows the startup page', async () => {
    userSettingsMock.startupTabs = 'defaultTab';
    userSettingsMock.startupPage = 'navigator';

    const { whenTabsReset } = await closeMainWindow();
    await whenTabsReset();

    expect(startWithDefaultTabMock).toHaveBeenCalledOnce();
    expect(routerPushMock).toHaveBeenCalledWith({ name: 'navigator' });
  });

  it('stays on the current page when the startup page is the last one', async () => {
    userSettingsMock.startupTabs = 'defaultTab';
    userSettingsMock.startupPage = 'last';

    const { whenTabsReset } = await closeMainWindow();
    await whenTabsReset();

    expect(startWithDefaultTabMock).toHaveBeenCalledOnce();
    expect(routerPushMock).not.toHaveBeenCalled();
  });

  it('saves the tabs and quits only after running file operations end', async () => {
    userSettingsMock.windowCloseBehavior = 'quitApp';
    const statusCenterStore = useStatusCenterStore();
    statusCenterStore.addOperation({
      id: 'copy-job',
      type: 'copy',
      status: 'in-progress',
      label: 'Copy',
      path: 'C:/Source',
    });

    await closeMainWindow();
    await flushPromises();
    expect(invokeMock).not.toHaveBeenCalled();

    statusCenterStore.completeOperation('copy-job');
    await flushPromises();

    expect(invokeMock).toHaveBeenCalledWith('quit_after_main_window_closed');
    expect(saveWorkspacesMock.mock.invocationCallOrder[0]!)
      .toBeLessThan(invokeMock.mock.invocationCallOrder[0]!);
  });

  it('does not wait for a paused transfer, which can go on after the next start', async () => {
    userSettingsMock.windowCloseBehavior = 'quitApp';
    useStatusCenterStore().addOperation({
      id: 'copy-job',
      type: 'copy',
      status: 'paused',
      label: 'Copy',
      path: 'C:/Source',
    });

    await closeMainWindow();
    await flushPromises();

    expect(invokeMock).toHaveBeenCalledWith('quit_after_main_window_closed');
  });
});
