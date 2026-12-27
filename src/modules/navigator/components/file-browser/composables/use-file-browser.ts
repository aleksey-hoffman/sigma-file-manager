// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  ref, computed, nextTick, toRef, onUnmounted, watch,
} from 'vue';
import type { Ref, ComputedRef, ComponentPublicInstance } from 'vue';
import { Trash2Icon } from '@lucide/vue';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useDismissalLayerStore } from '@/stores/runtime/dismissal-layer';
import { useQuickViewStore } from '@/stores/runtime/quick-view';
import { useRecycleBinStore } from '@/stores/runtime/recycle-bin';
import { useGlobalSearchStore } from '@/stores/runtime/global-search';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { useScrollRestoration } from '@/composables/use-scroll-restoration';
import { i18n } from '@/localization';
import type { DirEntry, DirContents } from '@/types/dir-entry';
import type { ListSortColumn, NavigatorGrouping } from '@/types/user-settings';
import type { Tab } from '@/types/workspaces';
import { showOperationToast } from '@/utils/operation-toast';
import { isTrashedEntry } from '@/utils/trash-entry';
import { isRecycleBinVirtualPath } from '@/utils/virtual-path-constants';
import { useFileBrowserNavigation } from './use-file-browser-navigation';
import { useFileBrowserSelection } from './use-file-browser-selection';
import { useFileBrowserEntries } from './use-file-browser-entries';
import { useFileBrowserFilter } from './use-file-browser-filter';
import { useFileBrowserFocus } from './use-file-browser-focus';
import { useFileBrowserDialogs } from './use-file-browser-dialogs';
import { useFileBrowserActions } from './use-file-browser-actions';
import { useFileBrowserKeyboardNavigation } from './use-file-browser-keyboard-navigation';
import { useFileBrowserLifecycle } from './use-file-browser-lifecycle';
import { useFileBrowserLinkMetadata } from './use-file-browser-link-metadata';
import { useFileBrowserOutdatedFiles } from './use-file-browser-outdated-files';
import { useFileBrowserMediaDetails } from './use-file-browser-media-details';
import { useFileBrowserItemCounts } from './use-file-browser-item-counts';
import { useFileBrowserDirSizes } from './use-file-browser-dir-sizes';
import { useFileBrowserDrag } from './use-file-browser-drag';
import { useFileBrowserInternalDropHandler } from './use-file-browser-internal-drop';
import { useFileBrowserExternalDrop } from './use-file-browser-external-drop';
import { useFileBrowserVirtualLayout } from './use-file-browser-virtual-layout';
import { useFileBrowserBoxSelection } from './use-file-browser-box-selection';
import { useNavigatorImageThumbnails } from '@/modules/navigator/composables/use-navigator-image-thumbnails';
import { useShellThumbnails } from './use-shell-thumbnails';
import { useVideoThumbnails } from './use-video-thumbnails';
import type { FileBrowserEntryRank } from '../file-browser-entry-groups';
import { findNearestRectIndex } from '../utils/nearest-rect';
import { getVirtualRowEntries } from '../utils/file-browser-virtual-rows';
import {
  getNavigatorSortSettingsForLayout,
  type NavigatorSortSource,
} from '@/modules/navigator/components/file-browser/utils/file-browser-sort-columns';
import { resolveNavigatorFolderSettings } from '@/modules/navigator/utils/resolve-navigator-folder-settings';
import { rejectArchiveDestination } from '@/utils/reject-archive-destination';

function createNavigatorSortSettingsComputed(
  getSource: () => NavigatorSortSource,
  layout: () => 'list' | 'grid' | undefined,
) {
  return computed(() => getNavigatorSortSettingsForLayout(getSource(), layout()));
}

function shouldApplyNavigatorSort(layout: 'list' | 'grid' | undefined) {
  return layout === 'list' || layout === 'grid';
}

export interface UseFileBrowserOptions {
  tab: () => Tab | undefined;
  layout: () => 'list' | 'grid' | undefined;
  externalEntries?: () => DirEntry[];
  basePath?: () => string;
  onSelectedEntriesChange: (entries: DirEntry[]) => void;
  onCurrentDirEntryChange: (entry: DirEntry | null) => void;
  onOpenEntry: (entry: DirEntry) => void;
  componentRef: Ref<HTMLElement | null>;
  isDefaultPane?: boolean;
  isActivePane?: () => boolean;
  entryDescription?: (entry: DirEntry) => string | undefined;
  entryRank?: () => FileBrowserEntryRank | undefined;
  scrollStateKey?: () => string | undefined;
  entryFilter?: () => ((entry: DirEntry) => boolean) | undefined;
  interceptFileOpen?: boolean;
  selectsFirstMatch?: () => boolean;
  rejectsPath?: (path: string) => boolean;
}

interface DataSource {
  entries: ComputedRef<DirEntry[]>;
  entriesBeforeEntryFilter: ComputedRef<DirEntry[]>;
  grouping: ComputedRef<NavigatorGrouping>;
  sortColumn: ComputedRef<ListSortColumn | null>;
  showHiddenFiles: ComputedRef<boolean>;
  currentPath: ComputedRef<string>;
  isDirectoryEmpty: ComputedRef<boolean>;
  dirContents: Ref<DirContents | null>;
  isLoading: Ref<boolean>;
  isRefreshing: Ref<boolean>;
  error: Ref<string | null>;
  pathInput: Ref<string>;
  canGoBack: Ref<boolean>;
  canGoForward: Ref<boolean>;
  parentPath: ComputedRef<string | null> | Ref<string | null>;
  navigateToPath: (path: string) => Promise<void>;
  navigateToEntry: (entry: DirEntry) => Promise<void>;
  navigateToParent: () => Promise<void>;
  unlockCurrentArchive: () => Promise<void>;
  navigateToHome: () => Promise<void>;
  goBack: () => void;
  goForward: () => void;
  refresh: () => void;
  handlePathSubmit: () => Promise<void>;
  openFile: (path: string) => Promise<void>;
  openFiles: (paths: string[]) => Promise<void>;
  silentRefresh: () => void;
  filterQuery: Ref<string>;
  isFilterOpen: Ref<boolean>;
  shouldFocusFilterInput: Ref<boolean>;
  toggleFilter: () => void;
  openFilter: () => void;
  focusFilter: () => void;
  clearFilterInputFocusRequest: () => void;
  closeFilter: () => void;
}

function setupNavigationDataSource(
  options: UseFileBrowserOptions,
  onNavigationCleanup: () => void,
): DataSource {
  const userSettingsStore = useUserSettingsStore();
  const dismissalLayerStore = useDismissalLayerStore();
  const globalSearchStore = useGlobalSearchStore();
  const workspacesStore = useWorkspacesStore();

  const navigation = useFileBrowserNavigation(
    options.tab,
    dirEntry => options.onCurrentDirEntryChange(dirEntry),
    onNavigationCleanup,
    options.rejectsPath,
  );

  watch(
    () => (options.isActivePane?.() ?? true) ? navigation.currentDirEntry.value : null,
    (entry) => {
      if (entry) {
        options.onCurrentDirEntryChange(entry);
      }
    },
  );

  const filter = useFileBrowserFilter({
    dismissalLayerStore,
    globalSearchStore,
    currentPath: navigation.currentPath,
    componentRef: options.componentRef,
    isDefaultPane: options.isDefaultPane ?? true,
    isActivePane: options.isActivePane,
  });

  const appliedFolderSettings = computed(() => resolveNavigatorFolderSettings(
    userSettingsStore.userSettings.navigator,
    navigation.currentPath.value,
  ));
  const grouping = computed(() => appliedFolderSettings.value.grouping);
  const showHiddenFiles = computed(() => appliedFolderSettings.value.showHiddenFiles);
  const sortSettings = createNavigatorSortSettingsComputed(
    () => appliedFolderSettings.value,
    options.layout,
  );
  const sortColumn = computed(() => sortSettings.value.column);
  const sortDirection = computed(() => sortSettings.value.direction);
  const applySort = computed(() => shouldApplyNavigatorSort(options.layout()));
  const {
    entries: filteredEntries,
    isDirectoryEmpty: filteredIsDirectoryEmpty,
  } = useFileBrowserEntries(
    navigation.dirContents,
    filter.filterQuery,
    showHiddenFiles,
    sortColumn,
    sortDirection,
    applySort,
  );

  const tabRef = toRef(options.tab);

  useFileBrowserLifecycle({
    tabRef,
    currentPath: navigation.currentPath,
    readDir: navigation.readDir,
    init: navigation.init,
    shouldAddExternalPathToHistory: workspacesStore.consumeCurrentTabPathNavigationRequest,
  });

  return {
    entries: computed(() => {
      const entryFilter = options.entryFilter?.();
      return entryFilter ? filteredEntries.value.filter(entryFilter) : filteredEntries.value;
    }),
    entriesBeforeEntryFilter: filteredEntries,
    grouping,
    sortColumn,
    showHiddenFiles,
    currentPath: computed(() => navigation.currentPath.value),
    isDirectoryEmpty: computed(() => filteredIsDirectoryEmpty.value),
    dirContents: navigation.dirContents,
    isLoading: navigation.isLoading,
    isRefreshing: navigation.isRefreshing,
    error: navigation.error,
    pathInput: navigation.pathInput,
    canGoBack: navigation.canGoBack,
    canGoForward: navigation.canGoForward,
    parentPath: navigation.parentPath,
    navigateToPath: navigation.navigateToPath,
    navigateToEntry: navigation.navigateToEntry,
    navigateToParent: navigation.navigateToParent,
    unlockCurrentArchive: navigation.unlockCurrentArchive,
    navigateToHome: navigation.navigateToHome,
    goBack: navigation.goBack,
    goForward: navigation.goForward,
    refresh: navigation.refresh,
    handlePathSubmit: navigation.handlePathSubmit,
    openFile: navigation.openFile,
    openFiles: navigation.openFiles,
    silentRefresh: navigation.silentRefresh,
    filterQuery: filter.filterQuery,
    isFilterOpen: filter.isFilterOpen,
    shouldFocusFilterInput: filter.shouldFocusFilterInput,
    toggleFilter: filter.toggleFilter,
    openFilter: filter.openFilter,
    focusFilter: filter.focusFilter,
    clearFilterInputFocusRequest: filter.clearFilterInputFocusRequest,
    closeFilter: filter.closeFilter,
  };
}

function setupExternalDataSource(options: UseFileBrowserOptions): DataSource {
  const globalSearchStore = useGlobalSearchStore();
  const workspacesStore = useWorkspacesStore();
  const userSettingsStore = useUserSettingsStore();
  const getEntries = options.externalEntries ?? (() => []);
  const getBasePath = options.basePath ?? (() => '');

  const externalDirContents = computed(() => ({ entries: getEntries() }));

  watch(() => workspacesStore.lastDeletedPaths, () => globalSearchStore.search());

  const grouping = computed(() => resolveNavigatorFolderSettings(
    userSettingsStore.userSettings.navigator,
    getBasePath(),
  ).grouping);
  const showAllEntries = computed(() => true);
  const emptyFilterQuery = ref('');
  const sortSettings = createNavigatorSortSettingsComputed(
    () => userSettingsStore.userSettings.navigator,
    options.layout,
  );
  const sortColumn = computed(() => sortSettings.value.column);
  const sortDirection = computed(() => sortSettings.value.direction);
  const applySort = computed(() => shouldApplyNavigatorSort(options.layout()));
  const {
    entries: sortedEntries,
    isDirectoryEmpty,
  } = useFileBrowserEntries(
    externalDirContents,
    emptyFilterQuery,
    showAllEntries,
    sortColumn,
    sortDirection,
    applySort,
  );

  return {
    entries: sortedEntries,
    entriesBeforeEntryFilter: sortedEntries,
    grouping,
    sortColumn,
    showHiddenFiles: showAllEntries,
    currentPath: computed(() => getBasePath()),
    isDirectoryEmpty,
    dirContents: ref(null),
    isLoading: ref(false),
    isRefreshing: ref(false),
    error: ref(null),
    pathInput: ref(''),
    canGoBack: ref(false),
    canGoForward: ref(false),
    parentPath: ref(null),
    navigateToPath: async () => {},
    navigateToEntry: async () => {},
    navigateToParent: async () => {},
    unlockCurrentArchive: async () => {},
    navigateToHome: async () => {},
    goBack: () => {},
    goForward: () => {},
    refresh: () => {},
    handlePathSubmit: async () => {},
    openFile: async () => {},
    openFiles: async () => {},
    silentRefresh: () => {
      globalSearchStore.search();
    },
    filterQuery: ref(''),
    isFilterOpen: ref(false),
    shouldFocusFilterInput: ref(false),
    toggleFilter: () => {},
    openFilter: () => {},
    focusFilter: () => {},
    clearFilterInputFocusRequest: () => {},
    closeFilter: () => {},
  };
}

export function useFileBrowser(options: UseFileBrowserOptions) {
  const isExternalMode = !!options.externalEntries;
  const quickViewStore = useQuickViewStore();
  const internalDropHandler = useFileBrowserInternalDropHandler();
  const userSettingsStore = useUserSettingsStore();
  const enableBoxSelection = computed(
    () => userSettingsStore.userSettings.navigator.enableBoxSelection,
  );
  const increaseFileViewGaps = computed(
    () => userSettingsStore.userSettings.navigator.increaseFileViewGaps,
  );

  const dataSource = isExternalMode
    ? setupExternalDataSource(options)
    : setupNavigationDataSource(options, () => {
        selection.clearSelection();
        selection.resetMouseState();
        boxSelection.stopBoxSelection();
      });
  const userStatsStore = useUserStatsStore();
  const recycleBinStore = useRecycleBinStore();
  const grouping = dataSource.grouping;

  let openPropertiesForSelection: (entries: DirEntry[]) => void = () => {};

  async function openEntry(entry: DirEntry) {
    if (isTrashedEntry(entry)) {
      showOperationToast({
        icon: Trash2Icon,
        title: i18n.global.t('recycleBin.restoreToOpen'),
        duration: 5000,
        action: {
          text: i18n.global.t('recycleBin.restore'),
          run: () => void recycleBinStore.restore([entry]),
        },
      });
      return;
    }

    if (isExternalMode) {
      options.onOpenEntry(entry);
      return;
    }

    if (entry.is_dir) {
      await dataSource.navigateToEntry(entry);
    }
    else if (options.interceptFileOpen) {
      options.onOpenEntry(entry);
    }
    else {
      await dataSource.openFile(entry.path);
    }
  }

  async function openEntries(entries: DirEntry[]) {
    const opensFilesTogether = entries.length > 1
      && !isExternalMode
      && !options.interceptFileOpen
      && entries.every(entry => !entry.is_dir && !isTrashedEntry(entry));

    if (opensFilesTogether) {
      await dataSource.openFiles(entries.map(entry => entry.path));
    }
    else if (entries[0]) {
      await openEntry(entries[0]);
    }
  }

  const pinnedMatcher = computed(() => {
    if (isExternalMode) return undefined;
    return userStatsStore.getFolderPinMatcher(dataSource.currentPath.value, userSettingsStore.userSettings.navigator.pinFavorites);
  });
  const virtualLayout = useFileBrowserVirtualLayout({
    entries: dataSource.entries,
    layout: options.layout,
    entryDescription: options.entryDescription,
    increaseFileViewGaps: () => increaseFileViewGaps.value,
    grouping: () => grouping.value,
    entryRank: options.entryRank,
    pinnedMatcher,
  });
  // Use the entire layout, including offscreen rows, for focus, ranges and Quick View.
  const visualEntries = computed(() => getVirtualRowEntries(virtualLayout.rows.value));
  const selection = useFileBrowserSelection(
    visualEntries,
    dataSource.currentPath,
    selectedItems => options.onSelectedEntriesChange(selectedItems),
    openEntry,
    (entries) => {
      openPropertiesForSelection(entries);
    },
    dataSource.silentRefresh,
    dataSource.error,
  );

  const scrollStateKey = computed(() => options.scrollStateKey?.());

  useScrollRestoration({
    stateKey: scrollStateKey,
    scrollContainerRef: virtualLayout.scrollViewportRef,
    setScrollTop: virtualLayout.setScrollTop,
    restoreTriggers: [dataSource.isLoading, virtualLayout.totalSize],
  });

  const linkMetadata = useFileBrowserLinkMetadata({
    enabled: !isExternalMode,
    currentPath: dataSource.currentPath,
    directoryEntries: computed(() => dataSource.dirContents.value?.entries ?? []),
    visibleRows: virtualLayout.visibleRows,
    layout: options.layout,
  });
  const mediaDetails = useFileBrowserMediaDetails({
    currentPath: dataSource.currentPath,
    directoryEntries: computed(() => options.externalEntries?.() ?? dataSource.dirContents.value?.entries ?? []),
    visibleRows: virtualLayout.visibleRows,
    layout: options.layout,
    sortColumn: dataSource.sortColumn,
  });
  useFileBrowserItemCounts({
    enabled: !isExternalMode,
    currentPath: dataSource.currentPath,
    directoryEntries: computed(() => dataSource.dirContents.value?.entries ?? []),
    visibleRows: virtualLayout.visibleRows,
    layout: options.layout,
  });
  useFileBrowserDirSizes({
    enabled: !isExternalMode,
    currentPath: dataSource.currentPath,
    dirContents: dataSource.dirContents,
    displayEntries: dataSource.entries,
    visibleRows: virtualLayout.visibleRows,
  });
  useFileBrowserOutdatedFiles({
    enabled: !isExternalMode,
    dirContents: dataSource.dirContents,
    visibleRows: virtualLayout.visibleRows,
  });

  const { entriesContainerRef, setEntriesContainerRef: setFocusEntriesContainerRef } = useFileBrowserFocus({
    entries: dataSource.entries,
    pendingFocusRequest: selection.pendingFocusRequest,
    currentPath: dataSource.currentPath,
    selectEntryByPath: selection.selectEntryByPath,
    clearPendingFocusRequest: selection.clearPendingFocusRequest,
    scrollToPath: virtualLayout.scrollToPath,
    getEntryElement: virtualLayout.getEntryElement,
  });

  function setEntriesContainerRef(element: Element | ComponentPublicInstance | null) {
    setFocusEntriesContainerRef(element);
    virtualLayout.scheduleViewportSizeUpdate();
  }

  const videoThumbnails = !isExternalMode
    ? useVideoThumbnails()
    : {
        getVideoThumbnail: () => undefined,
        cancelVideoThumbnail: () => undefined,
        clearThumbnails: () => undefined,
      };
  const shellThumbnails = !isExternalMode
    ? useShellThumbnails()
    : {
        getShellThumbnail: () => undefined,
        cancelShellThumbnail: () => undefined,
        clearThumbnails: () => undefined,
      };
  const imageThumbnails = !isExternalMode
    ? useNavigatorImageThumbnails()
    : {
        getImageThumbnail: () => undefined,
        getImageThumbnailPlaceholder: () => undefined,
        shouldShowImageThumbnailFallback: () => true,
        cancelImageThumbnail: () => undefined,
        clearThumbnails: () => undefined,
      };

  const dialogs = useFileBrowserDialogs({
    renameState: selection.renameState,
    cancelRename: selection.cancelRename,
    confirmRename: selection.confirmRename,
    createNewItem: selection.createNewItem,
  });

  function openNewItemDialog(type: 'directory' | 'file', targetPaths?: string[]) {
    if (rejectArchiveDestination(targetPaths?.[0] ?? dataSource.currentPath.value)) {
      return;
    }

    if (targetPaths || !isRecycleBinVirtualPath(dataSource.currentPath.value)) {
      dialogs.openNewItemDialog(type, targetPaths);
    }
  }

  const drag = useFileBrowserDrag({
    selectedEntries: selection.selectedEntries,
    currentPath: dataSource.currentPath,
    componentRef: options.componentRef,
    isEntrySelected: selection.isEntrySelected,
    replaceSelection: selection.replaceSelection,
    entriesContainerRef,
    disableBackgroundDrop: isExternalMode,
    fallbackDropHandler: internalDropHandler,
    onDrop: async (items, destinationPath, operation) => {
      await selection.handleExternalDrop(
        items.map(item => item.path),
        destinationPath,
        operation,
      );
    },
  });

  const boxSelection = useFileBrowserBoxSelection({
    enabled: enableBoxSelection,
    layout: options.layout,
    paneElementRef: options.componentRef,
    scrollViewportRef: virtualLayout.scrollViewportRef,
    entriesContainerRef,
    viewportWidth: virtualLayout.viewportWidth,
    virtualContentOffset: virtualLayout.virtualContentOffset,
    scrollTop: virtualLayout.scrollTop,
    virtualRows: virtualLayout.rows,
    increaseFileViewGaps,
    getSelectedEntries: () => selection.selectedEntries.value,
    applySelection: selection.setSelection,
    clearSelection: selection.clearSelection,
    isFileDragActive: drag.isDragging,
  });

  const externalDrop = useFileBrowserExternalDrop({
    componentRef: options.componentRef,
    currentPath: dataSource.currentPath,
    entriesContainerRef,
    disableBackgroundDrop: isExternalMode,
    onDrop: (sourcePaths, targetPath, operation) => selection.handleExternalDrop(sourcePaths, targetPath, operation),
    onUrlDrop: (urls, targetPath) => {
      selection.handleExternalUrlDrop(urls, targetPath);
    },
  });

  const actions = useFileBrowserActions({
    contextMenu: selection.contextMenu,
    selectedEntries: selection.selectedEntries,
    visibleEntries: visualEntries,
    quickViewStore,
    handleContextMenuAction: selection.handleContextMenuAction,
    openOpenWithDialog: dialogs.openOpenWithDialog,
    handleEntryMouseDown: selection.handleEntryMouseDown,
    handleEntryMouseUp: selection.handleEntryMouseUp,
    handleDragMouseDown: drag.handleDragMouseDown,
    isDragging: drag.isDragging,
  });

  openPropertiesForSelection = (entries) => {
    void actions.openProperties(entries);
  };

  const keyboardNav = useFileBrowserKeyboardNavigation({
    entries: visualEntries,
    selectedEntries: selection.selectedEntries,
    lastSelectedEntry: selection.lastSelectedEntry,
    focusedEntry: selection.focusedEntry,
    layout: options.layout,
    selectEntryByPath: selection.selectEntryByPath,
    selectRange: selection.selectRange,
    scrollToPath: virtualLayout.scrollToPath,
    getEntryElement: virtualLayout.getEntryElement,
    getGridNavigationEntry: virtualLayout.getGridNavigationEntry,
    goBack: dataSource.goBack,
    openEntries,
    entriesContainerRef,
  });

  // Only one entry can be reached with Tab. The arrow keys go to the others.
  const tabStopPath = computed(() => {
    const focusedPath = keyboardNav.getFocusedEntry()?.path;
    const isFocusedEntryRendered = focusedPath !== undefined
      && getVirtualRowEntries(virtualLayout.visibleRows.value).some(entry => entry.path === focusedPath);

    return isFocusedEntryRendered ? focusedPath : virtualLayout.firstEntryPathInView.value;
  });

  function getFocusedEntryRect(): DOMRect | null {
    const focusedEntry = keyboardNav.getFocusedEntry();
    const element = focusedEntry ? virtualLayout.getEntryElement(focusedEntry.path) : null;
    return element?.getBoundingClientRect() ?? null;
  }

  function getVisibleEntryRects() {
    const viewport = virtualLayout.scrollViewportRef.value;

    if (!viewport) {
      return [];
    }

    const viewportRect = viewport.getBoundingClientRect();

    return getVirtualRowEntries(virtualLayout.visibleRows.value).flatMap((entry) => {
      const rect = virtualLayout.getEntryElement(entry.path)?.getBoundingClientRect();

      if (!rect) {
        return [];
      }

      const centerY = rect.top + rect.height / 2;

      return centerY >= viewportRect.top && centerY <= viewportRect.bottom
        ? [{
            entry,
            rect,
          }]
        : [];
    });
  }

  function getEntryNearestTo(sourceRect: DOMRect | null): DirEntry | undefined {
    if (sourceRect) {
      const candidates = getVisibleEntryRects();
      const nearestIndex = findNearestRectIndex(candidates.map(candidate => candidate.rect), sourceRect);

      if (nearestIndex >= 0) {
        return candidates[nearestIndex].entry;
      }
    }

    return visualEntries.value[0];
  }

  async function selectEntryNearestTo(sourceRect: DOMRect | null) {
    const entry = getEntryNearestTo(sourceRect);

    if (!entry) return;

    selection.selectEntryByPath(entry.path);
    await virtualLayout.scrollToPath(entry.path);
    await nextTick();

    const element = virtualLayout.getEntryElement(entry.path);

    if (element) {
      element.focus({ preventScroll: true });
    }
  }

  function handleVirtualScroll(event: Event) {
    virtualLayout.handleScroll(event);

    if (externalDrop.isExternalDragActive.value) {
      externalDrop.refreshDropTargets();
    }
  }

  async function applyFilteredFirstEntrySelection(isCancelled: () => boolean) {
    await nextTick();

    if (isCancelled()) {
      return;
    }

    const firstEntry = visualEntries.value[0];

    if (!firstEntry) {
      selection.clearSelection();
      return;
    }

    selection.selectEntryByPath(firstEntry.path);
    await virtualLayout.scrollToPath(firstEntry.path);
  }

  watch([dataSource.filterQuery, dataSource.entries], ([filterQuery], _oldValue, onCleanup) => {
    let isCancelled = false;

    onCleanup(() => {
      isCancelled = true;
    });

    if (!filterQuery.trim() || options.selectsFirstMatch?.() === false) {
      return;
    }

    if (selection.pendingFocusRequest.value != null) {
      return;
    }

    applyFilteredFirstEntrySelection(() => isCancelled);
  });

  if (!isExternalMode) {
    onUnmounted(() => {
      imageThumbnails.clearThumbnails();
      videoThumbnails.clearThumbnails();
      shellThumbnails.clearThumbnails();
    });

    watch(dataSource.currentPath, () => {
      imageThumbnails.clearThumbnails();
      videoThumbnails.clearThumbnails();
      shellThumbnails.clearThumbnails();
    });
  }

  return {
    isExternalMode,
    showHiddenFiles: dataSource.showHiddenFiles,
    grouping,
    entries: visualEntries,
    entriesBeforeEntryFilter: dataSource.entriesBeforeEntryFilter,
    currentPath: dataSource.currentPath,
    isDirectoryEmpty: dataSource.isDirectoryEmpty,
    dirContents: dataSource.dirContents,
    isLoading: dataSource.isLoading,
    isLinkMetadataLoading: linkMetadata.isLinkMetadataLoading,
    isMediaSortLoading: mediaDetails.isMediaSortLoading,
    isRefreshing: dataSource.isRefreshing,
    error: dataSource.error,

    pathInput: dataSource.pathInput,
    canGoBack: dataSource.canGoBack,
    canGoForward: dataSource.canGoForward,
    parentPath: dataSource.parentPath,
    navigateToPath: dataSource.navigateToPath,
    navigateToParent: dataSource.navigateToParent,
    unlockCurrentArchive: dataSource.unlockCurrentArchive,
    navigateToHome: dataSource.navigateToHome,
    goBack: dataSource.goBack,
    goForward: dataSource.goForward,
    refresh: dataSource.refresh,
    handlePathSubmit: dataSource.handlePathSubmit,
    openFile: dataSource.openFile,

    filterQuery: dataSource.filterQuery,
    isFilterOpen: dataSource.isFilterOpen,
    shouldFocusFilterInput: dataSource.shouldFocusFilterInput,
    toggleFilter: dataSource.toggleFilter,
    openFilter: dataSource.openFilter,
    focusFilter: dataSource.focusFilter,
    clearFilterInputFocusRequest: dataSource.clearFilterInputFocusRequest,
    closeFilter: dataSource.closeFilter,

    selectedEntries: selection.selectedEntries,
    contextMenu: selection.contextMenu,
    renameState: selection.renameState,
    isEntrySelected: selection.isEntrySelected,
    clearSelection: selection.clearSelection,
    selectAll: selection.selectAll,
    selectEntryByPath: selection.selectEntryByPath,
    scrollToPath: virtualLayout.scrollToPath,
    requestFocusEntryAfterRefresh: selection.requestFocusEntryAfterRefresh,
    armFocusRevealStaleRestoreGuard: selection.armFocusRevealStaleRestoreGuard,
    removeFromSelection: selection.removeFromSelection,
    handleEntryFocus: selection.handleEntryFocus,
    handleEntryContextMenu: selection.handleEntryContextMenu,
    handleBackgroundContextMenu: selection.handleBackgroundContextMenu,
    closeContextMenu: selection.closeContextMenu,
    copyItems: selection.copyItems,
    cutItems: selection.cutItems,
    createLinksForEntries: selection.createLinksForEntries,
    pasteItems: selection.pasteItems,
    deleteItems: selection.deleteItems,
    startRename: selection.startRename,
    conflictDialogState: selection.conflictDialogState,
    showConflictDialog: selection.showConflictDialog,
    handleConflictResolution: selection.handleConflictResolution,
    handleConflictCancel: selection.handleConflictCancel,
    topLevelNameConflictDialogState: selection.topLevelNameConflictDialogState,
    handleTopLevelNameConflictRename: selection.handleTopLevelNameConflictRename,
    handleTopLevelNameConflictMerge: selection.handleTopLevelNameConflictMerge,
    handleTopLevelNameConflictCancel: selection.handleTopLevelNameConflictCancel,
    deleteConfirm: selection.deleteConfirm,

    getImageThumbnail: imageThumbnails.getImageThumbnail,
    getImageThumbnailPlaceholder: imageThumbnails.getImageThumbnailPlaceholder,
    shouldShowImageThumbnailFallback: imageThumbnails.shouldShowImageThumbnailFallback,
    cancelImageThumbnail: imageThumbnails.cancelImageThumbnail,
    getVideoThumbnail: videoThumbnails.getVideoThumbnail,
    cancelVideoThumbnail: videoThumbnails.cancelVideoThumbnail,
    getShellThumbnail: shellThumbnails.getShellThumbnail,
    cancelShellThumbnail: shellThumbnails.cancelShellThumbnail,
    entriesContainerRef,
    setEntriesContainerRef,
    setScrollViewportRef: virtualLayout.setScrollViewportRef,
    handleVirtualScroll,
    virtualRows: virtualLayout.rows,
    visibleVirtualRows: virtualLayout.visibleRows,
    tabStopPath,
    activeGridSectionRow: virtualLayout.activeGridSectionRow,
    virtualTotalSize: virtualLayout.totalSize,
    virtualOffsetY: virtualLayout.offsetY,
    virtualSpacerStyle: virtualLayout.spacerStyle,
    virtualWindowStyle: virtualLayout.windowStyle,
    virtualGridColumnCount: virtualLayout.gridColumnCount,

    openWithState: dialogs.openWithState,
    newItemDialogState: dialogs.newItemDialogState,
    isRenameDialogOpen: dialogs.isRenameDialogOpen,
    isNewItemDialogOpen: dialogs.isNewItemDialogOpen,
    openOpenWithDialog: dialogs.openOpenWithDialog,
    closeOpenWithDialog: dialogs.closeOpenWithDialog,
    openNewItemDialog,
    handleRenameConfirm: dialogs.handleRenameConfirm,
    handleRenameCancel: dialogs.handleRenameCancel,
    handleNewItemConfirm: dialogs.handleNewItemConfirm,
    handleNewItemCancel: dialogs.handleNewItemCancel,

    isDragging: drag.isDragging,
    dragItems: drag.dragItems,
    dragOperationType: drag.operationType,
    dragCursorX: drag.cursorX,
    dragCursorY: drag.cursorY,
    isCrossPaneTarget: drag.isCrossPaneTarget,

    isExternalDragActive: externalDrop.isExternalDragActive,
    externalDragItemCount: externalDrop.externalDragItemCount,
    externalDragOperationType: externalDrop.externalDragOperationType,
    isCopyOnlyDrop: externalDrop.isCopyOnlyDrop,
    isCurrentDirLocked: externalDrop.isCurrentDirLocked,
    isTargetingEntry: externalDrop.isTargetingEntry,

    onContextMenuAction: actions.onContextMenuAction,
    onEntryMouseDown: actions.onEntryMouseDown,
    onEntryMouseUp: actions.onEntryMouseUp,
    handleEntriesContainerPointerDown: boxSelection.handleEntriesContainerPointerDown,
    increaseFileViewGaps,

    quickView: actions.quickView,
    printEntry: actions.printEntry,
    openProperties: actions.openProperties,
    performSelectionAction: selection.performSelectionAction,
    getFocusedEntryRect,
    selectEntryNearestTo,

    navigateUp: keyboardNav.navigateUp,
    navigateDown: keyboardNav.navigateDown,
    navigateLeft: keyboardNav.navigateLeft,
    navigateRight: keyboardNav.navigateRight,
    openSelected: keyboardNav.openSelected,
  };
}
