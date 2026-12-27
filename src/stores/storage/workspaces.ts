// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { HistoryIcon } from '@lucide/vue';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { LazyStore } from '@tauri-apps/plugin-store';
import { defineStore } from 'pinia';
import {
  ref, watch, computed, markRaw, shallowRef,
} from 'vue';
import { useDebounceFn } from '@vueuse/core';
import { useI18n } from 'vue-i18n';
import { isFileDialogWindowLabel } from '@/modules/file-dialog/api';
import router from '@/router';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { useUserPathsStore } from '@/stores/storage/user-paths';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { UI_CONSTANTS } from '@/constants';
import clone from '@/utils/clone';
import {
  createMovedPathResolver,
  relocateDirEntry,
  remapDirEntry,
  type PathResolver,
  type RenamedPath,
} from '@/utils/file-operation-paths';
import normalizePath, { canonicalizePath, getPathDisplayName } from '@/utils/normalize-path';
import {
  isRecycleBinVirtualPath,
  isVirtualLocationPath,
  resolveDirEntry,
  resolveDirectoryContents,
} from '@/utils/virtual-locations';
import { getPathReadTimeoutMs } from '@/utils/path-slowness';
import {
  createDefaultDirectoryResolveInput,
  resolveDefaultDirectory,
  resolveDefaultDirectoryPath,
} from '@/utils/resolve-default-directory';
import uniqueId from '@/utils/unique-id';
import type { MovedPathPair } from '@/stores/runtime/clipboard';
import { rememberArchiveListing } from '@/utils/archive-paths';
import type { DirContents, DirEntry } from '@/types/dir-entry';
import type { Workspace, Tab, TabGroup } from '@/types/workspaces';
import type { SplitViewMode } from '@/types/user-settings';
import type { ComputedRef } from 'vue';
import {
  migrateWorkspacesStorage,
  parseWorkspaces,
  WORKSPACES_SCHEMA_VERSION,
  WORKSPACES_SCHEMA_VERSION_KEY,
} from '@/stores/schemas/workspaces';
import {
  canUseStartupStorageFastPath,
  getStartupStorageFile,
  getStartupStorageRecord,
  type StartupStorageFileBootstrap,
} from './utils/startup-storage-bootstrap';

type ClosedTabGroupHistoryEntry = {
  tabGroup: TabGroup;
  index: number;
};

type CurrentTabPathNavigationRequest = {
  tabId: string;
  path: string;
};

const CLOSED_TAB_GROUP_HISTORY_LIMIT = 20;

export const useWorkspacesStore = defineStore('workspaces', () => {
  const { t } = useI18n();
  const userPathsStore = useUserPathsStore();
  const userSettingsStore = useUserSettingsStore();

  const workspacesStorage = ref<LazyStore | null>(null);
  const isInitialized = ref(false);
  const workspaces = ref<Workspace[]>(createDefaultWorkspaces());
  const pendingLaunchRevealQueue = ref<Array<{
    parentPath: string;
    entryPath: string;
  }>>([]);
  const closedTabGroupHistory = ref<ClosedTabGroupHistoryEntry[]>([]);
  const currentTabPathNavigationRequest = ref<CurrentTabPathNavigationRequest | null>(null);
  let startupTab: Pick<Tab, 'id' | 'path'> | null = null;
  const pendingLaunchReveal = computed(() => pendingLaunchRevealQueue.value[0] ?? null);

  const primaryWorkspace: ComputedRef<Workspace | null> = computed(() => (
    workspaces.value?.find(workspace => workspace.isPrimary) || null
  ));

  const currentWorkspace: ComputedRef<Workspace | null> = computed(() => (
    workspaces.value?.find(workspace => workspace.isCurrent) || null
  ));

  const currentTabGroup: ComputedRef<TabGroup | null> = computed(() => (
    currentWorkspace?.value?.tabGroups[currentWorkspace?.value?.currentTabGroupIndex || 0] || null
  ));

  const currentTab: ComputedRef<Tab | null> = computed(() => (
    currentTabGroup?.value?.[currentWorkspace?.value?.currentTabIndex || 0] || null
  ));

  const currentSplitViewMode: ComputedRef<SplitViewMode> = computed(() => (
    (currentTabGroup.value && isTabGroupSplit(currentTabGroup.value)
      ? currentTabGroup.value[0].splitViewMode
      : undefined) ?? userSettingsStore.userSettings.navigator.splitViewMode
  ));

  const tabGroupCount: ComputedRef<number> = computed(() => (
    currentWorkspace.value?.tabGroups?.length || 0
  ));

  const tabs: ComputedRef<Tab[]> = computed(() => (
    currentWorkspace.value?.tabGroups?.flat() || []
  ));

  watch(() => currentWorkspace?.value?.tabGroups?.length, (value) => {
    if (value === 0) {
      preloadDefaultTab();
    }
  });

  function getCurrentTabGroup(workspace: Workspace) {
    return workspace.tabGroups[workspace.currentTabGroupIndex || 0];
  }

  function getTabGroupIndex(workspace: Workspace | null, tabGroup: TabGroup): number | undefined {
    return workspace?.tabGroups
      ?.findIndex((_tabGroup: TabGroup) => (
        _tabGroup.some((_tab: Tab) => _tab.id === tabGroup[0].id)
      ));
  }

  function createDefaultWorkspaces(): Workspace[] {
    return [
      {
        id: 0,
        isPrimary: true,
        isCurrent: true,
        name: 'primary',
        actions: [],
        tabGroups: [],
        currentTabGroupIndex: 0,
        currentTabIndex: 0,
      },
    ];
  }

  async function createNewTab(path?: string): Promise<Tab> {
    const tabPath = path || await resolveDefaultDirectory({
      ...createDefaultDirectoryResolveInput(
        userSettingsStore.userSettings.navigator?.defaultDirectory,
        userPathsStore.userPaths.homeDir,
      ),
      pathExists: candidatePath => invoke<boolean>('path_exists', { path: candidatePath }),
    });
    const tabName = getPathDisplayName(tabPath) || tabPath;

    return {
      id: uniqueId(),
      name: tabName,
      path: tabPath,
      type: 'directory',
      paneWidth: 100,
      filterQuery: '',
      dirEntries: [],
      selectedDirEntries: [],
    };
  }

  async function preloadDefaultTab() {
    await addNewTabGroup();

    if (currentTabGroup.value) {
      openTabGroup(currentTabGroup.value);
    }
  }

  function addTabGroup(tabGroup: Tab[]) {
    currentWorkspace.value?.tabGroups?.push(tabGroup);
  }

  function createClosedTabSnapshot(tab: Tab): Tab {
    return {
      ...tab,
      id: uniqueId(),
      dirEntries: [],
      selectedDirEntries: [],
    };
  }

  function createClosedTabGroupSnapshot(tabGroup: TabGroup): TabGroup {
    return tabGroup.map(createClosedTabSnapshot);
  }

  function recordClosedTabGroup(tabGroup: TabGroup, index: number) {
    if (!tabGroup.length) {
      return;
    }

    closedTabGroupHistory.value.push({
      tabGroup: createClosedTabGroupSnapshot(tabGroup),
      index,
    });

    const overflowCount = closedTabGroupHistory.value.length - CLOSED_TAB_GROUP_HISTORY_LIMIT;

    if (overflowCount > 0) {
      closedTabGroupHistory.value.splice(0, overflowCount);
    }
  }

  function recordClosedTabGroups(entries: ClosedTabGroupHistoryEntry[]) {
    entries.forEach(entry => recordClosedTabGroup(entry.tabGroup, entry.index));
  }

  function updateTabPath(tab: Tab, path: string) {
    tab.path = path;
    tab.name = getPathDisplayName(path) || path;
  }

  function updateTabGroupPathsAfterRename(tabGroup: TabGroup, resolvePath: PathResolver) {
    for (const tab of tabGroup) {
      const updatedPath = resolvePath(tab.path);

      if (updatedPath !== null) {
        updateTabPath(tab, updatedPath);
      }

      tab.dirEntries = tab.dirEntries.map(entry => relocateDirEntry(entry, resolvePath));
      tab.selectedDirEntries = tab.selectedDirEntries.map(entry => relocateDirEntry(entry, resolvePath));
    }
  }

  function updateTabGroupPathsAfterMove(
    tabGroup: TabGroup,
    resolveMovedPath: (path: string) => string | null,
  ) {
    for (const tab of tabGroup) {
      const previousPath = tab.path;
      const updatedPath = resolveMovedPath(previousPath);

      if (updatedPath === null) {
        continue;
      }

      updateTabPath(tab, updatedPath);
      tab.dirEntries = tab.dirEntries.map(entry => remapDirEntry(entry, previousPath, updatedPath));
      tab.selectedDirEntries = tab.selectedDirEntries.map(
        entry => remapDirEntry(entry, previousPath, updatedPath),
      );
    }
  }

  function isPathAffectedByDeletedPath(path: string, deletedPath: string): boolean {
    return path === deletedPath || path.startsWith(deletedPath + '/');
  }

  function updateTabGroupPathsAfterDelete(tabGroup: TabGroup, deletedPaths: string[], fallbackPath: string) {
    for (const tab of tabGroup) {
      const isAffected = deletedPaths.some(deletedPath =>
        isPathAffectedByDeletedPath(tab.path, deletedPath),
      );

      if (isAffected) {
        updateTabPath(tab, fallbackPath);
      }
    }
  }

  function showClosedTabRestoredToast(path: string) {
    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          icon: HistoryIcon,
          title: t('tabs.closedTabRestored'),
          description: path,
        },
      },
      duration: 2000,
    });
  }

  function showNoClosedTabToRestoreToast() {
    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          title: t('tabs.noClosedTabsToRestore'),
        },
      },
      duration: 2000,
    });
  }

  async function closeTabGroup(tabGroup: Tab[]) {
    if (tabGroupCount.value <= 1) {
      await closeAllTabGroups();
      return;
    }

    const initialCurrentTabGroupIndex = currentWorkspace.value?.currentTabGroupIndex ?? -1;
    const isInitialClosingTabGroupCurrent = currentTabGroup.value?.[0]?.id === tabGroup[0].id;
    const initialClosingTabGroupIndex = currentWorkspace.value?.tabGroups
      ?.findIndex(_tabGroup => _tabGroup[0].id === tabGroup[0].id);
    const initialLastTabIndex = tabGroupCount.value - 1;

    if (typeof initialClosingTabGroupIndex === 'number' && initialClosingTabGroupIndex !== -1) {
      const previousTabGroupIndex = Math.max(0, initialClosingTabGroupIndex);
      recordClosedTabGroup(tabGroup, initialClosingTabGroupIndex);
      currentWorkspace.value?.tabGroups?.splice(initialClosingTabGroupIndex, 1);
      setCurrentTabGroupAfterClosing({
        initialCurrentTabGroupIndex,
        isInitialClosingTabGroupCurrent,
        initialLastTabIndex,
        previousTabGroupIndex,
        initialClosingTabGroupIndex,
      });
    }
  }

  function getTabGroupHistoryEntries(workspace: Workspace): ClosedTabGroupHistoryEntry[] {
    return workspace.tabGroups.map((tabGroup, index) => ({
      tabGroup,
      index,
    }));
  }

  function showOnlyTab(workspace: Workspace, tab: Tab) {
    workspace.tabGroups = [[tab]];
    workspace.currentTabGroupIndex = 0;
    workspace.currentTabIndex = 0;
  }

  async function closeAllTabGroups() {
    if (!currentWorkspace.value) {
      return;
    }

    const behavior = userSettingsStore.userSettings.navigator?.lastTabCloseBehavior ?? 'createDefaultTab';

    if (behavior === 'closeWindow') {
      getCurrentWindow().close();
      return;
    }

    recordClosedTabGroups(getTabGroupHistoryEntries(currentWorkspace.value));
    const newTab = await createNewTab();
    showOnlyTab(currentWorkspace.value, newTab);
    await openTabGroup([newTab]);

    if (behavior === 'navigateToHomePage') {
      await router.push({ name: 'home' });
      return;
    }

    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          title: t('tabs.defaultTabOpened'),
        },
      },
      duration: 2000,
    });
  }

  async function startWithDefaultTab() {
    const defaultTab = await createNewTab();
    const workspace = currentWorkspace.value;

    if (!workspace) {
      return;
    }

    recordClosedTabGroups(getTabGroupHistoryEntries(workspace).filter(
      ({ tabGroup }) => isTabGroupSplit(tabGroup) || tabGroup[0]?.path !== defaultTab.path,
    ));
    showOnlyTab(workspace, defaultTab);
    startupTab = {
      id: defaultTab.id,
      path: defaultTab.path,
    };
  }

  function getUnusedStartupTab(): Tab | null {
    const [onlyTab, ...otherTabs] = tabs.value;

    return onlyTab
      && otherTabs.length === 0
      && onlyTab.id === startupTab?.id
      && onlyTab.path === startupTab.path
      ? onlyTab
      : null;
  }

  function discardTab(tab: Tab) {
    const workspace = currentWorkspace.value;
    const tabGroupIndex = getTabGroupIndex(workspace, [tab]) ?? -1;

    if (!workspace || tabGroupIndex < 0) {
      return;
    }

    workspace.tabGroups.splice(tabGroupIndex, 1);

    if (tabGroupIndex < workspace.currentTabGroupIndex) {
      setCurrentTabGroupIndex(workspace.currentTabGroupIndex - 1);
    }
  }

  function closeOtherTabGroups(keepTabGroup?: Tab[]) {
    if (!currentWorkspace.value) {
      return;
    }

    const tabGroupToKeep = keepTabGroup || currentTabGroup.value;

    if (!tabGroupToKeep) {
      return;
    }

    const closedTabGroups = getTabGroupHistoryEntries(currentWorkspace.value)
      .filter(entry => entry.tabGroup[0]?.id !== tabGroupToKeep[0]?.id);

    recordClosedTabGroups(closedTabGroups);

    const tabGroupCopy = [...tabGroupToKeep];
    currentWorkspace.value.tabGroups = [tabGroupCopy];
    currentWorkspace.value.currentTabGroupIndex = 0;
    currentWorkspace.value.currentTabIndex = 0;
  }

  function tabPathDedupKey(path: string): string {
    const normalizedPath = canonicalizePath(path);
    return /^[A-Za-z]:/.test(normalizedPath) ? normalizedPath.toLowerCase() : normalizedPath;
  }

  function getSingleTabGroupsByPathDedupKey(workspace: Workspace): Map<string, {
    index: number;
    tab: Tab;
  }[]> {
    const pathToSingleTabGroups = new Map<string, {
      index: number;
      tab: Tab;
    }[]>();

    workspace.tabGroups.forEach((tabGroup, index) => {
      if (tabGroup.length !== 1) {
        return;
      }

      const tab = tabGroup[0];
      const key = tabPathDedupKey(tab.path);
      const list = pathToSingleTabGroups.get(key) ?? [];
      list.push({
        index,
        tab,
      });
      pathToSingleTabGroups.set(key, list);
    });

    return pathToSingleTabGroups;
  }

  const hasDuplicatePathTabs = computed(() => {
    if (!currentWorkspace.value) {
      return false;
    }

    for (const entries of getSingleTabGroupsByPathDedupKey(currentWorkspace.value).values()) {
      if (entries.length > 1) {
        return true;
      }
    }

    return false;
  });

  async function closeAllDuplicatePathTabs() {
    if (!currentWorkspace.value) {
      return;
    }

    const workspace = currentWorkspace.value;
    const pathToSingleTabGroups = getSingleTabGroupsByPathDedupKey(workspace);
    const indicesToRemove = new Set<number>();

    for (const entries of pathToSingleTabGroups.values()) {
      if (entries.length <= 1) {
        continue;
      }

      const sortedByIndex = [...entries].sort((left, right) => left.index - right.index);
      const keepEntry = sortedByIndex[0];

      for (const entry of sortedByIndex) {
        if (entry.index !== keepEntry.index) {
          indicesToRemove.add(entry.index);
        }
      }
    }

    if (indicesToRemove.size === 0) {
      return;
    }

    const sortedIndices = [...indicesToRemove].sort((left, right) => right - left);
    const groupsToClose = sortedIndices
      .map(index => workspace.tabGroups[index])
      .filter((group): group is Tab[] => Array.isArray(group));

    for (const tabGroup of groupsToClose) {
      await closeTabGroup(tabGroup);
    }
  }

  function setCurrentTabGroupAfterClosing(params: {
    initialCurrentTabGroupIndex: number;
    isInitialClosingTabGroupCurrent: boolean;
    initialLastTabIndex: number;
    previousTabGroupIndex: number;
    initialClosingTabGroupIndex: number;
  }) {
    const {
      initialCurrentTabGroupIndex,
      isInitialClosingTabGroupCurrent,
      initialLastTabIndex,
      previousTabGroupIndex,
      initialClosingTabGroupIndex,
    } = params;

    if (isInitialClosingTabGroupCurrent) {
      if (initialClosingTabGroupIndex < tabGroupCount.value) {
        setCurrentTabGroupIndex(previousTabGroupIndex);
        setCurrentTabIndex(0);
      }
      else {
        setCurrentTabGroupIndex(previousTabGroupIndex - 1);
        setCurrentTabIndex(0);
      }
    }
    else {
      if (initialClosingTabGroupIndex < initialCurrentTabGroupIndex) {
        if (initialCurrentTabGroupIndex === initialLastTabIndex) {
          setCurrentTabGroupIndex(tabGroupCount.value - 1);
          setCurrentTabIndex(0);
        }
      }
    }
  }

  function closeTab(workspace: Workspace, tabGroupIndex: number, tabIndex: number) {
    const tabGroup = workspace.tabGroups[tabGroupIndex];

    if (tabGroup) {
      tabGroup.splice(tabIndex, 1);
      setCurrentTabIndex(0);
    }
  }

  async function addNewTabGroup(path?: string) {
    const newTab = await createNewTab(path);
    const newTabGroup = [newTab];
    addTabGroup(newTabGroup);
    return newTabGroup;
  }

  async function openNewTabGroup(path?: string, options?: { activate?: boolean }) {
    const newTabGroup = await addNewTabGroup(path);

    if (options?.activate !== false) {
      openTabGroup(newTabGroup);
    }
  }

  async function openPathInCurrentTab(path: string) {
    if (!currentTab.value || !currentTabGroup.value) {
      await openNewTabGroup(path);
      return;
    }

    currentTabPathNavigationRequest.value = normalizePath(currentTab.value.path) === normalizePath(path)
      ? null
      : {
          tabId: currentTab.value.id,
          path,
        };
    updateTabPath(currentTab.value, path);
    currentTab.value.dirEntries = [];
    currentTab.value.selectedDirEntries = [];
    currentTab.value.filterQuery = '';
    await loadCurrentTabGroup();
  }

  function consumeCurrentTabPathNavigationRequest(tabId: string, path: string): boolean {
    const request = currentTabPathNavigationRequest.value;

    if (
      !request
      || request.tabId !== tabId
      || normalizePath(request.path) !== normalizePath(path)
    ) {
      return false;
    }

    currentTabPathNavigationRequest.value = null;
    return true;
  }

  async function restoreLastClosedTabGroup(): Promise<boolean> {
    if (!currentWorkspace.value) {
      showNoClosedTabToRestoreToast();
      return false;
    }

    const historyEntry = closedTabGroupHistory.value.pop();

    if (!historyEntry) {
      showNoClosedTabToRestoreToast();
      return false;
    }

    const restoredTabGroup = createClosedTabGroupSnapshot(historyEntry.tabGroup);
    const restoredTabGroupIndex = Math.min(
      Math.max(historyEntry.index, 0),
      currentWorkspace.value.tabGroups.length,
    );

    currentWorkspace.value.tabGroups.splice(restoredTabGroupIndex, 0, restoredTabGroup);
    setCurrentTabIndex(0);
    await openTabGroup(restoredTabGroup);
    showClosedTabRestoredToast(restoredTabGroup[0].path);
    return true;
  }

  function findTabGroupIndexByPath(path: string): number {
    const normalized = normalizePath(path);
    return currentWorkspace.value?.tabGroups?.findIndex(
      (tabGroup: TabGroup) => tabGroup.some(
        (tab: Tab) => normalizePath(tab.path) === normalized,
      ),
    ) ?? -1;
  }

  async function switchToAdjacentTabGroup(direction: 'next' | 'previous'): Promise<boolean> {
    if (!currentWorkspace.value) {
      return false;
    }

    const tabGroups = currentWorkspace.value.tabGroups;
    const tabGroupTotal = tabGroups.length;

    if (tabGroupTotal < 2) {
      return true;
    }

    const currentIndex = currentWorkspace.value.currentTabGroupIndex || 0;
    const offset = direction === 'next' ? 1 : -1;
    const nextIndex = (currentIndex + offset + tabGroupTotal) % tabGroupTotal;
    const nextTabGroup = tabGroups[nextIndex];

    if (!nextTabGroup) {
      return false;
    }

    await openTabGroup(nextTabGroup);
    return true;
  }

  async function openOrFocusTabGroup(path: string) {
    const existingIndex = findTabGroupIndexByPath(path);

    if (existingIndex >= 0) {
      setCurrentTabGroupIndex(existingIndex);
      const tabGroup = currentWorkspace.value?.tabGroups[existingIndex];

      if (tabGroup) {
        await loadTabGroupDirEntries(tabGroup);
      }
    }
    else {
      await openNewTabGroup(path);
    }
  }

  function setTabFilterQuery(tab: Tab, filterQuery: string) {
    tab.filterQuery = filterQuery;
  }

  function setCurrentTabGroupIndex(newTabGroupGroupIndex: number) {
    const index = Math.max(0, newTabGroupGroupIndex);

    if (currentWorkspace.value && currentWorkspace.value.tabGroups[index]) {
      currentWorkspace.value.currentTabGroupIndex = index;
    }
  }

  function setCurrentTabIndex(newTabGroupIndex: number) {
    const index = Math.max(0, newTabGroupIndex);

    if (currentWorkspace.value) {
      currentWorkspace.value.currentTabIndex = index;
    }
  }

  async function setTabs(tabGroups: TabGroup[]) {
    let currentTabGroupId = '';

    if (!tabGroups.length) {
      return;
    }

    if (currentTabGroup.value) {
      currentTabGroupId = currentTab?.value?.id ?? '';
    }

    if (currentWorkspace.value) {
      currentWorkspace.value.tabGroups = tabGroups;
    }

    const newCurrentTabGroupIndex = currentWorkspace.value?.tabGroups
      ?.findIndex(_tabGroup => _tabGroup.some(tab => tab.id === currentTabGroupId)) ?? -1;
    setCurrentTabGroupIndex(newCurrentTabGroupIndex);
  }

  const preloadVersions = new WeakMap<Tab, number>();

  async function loadTabGroupDirEntries(tabGroup: TabGroup, options: { timeoutMs?: number } = {}) {
    await Promise.all(tabGroup.map(async (tab: Tab) => {
      if (tab.type === 'directory') {
        const requestedPath = normalizePath(tab.path);
        const previousEntries = tab.dirEntries;
        const version = (preloadVersions.get(tab) ?? 0) + 1;
        preloadVersions.set(tab, version);
        const dirEntries = await getDirEntries({
          path: tab.path,
          timeoutMs: options.timeoutMs,
        });

        if (preloadVersions.get(tab) === version && tab.dirEntries === previousEntries
          && tab.type === 'directory' && normalizePath(tab.path) === requestedPath) {
          tab.dirEntries = markRaw(dirEntries);
        }
      }
    }));
  }

  async function openTabGroup(tabGroup: TabGroup, options: {
    dirEntryTimeoutMs?: number;
    preload?: boolean;
  } = {}) {
    try {
      const tabGroupIndex = getTabGroupIndex(currentWorkspace.value, tabGroup);

      if (typeof tabGroupIndex !== 'number' || tabGroupIndex === -1 || !checkTabGroupExists(tabGroup)) {
        throw Error('Tab doesn\'t exist');
      }

      if (tabGroupIndex !== currentWorkspace.value?.currentTabGroupIndex) {
        setCurrentTabIndex(0);
      }

      setCurrentTabGroupIndex(tabGroupIndex);

      // A newly mounted navigator pane owns the live listing and paints cached rows first.
      if (options.preload !== false) {
        await loadTabGroupDirEntries(tabGroup, { timeoutMs: options.dirEntryTimeoutMs });
      }
    }
    catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      throw Error(`Could not open tab: ${errorMessage}`);
    }
  }

  function checkTabGroupExists(tabGroup: TabGroup) {
    return tabGroup.some(tab => tabs.value.some((_tab: Tab) => _tab.id === tab.id));
  }

  async function getDirEntry(params: {
    path: string | null;
    timeoutMs?: number;
  }): Promise<DirEntry | null> {
    if (!params.path) {
      return null;
    }

    const effectiveTimeoutMs = params.timeoutMs ?? getPathReadTimeoutMs(params.path);
    return resolveDirEntry(params.path, effectiveTimeoutMs);
  }

  async function getDirEntries(params: {
    path: string;
    timeoutMs?: number;
  }): Promise<DirEntry[]> {
    try {
      if (isVirtualLocationPath(params.path)) {
        const dirContents = await resolveDirectoryContents(params.path);
        return dirContents.entries;
      }

      const effectiveTimeoutMs = params.timeoutMs ?? getPathReadTimeoutMs(params.path);
      const dirContents = await invoke<DirContents>('read_dir_with_timeout', {
        path: params.path,
        timeoutMs: effectiveTimeoutMs,
        options: {
          includeShortcutTargets: false,
          includeHardLinkCounts: false,
          includeItemCounts: false,
        },
      });
      rememberArchiveListing(dirContents);
      return dirContents.entries;
    }
    catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      console.warn(`Failed to preload directory entries for ${params.path}: ${errorMessage}`);
      return [];
    }
  }

  async function loadCurrentTabGroup(options: { dirEntryTimeoutMs?: number } = {}) {
    if (currentTabGroup.value) {
      await openTabGroup(currentTabGroup.value, options);
    }
  }

  function isTabGroupSplit(tabGroup: TabGroup) {
    return tabGroup.length > 1;
  }

  function toggleSplitView(mode: SplitViewMode = userSettingsStore.userSettings.navigator.splitViewMode) {
    if (!currentWorkspace.value) {
      return;
    }

    const tabGroup = getCurrentTabGroup(currentWorkspace.value);

    if (isTabGroupSplit(tabGroup)) {
      disableSplitView(currentWorkspace.value, tabGroup);
    }
    else {
      enableSplitView(tabGroup, mode);
    }
  }

  async function setCurrentSplitViewMode(mode: SplitViewMode) {
    if (!currentTabGroup.value || !isTabGroupSplit(currentTabGroup.value)) {
      return;
    }

    assignSplitViewMode(currentTabGroup.value, mode);
    await userSettingsStore.set('navigator.splitViewMode', mode);
  }

  function assignSplitViewMode(tabGroup: TabGroup, mode: SplitViewMode) {
    tabGroup.forEach((tab) => {
      tab.splitViewMode = mode;
    });
  }

  function disableSplitView(workspace: Workspace, tabGroup: TabGroup) {
    closeTab(workspace, workspace.currentTabGroupIndex, tabGroup.length - 1);
    adjustSplitViewPanes(tabGroup);
  }

  function enableSplitView(tabGroup: TabGroup, mode: SplitViewMode) {
    const maxPaneCountReached = tabGroup.length >= UI_CONSTANTS.WORKSPACE_MAX_PANE_COUNT;

    if (tabGroup && !maxPaneCountReached) {
      splitTabGroup(tabGroup);
      assignSplitViewMode(tabGroup, mode);
      adjustSplitViewPanes(tabGroup);
    }
  }

  function splitTabGroup(tabGroup: TabGroup) {
    const newTab = clone(tabGroup[0]);
    newTab.id = uniqueId();
    tabGroup.push(newTab);
  }

  function separateTabGroup(tabGroup: TabGroup) {
    const workspace = currentWorkspace.value;
    const tabGroupIndex = getTabGroupIndex(workspace, tabGroup) ?? -1;

    if (!workspace || tabGroupIndex < 0 || !isTabGroupSplit(tabGroup)) {
      return;
    }

    const separatedTabGroups = workspace.tabGroups[tabGroupIndex].map(tab => [tab]);
    const isCurrentTabGroup = workspace.currentTabGroupIndex === tabGroupIndex;
    let nextTabGroupIndex = workspace.currentTabGroupIndex;

    if (isCurrentTabGroup) {
      nextTabGroupIndex += Math.min(workspace.currentTabIndex, separatedTabGroups.length - 1);
    }
    else if (workspace.currentTabGroupIndex > tabGroupIndex) {
      nextTabGroupIndex += separatedTabGroups.length - 1;
    }

    separatedTabGroups.forEach(adjustSplitViewPanes);
    workspace.tabGroups.splice(tabGroupIndex, 1, ...separatedTabGroups);
    setCurrentTabGroupIndex(nextTabGroupIndex);

    if (isCurrentTabGroup) {
      setCurrentTabIndex(0);
    }
  }

  function adjustSplitViewPanes(tabGroup: TabGroup) {
    tabGroup.forEach((tab: Tab) => {
      tab.paneWidth = Math.round(100 / (tabGroup.length || 1));
    });
  }

  const lastRenamedPaths = shallowRef<RenamedPath[] | null>(null);
  const pathRenameEpoch = ref(0);
  const lastMovedPaths = ref<MovedPathPair[] | null>(null);
  const lastDeletedPaths = ref<string[] | null>(null);
  const lastModifiedDirectoryPaths = ref<string[] | null>(null);

  function handleDirectoryContentsChanged(directoryPaths: string[]) {
    lastModifiedDirectoryPaths.value = directoryPaths;
  }

  function handlePathsRenamed(renamedPaths: RenamedPath[]) {
    const resolvePath = createMovedPathResolver(renamedPaths);

    for (const workspace of workspaces.value) {
      for (const tabGroup of workspace.tabGroups) {
        updateTabGroupPathsAfterRename(tabGroup, resolvePath);
      }
    }

    for (const historyEntry of closedTabGroupHistory.value) {
      updateTabGroupPathsAfterRename(historyEntry.tabGroup, resolvePath);
    }

    pathRenameEpoch.value += 1;
    lastRenamedPaths.value = renamedPaths;
  }

  function handlePathsMoved(movedPaths: MovedPathPair[]) {
    const resolveMovedPath = createMovedPathResolver(movedPaths);

    for (const workspace of workspaces.value) {
      for (const tabGroup of workspace.tabGroups) {
        updateTabGroupPathsAfterMove(tabGroup, resolveMovedPath);
      }
    }

    for (const historyEntry of closedTabGroupHistory.value) {
      updateTabGroupPathsAfterMove(historyEntry.tabGroup, resolveMovedPath);
    }

    pathRenameEpoch.value += 1;
    lastMovedPaths.value = movedPaths;
  }

  function handlePathsDeleted(paths: string[]) {
    const defaultDirectoryPath = resolveDefaultDirectoryPath(
      createDefaultDirectoryResolveInput(
        userSettingsStore.userSettings.navigator?.defaultDirectory,
        userPathsStore.userPaths.homeDir,
      ),
    );

    for (const workspace of workspaces.value) {
      for (const tabGroup of workspace.tabGroups) {
        updateTabGroupPathsAfterDelete(tabGroup, paths, defaultDirectoryPath);
      }
    }

    for (const historyEntry of closedTabGroupHistory.value) {
      updateTabGroupPathsAfterDelete(historyEntry.tabGroup, paths, defaultDirectoryPath);
    }

    lastDeletedPaths.value = paths;
  }

  async function initStorage() {
    try {
      if (!workspacesStorage.value) {
        workspacesStorage.value = new LazyStore(userPathsStore.customPaths.appUserDataWorkspacesPath);
      }
    }
    catch (error) {
      console.error('Failed to initialize workspaces storage:', error);
    }
  }

  async function loadWorkspaces() {
    try {
      const storedWorkspacesValue = await workspacesStorage.value?.get<unknown>('workspaces');
      const storedCurrentTabGroupIndex = await workspacesStorage.value?.get<number>('currentTabGroupIndex');
      return applyLoadedWorkspaces(storedWorkspacesValue, storedCurrentTabGroupIndex);
    }
    catch (error) {
      console.error('Failed to load workspaces:', error);
      return false;
    }
  }

  /** The folders open in the main window right now, which this window's own state doesn't follow. */
  async function readStoredTabFolders(): Promise<string[]> {
    try {
      const storedWorkspaces = parseWorkspaces(await workspacesStorage.value?.get<unknown>('workspaces'));
      const tabGroups = storedWorkspaces?.find(workspace => workspace.isCurrent)?.tabGroups ?? [];
      return tabGroups.flat()
        .filter(tab => tab.type === 'directory' && !isRecycleBinVirtualPath(tab.path))
        .map(tab => tab.path);
    }
    catch (error) {
      console.error('Failed to read the open tabs:', error);
      return [];
    }
  }

  const persistedWorkspaces = computed(() => workspaces.value.map(workspace => ({
    id: workspace.id,
    isPrimary: workspace.isPrimary,
    isCurrent: workspace.isCurrent,
    name: workspace.name,
    actions: workspace.actions,
    currentTabGroupIndex: workspace.currentTabGroupIndex,
    currentTabIndex: workspace.currentTabIndex,
    tabGroups: workspace.tabGroups.map(tabGroup =>
      tabGroup.map(tab => ({
        id: tab.id,
        name: tab.name,
        path: tab.path,
        type: tab.type,
        paneWidth: tab.paneWidth,
        filterQuery: tab.filterQuery,
        splitViewMode: tab.splitViewMode,
      })),
    ),
  })));

  let savedWorkspacesSnapshot = '';

  function getWorkspacesSnapshot() {
    return JSON.stringify([persistedWorkspaces.value, currentWorkspace.value?.currentTabGroupIndex ?? 0]);
  }

  async function saveWorkspaces() {
    if (isFileDialogWindowLabel(getCurrentWindow().label)) {
      return;
    }

    try {
      if (workspacesStorage.value && isInitialized.value) {
        const snapshot = getWorkspacesSnapshot();

        if (snapshot === savedWorkspacesSnapshot) {
          return;
        }

        await workspacesStorage.value.set(WORKSPACES_SCHEMA_VERSION_KEY, WORKSPACES_SCHEMA_VERSION);
        await workspacesStorage.value.set('workspaces', persistedWorkspaces.value);
        await workspacesStorage.value.set('currentTabGroupIndex', currentWorkspace.value?.currentTabGroupIndex ?? 0);
        await workspacesStorage.value.save();
        savedWorkspacesSnapshot = snapshot;
      }
    }
    catch (error) {
      console.error('Failed to save workspaces:', error);
    }
  }

  const debouncedSaveWorkspaces = useDebounceFn(saveWorkspaces, UI_CONSTANTS.WORKSPACE_SAVE_DEBOUNCE_MS);

  watch(
    persistedWorkspaces,
    () => {
      debouncedSaveWorkspaces();
    },
    { deep: true },
  );

  function applyLoadedWorkspaces(
    storedWorkspacesValue: unknown,
    storedCurrentTabGroupIndex: unknown,
  ): boolean {
    const storedWorkspaces = storedWorkspacesValue ? parseWorkspaces(storedWorkspacesValue) : null;

    if (!storedWorkspaces) {
      return false;
    }

    for (const workspace of storedWorkspaces) {
      for (const tabGroup of workspace.tabGroups) {
        if (isTabGroupSplit(tabGroup)) {
          assignSplitViewMode(
            tabGroup,
            tabGroup[0].splitViewMode ?? userSettingsStore.userSettings.navigator.splitViewMode,
          );
        }
      }
    }

    workspaces.value = storedWorkspaces;

    if (typeof storedCurrentTabGroupIndex === 'number' && Number.isFinite(storedCurrentTabGroupIndex)) {
      setCurrentTabGroupIndex(storedCurrentTabGroupIndex);
    }

    savedWorkspacesSnapshot = getWorkspacesSnapshot();
    return true;
  }

  function loadWorkspacesFromBootstrap(bootstrapFile?: StartupStorageFileBootstrap): boolean | null {
    if (!canUseStartupStorageFastPath(bootstrapFile, WORKSPACES_SCHEMA_VERSION)) {
      return null;
    }

    const bootstrapRecord = getStartupStorageRecord(bootstrapFile);

    if (!bootstrapRecord) {
      return false;
    }

    return applyLoadedWorkspaces(
      bootstrapRecord.workspaces,
      bootstrapRecord.currentTabGroupIndex,
    );
  }

  async function init(
    bootstrapFile?: StartupStorageFileBootstrap,
    options?: {
      loadInitialTabGroup?: boolean;
      startWithDefaultTab?: boolean;
    },
  ) {
    try {
      const resolvedBootstrapFile = bootstrapFile ?? await getStartupStorageFile('workspaces');
      await initStorage();

      let loaded = loadWorkspacesFromBootstrap(resolvedBootstrapFile);

      if (loaded === null) {
        if (workspacesStorage.value) {
          await migrateWorkspacesStorage(workspacesStorage.value);
        }

        loaded = await loadWorkspaces();
      }

      if (options?.startWithDefaultTab) {
        await startWithDefaultTab();
      }
      else if (!loaded) {
        await preloadDefaultTab();
      }

      isInitialized.value = true;

      if (options?.loadInitialTabGroup !== false) {
        await loadCurrentTabGroup();
      }
    }
    catch (error) {
      console.error('Failed to initialize workspaces:', error);
      isInitialized.value = true;
    }
  }

  function setPendingLaunchReveal(parentPath: string, entryPath: string) {
    pendingLaunchRevealQueue.value.push({
      parentPath: normalizePath(parentPath),
      entryPath: normalizePath(entryPath),
    });
  }

  function clearPendingLaunchReveal() {
    pendingLaunchRevealQueue.value.shift();
  }

  return {
    workspaces,
    primaryWorkspace,
    currentWorkspace,
    tabs,
    currentTabGroup,
    currentTab,
    currentSplitViewMode,
    closedTabGroupHistory,
    pendingLaunchReveal,
    init,
    readStoredTabFolders,
    saveWorkspaces,
    startWithDefaultTab,
    getUnusedStartupTab,
    discardTab,
    addNewTabGroup,
    openNewTabGroup,
    openPathInCurrentTab,
    consumeCurrentTabPathNavigationRequest,
    restoreLastClosedTabGroup,
    switchToAdjacentTabGroup,
    openOrFocusTabGroup,
    preloadDefaultTab,
    getDirEntry,
    loadCurrentTabGroup,
    openTabGroup,
    closeTabGroup,
    closeAllTabGroups,
    closeOtherTabGroups,
    closeAllDuplicatePathTabs,
    hasDuplicatePathTabs,
    setCurrentTabIndex,
    setTabs,
    toggleSplitView,
    setCurrentSplitViewMode,
    separateTabGroup,
    setTabFilterQuery,
    setPendingLaunchReveal,
    clearPendingLaunchReveal,
    lastRenamedPaths,
    pathRenameEpoch,
    handlePathsRenamed,
    lastDeletedPaths,
    handlePathsMoved,
    lastMovedPaths,
    handlePathsDeleted,
    lastModifiedDirectoryPaths,
    handleDirectoryContentsChanged,
  };
});
