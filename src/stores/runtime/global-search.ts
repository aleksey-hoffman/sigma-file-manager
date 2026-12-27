// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { invoke } from '@tauri-apps/api/core';
import { computed, ref, watch } from 'vue';
import type { DirEntry } from '@/types/dir-entry';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useUserPathsStore } from '@/stores/storage/user-paths';
import { useAppStateStore } from '@/stores/runtime/app-state';
import { sharedDrives } from '@/modules/home/composables/use-drives';
import { fetchUserDirectories, sharedUserDirectories } from '@/modules/home/composables/use-user-directories';
import {
  createMovedPathResolver,
  normalizePathForComparison,
  relocateDirEntry,
  type RenamedPath,
} from '@/utils/file-operation-paths';
import { SEARCH_CONSTANTS } from '@/constants';
import type { DriveInfo } from '@/types/drive-info';
import { getSearchKindAliases } from '@/utils/search-filter-labels';
import { getSearchFilterRules, parseSearchQuery } from '@/utils/search-filters';
import { waitForIdle, type WaitForIdleOptions } from '@/utils/wait-for-idle';

type GlobalSearchDriveScanError = {
  drive_root: string;
  message: string;
};

export type GlobalSearchScanReason = 'manual' | 'startup' | 'idle' | 'driveChange' | 'settingsChange';
export type GlobalSearchScanPhase = 'idle' | 'scanning' | 'canceling' | 'committing';
export type GlobalSearchScanOutcome = 'completed' | 'canceled' | 'failed';

type GlobalSearchStatus = {
  is_scan_in_progress: boolean;
  is_committing: boolean;
  is_parallel_scan: boolean;
  scan_phase: GlobalSearchScanPhase;
  scan_reason: GlobalSearchScanReason | null;
  last_scan_time: number | null;
  last_scan_outcome: GlobalSearchScanOutcome | null;
  last_scan_reason: GlobalSearchScanReason | null;
  last_scan_started_time: number | null;
  last_scan_finished_time: number | null;
  last_scan_duration_ms: number | null;
  last_scan_indexed_item_count: number | null;
  last_scan_error: string | null;
  indexed_item_count: number;
  scan_indexed_item_count: number;
  indexed_drive_roots: string[];
  index_size_bytes: number;
  current_drive_root: string | null;
  current_scan_path: string | null;
  drive_scan_errors: GlobalSearchDriveScanError[];
  is_index_valid: boolean;
  scanned_drives_count: number;
  total_drives_count: number;
};

export type GlobalSearchResult = DirEntry & {
  score: number;
  match_rank: number;
};

type CancelScanOptions = {
  suppressAutoReindex?: boolean;
};

const DEBOUNCE_DELAY_MS = 200;
const POLL_INTERVAL_ACTIVE_MS = 300;
const POLL_INTERVAL_IDLE_MS = 5000;
const MIN_AUTO_REINDEX_SUPPRESSION_MS = 60 * 1000;
const FIRST_SCAN_START: WaitForIdleOptions = {
  delayMs: 3000,
  timeoutMs: 5000,
};
const DRIVE_TYPES_SKIPPED_BY_DEFAULT = new Set(['WSL', 'Network']);

/**
 * Drives scanned when the user has not picked any. WSL and network shares are slow to walk,
 * and reading a WSL share starts its distro, so they are only scanned when selected.
 */
export function getDefaultSearchDriveRoots(
  drives: ReadonlyArray<Pick<DriveInfo, 'path' | 'drive_type'>>,
): string[] {
  return drives
    .filter(drive => !DRIVE_TYPES_SKIPPED_BY_DEFAULT.has(drive.drive_type))
    .map(drive => drive.path);
}

export const useGlobalSearchStore = defineStore('globalSearch', () => {
  const isOpen = ref(false);
  const query = ref('');
  const parsedQuery = computed(() => parseSearchQuery(query.value, getSearchKindAliases()));
  const filterRules = computed(() => getSearchFilterRules(parsedQuery.value.filters));
  /** An unfinished filter such as `kind:` has nothing to search for yet. */
  const hasSearchTerms = computed(() => parsedQuery.value.text !== '' || filterRules.value.length > 0);
  const results = ref<GlobalSearchResult[]>([]);
  const resultsQuery = ref('');
  const isSearching = ref(false);
  const isScanInProgress = ref(false);
  const isCommitting = ref(false);
  const isParallelScan = ref(false);
  const scanPhase = ref<GlobalSearchScanPhase>('idle');
  const scanReason = ref<GlobalSearchScanReason | null>(null);
  const lastScanTime = ref<number | null>(null);
  const lastScanOutcome = ref<GlobalSearchScanOutcome | null>(null);
  const lastScanReason = ref<GlobalSearchScanReason | null>(null);
  const lastScanStartedTime = ref<number | null>(null);
  const lastScanFinishedTime = ref<number | null>(null);
  const lastScanDurationMs = ref<number | null>(null);
  const lastScanIndexedItemCount = ref<number | null>(null);
  const lastScanError = ref<string | null>(null);
  const indexedItemCount = ref<number>(0);
  const scanIndexedItemCount = ref<number>(0);
  const indexedDriveRoots = ref<string[]>([]);
  const indexSizeBytes = ref<number>(0);
  const currentDriveRoot = ref<string | null>(null);
  const currentScanPath = ref<string | null>(null);
  const driveScanErrors = ref<GlobalSearchDriveScanError[]>([]);
  const isIndexValid = ref(false);
  const scannedDrivesCount = ref(0);
  const totalDrivesCount = ref(0);
  const isInitialized = ref(false);
  const lastError = ref<string | null>(null);

  const statusPollTimerId = ref<ReturnType<typeof setTimeout> | null>(null);
  const debounceTimerId = ref<ReturnType<typeof setTimeout> | null>(null);
  const searchAbortController = ref<AbortController | null>(null);
  const driveChangeDebounceTimerId = ref<ReturnType<typeof setTimeout> | null>(null);
  const lastKnownDriveCount = ref<number>(0);
  let searchRequestSequence = 0;

  const userSettingsStore = useUserSettingsStore();
  const userStatsStore = useUserStatsStore();
  const userPathsStore = useUserPathsStore();

  const watchedUserFolders = computed(() => {
    if (!userSettingsStore.userSettings.globalSearch.watchUserFolders || !isIndexValid.value) {
      return [];
    }

    return sharedUserDirectories.value
      .filter(directory => directory.id !== 'home')
      .map(directory => directory.path);
  });

  const scanProgress = computed(() => {
    if (totalDrivesCount.value === 0) return 0;
    return Math.round((scannedDrivesCount.value / totalDrivesCount.value) * 100);
  });

  const needsScan = computed(() => {
    if (isScanInProgress.value) return false;
    if (!isIndexValid.value) return true;
    if (indexedItemCount.value === 0) return true;
    return false;
  });

  function getIsIndexStale() {
    if (!lastScanTime.value) return true;
    if (!isIndexValid.value) return true;
    if (indexedItemCount.value === 0) return true;

    const settings = userSettingsStore.userSettings.globalSearch;
    const staleThresholdMs = (settings.autoScanPeriodMinutes ?? 240) * 60 * 1000;
    const timeSinceLastScan = Date.now() - lastScanTime.value;

    return timeSinceLastScan > staleThresholdMs;
  }

  function getAutoReindexSuppressionDurationMs() {
    const settings = userSettingsStore.userSettings.globalSearch;
    const configuredPeriodMs = (settings.autoScanPeriodMinutes ?? 240) * 60 * 1000;
    return Math.max(MIN_AUTO_REINDEX_SUPPRESSION_MS, configuredPeriodMs);
  }

  async function suppressAutoReindexTemporarily() {
    await userSettingsStore.set('globalSearch.lastManualCancelTime', Date.now());
  }

  async function clearAutoReindexSuppression() {
    if (userSettingsStore.userSettings.globalSearch.lastManualCancelTime !== null) {
      await userSettingsStore.set('globalSearch.lastManualCancelTime', null);
    }
  }

  function getIsAutoReindexSuppressed() {
    const lastManualCancelTime = userSettingsStore.userSettings.globalSearch.lastManualCancelTime;
    if (typeof lastManualCancelTime !== 'number') return false;

    const suppressedUntil = lastManualCancelTime + getAutoReindexSuppressionDurationMs();

    if (Date.now() < suppressedUntil) {
      return true;
    }

    void clearAutoReindexSuppression();
    return false;
  }

  async function getDriveRoots(): Promise<string[]> {
    const selected = userSettingsStore.userSettings.globalSearch.selectedDriveRoots;
    if (selected.length > 0) return selected;

    try {
      const systemDrives = await invoke<DriveInfo[]>('get_system_drives');
      return getDefaultSearchDriveRoots(systemDrives);
    }
    catch (error) {
      lastError.value = String(error);
      return [];
    }
  }

  function updateStatusFromResponse(status: GlobalSearchStatus) {
    isScanInProgress.value = status.is_scan_in_progress;
    isCommitting.value = status.is_committing ?? false;
    isParallelScan.value = status.is_parallel_scan ?? false;
    scanPhase.value = status.scan_phase ?? (status.is_committing ? 'committing' : (status.is_scan_in_progress ? 'scanning' : 'idle'));
    scanReason.value = status.scan_reason ?? null;
    lastScanTime.value = status.last_scan_time ?? null;
    lastScanOutcome.value = status.last_scan_outcome ?? null;
    lastScanReason.value = status.last_scan_reason ?? null;
    lastScanStartedTime.value = status.last_scan_started_time ?? null;
    lastScanFinishedTime.value = status.last_scan_finished_time ?? null;
    lastScanDurationMs.value = status.last_scan_duration_ms ?? null;
    lastScanIndexedItemCount.value = status.last_scan_indexed_item_count ?? null;
    lastScanError.value = status.last_scan_error ?? null;
    indexedItemCount.value = status.indexed_item_count ?? 0;
    scanIndexedItemCount.value = status.scan_indexed_item_count ?? 0;
    indexedDriveRoots.value = Array.isArray(status.indexed_drive_roots) ? status.indexed_drive_roots : [];
    indexSizeBytes.value = status.index_size_bytes ?? 0;
    currentDriveRoot.value = status.current_drive_root ?? null;
    currentScanPath.value = status.current_scan_path ?? null;
    driveScanErrors.value = Array.isArray(status.drive_scan_errors) ? status.drive_scan_errors : [];
    isIndexValid.value = status.is_index_valid ?? false;
    scannedDrivesCount.value = status.scanned_drives_count ?? 0;
    totalDrivesCount.value = status.total_drives_count ?? 0;
  }

  async function refreshStatus() {
    try {
      const status = await invoke<GlobalSearchStatus>('global_search_get_status');
      updateStatusFromResponse(status);
      lastError.value = null;
    }
    catch (error) {
      lastError.value = String(error);
    }
  }

  let watchedFoldersUpdate: Promise<void> = Promise.resolve();

  async function startWatchingUserFolders() {
    await fetchUserDirectories();

    watch(
      [watchedUserFolders, () => sharedDrives.value.map(drive => drive.path).join('\n')],
      ([folders]) => {
        watchedFoldersUpdate = watchedFoldersUpdate
          .then(() => invoke<void>('global_search_watch_folders', { folders }))
          .catch((error) => {
            console.error('Failed to watch user folders for search:', error);
          });
      },
      { immediate: true },
    );
  }

  async function initOnLaunch() {
    if (isInitialized.value) return;

    try {
      const status = await invoke<GlobalSearchStatus>('global_search_init');
      updateStatusFromResponse(status);
      isInitialized.value = true;
      lastError.value = null;

      lastKnownDriveCount.value = sharedDrives.value.length;

      wireUserIdleDetectionToReindex();
      startWatchingUserFolders().catch((error) => {
        console.error('Failed to start watching user folders for search:', error);
      });

      const hasUnfinishedFirstScan = lastScanTime.value === null;
      const shouldScanAfterLaunch = !getIsAutoReindexSuppressed()
        && (needsScan.value || hasUnfinishedFirstScan);

      if (shouldScanAfterLaunch) {
        await waitForIdle(FIRST_SCAN_START);
        await startScan('startup');
      }
    }
    catch (error) {
      lastError.value = String(error);
      isInitialized.value = true;
      wireUserIdleDetectionToReindex();
    }
  }

  async function pollStatus() {
    await refreshStatus();

    if (statusPollTimerId.value !== null) {
      clearTimeout(statusPollTimerId.value);
    }

    const isActive = isScanInProgress.value || isCommitting.value;
    const interval = isActive ? POLL_INTERVAL_ACTIVE_MS : POLL_INTERVAL_IDLE_MS;
    statusPollTimerId.value = setTimeout(() => pollStatus(), interval);
  }

  function startStatusPolling() {
    if (statusPollTimerId.value !== null) return;
    pollStatus();
  }

  function stopStatusPolling() {
    if (statusPollTimerId.value === null) return;
    clearTimeout(statusPollTimerId.value);
    statusPollTimerId.value = null;
  }

  function createScanSettings(driveRoots: string[], scanReasonValue: GlobalSearchScanReason) {
    const settings = userSettingsStore.userSettings.globalSearch;
    return {
      scan_depth: Math.max(1, Math.floor(settings.scanDepth)),
      ignored_paths: settings.ignoredPaths,
      drive_roots: driveRoots,
      parallel_scan: settings.parallelScan ?? false,
      scan_reason: scanReasonValue,
    };
  }

  /** The index follows a rename later, and until then the results would show the old names. */
  function remapResults(renamedPaths: RenamedPath[]) {
    const resolvePath = createMovedPathResolver(renamedPaths);
    results.value = results.value.map(result => ({
      ...result,
      ...relocateDirEntry(result, resolvePath),
    }));
  }

  async function startScan(scanReasonValue: GlobalSearchScanReason = 'manual') {
    if (isScanInProgress.value) return;

    try {
      if (scanReasonValue === 'manual' || scanReasonValue === 'driveChange' || scanReasonValue === 'settingsChange') {
        await clearAutoReindexSuppression();
      }

      const driveRoots = await getDriveRoots();

      if (driveRoots.length === 0) {
        lastError.value = 'No drives available for scanning';
        return;
      }

      startStatusPolling();

      await invoke('global_search_start_scan', {
        settings: createScanSettings(driveRoots, scanReasonValue),
      });

      await refreshStatus();
      lastError.value = null;
    }
    catch (error) {
      lastError.value = String(error);
      isScanInProgress.value = false;
    }
  }

  async function cancelScan(options: CancelScanOptions = {}) {
    if (!isScanInProgress.value) return;

    try {
      await invoke('global_search_cancel_scan');
      await refreshStatus();

      const wasCancelAccepted = scanPhase.value === 'canceling' || lastScanOutcome.value === 'canceled';

      if (wasCancelAccepted && isScanInProgress.value) {
        scanPhase.value = 'canceling';
      }

      if (wasCancelAccepted && (options.suppressAutoReindex ?? true)) {
        await suppressAutoReindexTemporarily();
      }

      const maxWaitMs = 5000;
      const pollIntervalMs = 100;
      let waited = 0;

      while (waited < maxWaitMs) {
        await refreshStatus();

        if (!isScanInProgress.value) {
          break;
        }

        await new Promise(resolve => setTimeout(resolve, pollIntervalMs));
        waited += pollIntervalMs;
      }
    }
    catch (error) {
      lastError.value = String(error);
    }
  }

  function cancelPendingSearch() {
    if (debounceTimerId.value) {
      clearTimeout(debounceTimerId.value);
      debounceTimerId.value = null;
    }

    if (searchAbortController.value) {
      searchAbortController.value.abort();
      searchAbortController.value = null;
    }

    searchRequestSequence += 1;
  }

  async function executeSearch(searchQuery: string) {
    const trimmedSearchQuery = searchQuery.trim();
    const requestSequence = searchRequestSequence + 1;
    searchRequestSequence = requestSequence;

    if (!hasSearchTerms.value) {
      results.value = [];
      isSearching.value = false;
      return;
    }

    const abortController = new AbortController();
    searchAbortController.value = abortController;
    isSearching.value = true;

    try {
      const settings = userSettingsStore.userSettings.globalSearch;
      const queryOptions = {
        limit: settings.resultLimit ?? SEARCH_CONSTANTS.DEFAULT_RESULT_LIMIT,
        include_files: settings.includeFiles ?? true,
        include_directories: settings.includeDirectories ?? true,
        exact_match: settings.exactMatch ?? false,
        typo_tolerance: settings.typoTolerance ?? true,
        filters: filterRules.value,
      };
      const nameQuery = parsedQuery.value.text;

      const priorityPaths = getAllPriorityPaths();

      const searchPromises: Promise<GlobalSearchResult[]>[] = [];

      if (indexedItemCount.value > 0) {
        searchPromises.push(
          invoke<GlobalSearchResult[]>('global_search_query', {
            query: nameQuery,
            options: queryOptions,
          }),
        );
      }
      else {
        searchPromises.push(Promise.resolve([]));
      }

      if (priorityPaths.length > 0) {
        searchPromises.push(
          invoke<GlobalSearchResult[]>('global_search_query_paths', {
            paths: priorityPaths,
            query: nameQuery,
            options: queryOptions,
          }),
        );
      }
      else {
        searchPromises.push(Promise.resolve([]));
      }

      let indexedResults: GlobalSearchResult[] = [];
      let priorityResults: GlobalSearchResult[] = [];

      function publishResults() {
        if (abortController.signal.aborted || requestSequence !== searchRequestSequence) {
          return;
        }

        const mergedResults = mergeAndDeduplicateResults(indexedResults, priorityResults);

        resultsQuery.value = trimmedSearchQuery;
        results.value = mergedResults.slice(0, queryOptions.limit).map(item => ({
          name: item.name,
          ext: item.ext ?? null,
          path: item.path,
          size: item.size ?? 0,
          item_count: item.item_count ?? null,
          modified_time: item.modified_time ?? 0,
          accessed_time: item.accessed_time ?? 0,
          created_time: item.created_time ?? 0,
          mime: item.mime ?? null,
          is_file: Boolean(item.is_file),
          is_dir: Boolean(item.is_dir),
          is_symlink: Boolean(item.is_symlink),
          is_hidden: Boolean(item.is_hidden),
          score: item.score ?? 0,
          match_rank: item.match_rank ?? 0,
        }));

        lastError.value = null;
      }

      const responses = await Promise.allSettled(searchPromises.map(async (request, index) => {
        const entries = await request;

        if (index === 0) indexedResults = entries;
        else priorityResults = entries;

        if (entries.length) publishResults();
      }));

      if (!indexedResults.length && !priorityResults.length) {
        const failure = responses.find(response => response.status === 'rejected');

        if (failure) throw failure.reason;
        publishResults();
      }
    }
    catch (error) {
      if (!abortController.signal.aborted && requestSequence === searchRequestSequence) {
        lastError.value = String(error);
        results.value = [];
      }
    }
    finally {
      if (requestSequence === searchRequestSequence) {
        isSearching.value = false;

        if (searchAbortController.value === abortController) {
          searchAbortController.value = null;
        }
      }
    }
  }

  function mergeAndDeduplicateResults(
    indexedResults: GlobalSearchResult[],
    priorityResults: GlobalSearchResult[],
  ): GlobalSearchResult[] {
    const seenPaths = new Map<string, GlobalSearchResult>();

    for (const item of priorityResults) {
      const normalizedPath = normalizePathForComparison(item.path);
      seenPaths.set(normalizedPath, item);
    }

    for (const item of indexedResults) {
      const normalizedPath = normalizePathForComparison(item.path);

      if (!seenPaths.has(normalizedPath)) {
        seenPaths.set(normalizedPath, item);
      }
    }

    const merged = Array.from(seenPaths.values());

    merged.sort((itemA, itemB) => itemB.score - itemA.score || itemB.modified_time - itemA.modified_time);

    return merged;
  }

  function search() {
    cancelPendingSearch();

    if (!hasSearchTerms.value) {
      results.value = [];
      isSearching.value = false;
      return;
    }

    debounceTimerId.value = setTimeout(() => {
      executeSearch(query.value);
    }, DEBOUNCE_DELAY_MS);
  }

  async function open() {
    isOpen.value = true;
    await refreshStatus();
    startStatusPolling();
  }

  function close() {
    isOpen.value = false;
    cancelPendingSearch();

    const isActive = isScanInProgress.value || isCommitting.value;

    if (!isActive) {
      stopStatusPolling();
    }
  }

  function toggle() {
    if (isOpen.value) {
      close();
    }
    else {
      open();
    }
  }

  function setQuery(value: string) {
    query.value = value;
  }

  function clearQuery() {
    cancelPendingSearch();
    query.value = '';
    results.value = [];
  }

  function checkIdleReindex() {
    const settings = userSettingsStore.userSettings.globalSearch;

    if (!settings.autoReindexWhenIdle) return;
    if (isScanInProgress.value) return;
    if (getIsAutoReindexSuppressed()) return;
    if (!isInitialized.value) return;
    if (!getIsIndexStale()) return;

    const appStateStore = useAppStateStore();
    if (!appStateStore.getIsUserIdle()) return;

    startScan('idle');
  }

  function wireUserIdleDetectionToReindex() {
    useAppStateStore().startUserIdleDetection(() => {
      checkIdleReindex();
    });
  }

  function getAllPriorityPaths(): string[] {
    const paths = new Set<string>();

    const userDirs = [
      userPathsStore.userPaths.downloadDir,
      userPathsStore.userPaths.documentDir,
      userPathsStore.userPaths.desktopDir,
      userPathsStore.userPaths.pictureDir,
      userPathsStore.userPaths.videoDir,
      userPathsStore.userPaths.audioDir,
    ].filter(Boolean);

    for (const dirPath of userDirs) {
      paths.add(dirPath);
    }

    for (const favorite of userStatsStore.favorites) {
      if (favorite.path) paths.add(favorite.path);
    }

    for (const historyItem of userStatsStore.history) {
      if (historyItem.path) paths.add(historyItem.path);
    }

    for (const frequentItem of userStatsStore.frequentItems) {
      if (frequentItem.path) paths.add(frequentItem.path);
    }

    for (const taggedItem of userStatsStore.taggedItems) {
      if (taggedItem.path) paths.add(taggedItem.path);
    }

    return Array.from(paths);
  }

  async function handleDriveListChange() {
    if (!isInitialized.value) return;

    const currentCount = sharedDrives.value.length;

    if (lastKnownDriveCount.value === 0) {
      lastKnownDriveCount.value = currentCount;
      return;
    }

    if (currentCount !== lastKnownDriveCount.value) {
      lastKnownDriveCount.value = currentCount;

      if (driveChangeDebounceTimerId.value !== null) {
        clearTimeout(driveChangeDebounceTimerId.value);
      }

      if (isScanInProgress.value) {
        await cancelScan({ suppressAutoReindex: false });
      }

      driveChangeDebounceTimerId.value = setTimeout(() => {
        driveChangeDebounceTimerId.value = null;
        startScanWithCurrentDrives('driveChange');
      }, 2000);
    }
  }

  async function startScanWithCurrentDrives(scanReasonValue: GlobalSearchScanReason) {
    if (!isInitialized.value) return;
    if (isScanInProgress.value) return;

    const settings = userSettingsStore.userSettings.globalSearch;
    const selectedRoots = settings.selectedDriveRoots;
    let driveRoots: string[];

    if (selectedRoots.length > 0) {
      driveRoots = selectedRoots.filter(root =>
        sharedDrives.value.some(drive => drive.path === root),
      );
    }
    else {
      driveRoots = getDefaultSearchDriveRoots(sharedDrives.value);
    }

    if (driveRoots.length === 0) {
      return;
    }

    try {
      await clearAutoReindexSuppression();
      startStatusPolling();

      await invoke('global_search_start_scan', {
        settings: createScanSettings(driveRoots, scanReasonValue),
      });

      await refreshStatus();
      lastError.value = null;
    }
    catch (error) {
      lastError.value = String(error);
      isScanInProgress.value = false;
    }
  }

  watch(query, () => {
    search();
  });

  watch([isScanInProgress, () => indexedItemCount.value > 0], ([isScanning, hasEntries], [wasScanning, hadEntries]) => {
    const didScanFinish = wasScanning && !isScanning;
    const didIndexBecomeUsable = hasEntries && !hadEntries;

    if (isOpen.value && hasSearchTerms.value && (didScanFinish || didIndexBecomeUsable)) {
      search();
    }
  });

  watch(sharedDrives, () => {
    handleDriveListChange();
  }, { deep: true });

  watch(
    () => userSettingsStore.userSettings.globalSearch.ignoredPaths,
    async (newPaths, oldPaths) => {
      if (!isInitialized.value) return;

      const pathsChanged = JSON.stringify(newPaths) !== JSON.stringify(oldPaths);

      if (pathsChanged) {
        if (isScanInProgress.value) {
          await cancelScan({ suppressAutoReindex: false });
        }

        startScan('settingsChange');
      }
    },
    { deep: true },
  );

  return {
    isOpen,
    query,
    parsedQuery,
    filterRules,
    hasSearchTerms,
    results,
    remapResults,
    resultsQuery,
    isSearching,
    isScanInProgress,
    isCommitting,
    isParallelScan,
    scanPhase,
    scanReason,
    lastScanTime,
    lastScanOutcome,
    lastScanReason,
    lastScanStartedTime,
    lastScanFinishedTime,
    lastScanDurationMs,
    lastScanIndexedItemCount,
    lastScanError,
    indexedItemCount,
    scanIndexedItemCount,
    indexedDriveRoots,
    indexSizeBytes,
    currentDriveRoot,
    currentScanPath,
    driveScanErrors,
    isIndexValid,
    scannedDrivesCount,
    totalDrivesCount,
    scanProgress,
    needsScan,
    getIsIndexStale,
    isInitialized,
    lastError,
    open,
    close,
    toggle,
    setQuery,
    clearQuery,
    refreshStatus,
    initOnLaunch,
    startStatusPolling,
    stopStatusPolling,
    startScan,
    cancelScan,
    search,
  };
});
