<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  computed,
  provide,
  ref,
  onMounted,
  onUnmounted,
  watch,
  nextTick,
  type Ref,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { TabBar } from '@/modules/tab-bar';
import { ResizablePanelGroup, ResizablePanel, ResizableHandle } from '@/components/ui/resizable';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useClipboardStore } from '@/stores/runtime/clipboard';
import { useDismissalLayerStore } from '@/stores/runtime/dismissal-layer';
import { useGlobalSearchStore } from '@/stores/runtime/global-search';
import { useShortcutsStore, getSelectedTextForCopy, type ShortcutHandler } from '@/stores/runtime/shortcuts';
import { toast } from '@/components/ui/toaster';
import {
  getVirtualLocationActionContext,
  resolveDuplicateCurrentTabShortcutTarget,
} from '@/utils/virtual-location-action-target';
import { blurFocusedDirEntry } from '@/modules/navigator/utils/blur-focused-dir-entry';
import { useTerminalsStore } from '@/stores/runtime/terminals';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useNavigatorSelectionStore } from '@/stores/runtime/navigator-selection';
import { FileBrowser } from '@/modules/navigator/components/file-browser';
import { isFileBrowserEmptyAreaClickTarget } from '@/modules/navigator/components/file-browser/utils/file-browser-empty-area-click-target';
import type { AddressBarEditorMode } from '@/modules/navigator/components/file-browser/address-bar-editor-utils';
import type { ContextMenuAction } from '@/modules/navigator/components/file-browser/types';
import FileBrowserConflictDialog from '@/modules/navigator/components/file-browser/file-browser-conflict-dialog.vue';
import FileBrowserTopLevelConflictDialog from '@/modules/navigator/components/file-browser/file-browser-top-level-conflict-dialog.vue';
import FileBrowserDragOverlay from '@/modules/navigator/components/file-browser/file-browser-drag-overlay.vue';
import {
  useActiveFileBrowserDragState,
  type DragOperationType,
} from '@/modules/navigator/components/file-browser/composables/use-file-browser-drag';
import { provideFileBrowserInternalDropHandler } from '@/modules/navigator/components/file-browser/composables/use-file-browser-internal-drop';
import { InfoPanel } from '@/modules/navigator/components/info-panel';
import {
  consumeNavigatorLayoutResetPending,
  useInfoPanelLayout,
} from '@/modules/navigator/components/info-panel/composables/use-info-panel-layout';
import { useInfoPanelVisibility } from '@/modules/navigator/components/info-panel/composables/use-info-panel-visibility';
import { SplitLinkButton } from '@/modules/navigator/components/split-link-button';
import { NavigatorToolbarActions } from '@/modules/navigator/components/navigator-toolbar-actions';
import { NavigationPanelFrame, NavigationPanelToggle } from '@/modules/navigator/components/navigation-panel';
import {
  navigationPanelLayoutKey,
  useNavigationPanelLayout,
} from '@/modules/navigator/components/navigation-panel/composables/use-navigation-panel-layout';
import {
  ClipboardToolbar,
  ExternalClipboardWidget,
  provideExternalClipboardContext,
  type ExternalClipboardPasteTarget,
} from '@/modules/navigator/components/clipboard-toolbar';
import { isFileBrowserFilterTypingInProgress } from '@/modules/navigator/components/file-browser/composables/use-file-browser-filter';
import { GlobalSearchView } from '@/modules/global-search';
import type { DirEntry } from '@/types/dir-entry';
import type { Tab } from '@/types/workspaces';
import type { NavigatorFolderSettings, SplitViewMode } from '@/types/user-settings';
import { persistNavigatorOptions } from '@/modules/navigator/utils/persist-navigator-folder-settings';
import {
  resolveNavigatorFolderSettings,
  type NavigatorFolderSettingsPatch,
} from '@/modules/navigator/utils/resolve-navigator-folder-settings';

import { useIsSmallScreen } from '@/composables/use-responsive-query';
import { useFileDropOperation } from '@/composables/use-file-drop-operation';
import { provideNavigatorImageThumbnails } from '@/modules/navigator/composables/use-navigator-image-thumbnails';
import {
  blockShortcutUnderOpenLayers,
  hasBlockingDismissalLayersForNavigatorShortcuts,
  hasBlockingRekaDismissableLayersForNavigatorShortcuts,
  isExtendSelectionShortcutEvent,
} from '@/modules/navigator/utils/navigator-shortcut-guards';
import { arePathsEquivalent, getParentPath } from '@/utils/file-operation-paths';
import {
  createLinkedPaneSyncQueueState,
  drainLinkedPaneSyncQueue,
  getLinkedPaneNavigationTarget,
  queueLinkedPaneNavigation,
} from '@/modules/navigator/utils/linked-split-sync';
import { getNavigatorPaneSwitchTarget } from '@/modules/navigator/utils/navigator-pane-switch';
import { copyTextWithToast } from '@/utils/copy-text-with-toast';
import { getPathDisplayName } from '@/utils/normalize-path';
import { isTrashedEntry } from '@/utils/trash-entry';
import { isRecycleBinVirtualPath } from '@/utils/virtual-path-constants';
import {
  registerNavigationProvider,
  unregisterNavigationProvider,
  emitPathChange,
  emitSelectionChange,
} from '@/modules/extensions/context';
import {
  registerNavigateToPath,
  registerNavigatorCommands,
  registerOpenNavigatorFile,
  unregisterNavigateToPath,
  unregisterNavigatorCommands,
  unregisterOpenNavigatorFile,
} from '@/modules/extensions/builtin-commands';
import { undoLastOperation } from '@/utils/operation-toast';

type FileBrowserInstance = InstanceType<typeof FileBrowser> & {
  rootElement?: HTMLElement | null;
  filterQuery?: string;
  isFilterOpen?: boolean;
  currentPath?: string;
  selectedEntries?: Ref<DirEntry[]> | DirEntry[];
  focusFilter?: () => void;
  openAddressBarEditor?: (mode: AddressBarEditorMode) => void;
  openCopiedPath?: () => Promise<boolean>;
  navigateToPath?: (path: string) => Promise<void>;
  openFile?: (path: string) => Promise<void>;
  refresh?: () => void | Promise<void>;
  requestFocusEntryAfterRefresh?: (parentDirectoryPath: string, entryPath: string) => void;
  startRename?: (entry: DirEntry) => void;
  getFocusedEntryRect?: () => DOMRect | null;
  selectEntryNearestTo?: (sourceRect: DOMRect | null) => Promise<void>;
  navigateUp?: (extendSelection?: boolean) => void;
  navigateDown?: (extendSelection?: boolean) => void;
  navigateLeft?: (extendSelection?: boolean) => void;
  navigateRight?: (extendSelection?: boolean) => void;
  openSelected?: () => void;
  goBack?: () => void | Promise<void>;
  goForward?: () => void | Promise<void>;
  navigateToParent?: () => void | Promise<void>;
  openNewItemDialog?: (type: 'file' | 'directory') => void;
  error?: string | null;
  printEntry?: (entry?: DirEntry) => Promise<void>;
  openProperties?: (entries: DirEntry[]) => Promise<void>;
  performSelectionAction?: (action: ContextMenuAction) => void;
};

type GlobalSearchViewInstance = InstanceType<typeof GlobalSearchView> & {
  getActiveFileBrowser?: () => FileBrowserInstance | undefined;
  clearSelections?: () => void;
};

const workspacesStore = useWorkspacesStore();
const userSettingsStore = useUserSettingsStore();
const clipboardStore = useClipboardStore();
const dismissalLayerStore = useDismissalLayerStore();
const globalSearchStore = useGlobalSearchStore();
const shortcutsStore = useShortcutsStore();
const terminalsStore = useTerminalsStore();
const dirSizesStore = useDirSizesStore();
provideNavigatorImageThumbnails();
const navigatorSelectionStore = useNavigatorSelectionStore();
const { t } = useI18n();
const activeFileBrowserDragState = useActiveFileBrowserDragState();
const {
  conflictDialogState: internalDropConflictDialogState,
  handleConflictResolution: handleInternalDropConflictResolution,
  handleConflictCancel: handleInternalDropConflictCancel,
  topLevelNameConflictDialogState: internalDropTopLevelNameConflictDialogState,
  handleTopLevelNameConflictRename: handleInternalDropTopLevelNameConflictRename,
  handleTopLevelNameConflictMerge: handleInternalDropTopLevelNameConflictMerge,
  handleTopLevelNameConflictCancel: handleInternalDropTopLevelNameConflictCancel,
  performDrop: performInternalDrop,
} = useFileDropOperation();

async function handleInternalDrop(
  items: DirEntry[],
  destinationPath: string,
  operation: DragOperationType,
): Promise<boolean> {
  const didTransferAnyItem = await performInternalDrop(
    items.map(item => item.path),
    destinationPath,
    operation,
  );

  if (!didTransferAnyItem) {
    return false;
  }

  const pathsToRefresh = new Set<string>([destinationPath]);

  if (operation === 'move') {
    for (const item of items) {
      pathsToRefresh.add(getParentPath(item.path));
    }
  }

  await refreshFileBrowsersAtPaths([...pathsToRefresh]);
  return true;
}

provideFileBrowserInternalDropHandler(async (items, destinationPath, operation) => {
  if (isRecycleBinVirtualPath(destinationPath)) {
    if (operation === 'move') {
      await getNavigatorPaneRef()?.deleteItems(items.filter(item => !isTrashedEntry(item)), true);
    }

    return;
  }

  await handleInternalDrop(items, destinationPath, operation);
});

const TEXT_COPY_PREVIEW_MAX_LENGTH = 400;

function truncateTextCopyPreview(text: string): string {
  if (text.length <= TEXT_COPY_PREVIEW_MAX_LENGTH) {
    return text;
  }

  return `${text.slice(0, TEXT_COPY_PREVIEW_MAX_LENGTH)}…`;
}

function getDirectoryDirEntryFromTab(tab: Tab | null | undefined): DirEntry | null {
  if (!tab?.path) {
    return null;
  }

  return {
    name: getPathDisplayName(tab.path) || tab.path,
    path: tab.path,
    is_dir: true,
    is_file: false,
    is_hidden: false,
    is_symlink: false,
    size: 0,
    created_time: 0,
    modified_time: 0,
    accessed_time: 0,
    item_count: tab.dirEntries.length > 0 ? tab.dirEntries.length : null,
    ext: null,
    mime: null,
  };
}

const paneRefsMap = ref<Map<string, FileBrowserInstance>>(new Map());
const singlePaneRef = ref<FileBrowserInstance | null>(null);
const globalSearchViewRef = ref<GlobalSearchViewInstance | null>(null);
const isSearchSelectionActive = ref(false);
const {
  layoutSizingKey: infoPanelLayoutSizingKey,
  setInfoPanelWidthPanelRef,
  handleInfoPanelWidthHandleDragging,
  showInfoPanelAnimated,
  hideInfoPanelAnimated,
  isInfoPanelVisibilityAnimating,
  infoPanelWidthDefault,
  infoPanelLayout,
  clearPanelRefs,
  requestLayoutReset,
  isDynamicSize: isInfoPanelDynamicSize,
  setDynamicSize: setInfoPanelDynamicSize,
} = useInfoPanelLayout();

const navigationPanelLayout = useNavigationPanelLayout();
const navigationPanelFrameRef = ref<InstanceType<typeof NavigationPanelFrame> | null>(null);
provide(navigationPanelLayoutKey, navigationPanelLayout);
const isSmallScreen = useIsSmallScreen();
const {
  showInfoPanel,
  infoPanelSlideVisible,
  handleToggleInfoPanel,
} = useInfoPanelVisibility({
  isSmallScreen,
  showInfoPanelAnimated,
  hideInfoPanelAnimated,
  isInfoPanelVisibilityAnimating,
});
const infoPanelDefaultSize = ref(showInfoPanel.value ? infoPanelWidthDefault.value : 0);

function syncInfoPanelDefaultSize() {
  infoPanelDefaultSize.value = showInfoPanel.value ? infoPanelWidthDefault.value : 0;
}

watch(infoPanelLayoutSizingKey, () => {
  syncInfoPanelDefaultSize();
}, { flush: 'sync' });

watch(isSmallScreen, (smallScreen) => {
  if (smallScreen) {
    return;
  }

  syncInfoPanelDefaultSize();
}, { flush: 'sync' });

const isInfoPanelHandleCollapsed = computed(() => {
  if (isInfoPanelVisibilityAnimating.value) {
    return !infoPanelSlideVisible.value;
  }

  return !showInfoPanel.value;
});

const selectedEntries = ref<DirEntry[]>([]);

watch(selectedEntries, (entries) => {
  navigatorSelectionStore.setSelectedDirEntries(entries);
}, { deep: true });

const currentDirEntry = ref<DirEntry | null>(
  getDirectoryDirEntryFromTab(workspacesStore.currentTab),
);
const activeTabId = ref<string | null>(null);

watch(() => workspacesStore.currentTabGroup, (newGroup, oldGroup) => {
  const currentTabIds = new Set(
    workspacesStore.currentTabGroup?.map(tab => tab.id) || [],
  );

  for (const tabId of paneRefsMap.value.keys()) {
    if (!currentTabIds.has(tabId)) {
      paneRefsMap.value.delete(tabId);
    }
  }

  const newPrimaryTabId = newGroup?.[0]?.id;
  const oldPrimaryTabId = oldGroup?.[0]?.id;

  if (oldPrimaryTabId !== undefined && newPrimaryTabId !== oldPrimaryTabId) {
    selectedEntries.value = [];
    currentDirEntry.value = getDirectoryDirEntryFromTab(newGroup?.[0]);

    if (newPrimaryTabId !== undefined) {
      activeTabId.value = newPrimaryTabId;
    }
  }
});

watch(() => workspacesStore.currentTab?.id, (tabId) => {
  if (tabId) {
    activeTabId.value = tabId;
  }
});

const infoPanelEntry = computed(() => {
  if (selectedEntries.value.length > 0) {
    return selectedEntries.value[selectedEntries.value.length - 1];
  }

  return currentDirEntry.value;
});

const isSplitView = computed(() => {
  return (workspacesStore.currentTabGroup?.length ?? 0) > 1;
});

const activeSplitTab = computed(() => {
  if (!isSplitView.value || !activeTabId.value) {
    return undefined;
  }

  return workspacesStore.currentTabGroup?.find(tab => tab.id === activeTabId.value);
});

const navigationPanelTab = computed(() => {
  return activeSplitTab.value ?? workspacesStore.currentTabGroup?.[0];
});

const navigationPanelPath = computed(() => {
  const tab = navigationPanelTab.value;
  return tab?.type === 'directory' ? tab.path : '';
});

const trackNavigatorRelativeTime = computed(() => !globalSearchStore.isOpen);

const currentActivePath = computed(() => {
  return currentDirEntry.value?.path;
});

const singlePanePastePath = computed(() => {
  const currentPath = currentActivePath.value;
  const actionContext = getVirtualLocationActionContext(selectedEntries.value, currentPath);

  if (actionContext.isBrowsingVirtualLocations && !isRecycleBinVirtualPath(currentPath ?? '')) {
    return actionContext.actionDirectoryPath ?? undefined;
  }

  return currentPath;
});

const externalClipboardPasteTargets = computed<ExternalClipboardPasteTarget[]>(() => {
  if (!isSplitView.value) {
    return [{
      paneIndex: null,
      path: singlePanePastePath.value,
    }];
  }

  return [0, 1].map(paneIndex => ({
    paneIndex,
    path: workspacesStore.currentTabGroup?.[paneIndex]?.path,
  }));
});

async function copyClipboardImageTo(destinationPath: string) {
  const result = await clipboardStore.pasteSystemClipboardImage(destinationPath);

  if (!result.success) {
    if (result.error) {
      toast.error(result.error);
    }

    return;
  }

  await dirSizesStore.refreshSizesAfterCopyMove([], destinationPath, [destinationPath]);
  await refreshFileBrowsersAtPaths([destinationPath]);
}

const externalClipboardRestFootprintPx = ref(0);

provideExternalClipboardContext({
  pasteTargets: externalClipboardPasteTargets,
  restFootprintPx: externalClipboardRestFootprintPx,
  pasteClipboard: paneIndex => paneIndex === null ? handlePasteShortcut() : handlePasteToPane(paneIndex),
  transferEntriesTo: (entries, destinationPath, operation) => handleInternalDrop(entries, destinationPath, operation),
  copyClipboardImageTo,
});

function getLayoutForPath(path: string | undefined): 'list' | 'grid' {
  return resolveNavigatorFolderSettings(
    userSettingsStore.userSettings.navigator,
    path ?? '',
  ).layout;
}

const wasSplitViewBeforeSearch = ref(false);
const splitViewModeBeforeSearch = ref<SplitViewMode>('split');

watch(() => globalSearchStore.isOpen, (isOpen) => {
  if (isOpen) {
    wasSplitViewBeforeSearch.value = isSplitView.value;
    splitViewModeBeforeSearch.value = workspacesStore.currentSplitViewMode;

    if (isSplitView.value) {
      workspacesStore.toggleSplitView();
    }
  }
  else {
    if (wasSplitViewBeforeSearch.value && !isSplitView.value) {
      workspacesStore.toggleSplitView(splitViewModeBeforeSearch.value);
    }

    if (isSearchSelectionActive.value) {
      isSearchSelectionActive.value = false;
      selectedEntries.value = [];
    }
  }
});

watch(
  () => [
    workspacesStore.pendingLaunchReveal,
    workspacesStore.currentTab?.id,
  ] as const,
  async () => {
    await nextTick();
    applyPendingLaunchReveal();
  },
  { deep: true },
);

function handleToggleSplitView() {
  if (globalSearchStore.isOpen) return;
  workspacesStore.toggleSplitView();
}

const isLinkedMode = computed(() => workspacesStore.currentSplitViewMode === 'linked' && isSplitView.value);

function handleToggleLinkedPanesCommand() {
  if (globalSearchStore.isOpen) return;

  if (isSplitView.value) {
    handleToggleLinkedPanes();
    return;
  }

  workspacesStore.toggleSplitView('linked');
}

async function updateActiveFolderOptions(
  getPatch: (current: NavigatorFolderSettings) => NavigatorFolderSettingsPatch,
) {
  const folder = getActiveCurrentPath() ?? '';
  const current = resolveNavigatorFolderSettings(userSettingsStore.userSettings.navigator, folder);
  await persistNavigatorOptions({ folder }, getPatch(current));
}

function handleToggleLinkedPanes() {
  void workspacesStore.setCurrentSplitViewMode(isLinkedMode.value ? 'split' : 'linked');
}

const linkedPaneSyncQueue = createLinkedPaneSyncQueueState();

function syncLinkedPane(entries: DirEntry[], tabId: string) {
  const tabGroup = workspacesStore.currentTabGroup;
  const targetPath = getLinkedPaneNavigationTarget(
    entries,
    tabId,
    tabGroup?.[0]?.id ?? null,
    tabGroup?.length ?? 0,
  );

  if (!targetPath) {
    return;
  }

  queueLinkedPaneNavigation(
    linkedPaneSyncQueue,
    targetPath,
    () => drainLinkedPaneSyncQueue(
      linkedPaneSyncQueue,
      () => workspacesStore.currentTabGroup?.length ?? 0,
      () => {
        const latestTabGroup = workspacesStore.currentTabGroup;

        if (!latestTabGroup || latestTabGroup.length < 2) {
          return undefined;
        }

        return paneRefsMap.value.get(latestTabGroup[1].id)?.navigateToPath;
      },
    ),
  );
}

async function handleNavigationPanelNavigate(path: string) {
  const tabId = navigationPanelTab.value?.id;
  const pane = (tabId ? paneRefsMap.value.get(tabId) : undefined) ?? singlePaneRef.value;

  try {
    await pane?.navigateToPath?.(path);
  }
  catch (caughtError: unknown) {
    console.error('Failed to open directory from navigation panel:', caughtError);
  }
}

function activateTabPane(tabId: string) {
  const tabIndex = workspacesStore.currentTabGroup?.findIndex(tab => tab.id === tabId) ?? -1;

  activeTabId.value = tabId;

  if (tabIndex >= 0) {
    workspacesStore.setCurrentTabIndex(tabIndex);
  }
}

function handleSelectionChange(entries: DirEntry[], tabId?: string) {
  if (isLinkedMode.value && tabId) {
    syncLinkedPane(entries, tabId);
  }

  if (entries.length > 0) {
    isSearchSelectionActive.value = false;
    globalSearchViewRef.value?.clearSelections?.();
    selectedEntries.value = entries;

    if (tabId) {
      activateTabPane(tabId);

      paneRefsMap.value.forEach((pane, paneTabId) => {
        if (paneTabId !== tabId) {
          pane.clearSelection();
        }
      });
    }
  }
  else if (!isSearchSelectionActive.value && entries.length === 0) {
    if (!tabId || tabId === activeTabId.value || activeTabId.value === null) {
      selectedEntries.value = [];
    }
  }
}

function handleSearchSelectionChange(entries: DirEntry[]) {
  if (entries.length > 0) {
    isSearchSelectionActive.value = true;
    selectedEntries.value = entries;

    paneRefsMap.value.forEach(pane => pane.clearSelection());

    if (singlePaneRef.value) {
      singlePaneRef.value.clearSelection();
    }
  }
  else {
    isSearchSelectionActive.value = false;
    selectedEntries.value = [];
  }
}

function handleCurrentDirChange(entry: DirEntry | null) {
  currentDirEntry.value = entry;
}

function handlePaneFocus(tabId: string) {
  activateTabPane(tabId);
  syncActivePaneSelectionToGlobal();
}

function handlePaneEmptyAreaPointerDown(tabId: string, event: PointerEvent) {
  if (event.button !== 0 || !isFileBrowserEmptyAreaClickTarget(event.target)) {
    return;
  }

  handlePaneFocus(tabId);
}

function setPaneRef(element: FileBrowserInstance | null, tabId: string) {
  if (element) {
    paneRefsMap.value.set(tabId, element);
    applyPendingLaunchReveal();
  }
  else {
    paneRefsMap.value.delete(tabId);
  }
}

async function refreshFileBrowsersAtPaths(directoryPaths: string[]) {
  if (directoryPaths.length === 0) {
    return;
  }

  const seenPanes = new Set<FileBrowserInstance>();
  const refreshTasks: Promise<unknown>[] = [];

  function scheduleRefresh(pane: FileBrowserInstance | null | undefined) {
    if (!pane?.refresh || !pane.currentPath) {
      return;
    }

    const matchesPath = directoryPaths.some(directoryPath =>
      arePathsEquivalent(pane.currentPath!, directoryPath),
    );

    if (!matchesPath || seenPanes.has(pane)) {
      return;
    }

    seenPanes.add(pane);
    refreshTasks.push(
      Promise.resolve(pane.refresh()).catch((error: unknown) => {
        console.error('File browser refresh failed:', error);
      }),
    );
  }

  for (const pane of paneRefsMap.value.values()) {
    scheduleRefresh(pane);
  }

  scheduleRefresh(singlePaneRef.value);

  await Promise.all(refreshTasks);
}

function getFocusedSplitPaneRef(): FileBrowserInstance | undefined {
  const activeElement = document.activeElement;

  if (!(activeElement instanceof HTMLElement)) {
    return undefined;
  }

  for (const pane of paneRefsMap.value.values()) {
    if (pane.rootElement?.contains(activeElement)) {
      return pane;
    }
  }

  return undefined;
}

function getNavigatorPaneRef(): FileBrowserInstance | undefined {
  if (!isSplitView.value) {
    const currentTabId = workspacesStore.currentTabGroup?.[0]?.id;

    if (currentTabId && paneRefsMap.value.has(currentTabId)) {
      return paneRefsMap.value.get(currentTabId);
    }

    return singlePaneRef.value || undefined;
  }

  const focusedPane = getFocusedSplitPaneRef();

  if (focusedPane) {
    return focusedPane;
  }

  if (activeTabId.value && paneRefsMap.value.has(activeTabId.value)) {
    return paneRefsMap.value.get(activeTabId.value);
  }

  const firstCurrentTabId = workspacesStore.currentTabGroup?.[0]?.id;

  if (firstCurrentTabId && paneRefsMap.value.has(firstCurrentTabId)) {
    return paneRefsMap.value.get(firstCurrentTabId);
  }

  return undefined;
}

function applyPendingLaunchReveal() {
  const pendingLaunchReveal = workspacesStore.pendingLaunchReveal;

  if (!pendingLaunchReveal) {
    return;
  }

  const pane = getNavigatorPaneRef();

  if (!pane?.requestFocusEntryAfterRefresh) {
    return;
  }

  pane.requestFocusEntryAfterRefresh(
    pendingLaunchReveal.parentPath,
    pendingLaunchReveal.entryPath,
  );
  workspacesStore.clearPendingLaunchReveal();
}

function getActivePaneRef(): FileBrowserInstance | undefined {
  if (isSearchSelectionActive.value && globalSearchStore.isOpen) {
    const searchFileBrowser = globalSearchViewRef.value?.getActiveFileBrowser?.();

    if (searchFileBrowser) {
      return searchFileBrowser;
    }
  }

  return getNavigatorPaneRef();
}

function readPaneSelectedEntries(pane: FileBrowserInstance): DirEntry[] {
  const paneSelection = pane.selectedEntries as Ref<DirEntry[]> | DirEntry[] | undefined;

  if (!paneSelection) {
    return [];
  }

  if (Array.isArray(paneSelection)) {
    return [...paneSelection];
  }

  return [...paneSelection.value];
}

function syncActivePaneSelectionToGlobal() {
  const pane = getActivePaneRef();

  if (!pane) {
    return;
  }

  selectedEntries.value = readPaneSelectedEntries(pane);
}

function getActivePaneSelectedEntries(): DirEntry[] {
  const pane = getActivePaneRef();

  if (pane) {
    return readPaneSelectedEntries(pane);
  }

  return selectedEntries.value;
}

function getNavigatorActionContext(currentDirectoryPath?: string) {
  return getVirtualLocationActionContext(
    getActivePaneSelectedEntries(),
    currentDirectoryPath ?? getActiveCurrentPath(),
  );
}

function getTabGroupFallbackPath(): string | undefined {
  return activeSplitTab.value?.path || workspacesStore.currentTabGroup?.[0]?.path;
}

function getActiveCurrentPath(): string | undefined {
  const pane = getActivePaneRef();

  if (pane?.currentPath) {
    return pane.currentPath;
  }

  return getTabGroupFallbackPath();
}

function getPasteTargetPath(): string | undefined {
  const currentPath = getActiveCurrentPath();
  const actionContext = getNavigatorActionContext(currentPath);

  if (actionContext.isBrowsingVirtualLocations && !isRecycleBinVirtualPath(currentPath ?? '')) {
    return actionContext.actionDirectoryPath ?? undefined;
  }

  return currentPath;
}

async function handleGlobalSearchOpenEntry(entry: DirEntry) {
  const pane = getNavigatorPaneRef();
  if (!pane) return;

  if (entry.is_dir && pane.navigateToPath) {
    await pane.navigateToPath(entry.path);
  }
  else if (entry.is_file && pane.openFile) {
    await pane.openFile(entry.path);
  }
}

function handleFilterShortcut() {
  const pane = getActivePaneRef();

  if (pane) {
    pane.focusFilter?.();
  }
}

function openAddressBarEditor(mode: AddressBarEditorMode): boolean {
  const pane = getNavigatorPaneRef();

  if (!pane?.openAddressBarEditor) {
    return false;
  }

  pane.openAddressBarEditor(mode);
  return true;
}

async function handleReloadShortcut() {
  const pane = getActivePaneRef();

  if (pane?.refresh) {
    await pane.refresh();
  }
}

function handleCopyShortcut(): boolean {
  const selectedText = getSelectedTextForCopy();

  if (selectedText !== null) {
    void copyTextWithToast(selectedText, t('notifications.copied'), truncateTextCopyPreview(selectedText));
    return true;
  }

  if (hasBlockingRekaDismissableLayersForNavigatorShortcuts({ allowFileSelectionMenus: true })) return false;

  const pane = getActivePaneRef();
  if (!pane) return true;

  const activePaneSelection = getActivePaneSelectedEntries();

  if (activePaneSelection.length > 0) {
    pane.copyItems(activePaneSelection);
  }

  return true;
}

async function handleCopyCurrentDirectoryPathShortcut() {
  const currentPath = getActiveCurrentPath();
  const actionContext = getNavigatorActionContext(currentPath);

  if (actionContext.isBrowsingVirtualLocations) {
    if (actionContext.actionTargetEntries.length === 0) {
      return false;
    }

    return copyTextWithToast(actionContext.actionTargetPathsText, t('lanShare.addressCopied'));
  }

  if (!currentPath) {
    return false;
  }

  return copyTextWithToast(currentPath, t('lanShare.addressCopied'));
}

function handleCutShortcut() {
  if (getSelectedTextForCopy() !== null) {
    return false;
  }

  const pane = getActivePaneRef();
  if (!pane) return;

  const activePaneSelection = getActivePaneSelectedEntries();

  if (activePaneSelection.length > 0) {
    pane.cutItems(activePaneSelection);
  }

  return true;
}

async function handlePasteShortcut() {
  const pane = getActivePaneRef();
  const pasteTargetPath = getPasteTargetPath();

  if (!pane || !pasteTargetPath || pane.error) {
    return;
  }

  await pane.pasteItems(pasteTargetPath);
}

async function handlePasteToPane(paneIndex: number) {
  const tabGroup = workspacesStore.currentTabGroup;
  if (!tabGroup) return;

  const tab = tabGroup[paneIndex];
  if (!tab) return;

  const pane = paneRefsMap.value.get(tab.id);

  if (!pane || pane.error) {
    return;
  }

  await pane.pasteItems(tab.path);
}

function handleSelectAllShortcut() {
  const pane = getActivePaneRef();

  if (pane) {
    pane.selectAll();
  }
}

async function handleDeleteShortcut() {
  const pane = getActivePaneRef();
  if (!pane) return;

  const activePaneSelection = getActivePaneSelectedEntries();

  if (activePaneSelection.length > 0) {
    await pane.deleteItems(activePaneSelection, true);
  }
}

async function handleDeletePermanentlyShortcut() {
  const pane = getActivePaneRef();
  if (!pane) return;

  const activePaneSelection = getActivePaneSelectedEntries();

  if (activePaneSelection.length > 0) {
    await pane.deleteItems(activePaneSelection, false);
  }
}

function clearAllSelections() {
  selectedEntries.value = [];
  paneRefsMap.value.forEach((pane) => {
    pane.clearSelection();
  });

  if (singlePaneRef.value) {
    singlePaneRef.value.clearSelection();
  }
}

function handleEscapeKey(): boolean {
  const hasRekaDismissableLayers = document.querySelectorAll('[data-dismissable-layer]').length > 0;

  if (hasRekaDismissableLayers) {
    return false;
  }

  if (dismissalLayerStore.hasLayers) {
    return dismissalLayerStore.dismissTopLayer();
  }

  if (clipboardStore.hasItems) {
    clipboardStore.discardClipboard();
    return true;
  }

  if (selectedEntries.value.length > 0) {
    clearAllSelections();
    return true;
  }

  if (globalSearchStore.isOpen) {
    globalSearchStore.close();
    return true;
  }

  return false;
}

function hasSelectedItems(): boolean {
  return getActivePaneSelectedEntries().length > 0;
}

async function handleQuickViewShortcut(event?: KeyboardEvent | MouseEvent) {
  if (isNavigationPanelFocused()) {
    return false;
  }

  if (
    event instanceof KeyboardEvent
    && event.key === ' '
    && isFileBrowserFilterTypingInProgress()
  ) {
    return false;
  }

  const pane = getActivePaneRef();
  const activePaneSelection = getActivePaneSelectedEntries();

  if (pane && activePaneSelection.length > 0) {
    const lastSelected = activePaneSelection[activePaneSelection.length - 1];

    if (lastSelected.is_file) {
      await pane.quickView(lastSelected);
    }
  }
}

async function handlePrintShortcut() {
  const pane = getActivePaneRef();
  const activePaneSelection = getActivePaneSelectedEntries();

  if (pane && activePaneSelection.length > 0) {
    const lastSelected = activePaneSelection[activePaneSelection.length - 1];

    if (lastSelected.is_file) {
      await pane.printEntry?.(lastSelected);
    }
  }
}

async function handlePropertiesShortcut() {
  const pane = getActivePaneRef();
  const activePaneSelection = getActivePaneSelectedEntries();

  if (pane && activePaneSelection.length > 0) {
    await pane.openProperties?.(activePaneSelection);
  }
}

async function openTerminalWithOptions(asAdmin: boolean) {
  blurFocusedDirEntry();
  const actionContext = getNavigatorActionContext();

  if (!actionContext.actionDirectoryPath) {
    return;
  }

  await terminalsStore.openConfiguredTerminal(actionContext.actionDirectoryPath, asAdmin);
}

async function handleOpenNewTabShortcut() {
  await workspacesStore.openNewTabGroup();
}

async function handleDuplicateCurrentTabShortcut() {
  const currentPath = getActiveCurrentPath();
  const target = resolveDuplicateCurrentTabShortcutTarget(
    currentPath,
    getNavigatorActionContext(currentPath),
  );

  if (!target) {
    return;
  }

  switch (target.kind) {
    case 'open-selection':
      getActivePaneRef()?.performSelectionAction?.('open-in-new-tab');
      return;
    case 'clone-path':
      await workspacesStore.openNewTabGroup(target.path);
      return;

    default: {
      const exhaustiveCheck: never = target;
      return exhaustiveCheck;
    }
  }
}

async function handleCloseCurrentTabShortcut() {
  const tabGroup = workspacesStore.currentTabGroup;

  if (tabGroup) {
    await workspacesStore.closeTabGroup(tabGroup);
  }
}

async function handleRestoreLastClosedTabShortcut() {
  return workspacesStore.restoreLastClosedTabGroup();
}

async function handleSwitchToNextTabShortcut() {
  return workspacesStore.switchToAdjacentTabGroup('next');
}

async function handleSwitchToPreviousTabShortcut() {
  return workspacesStore.switchToAdjacentTabGroup('previous');
}

async function handleOpenTerminalShortcut() {
  await openTerminalWithOptions(false);
}

async function handleOpenTerminalAdminShortcut() {
  await openTerminalWithOptions(true);
}

function isNavigationPanelFocused(): boolean {
  return navigationPanelFrameRef.value?.containsFocus() ?? false;
}

function blurNavigationPanel() {
  if (isNavigationPanelFocused() && document.activeElement instanceof HTMLElement) {
    document.activeElement.blur();
  }
}

function getFocusedItemRect(): DOMRect | null {
  if (isNavigationPanelFocused()) {
    return document.activeElement?.getBoundingClientRect() ?? null;
  }

  return getNavigatorPaneRef()?.getFocusedEntryRect?.() ?? null;
}

function switchToPane(paneIndex: number): boolean {
  const targetTab = workspacesStore.currentTabGroup?.[paneIndex];
  const targetPane = targetTab ? paneRefsMap.value.get(targetTab.id) : singlePaneRef.value;

  if (!targetPane) return false;

  const sourceRect = getFocusedItemRect();
  blurNavigationPanel();

  if (targetTab && isSplitView.value) {
    activateTabPane(targetTab.id);

    paneRefsMap.value.forEach((pane, tabId) => {
      if (tabId !== targetTab.id) {
        pane.clearSelection();
      }
    });
  }

  targetPane.selectEntryNearestTo?.(sourceRect);
  return true;
}

function switchToNavigationPanel(): boolean {
  clearAllSelections();
  navigationPanelFrameRef.value?.focus();
  return true;
}

function switchToAdjacentPane(direction: 'left' | 'right'): boolean {
  const activePane = getNavigatorPaneRef();
  const activePaneIndex = workspacesStore.currentTabGroup?.findIndex(
    tab => paneRefsMap.value.get(tab.id) === activePane,
  ) ?? 0;
  const target = getNavigatorPaneSwitchTarget({
    direction,
    paneCount: workspacesStore.currentTabGroup?.length ?? 1,
    activePaneIndex: Math.max(activePaneIndex, 0),
    isNavigationPanelOpen: navigationPanelLayout.navigationPanelSlideVisible.value,
    isNavigationPanelFocused: isNavigationPanelFocused(),
  });

  if (!target) return false;

  return target.kind === 'navigation-panel'
    ? switchToNavigationPanel()
    : switchToPane(target.paneIndex);
}

function callActivePaneMethod(method: keyof Pick<
  FileBrowserInstance,
  'navigateUp' | 'navigateDown' | 'navigateLeft' | 'navigateRight' | 'openSelected' | 'goBack' | 'goForward' | 'navigateToParent' | 'openCopiedPath'
>): boolean {
  if (hasBlockingDismissalLayersForNavigatorShortcuts()) return false;

  if (hasBlockingRekaDismissableLayersForNavigatorShortcuts()) return false;

  const pane = getActivePaneRef();

  if (pane?.[method]) {
    pane[method]!();
    return true;
  }

  return false;
}

function callActivePaneNavigate(
  method: 'navigateUp' | 'navigateDown' | 'navigateLeft' | 'navigateRight',
  event?: KeyboardEvent | MouseEvent,
): boolean {
  if (isNavigationPanelFocused()) return false;

  if (hasBlockingDismissalLayersForNavigatorShortcuts()) return false;

  if (hasBlockingRekaDismissableLayersForNavigatorShortcuts()) return false;

  const pane = getActivePaneRef();

  if (pane?.[method]) {
    pane[method]!(isExtendSelectionShortcutEvent(event));
    return true;
  }

  return false;
}

function handleOpenSelectedShortcut(): boolean {
  if (isNavigationPanelFocused()) return false;

  return callActivePaneMethod('openSelected');
}

function handleNavigateHistoryBackShortcut(): boolean {
  return callActivePaneMethod('goBack');
}

function handleNavigateHistoryForwardShortcut(): boolean {
  return callActivePaneMethod('goForward');
}

function handleGoUpDirectoryShortcut(): boolean {
  return callActivePaneMethod('navigateToParent');
}

function handleCreateNewItemShortcut(type: 'file' | 'directory'): boolean {
  if (globalSearchStore.isOpen) return false;

  if (hasBlockingDismissalLayersForNavigatorShortcuts()) return false;

  if (hasBlockingRekaDismissableLayersForNavigatorShortcuts()) return false;

  const pane = getNavigatorPaneRef();

  if (pane?.error) {
    return false;
  }

  if (pane?.openNewItemDialog) {
    pane.openNewItemDialog(type);
    return true;
  }

  return false;
}

function blockUnderUnrelatedLayers(handler: ShortcutHandler): ShortcutHandler {
  return blockShortcutUnderOpenLayers(handler, { allowFileSelectionMenus: true });
}

function registerShortcutHandlers() {
  shortcutsStore.registerHandler('toggleAddressBar', () => openAddressBarEditor('path'));
  shortcutsStore.registerHandler('openEntry', () => openAddressBarEditor('entry'));
  shortcutsStore.registerHandler('toggleFilter', handleFilterShortcut);
  shortcutsStore.registerHandler('reloadCurrentDirectory', handleReloadShortcut);
  shortcutsStore.registerHandler('createNewFile', () => handleCreateNewItemShortcut('file'));
  shortcutsStore.registerHandler('createNewDirectory', () => handleCreateNewItemShortcut('directory'));
  shortcutsStore.registerHandler('copyCurrentDirectoryPath', handleCopyCurrentDirectoryPathShortcut);
  shortcutsStore.registerHandler('openCopiedPath', () => callActivePaneMethod('openCopiedPath'));
  shortcutsStore.registerHandler('copy', handleCopyShortcut);
  shortcutsStore.registerHandler('cut', blockUnderUnrelatedLayers(handleCutShortcut));
  shortcutsStore.registerHandler('paste', blockUnderUnrelatedLayers(handlePasteShortcut));
  shortcutsStore.registerHandler('selectAll', blockShortcutUnderOpenLayers(handleSelectAllShortcut));
  shortcutsStore.registerHandler('delete', blockUnderUnrelatedLayers(handleDeleteShortcut));
  shortcutsStore.registerHandler('deletePermanently', blockUnderUnrelatedLayers(handleDeletePermanentlyShortcut));
  shortcutsStore.registerHandler('undo', blockShortcutUnderOpenLayers(undoLastOperation));
  shortcutsStore.registerHandler('rename', blockUnderUnrelatedLayers(() => {
    const pane = getActivePaneRef();
    const activePaneSelection = getActivePaneSelectedEntries();

    if (pane && activePaneSelection.length > 0) {
      pane.startRename(activePaneSelection[0]);
    }
  }), { checkItemSelected: hasSelectedItems });
  shortcutsStore.registerHandler('escape', handleEscapeKey);
  shortcutsStore.registerHandler('quickView', blockUnderUnrelatedLayers(handleQuickViewShortcut), { checkItemSelected: hasSelectedItems });
  shortcutsStore.registerHandler('print', blockUnderUnrelatedLayers(handlePrintShortcut), { checkItemSelected: hasSelectedItems });
  shortcutsStore.registerHandler('properties', blockUnderUnrelatedLayers(handlePropertiesShortcut), { checkItemSelected: hasSelectedItems });
  shortcutsStore.registerHandler('openNewTab', handleOpenNewTabShortcut);
  shortcutsStore.registerHandler('duplicateCurrentTab', handleDuplicateCurrentTabShortcut);
  shortcutsStore.registerHandler('closeCurrentTab', handleCloseCurrentTabShortcut);
  shortcutsStore.registerHandler('restoreLastClosedTab', handleRestoreLastClosedTabShortcut);
  shortcutsStore.registerHandler('switchToNextTab', handleSwitchToNextTabShortcut);
  shortcutsStore.registerHandler('switchToPreviousTab', handleSwitchToPreviousTabShortcut);
  shortcutsStore.registerHandler('openTerminal', handleOpenTerminalShortcut);
  shortcutsStore.registerHandler('openTerminalAdmin', handleOpenTerminalAdminShortcut);
  shortcutsStore.registerHandler('navigateUp', event => callActivePaneNavigate('navigateUp', event));
  shortcutsStore.registerHandler('navigateDown', event => callActivePaneNavigate('navigateDown', event));
  shortcutsStore.registerHandler('navigateLeft', event => callActivePaneNavigate('navigateLeft', event));
  shortcutsStore.registerHandler('navigateRight', event => callActivePaneNavigate('navigateRight', event));
  shortcutsStore.registerHandler('openSelected', handleOpenSelectedShortcut, { checkItemSelected: hasSelectedItems });
  shortcutsStore.registerHandler('navigateHistoryBack', handleNavigateHistoryBackShortcut);
  shortcutsStore.registerHandler('navigateHistoryForward', handleNavigateHistoryForwardShortcut);
  shortcutsStore.registerHandler('goUpDirectory', handleGoUpDirectoryShortcut);
  shortcutsStore.registerHandler('switchToLeftPane', () => switchToAdjacentPane('left'));
  shortcutsStore.registerHandler('switchToRightPane', () => switchToAdjacentPane('right'));
  shortcutsStore.registerHandler('toggleSplitView', () => {
    if (globalSearchStore.isOpen) return false;
    handleToggleSplitView();
  });
  shortcutsStore.registerHandler('toggleNavigationPanel', navigationPanelLayout.toggleNavigationPanel);
  shortcutsStore.registerHandler('toggleInfoPanel', handleToggleInfoPanel);
}

watch(getActiveCurrentPath, path => emitPathChange(path ?? null));
watch(selectedEntries, entries => emitSelectionChange(entries), { deep: true });

onMounted(async () => {
  registerNavigationProvider({
    getCurrentPath: () => getActiveCurrentPath() ?? null,
    getSelectedEntries: getActivePaneSelectedEntries,
  });

  registerNavigateToPath(async (path) => {
    await getNavigatorPaneRef()?.navigateToPath(path);
  });

  registerOpenNavigatorFile(async (path) => {
    await getNavigatorPaneRef()?.openFile(path);
  });

  registerNavigatorCommands({
    'sigma.navigator.toggleLayout': () => updateActiveFolderOptions(
      ({ layout }) => ({ layout: layout === 'grid' ? 'list' : 'grid' }),
    ),
    'sigma.navigator.toggleHiddenItems': () => updateActiveFolderOptions(
      ({ showHiddenFiles }) => ({ showHiddenFiles: !showHiddenFiles }),
    ),
    'sigma.navigator.toggleSplitView': handleToggleSplitView,
    'sigma.navigator.toggleLinkedPanes': handleToggleLinkedPanesCommand,
    'sigma.navigator.toggleNavigationPanel': navigationPanelLayout.toggleNavigationPanel,
    'sigma.navigator.toggleInfoPanel': handleToggleInfoPanel,
    'sigma.navigator.toggleDynamicInfoPanelSize': () => setInfoPanelDynamicSize(!isInfoPanelDynamicSize.value),
  });

  registerShortcutHandlers();
  dirSizesStore.recoverActiveCalculations();

  if (!consumeNavigatorLayoutResetPending()) {
    return;
  }

  await nextTick();
  requestAnimationFrame(() => {
    requestLayoutReset();
  });
});

onUnmounted(() => {
  unregisterNavigationProvider();
  unregisterNavigateToPath();
  unregisterOpenNavigatorFile();
  unregisterNavigatorCommands();
  navigatorSelectionStore.setSelectedDirEntries([]);
  clearPanelRefs();
  navigationPanelLayout.disposeNavigationPanelLayout();
});
</script>

<template>
  <NavigationPanelToggle />
  <NavigatorToolbarActions
    :is-split-view="isSplitView"
    :split-view-mode="workspacesStore.currentSplitViewMode"
    :show-info-panel="showInfoPanel"
    :is-global-search-open="globalSearchStore.isOpen"
    @toggle-split-view="handleToggleSplitView"
    @toggle-info-panel="handleToggleInfoPanel"
  />
  <div class="navigator-page">
    <TabBar v-if="!isSmallScreen" />
    <div class="navigator-page__main">
      <div
        v-if="isSmallScreen"
        class="navigator-page__compact-header"
      >
        <TabBar
          teleport-target=""
          :compact="true"
        />
        <InfoPanel
          v-if="showInfoPanel"
          :selected-entry="infoPanelEntry"
          :is-current-dir="selectedEntries.length === 0 && !!currentDirEntry"
        />
      </div>
      <div
        v-if="!isSmallScreen"
        class="navigator-page__workspace"
      >
        <NavigationPanelFrame
          ref="navigationPanelFrameRef"
          :active-path="navigationPanelPath"
          @navigate="handleNavigationPanelNavigate"
        />
        <ResizablePanelGroup
          :key="`info-panel-width-${infoPanelLayoutSizingKey}`"
          direction="horizontal"
          class="navigator-page__main-resizable"
          :class="{
            'navigator-page__main-resizable--info-panel-closed': isInfoPanelHandleCollapsed,
          }"
        >
          <ResizablePanel
            :order="1"
            :min-size="infoPanelLayout.MAIN_MIN_WIDTH_PERCENT"
          >
            <div class="navigator-page__panes-wrapper">
              <div class="navigator-page__panes-container">
                <GlobalSearchView
                  ref="globalSearchViewRef"
                  v-show="globalSearchStore.isOpen"
                  class="navigator-page__search-panel"
                  @close="globalSearchStore.close()"
                  @open-entry="handleGlobalSearchOpenEntry"
                  @update:selected-entries="handleSearchSelectionChange"
                />
                <ResizablePanelGroup
                  direction="horizontal"
                  class="navigator-page__panes"
                >
                  <template v-if="workspacesStore.currentTabGroup && isSplitView">
                    <template
                      v-for="(tab, index) in workspacesStore.currentTabGroup"
                      :key="tab.id"
                    >
                      <ResizablePanel
                        :order="index"
                        :default-size="50"
                        :min-size="15"
                        @pointerdown="handlePaneEmptyAreaPointerDown(tab.id, $event)"
                        @mousedown="handlePaneFocus(tab.id)"
                      >
                        <FileBrowser
                          :ref="(el) => setPaneRef(el as FileBrowserInstance, tab.id)"
                          :tab="tab"
                          :pane-index="index"
                          :layout="getLayoutForPath(tab.path)"
                          :track-relative-time="trackNavigatorRelativeTime"
                          :is-active-pane="activeTabId ? activeTabId === tab.id : index === 0"
                          :is-split-view="true"
                          class="navigator-page__pane"
                          @update:selected-entries="(entries) => handleSelectionChange(entries, tab.id)"
                          @update:current-dir-entry="handleCurrentDirChange"
                        />
                      </ResizablePanel>
                      <ResizableHandle
                        v-if="index === 0"
                        with-handle
                      />
                      <SplitLinkButton
                        v-if="index === 0"
                        class="navigator-page__split-link"
                        :is-linked="isLinkedMode"
                        @toggle="handleToggleLinkedPanes"
                      />
                    </template>
                  </template>
                  <template v-else-if="workspacesStore.currentTabGroup">
                    <ResizablePanel :default-size="100">
                      <FileBrowser
                        :key="workspacesStore.currentTabGroup[0].id"
                        :ref="(el) => setPaneRef(el as FileBrowserInstance, workspacesStore.currentTabGroup![0].id)"
                        :tab="workspacesStore.currentTabGroup[0]"
                        :pane-index="0"
                        :layout="getLayoutForPath(workspacesStore.currentTabGroup[0].path)"
                        :track-relative-time="trackNavigatorRelativeTime"
                        :is-active-pane="true"
                        class="navigator-page__pane"
                        @update:selected-entries="(entries) => handleSelectionChange(entries, workspacesStore.currentTabGroup![0].id)"
                        @update:current-dir-entry="handleCurrentDirChange"
                      />
                    </ResizablePanel>
                  </template>
                  <ResizablePanel
                    v-else
                    :default-size="100"
                  >
                    <FileBrowser
                      ref="singlePaneRef"
                      :layout="getLayoutForPath(currentActivePath)"
                      :track-relative-time="trackNavigatorRelativeTime"
                      :is-active-pane="true"
                      class="navigator-page__pane"
                      @update:selected-entries="(entries) => handleSelectionChange(entries)"
                      @update:current-dir-entry="handleCurrentDirChange"
                    />
                  </ResizablePanel>
                </ResizablePanelGroup>
                <ExternalClipboardWidget v-if="!globalSearchStore.isOpen" />
              </div>
              <ClipboardToolbar
                :current-path="singlePanePastePath"
                :is-split-view="isSplitView"
                :pane1-path="workspacesStore.currentTabGroup?.[0]?.path"
                :pane2-path="workspacesStore.currentTabGroup?.[1]?.path"
                @paste="handlePasteShortcut"
                @paste-to-pane="handlePasteToPane"
              />
              <FileBrowserDragOverlay
                :is-active="activeFileBrowserDragState.isActive"
                :item-count="activeFileBrowserDragState.items.length"
                :operation-type="activeFileBrowserDragState.operationType"
                :is-operation-locked="activeFileBrowserDragState.isOperationLocked"
                :cursor-x="activeFileBrowserDragState.cursorX"
                :cursor-y="activeFileBrowserDragState.cursorY"
              />
              <FileBrowserConflictDialog
                v-model:open="internalDropConflictDialogState.isOpen"
                :conflicts="internalDropConflictDialogState.conflicts"
                :operation-type="internalDropConflictDialogState.operationType"
                :is-checking-conflicts="internalDropConflictDialogState.isCheckingConflicts"
                @resolve="handleInternalDropConflictResolution"
                @cancel="handleInternalDropConflictCancel"
              />
              <FileBrowserTopLevelConflictDialog
                v-model:open="internalDropTopLevelNameConflictDialogState.isOpen"
                :conflicts="internalDropTopLevelNameConflictDialogState.conflicts"
                @rename="handleInternalDropTopLevelNameConflictRename"
                @merge="handleInternalDropTopLevelNameConflictMerge"
                @cancel="handleInternalDropTopLevelNameConflictCancel"
              />
            </div>
          </ResizablePanel>
          <ResizableHandle
            class="navigator-page__info-panel-handle"
            :class="{ 'navigator-page__info-panel-handle--collapsed': isInfoPanelHandleCollapsed }"
            with-handle
            @dragging="handleInfoPanelWidthHandleDragging"
          />
          <ResizablePanel
            :ref="setInfoPanelWidthPanelRef"
            class="navigator-page__info-panel"
            :order="2"
            :default-size="infoPanelDefaultSize"
            collapsible
            :collapsed-size="0"
            size-unit="px"
            :min-size="0"
            :max-size="infoPanelLayout.MAX_WIDTH_PX"
          >
            <div
              class="navigator-page__info-panel-slide"
              :class="{ 'navigator-page__info-panel-slide--visible': infoPanelSlideVisible }"
              :style="{
                '--info-panel-content-min-width': `${infoPanelLayout.MIN_WIDTH_PX}px`,
              }"
            >
              <InfoPanel
                :selected-entry="infoPanelEntry"
                :is-current-dir="selectedEntries.length === 0 && !!currentDirEntry"
              />
            </div>
          </ResizablePanel>
        </ResizablePanelGroup>
      </div>
      <div
        v-else
        class="navigator-page__panes-wrapper"
      >
        <NavigationPanelFrame
          ref="navigationPanelFrameRef"
          compact
          :active-path="navigationPanelPath"
          @navigate="handleNavigationPanelNavigate"
        />
        <div class="navigator-page__panes-container">
          <GlobalSearchView
            ref="globalSearchViewRef"
            v-show="globalSearchStore.isOpen"
            class="navigator-page__search-panel"
            @close="globalSearchStore.close()"
            @open-entry="handleGlobalSearchOpenEntry"
            @update:selected-entries="handleSearchSelectionChange"
          />
          <ResizablePanelGroup
            direction="horizontal"
            class="navigator-page__panes"
          >
            <template v-if="workspacesStore.currentTabGroup && isSplitView">
              <template
                v-for="(tab, index) in workspacesStore.currentTabGroup"
                :key="tab.id"
              >
                <ResizablePanel
                  :order="index"
                  :default-size="50"
                  :min-size="15"
                  @pointerdown="handlePaneEmptyAreaPointerDown(tab.id, $event)"
                  @mousedown="handlePaneFocus(tab.id)"
                >
                  <FileBrowser
                    :ref="(el) => setPaneRef(el as FileBrowserInstance, tab.id)"
                    :tab="tab"
                    :pane-index="index"
                    :layout="getLayoutForPath(tab.path)"
                    :track-relative-time="trackNavigatorRelativeTime"
                    :is-active-pane="activeTabId ? activeTabId === tab.id : index === 0"
                    :is-split-view="true"
                    class="navigator-page__pane"
                    @update:selected-entries="(entries) => handleSelectionChange(entries, tab.id)"
                    @update:current-dir-entry="handleCurrentDirChange"
                  />
                </ResizablePanel>
                <ResizableHandle
                  v-if="index === 0"
                  with-handle
                />
                <SplitLinkButton
                  v-if="index === 0"
                  class="navigator-page__split-link"
                  :is-linked="isLinkedMode"
                  @toggle="handleToggleLinkedPanes"
                />
              </template>
            </template>
            <template v-else-if="workspacesStore.currentTabGroup">
              <ResizablePanel :default-size="100">
                <FileBrowser
                  :key="workspacesStore.currentTabGroup[0].id"
                  :ref="(el) => setPaneRef(el as FileBrowserInstance, workspacesStore.currentTabGroup![0].id)"
                  :tab="workspacesStore.currentTabGroup[0]"
                  :pane-index="0"
                  :layout="getLayoutForPath(workspacesStore.currentTabGroup[0].path)"
                  :track-relative-time="trackNavigatorRelativeTime"
                  :is-active-pane="true"
                  class="navigator-page__pane"
                  @update:selected-entries="(entries) => handleSelectionChange(entries, workspacesStore.currentTabGroup![0].id)"
                  @update:current-dir-entry="handleCurrentDirChange"
                />
              </ResizablePanel>
            </template>
            <ResizablePanel
              v-else
              :default-size="100"
            >
              <FileBrowser
                ref="singlePaneRef"
                :layout="getLayoutForPath(currentActivePath)"
                :track-relative-time="trackNavigatorRelativeTime"
                :is-active-pane="true"
                class="navigator-page__pane"
                @update:selected-entries="(entries) => handleSelectionChange(entries)"
                @update:current-dir-entry="handleCurrentDirChange"
              />
            </ResizablePanel>
          </ResizablePanelGroup>
          <ExternalClipboardWidget v-if="!globalSearchStore.isOpen" />
        </div>
        <ClipboardToolbar
          :current-path="singlePanePastePath"
          :is-split-view="isSplitView"
          :pane1-path="workspacesStore.currentTabGroup?.[0]?.path"
          :pane2-path="workspacesStore.currentTabGroup?.[1]?.path"
          @paste="handlePasteShortcut"
          @paste-to-pane="handlePasteToPane"
        />
        <FileBrowserDragOverlay
          :is-active="activeFileBrowserDragState.isActive"
          :item-count="activeFileBrowserDragState.items.length"
          :operation-type="activeFileBrowserDragState.operationType"
          :is-operation-locked="activeFileBrowserDragState.isOperationLocked"
          :cursor-x="activeFileBrowserDragState.cursorX"
          :cursor-y="activeFileBrowserDragState.cursorY"
        />
        <FileBrowserConflictDialog
          v-model:open="internalDropConflictDialogState.isOpen"
          :conflicts="internalDropConflictDialogState.conflicts"
          :operation-type="internalDropConflictDialogState.operationType"
          :is-checking-conflicts="internalDropConflictDialogState.isCheckingConflicts"
          @resolve="handleInternalDropConflictResolution"
          @cancel="handleInternalDropConflictCancel"
        />
        <FileBrowserTopLevelConflictDialog
          v-model:open="internalDropTopLevelNameConflictDialogState.isOpen"
          :conflicts="internalDropTopLevelNameConflictDialogState.conflicts"
          @rename="handleInternalDropTopLevelNameConflictRename"
          @merge="handleInternalDropTopLevelNameConflictMerge"
          @cancel="handleInternalDropTopLevelNameConflictCancel"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
.navigator-page {
  display: flex;
  overflow: hidden;
  height: calc(100vh - var(--window-toolbar-height));
  flex-direction: column;
  padding-right: 6px;
  padding-bottom: 6px;
  color: hsl(var(--foreground));
}

.navigator-page__main {
  display: flex;
  overflow: hidden;
  flex: 1;
  flex-direction: column;
  gap: 6px;
}

.navigator-page__workspace {
  --navigator-workspace-gap: 6px;

  display: flex;
  overflow: hidden;
  min-width: 0;
  min-height: 0;
  flex: 1;
  gap: var(--navigator-workspace-gap);
}

.navigator-page__main-resizable {
  overflow: hidden;
  min-width: 0;
  min-height: 0;
  flex: 1;
  gap: var(--navigator-workspace-gap);
  transition: gap var(--motion-layout) var(--motion-ease);
}

.navigator-page__main-resizable--info-panel-closed :deep(.navigator-page__info-panel),
.navigator-page__main-resizable--info-panel-closed :deep(.navigator-page__info-panel-handle) {
  margin-inline-start: calc(-1 * var(--navigator-workspace-gap));
}

.navigator-page__main-resizable :deep(.navigator-page__info-panel-handle) {
  overflow: visible;
  min-width: 0;
  max-width: 16px;
  flex-shrink: 0;
  opacity: 1;
  transition:
    max-width var(--motion-layout) var(--motion-ease),
    margin-inline var(--motion-layout) var(--motion-ease),
    opacity var(--motion-layout) var(--motion-ease);
}

.navigator-page__main-resizable :deep(.navigator-page__info-panel-handle--collapsed) {
  overflow: hidden;
  max-width: 0;
  opacity: 0;
  pointer-events: none;
}

.navigator-page__main-resizable :deep(.navigator-page__info-panel) {
  transition: margin-inline var(--motion-layout) var(--motion-ease);
}

.navigator-page__main-resizable :deep([data-panel]) {
  display: flex;
  overflow: hidden;
  min-width: 0;
  min-height: 0;
  flex-direction: column;
}

.navigator-page__info-panel-slide {
  overflow: hidden;
  width: 100%;
  min-width: 0;
  height: 100%;
  transform: translateX(100%);
  transition: transform var(--motion-layout) var(--motion-ease);
}

.navigator-page__info-panel-slide--visible {
  transform: translateX(0);
}

.navigator-page__panes {
  --navigator-panes-gap: 6px;

  overflow: hidden;
  width: 100%;
  min-width: 0;
  height: 100%;
  min-height: 0;
  flex: 1;
  gap: var(--navigator-panes-gap);
}

.navigator-page__split-link {
  margin-inline-start: calc(-1 * var(--navigator-panes-gap) - 0.5px);
}

.navigator-page__panes :deep([data-panel]) {
  display: flex;
  overflow: hidden;
  min-width: 0;
  min-height: 0;
}

.navigator-page__panes-wrapper {
  display: flex;
  overflow: hidden;
  width: 100%;
  min-width: 0;
  height: 100%;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  gap: 6px;
}

.navigator-page__panes-container {
  position: relative;
  display: flex;
  overflow: hidden;
  min-width: 0;
  flex: 1;
  container-type: inline-size;
  gap: 6px;
}

.navigator-page__search-panel {
  min-width: 280px;
  flex: 1;
  border-radius: var(--radius-sm);
}

.navigator-page__pane {
  width: 100%;
  height: 100%;
  border-radius: var(--radius-sm);
}

.navigator-page__compact-header {
  display: flex;
  overflow: hidden;
  width: 100%;
  min-width: 0;
  flex-direction: column;
  flex-shrink: 0;
}

.navigator-page__compact-header :deep(.info-panel) {
  padding: 8px;
  border-radius: 0;
}

@media (width <= 800px) {
  .navigator-page__main {
    flex-direction: column;
  }
}
</style>
