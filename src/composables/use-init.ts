// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { nextTick, onMounted, onUnmounted } from 'vue';
import { useRouter } from 'vue-router';
import { useExtensionsStorageStore } from '@/stores/storage/extensions';
import { useUserPathsStore } from '@/stores/storage/user-paths';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { applySkippedShellExtensions } from '@/composables/skipped-shell-extensions';
import { usePlatformStore } from '@/stores/runtime/platform';
import { useGlobalSearchStore } from '@/stores/runtime/global-search';
import { useAppWindowStore } from '@/stores/runtime/app-window';
import {
  BUILTIN_NAVIGATION_PAGE_SHORTCUTS,
  useShortcutsStore,
} from '@/stores/runtime/shortcuts';
import { useGlobalShortcutsStore } from '@/stores/runtime/global-shortcuts';
import { useTerminalsStore } from '@/stores/runtime/terminals';
import { useBackgroundMediaStore } from '@/stores/runtime/background-media';
import { disableWebViewFeatures } from '@/utils/disable-web-view-features';
import { useChangelog } from '@/modules/changelog';
import { useAppUpdater } from '@/modules/app-updater';
import { useExtensionsStore } from '@/stores/runtime/extensions';
import { useArchiveJobsStore } from '@/stores/runtime/archive-jobs';
import { useDeleteJobsStore } from '@/stores/runtime/delete-jobs';
import { useCopyMoveJobsStore } from '@/stores/runtime/copy-move-jobs';
import { useInterruptedTransfersStore } from '@/stores/runtime/interrupted-transfers';
import { useQuickViewStore } from '@/stores/runtime/quick-view';
import { useShelfStore } from '@/stores/runtime/shelf';
import { useNavigatorIconsStore } from '@/stores/runtime/navigator-icons';
import { withTimeout } from '@/utils/with-timeout';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { SIGMA_AUTOSTART_CLI_FLAG } from '@/constants/autostart';
import { applyLaunchAtStartupPreference } from '@/utils/autostart-sync';
import { isIsolatedDataDir, isPortableDataDir } from '@/utils/app-dirs';
import {
  prelaunchConfiguredAuxiliaryWindows,
  setupAuxiliaryWindowLifecycle,
} from '@/utils/auxiliary-windows';
import {
  hasLaunchDirectoryCandidates,
  resolveLaunchTargetsFromArgs,
  type LaunchContext,
} from '@/utils/launch-directories';
import { applyUiZoomStep } from '@/utils/ui-zoom';
import { useClipboardFocusSync } from '@/composables/use-clipboard-focus-sync';
import { useMainWindowClose } from '@/composables/use-main-window-close';
import { toggleCurrentWindowFullscreen } from '@/utils/window-fullscreen';
import { removeAppSplash } from '@/utils/app-splash';
import { invokeWithStartupPrefetch } from '@/utils/startup-prefetch';
import { waitForIdle, type WaitForIdleOptions } from '@/utils/wait-for-idle';
import { logInitTrace, traceInitStep } from '@/utils/init-trace';
import normalizePath from '@/utils/normalize-path';
import { warmPathComparisonVolumeCache } from '@/utils/path-comparison-volume-cache';
import { openRecycleBin, preloadNavigatorRoute } from '@/utils/open-navigator-directory';
import {
  persistLastRoute,
  resolveStartupRouteLocation,
  startLastRoutePersistence,
} from '@/utils/last-route';
import { showStartupStorageRecoveryNotice } from '@/stores/storage/utils/startup-storage-recovery-notice';
import { isFileDialogWindowLabel, prelaunchFileDialogWindow } from '@/modules/file-dialog/api';

const APP_LAUNCH_ARGS_EVENT = 'app-launch-args';
const STARTUP_BACKGROUND_REFRESH_TIMEOUT_MS = 1500;
const STARTUP_DIR_ENTRY_TIMEOUT_MS = 2000;
const STARTUP_ICON_THEME_PRELOAD_TIMEOUT_MS = 1000;
const AFTER_FIRST_RENDER: WaitForIdleOptions = { timeoutMs: 1000 };
const AFTER_STARTUP_SETTLES: WaitForIdleOptions = {
  delayMs: 2000,
  timeoutMs: 3000,
};

let markAppInitialized: () => void = () => {};

const appInitialized = new Promise<void>((resolve) => {
  markAppInitialized = resolve;
});

/** Resolves once this window's startup work is done, whether it succeeded or not. */
export function whenAppInitialized(): Promise<void> {
  return appInitialized;
}

export function useInit() {
  const router = useRouter();
  const userSettingsStore = useUserSettingsStore();
  const userStatsStore = useUserStatsStore();
  const workspacesStore = useWorkspacesStore();
  const userPathsStore = useUserPathsStore();
  const platformStore = usePlatformStore();
  const globalSearchStore = useGlobalSearchStore();
  const appWindowStore = useAppWindowStore();
  const shortcutsStore = useShortcutsStore();
  const globalShortcutsStore = useGlobalShortcutsStore();
  const terminalsStore = useTerminalsStore();
  const backgroundMediaStore = useBackgroundMediaStore();
  const extensionsStore = useExtensionsStore();
  const extensionsStorageStore = useExtensionsStorageStore();
  const archiveJobsStore = useArchiveJobsStore();
  const deleteJobsStore = useDeleteJobsStore();
  const copyMoveJobsStore = useCopyMoveJobsStore();
  const interruptedTransfersStore = useInterruptedTransfersStore();
  const quickViewStore = useQuickViewStore();
  const shelfStore = useShelfStore();
  const navigatorIconsStore = useNavigatorIconsStore();
  const { checkAndShowChangelog } = useChangelog();
  const { initAutoCheck } = useAppUpdater();
  useClipboardFocusSync();
  const {
    listenForMainWindowClose,
    stopListeningForMainWindowClose,
    whenTabsReset,
  } = useMainWindowClose(router);
  let appLaunchArgsUnlisten: UnlistenFn | null = null;
  let auxiliaryWindowLifecycleUnlisten: UnlistenFn | null = null;
  const backgroundTasks = new Set<Promise<void>>();

  function isMainWebviewWindow(): boolean {
    return getCurrentWebviewWindow().label === 'main';
  }

  function registerShortcutHandlers() {
    shortcutsStore.registerHandler('toggleGlobalSearch', () => {
      if (!globalSearchStore.isOpen) {
        router.push({ name: 'navigator' });
        globalSearchStore.open();
      }
      else {
        globalSearchStore.close();
      }
    });

    for (const shortcut of BUILTIN_NAVIGATION_PAGE_SHORTCUTS) {
      shortcutsStore.registerHandler(shortcut.id, () => {
        router.push({ name: shortcut.routeName });
      });
    }

    shortcutsStore.registerHandler('openRecycleBin', () => {
      openRecycleBin(router);
    });
    shortcutsStore.registerHandler('toggleShelf', shelfStore.togglePanel);
    shortcutsStore.registerHandler('navigatePageBack', () => {
      router.go(-1);
    });
    shortcutsStore.registerHandler('navigatePageForward', () => {
      router.go(1);
    });
    shortcutsStore.registerHandler('uiZoomIncrease', () => {
      void applyUiZoomStep(1);
    });
    shortcutsStore.registerHandler('uiZoomDecrease', () => {
      void applyUiZoomStep(-1);
    });
    shortcutsStore.registerHandler('toggleFullscreen', () => {
      void toggleCurrentWindowFullscreen();
    });
  }

  function unregisterShortcutHandlers() {
    shortcutsStore.unregisterHandler('toggleGlobalSearch');

    for (const shortcut of BUILTIN_NAVIGATION_PAGE_SHORTCUTS) {
      shortcutsStore.unregisterHandler(shortcut.id);
    }

    shortcutsStore.unregisterHandler('openRecycleBin');
    shortcutsStore.unregisterHandler('toggleShelf');
    shortcutsStore.unregisterHandler('navigatePageBack');
    shortcutsStore.unregisterHandler('navigatePageForward');
    shortcutsStore.unregisterHandler('uiZoomIncrease');
    shortcutsStore.unregisterHandler('uiZoomDecrease');
    shortcutsStore.unregisterHandler('toggleFullscreen');
  }

  function shouldKeepMainWindowHidden(
    launchContext: LaunchContext,
    openedLaunchTargets: boolean,
  ): boolean {
    if (openedLaunchTargets) {
      return false;
    }

    if (launchContext.hadAbsorbedShellPaths) {
      return false;
    }

    return launchContext.hadDelegatedShellPaths && launchContext.args.length <= 1;
  }

  function isCurrentNavigationReload(): boolean {
    const [navigationEntry] = performance.getEntriesByType('navigation') as PerformanceNavigationTiming[];

    return navigationEntry?.type === 'reload';
  }

  async function revealMainWindow(
    launchContextOverride?: LaunchContext,
    openedLaunchTargets = false,
  ) {
    await traceInitStep('revealMainWindow:nextTick', async () => {
      await nextTick();
      await new Promise(resolve => setTimeout(resolve, 0));
    });

    const currentWindow = getCurrentWindow();

    if (currentWindow.label === 'main') {
      const launchContext = launchContextOverride ?? await traceInitStep(
        'revealMainWindow:get_launch_context',
        () => invoke<LaunchContext>('get_launch_context'),
      );
      const launchedFromOsAutostart = launchContext.args.includes(SIGMA_AUTOSTART_CLI_FLAG);
      const stayHiddenAfterAutostart = launchedFromOsAutostart
        && userSettingsStore.userSettings.launchAtStartupHidden;
      const keepHidden = stayHiddenAfterAutostart
        || shouldKeepMainWindowHidden(launchContext, openedLaunchTargets);

      if (keepHidden) {
        await traceInitStep('revealMainWindow:hide', () => currentWindow.hide());
      }
      else {
        await traceInitStep('revealMainWindow:show', () => currentWindow.show());

        if (!isCurrentNavigationReload()) {
          await traceInitStep('revealMainWindow:setFocus', () => currentWindow.setFocus());
        }
      }
    }

    removeAppSplash();
  }

  async function openDirectoriesFromLaunchArgs(launchContext: LaunchContext): Promise<boolean> {
    const launchTargets = await resolveLaunchTargetsFromArgs(
      launchContext,
      path => workspacesStore.getDirEntry({
        path,
        timeoutMs: STARTUP_DIR_ENTRY_TIMEOUT_MS,
      }),
    );

    if (launchTargets.length === 0) {
      return false;
    }

    await router.push({ name: 'navigator' });
    const unusedStartupTab = workspacesStore.getUnusedStartupTab();

    for (const launchTarget of launchTargets) {
      await workspacesStore.openOrFocusTabGroup(launchTarget.directoryPath);

      if (launchTarget.focusPath) {
        workspacesStore.setPendingLaunchReveal(
          launchTarget.directoryPath,
          launchTarget.focusPath,
        );
      }
    }

    if (unusedStartupTab && !launchTargets.some(
      launchTarget => normalizePath(launchTarget.directoryPath) === normalizePath(unusedStartupTab.path),
    )) {
      workspacesStore.discardTab(unusedStartupTab);
    }

    return true;
  }

  async function applyStartupPage(
    launchContext: LaunchContext | undefined,
    openedLaunchTargets: boolean,
  ) {
    if (openedLaunchTargets || hasLaunchDirectoryCandidates(launchContext)) {
      return;
    }

    const startupRoute = resolveStartupRouteLocation(
      userSettingsStore.userSettings.startupPage ?? 'home',
      userSettingsStore.userSettings.lastRoute,
    );

    if (startupRoute) {
      await router.push(startupRoute);
    }
  }

  async function registerAppLaunchArgsListener() {
    if (appLaunchArgsUnlisten || !isMainWebviewWindow()) {
      return;
    }

    appLaunchArgsUnlisten = await listen<LaunchContext>(APP_LAUNCH_ARGS_EVENT, async (event) => {
      await whenTabsReset();
      const didOpenTargets = await openDirectoriesFromLaunchArgs(event.payload);

      if (didOpenTargets) {
        const currentWindow = getCurrentWindow();
        await currentWindow.show();
        await currentWindow.setFocus();
      }
    });
  }

  function unregisterAppLaunchArgsListener() {
    appLaunchArgsUnlisten?.();
    appLaunchArgsUnlisten = null;
  }

  function runInBackground(task: () => Promise<void>, errorMessage: string) {
    const backgroundTask: Promise<void> = new Promise<void>((resolve) => {
      setTimeout(() => {
        task().catch((error) => {
          console.error(errorMessage, error);
        }).finally(resolve);
      }, 0);
    }).finally(() => {
      backgroundTasks.delete(backgroundTask);
    });

    backgroundTasks.add(backgroundTask);
  }

  async function awaitBackgroundTasks() {
    await Promise.allSettled([...backgroundTasks]);
  }

  function runInBackgroundWithTrace(
    stepLabel: string,
    task: () => Promise<unknown>,
    errorMessage: string,
    startWhenIdle?: WaitForIdleOptions,
  ) {
    runInBackground(
      async () => {
        if (startWhenIdle) {
          await waitForIdle(startWhenIdle);
        }

        await traceInitStep(stepLabel, task).catch(() => undefined);
      },
      errorMessage,
    );
  }

  async function init() {
    try {
      await runInit();
    }
    catch (error) {
      console.error('Failed to initialize app:', error);
      removeAppSplash();
    }
    finally {
      markAppInitialized();
    }
  }

  async function runInit() {
    const isMainWindow = isMainWebviewWindow();
    const isFileDialogWindow = isFileDialogWindowLabel(getCurrentWebviewWindow().label);

    logInitTrace(`init started (mainWindow=${isMainWindow})`);

    await traceInitStep('platformStore.init', () => platformStore.init());
    await traceInitStep('pathComparisonVolumeCache.warm', () => warmPathComparisonVolumeCache());
    await traceInitStep('userPathsStore.init', () => userPathsStore.init());
    await traceInitStep('userSettingsStore.init', () => userSettingsStore.init());

    if (isMainWindow && platformStore.isWindows) {
      void applySkippedShellExtensions();
    }

    const iconThemePreload = traceInitStep(
      'navigatorIconsStore.preloadConfiguredThemes',
      () => withTimeout(
        () => navigatorIconsStore.preloadConfiguredThemes(),
        'navigator icon theme preload',
        STARTUP_ICON_THEME_PRELOAD_TIMEOUT_MS,
      ),
    ).catch(() => undefined);

    let initialLaunchContext: LaunchContext | undefined;
    let openedInitialLaunchTargets = false;
    let loadedInitialTabGroup = false;

    if (!isFileDialogWindow) {
      await traceInitStep(
        'backgroundMediaStore.refreshBackgrounds',
        () => backgroundMediaStore.refreshBackgrounds({
          timeoutMs: STARTUP_BACKGROUND_REFRESH_TIMEOUT_MS,
        }),
      );
    }

    await traceInitStep('userStatsStore.init', () => userStatsStore.init());
    await traceInitStep(
      'workspacesStore.init',
      () => workspacesStore.init(undefined, {
        loadInitialTabGroup: false,
        startWithDefaultTab: isMainWindow
          && userSettingsStore.userSettings.startupTabs === 'defaultTab'
          && !isCurrentNavigationReload(),
      }),
    );

    await iconThemePreload;

    if (isMainWindow) {
      initialLaunchContext = await traceInitStep(
        'invoke:get_launch_context',
        () => invokeWithStartupPrefetch<LaunchContext>('get_launch_context'),
      );

      if (initialLaunchContext.hadAbsorbedShellPaths) {
        try {
          await traceInitStep(
            'workspacesStore.loadCurrentTabGroup (absorbed shell)',
            () => workspacesStore.loadCurrentTabGroup({
              dirEntryTimeoutMs: STARTUP_DIR_ENTRY_TIMEOUT_MS,
            }),
          );
          loadedInitialTabGroup = true;
          openedInitialLaunchTargets = await traceInitStep(
            'openDirectoriesFromLaunchArgs (absorbed shell)',
            () => openDirectoriesFromLaunchArgs(initialLaunchContext as LaunchContext),
          );
        }
        catch (absorbedShellError) {
          console.error('Failed to prepare absorbed shell launch targets:', absorbedShellError);
        }
      }

      await traceInitStep(
        'applyStartupPage',
        () => applyStartupPage(initialLaunchContext, openedInitialLaunchTargets),
      );
      startLastRoutePersistence(router);

      if (openedInitialLaunchTargets || !hasLaunchDirectoryCandidates(initialLaunchContext)) {
        await persistLastRoute(router.currentRoute.value);
      }
    }

    await traceInitStep(
      'revealMainWindow',
      () => revealMainWindow(initialLaunchContext, openedInitialLaunchTargets),
    );
    await traceInitStep(
      'appWindowStore.initMainWindowStateListeners',
      () => appWindowStore.initMainWindowStateListeners(),
    );

    if (isMainWindow) {
      runInBackgroundWithTrace(
        'background:showStartupStorageRecoveryNotice',
        () => showStartupStorageRecoveryNotice(),
        'Failed to show the storage recovery notice:',
      );
      await traceInitStep('shortcutsStore.init', async () => {
        shortcutsStore.init();
      });
      await traceInitStep('globalShortcutsStore.init', () => globalShortcutsStore.init());
    }

    disableWebViewFeatures(isMainWindow);

    runInBackgroundWithTrace('background:preloadNavigatorRoute', async () => {
      preloadNavigatorRoute();
    }, 'Failed to preload navigator route:');

    runInBackgroundWithTrace('background:restoreStartupTabs', async () => {
      if (isFileDialogWindow) {
        return;
      }

      if (!loadedInitialTabGroup) {
        await workspacesStore.loadCurrentTabGroup({
          dirEntryTimeoutMs: STARTUP_DIR_ENTRY_TIMEOUT_MS,
        });
        loadedInitialTabGroup = true;
      }

      if (isMainWindow && initialLaunchContext && !openedInitialLaunchTargets) {
        openedInitialLaunchTargets = await openDirectoriesFromLaunchArgs(initialLaunchContext);

        if (openedInitialLaunchTargets) {
          await revealMainWindow(initialLaunchContext, true);
        }
      }
    }, 'Failed to restore startup tabs:');

    if (!isFileDialogWindow) {
      runInBackgroundWithTrace(
        'background:applyLaunchAtStartupPreference',
        async () => {
          // Isolated e2e runs start with default settings; syncing them would
          // change the user's real OS autostart entry.
          if (await isIsolatedDataDir() || await isPortableDataDir()) {
            return;
          }

          await applyLaunchAtStartupPreference(userSettingsStore.userSettings.launchAtStartup);
        },
        'Failed to apply launch at startup preference:',
      );
      runInBackgroundWithTrace(
        'background:userStats.runDeferredMaintenance',
        () => userStatsStore.runDeferredMaintenance(),
        'Failed to run deferred user stats maintenance:',
      );
      runInBackgroundWithTrace(
        'background:globalSearch.initOnLaunch',
        () => globalSearchStore.initOnLaunch(),
        'Failed to initialize global search on launch:',
      );
      runInBackgroundWithTrace(
        'background:terminals.init',
        () => terminalsStore.init(),
        'Failed to initialize terminals:',
        AFTER_FIRST_RENDER,
      );
      // Secondary windows need only the stored data, for extension themes. The full
      // init would treat an install running in the main window as interrupted and delete it.
      runInBackgroundWithTrace(
        'background:extensions.init',
        () => isMainWindow ? extensionsStore.init() : extensionsStorageStore.init(),
        'Failed to initialize extensions:',
        AFTER_FIRST_RENDER,
      );
    }

    runInBackgroundWithTrace(
      'background:archiveJobs.ensureEventListeners',
      () => archiveJobsStore.ensureEventListeners(),
      'Failed to initialize archive jobs:',
    );
    runInBackgroundWithTrace(
      'background:deleteJobs.ensureEventListeners',
      () => deleteJobsStore.ensureEventListeners(),
      'Failed to initialize delete jobs:',
    );
    runInBackgroundWithTrace(
      'background:copyMoveJobs.ensureEventListeners',
      () => isMainWindow ? copyMoveJobsStore.showRunningJobs() : copyMoveJobsStore.ensureEventListeners(),
      'Failed to initialize copy and move jobs:',
    );
    runInBackgroundWithTrace(
      'background:quickView.ensureMainWindowDisplayedPathListener',
      () => quickViewStore.ensureMainWindowDisplayedPathListener(),
      'Failed to initialize quick view listener:',
    );

    if (isMainWindow) {
      copyMoveJobsStore.followSettings();
      runInBackgroundWithTrace(
        'background:interruptedTransfers.init',
        () => interruptedTransfersStore.init(),
        'Failed to look for interrupted transfers:',
      );
      runInBackgroundWithTrace(
        'background:auxiliaryWindows.prelaunchConfigured',
        () => prelaunchConfiguredAuxiliaryWindows(),
        'Failed to prelaunch auxiliary windows:',
        AFTER_STARTUP_SETTLES,
      );
      runInBackgroundWithTrace(
        'background:fileDialog.prelaunch',
        () => prelaunchFileDialogWindow(),
        'Failed to prelaunch the file dialog window:',
        AFTER_STARTUP_SETTLES,
      );
      runInBackgroundWithTrace(
        'background:auxiliaryWindows.setupLifecycle',
        async () => {
          auxiliaryWindowLifecycleUnlisten = await setupAuxiliaryWindowLifecycle();
        },
        'Failed to set up auxiliary window lifecycle:',
      );
    }

    if (isMainWindow) {
      runInBackgroundWithTrace(
        'background:appUpdater.initAutoCheck',
        () => initAutoCheck(),
        'Failed to initialize app updater:',
      );
    }

    if (!isFileDialogWindow) {
      runInBackgroundWithTrace(
        'background:changelog.checkAndShow',
        () => checkAndShowChangelog(),
        'Failed to check changelog:',
      );
    }
  }

  onMounted(() => {
    if (isMainWebviewWindow()) {
      registerShortcutHandlers();
      void registerAppLaunchArgsListener();
      void listenForMainWindowClose();
    }
  });

  onUnmounted(() => {
    if (isMainWebviewWindow()) {
      unregisterShortcutHandlers();
      unregisterAppLaunchArgsListener();
      stopListeningForMainWindowClose();
    }

    appWindowStore.disposeMainWindowStateListeners();

    if (auxiliaryWindowLifecycleUnlisten) {
      void auxiliaryWindowLifecycleUnlisten();
      auxiliaryWindowLifecycleUnlisten = null;
    }
  });

  return {
    init,
    awaitBackgroundTasks,
  };
}
