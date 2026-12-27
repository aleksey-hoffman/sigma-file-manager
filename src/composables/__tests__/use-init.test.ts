// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';

const {
  appWindowInitMainWindowStateListenersMock,
  applyLaunchAtStartupPreferenceMock,
  archiveJobsEnsureEventListenersMock,
  backgroundMediaRefreshBackgroundsMock,
  checkAndShowChangelogMock,
  copyMoveJobsEnsureEventListenersMock,
  deleteJobsEnsureEventListenersMock,
  disableWebViewFeaturesMock,
  discardTabMock,
  extensionsInitMock,
  extensionsStorageInitMock,
  getDirEntryMock,
  getUnusedStartupTabMock,
  globalSearchInitOnLaunchMock,
  globalShortcutsInitMock,
  hideWindowMock,
  initAutoCheckMock,
  invokeMock,
  isIsolatedDataDirMock,
  isPortableDataDirMock,
  navigatorIconsPreloadConfiguredThemesMock,
  openOrFocusTabGroupMock,
  platformInitMock,
  quickViewEnsureMainWindowDisplayedPathListenerMock,
  removeAppSplashMock,
  resolveLaunchTargetsFromArgsMock,
  routerPushMock,
  setFocusMock,
  setPendingLaunchRevealMock,
  shortcutsInitMock,
  showWindowMock,
  terminalsInitMock,
  userPathsInitMock,
  userSettingsInitMock,
  userStatsInitMock,
  userStatsRunDeferredMaintenanceMock,
  workspacesInitMock,
  workspacesLoadCurrentTabGroupMock,
  userSettingsMock,
  userSettingsSetMock,
  currentWindowMock,
} = vi.hoisted(() => ({
  currentWindowMock: { label: 'main' },
  appWindowInitMainWindowStateListenersMock: vi.fn(),
  applyLaunchAtStartupPreferenceMock: vi.fn(),
  archiveJobsEnsureEventListenersMock: vi.fn(),
  backgroundMediaRefreshBackgroundsMock: vi.fn(),
  checkAndShowChangelogMock: vi.fn(),
  copyMoveJobsEnsureEventListenersMock: vi.fn(),
  deleteJobsEnsureEventListenersMock: vi.fn(),
  disableWebViewFeaturesMock: vi.fn(),
  discardTabMock: vi.fn(),
  extensionsInitMock: vi.fn(),
  extensionsStorageInitMock: vi.fn(),
  getDirEntryMock: vi.fn(),
  getUnusedStartupTabMock: vi.fn(),
  globalSearchInitOnLaunchMock: vi.fn(),
  globalShortcutsInitMock: vi.fn(),
  hideWindowMock: vi.fn(),
  initAutoCheckMock: vi.fn(),
  invokeMock: vi.fn(),
  isIsolatedDataDirMock: vi.fn(),
  isPortableDataDirMock: vi.fn(),
  navigatorIconsPreloadConfiguredThemesMock: vi.fn(),
  openOrFocusTabGroupMock: vi.fn(),
  platformInitMock: vi.fn(),
  quickViewEnsureMainWindowDisplayedPathListenerMock: vi.fn(),
  removeAppSplashMock: vi.fn(),
  resolveLaunchTargetsFromArgsMock: vi.fn(),
  routerPushMock: vi.fn(),
  setFocusMock: vi.fn(),
  setPendingLaunchRevealMock: vi.fn(),
  shortcutsInitMock: vi.fn(),
  showWindowMock: vi.fn(),
  terminalsInitMock: vi.fn(),
  userPathsInitMock: vi.fn(),
  userSettingsInitMock: vi.fn(),
  userStatsInitMock: vi.fn(),
  userStatsRunDeferredMaintenanceMock: vi.fn(),
  workspacesInitMock: vi.fn(),
  workspacesLoadCurrentTabGroupMock: vi.fn(),
  userSettingsMock: {
    launchAtStartup: false,
    launchAtStartupHidden: false,
    startupPage: 'home' as 'last' | 'home' | 'dashboard' | 'navigator',
    startupTabs: 'previousTabs' as 'previousTabs' | 'defaultTab',
    lastRoute: {
      name: 'home' as 'home' | 'navigator' | 'dashboard' | 'settings' | 'extensions' | 'extension-page',
      fullPageId: '',
    },
  },
  userSettingsSetMock: vi.fn(),
}));

vi.mock('vue', async () => {
  const actual = await vi.importActual<typeof import('vue')>('vue');
  return {
    ...actual,
    nextTick: () => Promise.resolve(),
    onMounted: () => {},
    onUnmounted: () => {},
  };
});

vi.mock('vue-router', async (importOriginal) => {
  const actual = await importOriginal<typeof import('vue-router')>();
  return {
    ...actual,
    useRouter: () => ({
      push: routerPushMock,
      afterEach: vi.fn(),
      currentRoute: {
        value: {
          name: 'home',
          params: {},
        },
      },
    }),
  };
});

vi.mock('@/router', () => ({
  default: {
    push: routerPushMock,
  },
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(async () => () => {}),
}));

vi.mock('@tauri-apps/api/webviewWindow', () => ({
  getCurrentWebviewWindow: () => ({
    label: currentWindowMock.label,
  }),
}));

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({
    label: 'main',
    show: showWindowMock,
    hide: hideWindowMock,
    setFocus: setFocusMock,
  }),
}));

vi.mock('@/stores/storage/extensions', () => ({
  useExtensionsStorageStore: () => ({
    init: extensionsStorageInitMock,
  }),
}));

vi.mock('@/stores/storage/user-paths', () => ({
  useUserPathsStore: () => ({
    init: userPathsInitMock,
  }),
}));

vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({
    init: userSettingsInitMock,
    userSettings: userSettingsMock,
    set: userSettingsSetMock,
  }),
}));

vi.mock('@/stores/storage/user-stats', () => ({
  useUserStatsStore: () => ({
    init: userStatsInitMock,
    runDeferredMaintenance: userStatsRunDeferredMaintenanceMock,
  }),
}));

vi.mock('@/stores/storage/workspaces', () => ({
  useWorkspacesStore: () => ({
    init: workspacesInitMock,
    loadCurrentTabGroup: workspacesLoadCurrentTabGroupMock,
    openOrFocusTabGroup: openOrFocusTabGroupMock,
    getDirEntry: getDirEntryMock,
    getUnusedStartupTab: getUnusedStartupTabMock,
    discardTab: discardTabMock,
    setPendingLaunchReveal: setPendingLaunchRevealMock,
  }),
}));

vi.mock('@/stores/runtime/platform', () => ({
  usePlatformStore: () => ({
    init: platformInitMock,
    appUpdatesManagedExternally: false,
  }),
}));

vi.mock('@/stores/runtime/global-search', () => ({
  useGlobalSearchStore: () => ({
    isOpen: false,
    initOnLaunch: globalSearchInitOnLaunchMock,
    open: vi.fn(),
    close: vi.fn(),
  }),
}));

vi.mock('@/stores/runtime/app-window', () => ({
  useAppWindowStore: () => ({
    initMainWindowStateListeners: appWindowInitMainWindowStateListenersMock,
    disposeMainWindowStateListeners: vi.fn(),
  }),
}));

vi.mock('@/stores/runtime/shortcuts', () => ({
  BUILTIN_NAVIGATION_PAGE_SHORTCUTS: [
    {
      id: 'switchToHomePage',
      routeName: 'home',
    },
    {
      id: 'switchToNavigatorPage',
      routeName: 'navigator',
    },
    {
      id: 'switchToDashboardPage',
      routeName: 'dashboard',
    },
    {
      id: 'switchToSettingsPage',
      routeName: 'settings',
    },
    {
      id: 'switchToExtensionsPage',
      routeName: 'extensions',
    },
  ],
  useShortcutsStore: () => ({
    init: shortcutsInitMock,
    registerHandler: vi.fn(),
    unregisterHandler: vi.fn(),
  }),
}));

vi.mock('@/stores/runtime/global-shortcuts', () => ({
  useGlobalShortcutsStore: () => ({
    init: globalShortcutsInitMock,
  }),
}));

vi.mock('@/stores/runtime/terminals', () => ({
  useTerminalsStore: () => ({
    init: terminalsInitMock,
  }),
}));

vi.mock('@/stores/runtime/background-media', () => ({
  useBackgroundMediaStore: () => ({
    refreshBackgrounds: backgroundMediaRefreshBackgroundsMock,
  }),
}));

vi.mock('@/stores/runtime/extensions', () => ({
  useExtensionsStore: () => ({
    init: extensionsInitMock,
  }),
}));

vi.mock('@/stores/runtime/archive-jobs', () => ({
  useArchiveJobsStore: () => ({
    ensureEventListeners: archiveJobsEnsureEventListenersMock,
  }),
}));

vi.mock('@/stores/runtime/delete-jobs', () => ({
  useDeleteJobsStore: () => ({
    ensureEventListeners: deleteJobsEnsureEventListenersMock,
  }),
}));

vi.mock('@/stores/runtime/copy-move-jobs', () => ({
  useCopyMoveJobsStore: () => ({
    ensureEventListeners: copyMoveJobsEnsureEventListenersMock,
    showRunningJobs: vi.fn(),
    followSettings: vi.fn(),
  }),
}));

vi.mock('@/stores/runtime/interrupted-transfers', () => ({
  useInterruptedTransfersStore: () => ({
    init: vi.fn(),
  }),
}));

vi.mock('@/stores/runtime/quick-view', () => ({
  useQuickViewStore: () => ({
    ensureMainWindowDisplayedPathListener: quickViewEnsureMainWindowDisplayedPathListenerMock,
  }),
}));

vi.mock('@/stores/runtime/shelf', () => ({
  useShelfStore: () => ({ togglePanel: vi.fn() }),
}));

vi.mock('@/stores/runtime/navigator-icons', () => ({
  useNavigatorIconsStore: () => ({
    preloadConfiguredThemes: navigatorIconsPreloadConfiguredThemesMock,
  }),
}));

vi.mock('@/utils/disable-web-view-features', () => ({
  disableWebViewFeatures: disableWebViewFeaturesMock,
}));

vi.mock('@/modules/changelog', () => ({
  useChangelog: () => ({
    checkAndShowChangelog: checkAndShowChangelogMock,
  }),
}));

vi.mock('@/modules/app-updater', () => ({
  useAppUpdater: () => ({
    initAutoCheck: initAutoCheckMock,
  }),
}));

vi.mock('@/composables/use-clipboard-focus-sync', () => ({
  useClipboardFocusSync: vi.fn(),
}));

vi.mock('@/composables/use-main-window-close', () => ({
  useMainWindowClose: () => ({
    listenForMainWindowClose: vi.fn(),
    stopListeningForMainWindowClose: vi.fn(),
    whenTabsReset: () => Promise.resolve(),
  }),
}));

vi.mock('@/utils/autostart-sync', () => ({
  applyLaunchAtStartupPreference: applyLaunchAtStartupPreferenceMock,
}));

vi.mock('@/utils/app-dirs', () => ({
  isIsolatedDataDir: isIsolatedDataDirMock,
  isPortableDataDir: isPortableDataDirMock,
}));

vi.mock('@/utils/auxiliary-windows', () => ({
  prelaunchConfiguredAuxiliaryWindows: vi.fn().mockResolvedValue(undefined),
  setupAuxiliaryWindowLifecycle: vi.fn().mockResolvedValue(vi.fn()),
  acquireAuxiliaryWindow: vi.fn().mockResolvedValue(null),
}));

vi.mock('@/utils/launch-directories', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/utils/launch-directories')>();
  return {
    ...actual,
    resolveLaunchTargetsFromArgs: resolveLaunchTargetsFromArgsMock,
  };
});

vi.mock('@/utils/ui-zoom', () => ({
  applyUiZoomStep: vi.fn(),
}));

vi.mock('@/utils/window-fullscreen', () => ({
  toggleCurrentWindowFullscreen: vi.fn(),
}));

vi.mock('@/utils/app-splash', () => ({
  removeAppSplash: removeAppSplashMock,
}));

vi.mock('@/stores/storage/utils/startup-storage-recovery-notice', () => ({
  showStartupStorageRecoveryNotice: vi.fn(async () => undefined),
}));

vi.mock('@/utils/open-navigator-directory', () => ({
  openRecycleBin: vi.fn(),
  preloadNavigatorRoute: vi.fn(),
}));

vi.mock('@/utils/path-comparison-volume-cache', () => ({
  warmPathComparisonVolumeCache: vi.fn().mockResolvedValue(undefined),
}));

describe('useInit startup restoration', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    appWindowInitMainWindowStateListenersMock.mockReset();
    applyLaunchAtStartupPreferenceMock.mockReset().mockResolvedValue(undefined);
    archiveJobsEnsureEventListenersMock.mockReset().mockResolvedValue(undefined);
    backgroundMediaRefreshBackgroundsMock.mockReset().mockResolvedValue(undefined);
    checkAndShowChangelogMock.mockReset().mockResolvedValue(undefined);
    copyMoveJobsEnsureEventListenersMock.mockReset().mockResolvedValue(undefined);
    deleteJobsEnsureEventListenersMock.mockReset().mockResolvedValue(undefined);
    disableWebViewFeaturesMock.mockReset();
    discardTabMock.mockReset();
    currentWindowMock.label = 'main';
    extensionsInitMock.mockReset().mockResolvedValue(undefined);
    extensionsStorageInitMock.mockReset().mockResolvedValue(undefined);
    getDirEntryMock.mockReset().mockResolvedValue(null);
    getUnusedStartupTabMock.mockReset().mockReturnValue(null);
    globalSearchInitOnLaunchMock.mockReset().mockResolvedValue(undefined);
    globalShortcutsInitMock.mockReset().mockResolvedValue(undefined);
    hideWindowMock.mockReset().mockResolvedValue(undefined);
    initAutoCheckMock.mockReset().mockResolvedValue(undefined);
    invokeMock.mockReset();
    isIsolatedDataDirMock.mockReset().mockResolvedValue(false);
    isPortableDataDirMock.mockReset().mockResolvedValue(false);
    navigatorIconsPreloadConfiguredThemesMock.mockReset().mockResolvedValue(undefined);
    openOrFocusTabGroupMock.mockReset().mockResolvedValue(undefined);
    platformInitMock.mockReset().mockResolvedValue(undefined);
    quickViewEnsureMainWindowDisplayedPathListenerMock.mockReset().mockResolvedValue(undefined);
    removeAppSplashMock.mockReset();
    resolveLaunchTargetsFromArgsMock.mockReset().mockResolvedValue([]);
    routerPushMock.mockReset().mockResolvedValue(undefined);
    setFocusMock.mockReset().mockResolvedValue(undefined);
    setPendingLaunchRevealMock.mockReset();
    shortcutsInitMock.mockReset().mockResolvedValue(undefined);
    showWindowMock.mockReset().mockResolvedValue(undefined);
    terminalsInitMock.mockReset().mockResolvedValue(undefined);
    userPathsInitMock.mockReset().mockResolvedValue(undefined);
    userSettingsInitMock.mockReset().mockResolvedValue(undefined);
    userStatsInitMock.mockReset().mockResolvedValue(undefined);
    userStatsRunDeferredMaintenanceMock.mockReset().mockResolvedValue(undefined);
    workspacesInitMock.mockReset().mockResolvedValue(undefined);
    workspacesLoadCurrentTabGroupMock.mockReset().mockResolvedValue(undefined);
    userSettingsSetMock.mockReset().mockResolvedValue(undefined);
    userSettingsMock.launchAtStartup = false;
    userSettingsMock.launchAtStartupHidden = false;
    userSettingsMock.startupPage = 'home';
    userSettingsMock.startupTabs = 'previousTabs';
    userSettingsMock.lastRoute = {
      name: 'home',
      fullPageId: '',
    };
    vi.spyOn(performance, 'getEntriesByType').mockReturnValue([
      { type: 'navigate' } as PerformanceNavigationTiming,
    ]);
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.useRealTimers();
  });

  it('loads the saved tab group before deferred launch targets', async () => {
    const callOrder: string[] = [];
    const launchContext = createLaunchContext({
      args: ['sigma-file-manager.exe', 'C:/Launch'],
    });

    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return launchContext;
      }

      return null;
    });

    workspacesLoadCurrentTabGroupMock.mockImplementation(async () => {
      callOrder.push('loadCurrentTabGroup');
    });

    openOrFocusTabGroupMock.mockImplementation(async (path: string) => {
      callOrder.push(`openOrFocusTabGroup:${path}`);
    });

    showWindowMock.mockImplementation(async () => {
      callOrder.push('showMainWindow');
    });

    resolveLaunchTargetsFromArgsMock.mockResolvedValue([
      {
        directoryPath: 'C:/Launch',
        focusPath: null,
      },
    ]);

    const { useInit } = await import('@/composables/use-init');
    const { init, awaitBackgroundTasks } = useInit();

    await completeInit(init, awaitBackgroundTasks);

    expect(workspacesInitMock).toHaveBeenCalledWith(undefined, {
      loadInitialTabGroup: false,
      startWithDefaultTab: false,
    });
    expect(callOrder.indexOf('loadCurrentTabGroup')).toBeGreaterThan(-1);
    expect(callOrder.indexOf('openOrFocusTabGroup:C:/Launch')).toBeGreaterThan(-1);
    expect(callOrder.indexOf('loadCurrentTabGroup')).toBeLessThan(
      callOrder.indexOf('openOrFocusTabGroup:C:/Launch'),
    );
  });

  it('opens absorbed shell launch targets before the first window show', async () => {
    const callOrder: string[] = [];
    const launchContext = createLaunchContext({
      args: ['sigma-file-manager.exe', 'C:/Launch'],
      hadAbsorbedShellPaths: true,
    });

    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return launchContext;
      }

      return null;
    });

    workspacesLoadCurrentTabGroupMock.mockImplementation(async () => {
      callOrder.push('loadCurrentTabGroup');
    });

    openOrFocusTabGroupMock.mockImplementation(async (path: string) => {
      callOrder.push(`openOrFocusTabGroup:${path}`);
    });

    showWindowMock.mockImplementation(async () => {
      callOrder.push('showMainWindow');
    });

    resolveLaunchTargetsFromArgsMock.mockResolvedValue([
      {
        directoryPath: 'C:/Launch',
        focusPath: null,
      },
    ]);

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();

    await completeInit(init);

    expect(workspacesLoadCurrentTabGroupMock).toHaveBeenCalledTimes(1);
    expect(openOrFocusTabGroupMock).toHaveBeenCalledTimes(1);
    expect(showWindowMock).toHaveBeenCalledTimes(1);
    expect(callOrder.indexOf('loadCurrentTabGroup')).toBeLessThan(callOrder.indexOf('showMainWindow'));
    expect(callOrder.indexOf('openOrFocusTabGroup:C:/Launch')).toBeLessThan(
      callOrder.indexOf('showMainWindow'),
    );
  });

  it('removes the app splash after init completes', async () => {
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();

    await completeInit(init);

    expect(showWindowMock).toHaveBeenCalledTimes(1);
    expect(setFocusMock).toHaveBeenCalledTimes(1);
    expect(hideWindowMock).not.toHaveBeenCalled();
    expect(removeAppSplashMock).toHaveBeenCalledTimes(1);
  });

  it('does not focus the main window after a webview reload', async () => {
    vi.mocked(performance.getEntriesByType).mockReturnValue([
      { type: 'reload' } as PerformanceNavigationTiming,
    ]);

    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();

    await completeInit(init);

    expect(showWindowMock).toHaveBeenCalledTimes(1);
    expect(setFocusMock).not.toHaveBeenCalled();
    expect(removeAppSplashMock).toHaveBeenCalledTimes(1);
  });

  it('passes a timeout when refreshing backgrounds during startup', async () => {
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();

    await completeInit(init);

    expect(backgroundMediaRefreshBackgroundsMock).toHaveBeenCalledTimes(1);
    expect(backgroundMediaRefreshBackgroundsMock).toHaveBeenCalledWith(
      expect.objectContaining({ timeoutMs: expect.any(Number) }),
    );
  });

  it('passes a directory-entry timeout when loading the saved tab group on startup', async () => {
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    const { useInit } = await import('@/composables/use-init');
    const { init, awaitBackgroundTasks } = useInit();

    await completeInit(init, awaitBackgroundTasks);

    expect(workspacesLoadCurrentTabGroupMock).toHaveBeenCalledWith(
      expect.objectContaining({ dirEntryTimeoutMs: expect.any(Number) }),
    );
  });

  it('passes a directory-entry timeout when resolving launch targets', async () => {
    const launchContext = createLaunchContext({
      args: ['sigma-file-manager.exe', 'C:/Launch'],
    });

    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return launchContext;
      }

      return null;
    });

    resolveLaunchTargetsFromArgsMock.mockImplementation(async (
      _context: unknown,
      resolveDirEntry: (path: string) => Promise<unknown>,
    ) => {
      await resolveDirEntry('C:/Launch');
      return [];
    });

    const { useInit } = await import('@/composables/use-init');
    const { init, awaitBackgroundTasks } = useInit();

    await completeInit(init, awaitBackgroundTasks);

    expect(getDirEntryMock).toHaveBeenCalledWith(
      expect.objectContaining({
        path: 'C:/Launch',
        timeoutMs: expect.any(Number),
      }),
    );
  });

  it('hides the main window when launched only with delegated shell paths', async () => {
    const launchContext = createLaunchContext({
      args: ['sigma-file-manager.exe'],
      hadDelegatedShellPaths: true,
    });

    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return launchContext;
      }

      return null;
    });

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();

    await completeInit(init);

    expect(hideWindowMock).toHaveBeenCalledTimes(1);
    expect(showWindowMock).not.toHaveBeenCalled();
    expect(removeAppSplashMock).toHaveBeenCalledTimes(1);
  });

  it('removes the app splash when init fails', async () => {
    platformInitMock.mockRejectedValue(new Error('Platform init failed'));

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();

    await completeInit(init);

    expect(removeAppSplashMock).toHaveBeenCalledTimes(1);
    expect(showWindowMock).not.toHaveBeenCalled();
  });

  it('schedules background startup work after init resolves', async () => {
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    const callOrder: string[] = [];

    globalSearchInitOnLaunchMock.mockImplementation(async () => {
      callOrder.push('globalSearch');
    });

    const { useInit } = await import('@/composables/use-init');
    const { init, awaitBackgroundTasks } = useInit();

    const initPromise = init();
    await vi.runOnlyPendingTimersAsync();
    await initPromise;

    expect(callOrder).toEqual([]);

    await vi.runAllTimersAsync();
    const backgroundTasksPromise = awaitBackgroundTasks();
    await drainBackgroundWork(backgroundTasksPromise);
    await backgroundTasksPromise;

    expect(callOrder).toContain('globalSearch');
  });

  it.each([
    {
      label: 'main',
      runsFullInit: true,
    },
    {
      label: 'quick-view',
      runsFullInit: false,
    },
  ])('initializes extensions in the $label window', async ({ label, runsFullInit }) => {
    currentWindowMock.label = label;
    invokeMock.mockImplementation(async (command: string) => {
      return command === 'get_launch_context' ? createLaunchContext({}) : null;
    });

    const { useInit } = await import('@/composables/use-init');
    const { init, awaitBackgroundTasks } = useInit();

    await completeInit(init, awaitBackgroundTasks);

    expect(extensionsInitMock).toHaveBeenCalledTimes(runsFullInit ? 1 : 0);
    expect(extensionsStorageInitMock).toHaveBeenCalledTimes(runsFullInit ? 0 : 1);
  });

  it('does not change the route when the startup page is Home', async () => {
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();

    await completeInit(init);

    expect(routerPushMock).not.toHaveBeenCalled();
  });

  it('opens the configured startup page before the first window show', async () => {
    userSettingsMock.startupPage = 'dashboard';
    const callOrder: string[] = [];

    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    routerPushMock.mockImplementation(async () => {
      callOrder.push('routerPush');
    });

    showWindowMock.mockImplementation(async () => {
      callOrder.push('showMainWindow');
    });

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();

    await completeInit(init);

    expect(routerPushMock).toHaveBeenCalledWith({ name: 'dashboard' });
    expect(callOrder.indexOf('routerPush')).toBeLessThan(callOrder.indexOf('showMainWindow'));
  });

  it('loads the selected icon theme before opening the startup page', async () => {
    userSettingsMock.startupPage = 'navigator';
    const callOrder: string[] = [];

    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    navigatorIconsPreloadConfiguredThemesMock.mockImplementation(async () => {
      await new Promise(resolve => setTimeout(resolve, 200));
      callOrder.push('iconThemeLoaded');
    });

    routerPushMock.mockImplementation(async () => {
      callOrder.push('routerPush');
    });

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();
    const initPromise = init();
    await vi.advanceTimersByTimeAsync(300);
    await initPromise;

    expect(callOrder).toEqual(['iconThemeLoaded', 'routerPush']);
  });

  it('opens the startup page when the icon theme does not load in time', async () => {
    userSettingsMock.startupPage = 'navigator';

    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    navigatorIconsPreloadConfiguredThemesMock.mockImplementation(() => new Promise(() => {}));
    vi.spyOn(console, 'error').mockImplementation(() => {});

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();
    const initPromise = init();
    await vi.advanceTimersByTimeAsync(1500);
    await initPromise;

    expect(routerPushMock).toHaveBeenCalledWith({ name: 'navigator' });
  });

  it('does not apply the startup page when launch args open a folder', async () => {
    userSettingsMock.startupPage = 'dashboard';
    userSettingsMock.lastRoute = {
      name: 'settings',
      fullPageId: '',
    };

    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({
          args: ['sigma-file-manager.exe', 'C:/Launch'],
        });
      }

      return null;
    });

    resolveLaunchTargetsFromArgsMock.mockResolvedValue([
      {
        directoryPath: 'C:/Launch',
        focusPath: null,
      },
    ]);

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();

    await completeInit(init);

    expect(routerPushMock).not.toHaveBeenCalledWith({ name: 'dashboard' });
    expect(userSettingsSetMock).not.toHaveBeenCalledWith('lastRoute', {
      name: 'home',
      fullPageId: '',
    });
  });

  it('restores the last page when that startup option is selected', async () => {
    userSettingsMock.startupPage = 'last';
    userSettingsMock.lastRoute = {
      name: 'settings',
      fullPageId: '',
    };

    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    const { useInit } = await import('@/composables/use-init');
    const { init } = useInit();

    await completeInit(init);

    expect(routerPushMock).toHaveBeenCalledWith({ name: 'settings' });
  });

  it.each([
    ['a normal startup', 'navigate', true],
    ['a page reload', 'reload', false],
  ])('handles the default tab option on %s', async (_startupKind, navigationType, startWithDefaultTab) => {
    userSettingsMock.startupTabs = 'defaultTab';
    vi.spyOn(performance, 'getEntriesByType').mockReturnValue([
      { type: navigationType } as PerformanceNavigationTiming,
    ]);
    invokeMock.mockResolvedValue(createLaunchContext({}));

    const { useInit } = await import('@/composables/use-init');
    await completeInit(useInit().init);

    expect(workspacesInitMock).toHaveBeenCalledWith(undefined, {
      loadInitialTabGroup: false,
      startWithDefaultTab,
    });
  });

  it.each([
    ['replaces the unused startup tab with', 'C:/Launch', true],
    ['keeps the unused startup tab for', 'C:/Users/aleks', false],
  ])('%s the folder opened from outside: %s', async (_outcome, launchPath, discardsStartupTab) => {
    const startupTab = {
      id: 'startup-tab',
      path: 'C:/Users/aleks',
    };
    getUnusedStartupTabMock.mockReturnValue(startupTab);
    invokeMock.mockResolvedValue(createLaunchContext({
      args: ['sigma-file-manager.exe', launchPath],
    }));
    resolveLaunchTargetsFromArgsMock.mockResolvedValue([
      {
        directoryPath: launchPath,
        focusPath: null,
      },
    ]);

    const { useInit } = await import('@/composables/use-init');
    const { init, awaitBackgroundTasks } = useInit();
    await completeInit(init, awaitBackgroundTasks);

    expect(openOrFocusTabGroupMock).toHaveBeenCalledWith(launchPath);
    expect(discardTabMock.mock.calls).toEqual(discardsStartupTab ? [[startupTab]] : []);
  });

  it('applies the launch at startup preference on a normal startup', async () => {
    userSettingsMock.launchAtStartup = true;
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    const { useInit } = await import('@/composables/use-init');
    const { init, awaitBackgroundTasks } = useInit();

    await completeInit(init, awaitBackgroundTasks);

    expect(applyLaunchAtStartupPreferenceMock).toHaveBeenCalledWith(true);
  });

  it.each([
    ['portable', isPortableDataDirMock],
    ['isolated', isIsolatedDataDirMock],
  ])('does not touch the OS autostart entry in a %s data folder', async (_dataFolderKind, dataDirMock) => {
    userSettingsMock.launchAtStartup = true;
    dataDirMock.mockResolvedValue(true);
    invokeMock.mockImplementation(async (command: string) => {
      if (command === 'get_launch_context') {
        return createLaunchContext({});
      }

      return null;
    });

    const { useInit } = await import('@/composables/use-init');
    const { init, awaitBackgroundTasks } = useInit();

    await completeInit(init, awaitBackgroundTasks);

    expect(applyLaunchAtStartupPreferenceMock).not.toHaveBeenCalled();
  });
});

function createLaunchContext(overrides: Partial<{
  args: string[];
  cwd: string | null;
  executableDir: string | null;
  hadAbsorbedShellPaths: boolean;
  hadDelegatedShellPaths: boolean;
}>) {
  return {
    args: ['sigma-file-manager.exe'],
    cwd: null,
    executableDir: null,
    hadAbsorbedShellPaths: false,
    hadDelegatedShellPaths: false,
    ...overrides,
  };
}

async function completeInit(
  init: () => Promise<void>,
  awaitBackgroundTasks?: () => Promise<void>,
) {
  const initPromise = init();
  await vi.runOnlyPendingTimersAsync();
  await initPromise;

  if (!awaitBackgroundTasks) {
    return;
  }

  await vi.runAllTimersAsync();
  const backgroundTasksPromise = awaitBackgroundTasks();
  await drainBackgroundWork(backgroundTasksPromise);
  await backgroundTasksPromise;
}

async function drainBackgroundWork(settledPromise: Promise<unknown>) {
  for (let attemptIndex = 0; attemptIndex < 50; attemptIndex += 1) {
    await Promise.resolve();
    await vi.runOnlyPendingTimersAsync();

    const settled = await Promise.race([
      settledPromise.then(() => true, () => true),
      Promise.resolve(false),
    ]);

    if (settled) {
      return;
    }
  }
}
