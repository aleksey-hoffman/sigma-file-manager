// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  ref,
  shallowRef,
  markRaw,
  computed,
  watch,
  nextTick,
  onUnmounted,
} from 'vue';
import { useDebounceFn } from '@vueuse/core';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { homeDir } from '@tauri-apps/api/path';
import { openFileWithNeighbors, openPathsDefault, type PictureOrder } from '@/utils/open-path-default';
import type { DirEntry, DirContents, ReadDirOptions } from '@/types/dir-entry';
import type { Tab } from '@/types/workspaces';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useUserPathsStore } from '@/stores/storage/user-paths';
import { useNavigatorIconsStore } from '@/stores/runtime/navigator-icons';
import { useLinkMetadataStore } from '@/stores/runtime/link-metadata';
import { useItemCountsStore } from '@/stores/runtime/item-counts';
import { usePlatformStore } from '@/stores/runtime/platform';
import {
  arePathsEquivalent,
  createMovedPathResolver,
  normalizePathForComparison,
  remapDirEntry,
  replacePathPrefix,
} from '@/utils/file-operation-paths';
import normalizePath, {
  getParentDirectory,
  getParentPath,
  getPathDisplayName,
  getPathLeafName,
  isSameOrDescendantPath,
} from '@/utils/normalize-path';
import { isArchiveFileName } from '@/utils/archive-name';
import {
  getContainingArchive,
  getFolderOnDisk,
  isArchiveLocation,
  isInsideArchive,
} from '@/utils/archive-paths';
import { isArchiveError, isArchivePasswordError } from '@/utils/translate-archive-error-message';
import { useArchivePasswordStore } from '@/stores/runtime/archive-password';
import { resolveNavigableItemTarget } from '@/utils/resolve-navigable-item-target';
import {
  buildVirtualDirectoryFromDrives,
  getNavigableParentPath,
  isRecycleBinVirtualPath,
  isVirtualDirectoryPath,
  isVirtualLocationPath,
  resolveDirectoryContents,
  getLocationsEntriesDisplaySignature,
} from '@/utils/virtual-locations';
import { sharedDrives } from '@/modules/home/composables/use-drives';
import { getFileBrowserSortReadDirOptions, getNavigatorSortSettingsForLayout } from '@/modules/navigator/components/file-browser/utils/file-browser-sort-columns';
import { resolveNavigatorFolderSettings } from '@/modules/navigator/utils/resolve-navigator-folder-settings';
import {
  createDefaultDirectoryResolveInput,
  resolveDefaultDirectory,
} from '@/utils/resolve-default-directory';
import {
  DIR_CHANGE_EVENT,
  DIR_WATCHER_DEBOUNCE_MS,
  DIR_WATCHER_MAX_WAIT_MS,
  type DirChangePayload,
} from '@/modules/navigator/constants/dir-watcher';

const DIRECTORY_DWELL_TIME_MS = 3000;

function dirWatcherDiagEnabled(): boolean {
  return import.meta.env.DEV && localStorage.getItem('SFM_DIR_WATCHER_DIAG') === '1';
}

function logDirWatcherDiag(message: string, details?: Record<string, unknown>) {
  if (!dirWatcherDiagEnabled()) {
    return;
  }

  if (details) {
    console.debug(`[dir-watcher-diag] ${message}`, details);
    return;
  }

  console.debug(`[dir-watcher-diag] ${message}`);
}

function buildDirContentsFromEntries(path: string, entries: DirEntry[]): DirContents {
  let dirCount = 0;
  let fileCount = 0;

  for (const entry of entries) {
    if (entry.is_dir) {
      dirCount += 1;
    }
    else if (entry.is_file) {
      fileCount += 1;
    }
  }

  return {
    path,
    entries,
    total_count: dirCount + fileCount,
    dir_count: dirCount,
    file_count: fileCount,
    opened_directory_times: {
      modified_time: 0,
      accessed_time: 0,
      created_time: 0,
    },
  };
}

export function useFileBrowserNavigation(
  tab: () => Tab | undefined,
  onNavigationComplete?: (dirEntry: DirEntry | null) => void,
  onSelectionClear?: () => void,
  rejectsPath?: (path: string) => boolean,
) {
  const workspacesStore = useWorkspacesStore();
  const userStatsStore = useUserStatsStore();
  const userSettingsStore = useUserSettingsStore();
  const userPathsStore = useUserPathsStore();
  const navigatorIconsStore = useNavigatorIconsStore();
  const linkMetadataStore = useLinkMetadataStore();
  const itemCountsStore = useItemCountsStore();
  const platformStore = usePlatformStore();
  let preserveSelectionForPath: string | null = null;
  let consumedChildRenameToken: string | null = null;

  function getParentOfPath(path: string): string | null {
    return getNavigableParentPath(path, platformStore.currentPlatform);
  }

  async function loadDirectoryContents(path: string, options?: ReadDirOptions): Promise<DirContents> {
    const contents = await resolveDirectoryContents(path, options ?? createReadDirOptions());

    if (contents.archive && rejectsPath?.(contents.path)) {
      throw new Error(`Path is not a directory: ${path}`);
    }

    return contents;
  }

  async function directoryPathExists(path: string): Promise<boolean> {
    if (isVirtualDirectoryPath(path)) {
      return true;
    }

    try {
      return await invoke<boolean>('directory_is_accessible', { path });
    }
    catch {
      return false;
    }
  }

  const currentPath = ref('');
  const dirContents = shallowRef<DirContents | null>(null);
  const isLoading = ref(false);
  const isRefreshing = ref(false);
  const error = ref<string | null>(null);
  const history = ref<string[]>([]);
  const historyIndex = ref(-1);
  const pathInput = ref('');
  let pendingDirectoryRecordTimer: ReturnType<typeof setTimeout> | null = null;
  let pendingDirectoryPath: string | null = null;

  let watchedPath: string | null = null;
  /** For an archive this is the folder where its file is. */
  let watchedFolder: string | null = null;
  let shownArchive: {
    path: string;
    size: number;
    modifiedTime: number;
  } | null = null;
  let dirChangeUnlisten: UnlistenFn | null = null;
  let watcherRefresh: {
    path: string;
    changedAgain: boolean;
  } | null = null;
  // Without a maximum wait, a long operation keeps postponing the refresh until it ends.
  const refreshFromWatcher = useDebounceFn(async () => {
    const path = currentPath.value;

    if (!path || watchedPath !== path) {
      return;
    }

    if (isArchiveLocation(path) && !await hasShownArchiveChanged(path)) {
      return;
    }

    // Each refresh discards the one before it, so in a folder that is slow to read, overlapping
    // refreshes would never show a result.
    if (watcherRefresh?.path === path) {
      watcherRefresh.changedAgain = true;
      return;
    }

    const refresh = {
      path,
      changedAgain: false,
    };
    watcherRefresh = refresh;

    try {
      await silentRefresh();
    }
    finally {
      if (watcherRefresh === refresh) {
        watcherRefresh = null;
      }
    }

    if (refresh.changedAgain && !isDisposed) {
      void refreshFromWatcher();
    }
  }, DIR_WATCHER_DEBOUNCE_MS, { maxWait: DIR_WATCHER_MAX_WAIT_MS });
  let watcherValidationTimer: ReturnType<typeof setTimeout> | null = null;
  let iconPrefetchTimer: ReturnType<typeof setTimeout> | null = null;
  let watcherOperation = Promise.resolve();
  let readGeneration = 0;
  let silentRefreshGeneration = 0;
  let isDisposed = false;

  function createReadDirOptions(path = currentPath.value): ReadDirOptions {
    const appliedFolderSettings = resolveNavigatorFolderSettings(
      userSettingsStore.userSettings.navigator,
      path,
    );

    return getFileBrowserSortReadDirOptions(
      appliedFolderSettings,
      appliedFolderSettings.layout,
    );
  }

  function getReadDirOptionsSignature(options: ReadDirOptions): string {
    return [
      options.includeShortcutTargets ? 'shortcuts' : '',
      options.includeHardLinkCounts ? 'hard-links' : '',
      options.includeItemCounts ? 'items' : '',
      options.includeHiddenItemCounts ? 'hidden-item-counts' : '',
    ].join(':');
  }

  function shouldRefreshForReadDirOptions(options: ReadDirOptions): boolean {
    return Boolean(
      options.includeShortcutTargets
      || options.includeHardLinkCounts
      || options.includeItemCounts,
    );
  }

  function primeDirectoryMetadataCaches(contents: DirContents, options: ReadDirOptions): void {
    if (options.includeItemCounts) {
      itemCountsStore.primeItemCounts(contents.entries, {
        includeHiddenFiles: options.includeHiddenItemCounts ?? true,
      });
    }

    if (options.includeShortcutTargets || options.includeHardLinkCounts) {
      linkMetadataStore.primeMetadata(contents.entries, options);
    }
  }

  function invalidateDirectoryLinkMetadata(contents: DirContents): void {
    linkMetadataStore.invalidate(contents.entries.map(entry => entry.path));
  }

  function invalidateDirectoryItemCounts(contents: DirContents): void {
    itemCountsStore.invalidate(contents.entries.map(entry => entry.path));
  }

  function cancelPendingDirectoryRecord() {
    if (pendingDirectoryRecordTimer) {
      clearTimeout(pendingDirectoryRecordTimer);
      pendingDirectoryRecordTimer = null;
      pendingDirectoryPath = null;
    }
  }

  function schedulePendingDirectoryRecord(path: string) {
    cancelPendingDirectoryRecord();

    if (isRecycleBinVirtualPath(path) || isInsideArchive(path)) {
      return;
    }

    const isArchive = isArchiveLocation(path);
    pendingDirectoryPath = path;
    pendingDirectoryRecordTimer = setTimeout(() => {
      if (pendingDirectoryPath === path) {
        userStatsStore.recordItemOpen(path, isArchive);
      }

      pendingDirectoryRecordTimer = null;
      pendingDirectoryPath = null;
    }, DIRECTORY_DWELL_TIME_MS);
  }

  async function readArchiveFile(path: string): Promise<typeof shownArchive> {
    const archivePath = getContainingArchive(path);

    if (!archivePath) {
      return null;
    }

    try {
      const { size, modified_time: modifiedTime } = await invoke<DirEntry>('get_dir_entry_with_timeout', { path: archivePath });
      return {
        path: archivePath,
        size,
        modifiedTime,
      };
    }
    catch {
      return null;
    }
  }

  /** The folder around the archive is watched, so most of the changes in it are about other files. */
  async function hasShownArchiveChanged(path: string): Promise<boolean> {
    const previousArchive = shownArchive;
    const archive = await readArchiveFile(path);

    if (currentPath.value !== path) {
      return false;
    }

    shownArchive = archive;
    return !archive
      || !previousArchive
      || archive.path !== previousArchive.path
      || archive.size !== previousArchive.size
      || archive.modifiedTime !== previousArchive.modifiedTime;
  }

  function enqueueWatcherOperation(operation: () => Promise<void>): Promise<void> {
    const result = watcherOperation.then(operation, operation);
    watcherOperation = result.catch(() => {});
    return result;
  }

  function startWatching(path: string): Promise<void> {
    const normalizedPath = normalizePath(path);

    return enqueueWatcherOperation(async () => {
      if (isDisposed || normalizePath(currentPath.value) !== normalizedPath) {
        return;
      }

      if (watchedPath === normalizedPath) {
        logDirWatcherDiag('startWatching skipped already watching', { path: normalizedPath });
        return;
      }

      logDirWatcherDiag('startWatching begin', {
        path: normalizedPath,
        previousPath: watchedPath,
      });

      await stopWatchingImmediately();

      if (isDisposed || normalizePath(currentPath.value) !== normalizedPath) {
        return;
      }

      try {
        const folder = getFolderOnDisk(normalizedPath);
        await invoke('watch_directory', { path: folder });

        if (isDisposed || normalizePath(currentPath.value) !== normalizedPath) {
          await invoke('unwatch_directory', { path: folder });
          return;
        }

        watchedPath = normalizedPath;
        watchedFolder = folder;

        logDirWatcherDiag('startWatching complete', { path: normalizedPath });

        if (!dirChangeUnlisten) {
          const unlisten = await listen<DirChangePayload>(DIR_CHANGE_EVENT, (event) => {
            if (event.payload.watchedPath === watchedFolder) {
              void refreshFromWatcher();
            }
            else if (currentPath.value) {
              if (watcherValidationTimer) {
                clearTimeout(watcherValidationTimer);
              }

              watcherValidationTimer = setTimeout(() => {
                validateCurrentPath();
                watcherValidationTimer = null;
              }, DIR_WATCHER_DEBOUNCE_MS);
            }
          });

          if (isDisposed) {
            unlisten();
            return;
          }

          dirChangeUnlisten = unlisten;
        }

        if (isRecycleBinVirtualPath(normalizedPath)) {
          // Items can reach the bin after the list was read and before the watcher started.
          void silentRefresh();
        }
      }
      catch (error) {
        console.error('[dir-watcher-diag] Failed to start directory watcher:', error);
      }
    });
  }

  async function stopWatchingImmediately(): Promise<void> {
    refreshFromWatcher.cancel();

    if (watcherValidationTimer) {
      clearTimeout(watcherValidationTimer);
      watcherValidationTimer = null;
    }

    if (watchedPath) {
      const pathToStop = watchedPath;
      logDirWatcherDiag('stopWatching begin', { path: pathToStop });

      try {
        await invoke('unwatch_directory', { path: watchedFolder });
        logDirWatcherDiag('stopWatching complete', { path: pathToStop });
      }
      catch (error) {
        console.error('[dir-watcher-diag] Failed to stop directory watcher:', error);
      }

      watchedPath = null;
      watchedFolder = null;
    }
  }

  function stopWatching(): Promise<void> {
    return enqueueWatcherOperation(stopWatchingImmediately);
  }

  watch(sharedDrives, () => {
    if (!isVirtualDirectoryPath(currentPath.value) || !dirContents.value) {
      return;
    }

    const displayedSignature = getLocationsEntriesDisplaySignature(dirContents.value.entries);
    const liveDirectory = buildVirtualDirectoryFromDrives(currentPath.value, sharedDrives.value);

    if (!liveDirectory) {
      return;
    }

    const liveSignature = getLocationsEntriesDisplaySignature(liveDirectory.entries);

    if (displayedSignature === liveSignature) {
      return;
    }

    void silentRefresh();
  }, { deep: true });

  watch(() => sharedDrives.value.map(drive => drive.path), async (drivePaths, previousDrivePaths) => {
    const failedPath = currentPath.value;

    if (!error.value || !failedPath) {
      return;
    }

    const isOnConnectedDrive = drivePaths.some(drivePath =>
      !previousDrivePaths.includes(drivePath)
      && isSameOrDescendantPath(
        normalizePathForComparison(failedPath),
        normalizePathForComparison(drivePath),
      ),
    );

    if (!isOnConnectedDrive || !(await directoryPathExists(failedPath))) {
      return;
    }

    // A watcher started before the drive was removed no longer reports changes.
    await stopWatching();

    if (!isDisposed && error.value && currentPath.value === failedPath) {
      await readRequestedDir(failedPath, false);
    }
  });

  onUnmounted(() => {
    isDisposed = true;
    readGeneration += 1;
    cancelPendingDirectoryRecord();
    stopWatching();

    if (iconPrefetchTimer) {
      clearTimeout(iconPrefetchTimer);
      iconPrefetchTimer = null;
    }

    if (dirChangeUnlisten) {
      dirChangeUnlisten();
      dirChangeUnlisten = null;
    }
  });

  const canGoBack = computed(() => historyIndex.value > 0);
  const canGoForward = computed(() => historyIndex.value < history.value.length - 1);

  function getCachedDirContentsForPath(path: string): DirContents | null {
    const currentTab = tab();

    if (!currentTab || currentTab.type !== 'directory') {
      return null;
    }

    if (normalizePath(currentTab.path) !== path) {
      return null;
    }

    if (!Array.isArray(currentTab.dirEntries) || currentTab.dirEntries.length === 0) {
      return null;
    }

    return buildDirContentsFromEntries(path, currentTab.dirEntries);
  }

  function applyDirectoryContents(
    result: DirContents,
    readOptions: ReadDirOptions,
    options: {
      addToHistory: boolean;
      invalidateLinkMetadata: boolean;
      updateTabName: boolean;
    },
  ): void {
    if (options.invalidateLinkMetadata) {
      invalidateDirectoryLinkMetadata(result);
      invalidateDirectoryItemCounts(result);
    }

    primeDirectoryMetadataCaches(result, readOptions);
    dirContents.value = result;
    currentPath.value = result.path;
    pathInput.value = result.path;

    const currentTab = tab();

    if (currentTab) {
      currentTab.path = result.path;
      currentTab.dirEntries = markRaw(result.entries);

      if (options.updateTabName) {
        currentTab.name = isVirtualLocationPath(result.path)
          ? result.path
          : (getPathDisplayName(result.path) || result.path);
      }
    }

    if (options.addToHistory) {
      if (historyIndex.value < history.value.length - 1) {
        history.value.splice(historyIndex.value + 1);
      }

      history.value.push(result.path);
      historyIndex.value = history.value.length - 1;
    }

    nextTick(() => {
      onNavigationComplete?.(currentDirEntry.value);
    });
  }

  function scheduleDirectoryIconPrefetch(entries: DirEntry[]): void {
    if (iconPrefetchTimer) {
      clearTimeout(iconPrefetchTimer);
    }

    iconPrefetchTimer = setTimeout(() => {
      iconPrefetchTimer = null;

      if (!isDisposed) {
        navigatorIconsStore.prefetchForDirectoryEntries(entries);
      }
    }, 0);
  }

  function omitTemporaryRenameEntries(result: DirContents): DirContents {
    const entries = result.entries.filter(entry => !entry.name.startsWith('.sfm-rename-'));

    if (entries.length === result.entries.length) {
      return result;
    }

    let dirCount = 0;
    let fileCount = 0;

    for (const entry of entries) {
      if (entry.is_dir) {
        dirCount += 1;
      }
      else {
        fileCount += 1;
      }
    }

    return {
      ...result,
      entries,
      total_count: entries.length,
      dir_count: dirCount,
      file_count: fileCount,
    };
  }

  async function silentRefresh(): Promise<void> {
    const requestGeneration = ++silentRefreshGeneration;
    const startingReadGeneration = readGeneration;
    const startingRenameEpoch = workspacesStore.pathRenameEpoch;
    const refreshPath = currentPath.value;
    const refreshTabId = tab()?.id;

    if (!refreshPath) {
      return;
    }

    isRefreshing.value = true;

    try {
      const readOptions = createReadDirOptions(refreshPath);
      const virtualDirectory = buildVirtualDirectoryFromDrives(refreshPath, sharedDrives.value);
      const result = virtualDirectory
        ? virtualDirectory
        : await loadDirectoryContents(refreshPath, readOptions);

      const currentTab = tab();

      if (
        isDisposed
        || requestGeneration !== silentRefreshGeneration
        || startingReadGeneration !== readGeneration
        || currentPath.value !== refreshPath
        || currentTab?.id !== refreshTabId
        || workspacesStore.pathRenameEpoch !== startingRenameEpoch
        || (currentTab && normalizePath(currentTab.path) !== normalizePath(refreshPath) && !error.value)
      ) {
        return;
      }

      const visibleResult = omitTemporaryRenameEntries(result);
      invalidateDirectoryLinkMetadata(visibleResult);
      invalidateDirectoryItemCounts(visibleResult);
      primeDirectoryMetadataCaches(visibleResult, readOptions);
      dirContents.value = visibleResult;
      error.value = null;

      if (currentTab) {
        currentTab.path = refreshPath;
        currentTab.dirEntries = markRaw(visibleResult.entries);
        currentTab.name = isVirtualLocationPath(refreshPath)
          ? refreshPath
          : (getPathDisplayName(refreshPath) || refreshPath);
      }

      scheduleDirectoryIconPrefetch(visibleResult.entries);
    }
    catch {
      const currentTab = tab();

      if (
        isDisposed
        || requestGeneration !== silentRefreshGeneration
        || startingReadGeneration !== readGeneration
        || currentPath.value !== refreshPath
        || currentTab?.id !== refreshTabId
        || workspacesStore.pathRenameEpoch !== startingRenameEpoch
        || (currentTab && normalizePath(currentTab.path) !== normalizePath(refreshPath) && !error.value)
      ) {
        return;
      }

      if (error.value) {
        return;
      }

      await navigateToNearestExistingAncestor();
    }
    finally {
      if (
        !isDisposed
        && requestGeneration === silentRefreshGeneration
        && startingReadGeneration === readGeneration
      ) {
        isRefreshing.value = false;
      }
    }
  }

  async function navigateToNearestExistingAncestor(): Promise<void> {
    let pathToTry = getParentOfPath(currentPath.value);

    while (pathToTry) {
      const pathIsAccessible = await directoryPathExists(pathToTry);

      if (pathIsAccessible) {
        await readDir(pathToTry);
        return;
      }

      pathToTry = getParentOfPath(pathToTry);
    }

    await navigateToDefaultDirectory();
  }

  async function validateCurrentPath(): Promise<void> {
    if (!currentPath.value || error.value) return;

    const pathIsAccessible = await directoryPathExists(currentPath.value);

    if (!pathIsAccessible) {
      await navigateToNearestExistingAncestor();
    }
  }

  const parentPath = computed(() => {
    if (!currentPath.value) return null;
    return getParentOfPath(currentPath.value);
  });

  const currentDirEntry = computed<DirEntry | null>(() => {
    const name = getPathDisplayName(currentPath.value) || currentPath.value;

    if (!dirContents.value) {
      if (!error.value || !currentPath.value) {
        return null;
      }

      return {
        name,
        path: currentPath.value,
        is_dir: true,
        is_file: false,
        is_hidden: false,
        is_symlink: false,
        size: 0,
        created_time: 0,
        modified_time: 0,
        accessed_time: 0,
        item_count: null,
        ext: null,
        mime: null,
      };
    }

    const times = dirContents.value.opened_directory_times;
    return {
      name,
      path: currentPath.value,
      is_dir: true,
      is_file: false,
      is_hidden: false,
      is_symlink: false,
      size: dirContents.value.archive ? dirContents.value.entries.reduce((total, entry) => total + entry.size, 0) : 0,
      created_time: times.created_time,
      modified_time: times.modified_time,
      accessed_time: times.accessed_time,
      item_count: dirContents.value.entries.length,
      ext: null,
      mime: null,
    };
  });

  async function readDir(
    path: string,
    addToHistory = true,
    forceLoading = false,
    invalidateLinkMetadata = false,
  ) {
    const requestGeneration = ++readGeneration;
    const normalizedPath = normalizePath(path);
    const preserveSelection = preserveSelectionForPath !== null
      && normalizePath(preserveSelectionForPath) === normalizedPath;
    const isNewDirectory = normalizedPath !== currentPath.value && !preserveSelection;
    const cachedContents = !forceLoading
      ? getCachedDirContentsForPath(normalizedPath)
      : null;

    if (cachedContents) {
      dirContents.value = cachedContents;
      currentPath.value = cachedContents.path;
      pathInput.value = cachedContents.path;
      isLoading.value = false;
      isRefreshing.value = true;
    }
    else {
      isLoading.value = forceLoading || isNewDirectory || !dirContents.value;
    }

    error.value = null;

    if (!preserveSelection) {
      onSelectionClear?.();
    }

    const stopWatcherPromise = (watchedPath && watchedPath !== normalizedPath)
      ? (() => {
          logDirWatcherDiag('readDir stopping watcher before navigation', {
            from: watchedPath,
            to: normalizedPath,
          });
          return stopWatching();
        })()
      : Promise.resolve();

    try {
      logDirWatcherDiag('readDir loading directory', { path: normalizedPath });
      const readOptions = createReadDirOptions(normalizedPath);
      const [result] = await Promise.all([
        loadDirectoryContents(path, readOptions),
        stopWatcherPromise,
      ]);

      if (isDisposed || requestGeneration !== readGeneration) {
        return;
      }

      applyDirectoryContents(result, readOptions, {
        addToHistory,
        invalidateLinkMetadata,
        updateTabName: true,
      });

      isLoading.value = false;
      isRefreshing.value = false;
      scheduleDirectoryIconPrefetch(result.entries);

      if (!isVirtualDirectoryPath(result.path) || isRecycleBinVirtualPath(result.path)) {
        logDirWatcherDiag('readDir starting watcher after load', {
          path: result.path,
          entryCount: result.entries.length,
        });
        startWatching(result.path);
      }

      if (isArchiveLocation(result.path)) {
        void readArchiveFile(result.path).then((archive) => {
          shownArchive = archive;
        });
      }
    }
    catch (caughtError: unknown) {
      if (isDisposed || requestGeneration !== readGeneration) {
        return;
      }

      const errorMessage = caughtError instanceof Error ? caughtError.message : String(caughtError);
      error.value = errorMessage;
      currentPath.value = normalizedPath;
      pathInput.value = normalizedPath;
      dirContents.value = null;

      const currentTab = tab();

      if (currentTab) {
        currentTab.dirEntries = [];
        currentTab.name = isVirtualLocationPath(normalizedPath)
          ? normalizedPath
          : (getPathDisplayName(normalizedPath) || normalizedPath);
      }

      if (addToHistory) {
        if (historyIndex.value < history.value.length - 1) {
          history.value.splice(historyIndex.value + 1);
        }

        history.value.push(normalizedPath);
        historyIndex.value = history.value.length - 1;
      }

      const failedEntry: DirEntry = {
        name: getPathDisplayName(normalizedPath) || normalizedPath,
        path: normalizedPath,
        is_dir: true,
        is_file: false,
        is_hidden: false,
        is_symlink: false,
        size: 0,
        created_time: 0,
        modified_time: 0,
        accessed_time: 0,
        item_count: null,
        ext: null,
        mime: null,
      };

      onNavigationComplete?.(failedEntry);

      if (!isArchiveError(caughtError)) {
        console.error(caughtError);
      }
    }
    finally {
      if (!isDisposed && requestGeneration === readGeneration) {
        isLoading.value = false;
        isRefreshing.value = false;
      }
    }
  }

  async function getLockedArchivePath(path: string): Promise<string | null> {
    const knownArchive = getContainingArchive(path);

    if (knownArchive) {
      return knownArchive;
    }

    for (let archivePath: string | null = path; archivePath; archivePath = getParentPath(archivePath)) {
      if (
        isArchiveFileName(getPathLeafName(archivePath))
        && await invoke<DirEntry>('get_dir_entry_with_timeout', { path: archivePath }).then(entry => entry.is_file, () => false)
      ) {
        return archivePath;
      }
    }

    return null;
  }

  /** For an archive that doesn't even show the names of its files without the password. */
  async function unlockCurrentArchive(): Promise<void> {
    const path = currentPath.value;
    const archivePath = await getLockedArchivePath(path);

    if (
      archivePath
      && await useArchivePasswordStore().unlock(archivePath)
      && !isDisposed
      && currentPath.value === path
      && error.value
    ) {
      await readDir(path, false);
      schedulePendingDirectoryRecordIfCurrent(path);
    }
  }

  async function readRequestedDir(path: string, addToHistory = true): Promise<void> {
    await readDir(path, addToHistory);

    if (error.value && isArchivePasswordError(error.value) && currentPath.value === normalizePath(path)) {
      await unlockCurrentArchive();
    }

    schedulePendingDirectoryRecordIfCurrent(path);
  }

  function schedulePendingDirectoryRecordIfCurrent(path: string): void {
    if (!error.value && normalizePath(currentPath.value) === normalizePath(path)) {
      schedulePendingDirectoryRecord(path);
    }
  }

  async function navigateToPath(path: string) {
    if (rejectsPath?.(path)) {
      return;
    }

    cancelPendingDirectoryRecord();
    await readRequestedDir(path);
  }

  async function navigateToEntry(entry: DirEntry) {
    if (entry.is_dir) {
      cancelPendingDirectoryRecord();
      await readRequestedDir(entry.path);
    }
  }

  async function navigateToParent() {
    if (!parentPath.value) {
      return;
    }

    const targetPath = parentPath.value;
    cancelPendingDirectoryRecord();
    await readRequestedDir(targetPath);
  }

  async function navigateToResolvedPath(targetPath: string) {
    cancelPendingDirectoryRecord();
    await readRequestedDir(targetPath);
  }

  async function navigateToDefaultDirectory() {
    const defaultPath = await resolveDefaultDirectory({
      ...createDefaultDirectoryResolveInput(
        userSettingsStore.userSettings.navigator?.defaultDirectory,
        userPathsStore.userPaths.homeDir || normalizePath(await homeDir()),
      ),
      pathExists: candidatePath => invoke<boolean>('path_exists', { path: candidatePath }),
    });
    await navigateToResolvedPath(defaultPath);
  }

  async function navigateToHome() {
    await navigateToResolvedPath(
      userPathsStore.userPaths.homeDir || normalizePath(await homeDir()),
    );
  }

  async function goBack() {
    if (canGoBack.value) {
      cancelPendingDirectoryRecord();
      historyIndex.value--;
      const targetPath = history.value[historyIndex.value];
      await readRequestedDir(targetPath, false);
    }
  }

  async function goForward() {
    if (canGoForward.value) {
      cancelPendingDirectoryRecord();
      historyIndex.value++;
      const targetPath = history.value[historyIndex.value];
      await readRequestedDir(targetPath, false);
    }
  }

  async function refresh() {
    cancelPendingDirectoryRecord();

    if (currentPath.value) {
      await readDir(currentPath.value, false, true, true);
    }
  }

  async function handlePathSubmit() {
    if (pathInput.value && (pathInput.value !== currentPath.value || error.value)) {
      cancelPendingDirectoryRecord();
      const submittedPath = pathInput.value;
      await readRequestedDir(submittedPath);
    }
  }

  function getPictureOrder(filePath: string): PictureOrder | undefined {
    const folderPath = getParentOfPath(filePath) ?? currentPath.value;
    const folderSettings = resolveNavigatorFolderSettings(userSettingsStore.userSettings.navigator, folderPath);
    const { column, direction } = getNavigatorSortSettingsForLayout(folderSettings, folderSettings.layout);

    switch (column) {
      case 'name':
      case 'kind':
      case 'size':
      case 'modified':
      case 'created':
        return {
          column,
          isAscending: direction === 'asc',
        };
      default:
        return undefined;
    }
  }

  async function openFiles(paths: string[]) {
    // Several archives at once would need a tab each, so they open in their program.
    const browseArchives = paths.length === 1 && !rejectsPath?.(paths[0]);
    const resolvedTargets = await Promise.all(
      paths.map(path => resolveNavigableItemTarget(path, true, { browseArchives })),
    );
    const navigableItemTargets = resolvedTargets.filter(target => target !== null);
    const filePaths = navigableItemTargets
      .filter(navigableItemTarget => navigableItemTarget.opensAsFile)
      .map(navigableItemTarget => navigableItemTarget.targetPath);

    if (filePaths.length === 0) {
      if (navigableItemTargets[0]) {
        await navigateToPath(navigableItemTargets[0].targetPath);
      }

      return;
    }

    if (filePaths.length === 1 && platformStore.isWindows) {
      await openFileWithNeighbors(filePaths[0], getPictureOrder(filePaths[0]));
    }
    else {
      await openPathsDefault(filePaths);
    }

    for (const filePath of filePaths.filter(path => !isInsideArchive(path))) {
      userStatsStore.recordItemOpen(filePath, true);
    }
  }

  async function openFile(path: string) {
    await openFiles([path]);
  }

  async function init() {
    const currentTab = tab();

    if (currentTab?.path) {
      await readDir(currentTab.path, false);

      if (error.value && !isArchivePasswordError(error.value)) {
        await navigateToDefaultDirectory();
      }
      else {
        if (currentPath.value && history.value.length === 0) {
          history.value = [currentPath.value];
          historyIndex.value = 0;
        }

        schedulePendingDirectoryRecordIfCurrent(currentTab.path);
      }
    }
    else {
      await navigateToDefaultDirectory();
    }
  }

  function applyRenamedPathToVisibleEntries(oldPath: string, newPath: string) {
    if (!dirContents.value) {
      return;
    }

    const updatedDirectoryPath = replacePathPrefix(dirContents.value.path, oldPath, newPath);

    dirContents.value = {
      ...dirContents.value,
      path: updatedDirectoryPath ?? dirContents.value.path,
      entries: dirContents.value.entries.map(entry => remapDirEntry(entry, oldPath, newPath)),
    };
  }

  watch(() => workspacesStore.lastRenamedPath, async (renamed) => {
    if (!renamed || !currentPath.value) return;

    const pathBeforeRename = currentPath.value;
    applyRenamedPathToVisibleEntries(renamed.oldPath, renamed.newPath);
    history.value = history.value.map(historyPath => (
      replacePathPrefix(historyPath, renamed.oldPath, renamed.newPath) ?? historyPath
    ));

    const updatedPath = replacePathPrefix(pathBeforeRename, renamed.oldPath, renamed.newPath);

    if (!updatedPath || normalizePath(updatedPath) === normalizePath(pathBeforeRename)) {
      return;
    }

    preserveSelectionForPath = updatedPath;

    try {
      await readDir(updatedPath, false);
    }
    finally {
      preserveSelectionForPath = null;
    }
  });

  watch(() => workspacesStore.lastMovedPaths, async (movedPaths) => {
    if (!movedPaths || !currentPath.value) return;

    const resolveMovedPath = createMovedPathResolver(movedPaths);
    history.value = history.value.map(historyPath => resolveMovedPath(historyPath) ?? historyPath);

    const updatedPath = resolveMovedPath(currentPath.value);

    if (updatedPath) {
      await readDir(updatedPath, false);
    }
  });

  watch(() => workspacesStore.lastDeletedPaths, async (deletedPaths) => {
    if (!deletedPaths || !currentPath.value) return;

    const isAffected = deletedPaths.some(deletedPath =>
      currentPath.value === deletedPath || currentPath.value.startsWith(deletedPath + '/'),
    );

    if (isAffected) {
      await navigateToDefaultDirectory();
    }
    else if (deletedPaths.some(path => arePathsEquivalent(getParentDirectory(path), currentPath.value))) {
      await silentRefresh();
    }
  });

  watch(() => workspacesStore.lastModifiedDirectoryPaths, async (modifiedPaths) => {
    if (!modifiedPaths || !currentPath.value) return;

    if (modifiedPaths.some(path => arePathsEquivalent(path, currentPath.value))) {
      const renamed = workspacesStore.lastRenamedPath;
      const renamedParent = renamed === null ? null : getParentOfPath(renamed.newPath);
      const renameToken = renamed === null
        ? null
        : `${renamed.oldPath}\0${renamed.newPath}`;
      // The refresh after a child rename would otherwise clear the selection that
      // was just remapped onto the new name. Preserve it for that one refresh.
      const preserveChildRename = renamed !== null
        && renamedParent !== null
        && renameToken !== consumedChildRenameToken
        && arePathsEquivalent(renamedParent, currentPath.value);

      if (preserveChildRename) {
        consumedChildRenameToken = renameToken;
        preserveSelectionForPath = currentPath.value;
      }

      try {
        await readDir(currentPath.value, false, false, true);
      }
      finally {
        if (preserveChildRename) {
          preserveSelectionForPath = null;
        }
      }
    }
  });

  watch(
    () => createReadDirOptions(),
    (readOptions, previousReadOptions) => {
      if (!currentPath.value || !dirContents.value) {
        return;
      }

      if (
        shouldRefreshForReadDirOptions(readOptions)
        && getReadDirOptionsSignature(readOptions) !== getReadDirOptionsSignature(previousReadOptions)
      ) {
        void silentRefresh();
      }
    },
  );

  return {
    unlockCurrentArchive,
    currentPath,
    dirContents,
    isLoading,
    isRefreshing,
    error,
    history,
    historyIndex,
    pathInput,
    canGoBack,
    canGoForward,
    parentPath,
    currentDirEntry,
    readDir,
    silentRefresh,
    navigateToPath,
    navigateToEntry,
    navigateToParent,
    navigateToHome,
    goBack,
    goForward,
    refresh,
    handlePathSubmit,
    openFile,
    openFiles,
    init,
  };
}
