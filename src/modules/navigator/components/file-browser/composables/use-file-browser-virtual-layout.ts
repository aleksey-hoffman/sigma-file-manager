// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  computed,
  nextTick,
  onBeforeUnmount,
  ref,
  watch,
  type ComponentPublicInstance,
  type ComputedRef,
} from 'vue';
import type { DirEntry } from '@/types/dir-entry';
import type { NavigatorGrouping } from '@/types/user-settings';
import normalizePath from '@/utils/normalize-path';
import { computeVerticalVirtualRange } from '@/composables/use-vertical-virtual-list';
import {
  getFileBrowserEntrySections,
  type FileBrowserEntryRank,
  type FileBrowserEntrySection,
} from '../file-browser-entry-groups';
import { getFileBrowserGridGap } from '../utils/file-browser-layout-gaps';
import { getElementContentBoxWidth } from '../utils/file-browser-content-box';
import {
  getGridColumnCount,
  getVirtualRowEntries,
  type FileBrowserGridItemsVirtualRow,
  type FileBrowserGridSectionKey,
  type FileBrowserGridSectionVirtualRow,
  type FileBrowserListVirtualRow,
  type FileBrowserVirtualRow,
} from '../utils/file-browser-virtual-rows';

export type {
  FileBrowserGridEntryVariant,
  FileBrowserGridItemsVirtualRow,
  FileBrowserGridSectionKey,
  FileBrowserGridSectionVirtualRow,
  FileBrowserListSectionVirtualRow,
  FileBrowserListVirtualRow,
  FileBrowserVirtualRow,
} from '../utils/file-browser-virtual-rows';
export { getGridColumnCount } from '../utils/file-browser-virtual-rows';

const LIST_SECTION_HEADER_HEIGHT = 42;
const LIST_ENTRY_HEIGHT = 42;
const LIST_ENTRY_WITH_DESCRIPTION_HEIGHT = 56;
const GRID_SECTION_HEADER_HEIGHT = 42;
const GRID_DIR_ENTRY_HEIGHT = 52;
const GRID_ENTRY_HEIGHT = 120;
const VIRTUAL_OVERSCAN_PX = 420;
const SCROLL_TO_PATH_DOM_SYNC_ATTEMPTS = 12;
const STATUS_BAR_BORDER_CLEARANCE = 2;
const SCROLL_VIEWPORT_SELECTOR = '.file-browser__scroll-area-viewport';
const ENTRIES_CONTAINER_SELECTOR = '.file-browser__entries-container';
const CONTENT_INNER_SELECTOR = '.file-browser__content-inner';
const FILE_BROWSER_SELECTOR = '.file-browser';
const STATUS_BAR_SELECTOR = '.file-browser-status-bar';
const VIRTUAL_SPACER_SELECTOR = '.file-browser-list-view__list, .file-browser-grid-view__spacer';

interface GridSectionDefinition {
  key: FileBrowserGridSectionKey;
  showHeader: boolean;
  labelKey: string | null;
  icon: FileBrowserEntrySection['icon'];
  entries: DirEntry[];
  stickyIndex: number;
  cardHeight: FileBrowserEntrySection['cardHeight'];
  headerPaddingTop: number;
  gridLeadingPaddingTop: number;
}

function resolveScrollViewportElement(element: HTMLElement): HTMLElement {
  if (element.matches(SCROLL_VIEWPORT_SELECTOR)) {
    return element;
  }

  const closestViewport = element.closest<HTMLElement>(SCROLL_VIEWPORT_SELECTOR);

  if (closestViewport) {
    return closestViewport;
  }

  return element.querySelector<HTMLElement>(SCROLL_VIEWPORT_SELECTOR) ?? element;
}

function resolveElement(element: Element | ComponentPublicInstance | null): HTMLElement | null {
  const rawElement = element instanceof HTMLElement
    ? element
    : element && '$el' in element && element.$el instanceof HTMLElement
      ? element.$el
      : null;

  return rawElement ? resolveScrollViewportElement(rawElement) : null;
}

function getRowEnd(row: FileBrowserVirtualRow): number {
  return row.start + row.size;
}

function getRowScrollMarginTop(
  row: FileBrowserVirtualRow,
  virtualContentOffset: number,
): number {
  if (row.type === 'list-entry' || row.type === 'list-section') {
    return virtualContentOffset;
  }

  return row.type === 'grid-items' ? row.stickyHeaderSize : 0;
}

function getStatusBarOverlap(viewport: HTMLElement, statusBar: HTMLElement | null | undefined): number {
  if (!statusBar) {
    return 0;
  }

  const viewportRect = viewport.getBoundingClientRect();
  const statusBarRect = statusBar.getBoundingClientRect();
  const overlap = Math.max(0, viewportRect.bottom - statusBarRect.top);

  return overlap > 0 ? overlap + STATUS_BAR_BORDER_CLEARANCE : 0;
}

function getVirtualContentOffset(viewport: HTMLElement): number {
  const virtualSpacer = viewport.querySelector<HTMLElement>(VIRTUAL_SPACER_SELECTOR);

  if (!virtualSpacer) {
    return 0;
  }

  return Math.max(0, virtualSpacer.getBoundingClientRect().top - viewport.getBoundingClientRect().top + viewport.scrollTop);
}

function escapeCssAttribute(value: string): string {
  return typeof CSS !== 'undefined' && CSS.escape ? CSS.escape(value) : value.replace(/"/g, '\\"');
}

function getEntryDescriptionHeight(
  entry: DirEntry,
  entryDescription?: (entry: DirEntry) => string | undefined,
): number {
  return entryDescription?.(entry) ? LIST_ENTRY_WITH_DESCRIPTION_HEIGHT : LIST_ENTRY_HEIGHT;
}

export function resolveViewportContentWidth(viewport: HTMLElement): number {
  const entriesContainer = viewport.querySelector<HTMLElement>(ENTRIES_CONTAINER_SELECTOR);

  if (entriesContainer) {
    return getElementContentBoxWidth(entriesContainer);
  }

  const contentInner = viewport.querySelector<HTMLElement>(CONTENT_INNER_SELECTOR);

  if (contentInner) {
    return getElementContentBoxWidth(contentInner);
  }

  return getElementContentBoxWidth(viewport);
}

function appendListEntryRow(
  rows: FileBrowserVirtualRow[],
  entry: DirEntry,
  entryIndex: number,
  offset: number,
  entryDescription?: (entry: DirEntry) => string | undefined,
): number {
  const size = getEntryDescriptionHeight(entry, entryDescription);
  const row: FileBrowserListVirtualRow = {
    type: 'list-entry',
    key: `list:${entry.path}`,
    entry,
    entryIndex,
    rowIndex: rows.length,
    start: offset,
    size,
  };

  rows.push(row);
  return offset + size;
}

function createListRows(
  sections: FileBrowserEntrySection[],
  entryDescription?: (entry: DirEntry) => string | undefined,
): FileBrowserVirtualRow[] {
  const rows: FileBrowserVirtualRow[] = [];
  let offset = 0;
  let entryIndex = 0;

  for (const section of sections) {
    if (section.showHeader) {
      rows.push({
        type: 'list-section',
        rowIndex: rows.length,
        key: `list-section:${section.id}`,
        sectionKey: section.id,
        labelKey: section.labelKey,
        icon: section.icon,
        contentPaddingTop: section.headerPaddingTop,
        count: section.entries.length,
        start: offset,
        size: LIST_SECTION_HEADER_HEIGHT,
      });
      offset += LIST_SECTION_HEADER_HEIGHT;
    }

    for (const entry of section.entries) {
      offset = appendListEntryRow(rows, entry, entryIndex, offset, entryDescription);
      entryIndex += 1;
    }
  }

  return rows;
}

function appendGridItemRows(
  rows: FileBrowserVirtualRow[],
  section: GridSectionDefinition,
  entries: readonly DirEntry[],
  entryHeight: number,
  columnCount: number,
  offset: number,
  gridGap: number,
  rowIndexStart: number,
  leadingPadding: number,
  firstEntryIndex: number,
): {
  offset: number;
  rowIndex: number;
} {
  let rowIndex = rowIndexStart;
  let remainingLeadingPadding = leadingPadding;

  for (let entryIndex = 0; entryIndex < entries.length; entryIndex += columnCount) {
    const rowEntries = entries.slice(entryIndex, entryIndex + columnCount);
    const contentPaddingTop = remainingLeadingPadding;
    remainingLeadingPadding = 0;
    const size = entryHeight + gridGap + contentPaddingTop;

    rows.push({
      type: 'grid-items',
      key: `grid-items:${section.key}:${rowIndex}:${rowEntries.map(entry => entry.path).join('|')}`,
      sectionKey: section.key,
      contentPaddingTop,
      stickyHeaderSize: section.showHeader ? GRID_SECTION_HEADER_HEIGHT + gridGap : 0,
      cardHeight: section.cardHeight,
      entries: rowEntries,
      rowIndex,
      firstEntryIndex: firstEntryIndex + entryIndex,
      start: offset,
      size,
    });
    offset += size;
    rowIndex += 1;
  }

  return {
    offset,
    rowIndex,
  };
}

function createGridSectionRows(
  section: GridSectionDefinition,
  columnCount: number,
  offset: number,
  gridGap: number,
  firstEntryIndex: number,
): {
  rows: FileBrowserVirtualRow[];
  offset: number;
} {
  if (section.entries.length === 0) {
    return {
      rows: [],
      offset,
    };
  }

  const rows: FileBrowserVirtualRow[] = [];

  if (section.showHeader) {
    const headerHeight = GRID_SECTION_HEADER_HEIGHT;
    rows.push({
      type: 'grid-section',
      key: `grid-section:${section.key}`,
      sectionKey: section.key,
      labelKey: section.labelKey,
      icon: section.icon,
      contentPaddingTop: section.headerPaddingTop,
      count: section.entries.length,
      stickyIndex: section.stickyIndex,
      start: offset,
      size: headerHeight + gridGap,
    });
    offset += headerHeight + gridGap;
  }

  const leadingPadding = section.showHeader ? 0 : section.gridLeadingPaddingTop;

  if (section.cardHeight === 'split') {
    const directoryEntries = section.entries.filter(entry => entry.is_dir);
    const fileEntries = section.entries.filter(entry => !entry.is_dir);
    const directoryRows = appendGridItemRows(
      rows,
      section,
      directoryEntries,
      GRID_DIR_ENTRY_HEIGHT,
      columnCount,
      offset,
      gridGap,
      0,
      leadingPadding,
      firstEntryIndex,
    );
    const fileRows = appendGridItemRows(
      rows,
      section,
      fileEntries,
      GRID_ENTRY_HEIGHT,
      columnCount,
      directoryRows.offset,
      gridGap,
      directoryRows.rowIndex,
      directoryEntries.length > 0 ? 0 : leadingPadding,
      firstEntryIndex + directoryEntries.length,
    );

    return {
      rows,
      offset: fileRows.offset,
    };
  }

  const entryHeight = section.cardHeight === 'dir' ? GRID_DIR_ENTRY_HEIGHT : GRID_ENTRY_HEIGHT;
  const itemRows = appendGridItemRows(
    rows,
    section,
    section.entries,
    entryHeight,
    columnCount,
    offset,
    gridGap,
    0,
    leadingPadding,
    firstEntryIndex,
  );

  return {
    rows,
    offset: itemRows.offset,
  };
}

function toGridSectionDefinition(section: FileBrowserEntrySection, sectionIndex: number): GridSectionDefinition {
  return {
    key: section.id,
    showHeader: section.showHeader,
    labelKey: section.labelKey,
    icon: section.icon,
    entries: section.entries,
    stickyIndex: 10 + sectionIndex,
    cardHeight: section.cardHeight,
    headerPaddingTop: section.headerPaddingTop,
    gridLeadingPaddingTop: section.gridLeadingPaddingTop,
  };
}

function createGridRows(
  sections: FileBrowserEntrySection[],
  columnCount: number,
  gridGap: number,
): FileBrowserVirtualRow[] {
  let offset = 0;
  let firstEntryIndex = 0;
  const rows: FileBrowserVirtualRow[] = [];

  for (const section of sections.map(toGridSectionDefinition)) {
    const result = createGridSectionRows(
      section,
      columnCount,
      offset,
      gridGap,
      firstEntryIndex,
    );

    rows.push(...result.rows);
    firstEntryIndex += section.entries.length;
    offset = result.offset;
  }

  return rows;
}

export function createFileBrowserVirtualRows(options: {
  entries: readonly DirEntry[];
  layout: 'list' | 'grid' | undefined;
  viewportWidth: number;
  entryDescription?: (entry: DirEntry) => string | undefined;
  increaseFileViewGaps?: boolean;
  grouping: NavigatorGrouping;
  getEntryRank?: FileBrowserEntryRank;
  isPinned?: (path: string) => boolean;
}): FileBrowserVirtualRow[] {
  const sections = getFileBrowserEntrySections(options.entries, options.grouping, {
    getEntryRank: options.getEntryRank,
    isPinned: options.isPinned,
  });

  if (options.layout === 'grid') {
    const gridGap = getFileBrowserGridGap(!!options.increaseFileViewGaps);
    return createGridRows(
      sections,
      getGridColumnCount(options.viewportWidth, gridGap),
      gridGap,
    );
  }

  return createListRows(sections, options.entryDescription);
}

export function getFileBrowserGridNavigationEntry(
  rows: readonly FileBrowserVirtualRow[],
  path: string,
  direction: 'up' | 'down',
): DirEntry | null {
  const currentRow = rows.find((row): row is FileBrowserGridItemsVirtualRow => {
    return row.type === 'grid-items' && row.entries.some(entry => entry.path === path);
  });

  if (!currentRow) {
    return null;
  }

  const currentColumnIndex = currentRow.entries.findIndex(entry => entry.path === path);
  const gridRows = rows.filter((row): row is FileBrowserGridItemsVirtualRow => row.type === 'grid-items');
  const currentGridRowIndex = gridRows.findIndex(row => row === currentRow);
  const targetGridRowIndex = direction === 'down' ? currentGridRowIndex + 1 : currentGridRowIndex - 1;
  const targetRow = gridRows[targetGridRowIndex];

  if (!targetRow) {
    return null;
  }

  return targetRow.entries[Math.min(currentColumnIndex, targetRow.entries.length - 1)] ?? null;
}

export function useFileBrowserVirtualLayout(options: {
  entries: ComputedRef<DirEntry[]>;
  layout: () => 'list' | 'grid' | undefined;
  entryDescription?: (entry: DirEntry) => string | undefined;
  increaseFileViewGaps?: () => boolean;
  grouping: () => NavigatorGrouping;
  entryRank?: () => FileBrowserEntryRank | undefined;
  pinnedMatcher?: ComputedRef<((path: string) => boolean) | undefined>;
}) {
  const scrollViewportRef = ref<HTMLElement | null>(null);
  const viewportHeight = ref(0);
  const viewportWidth = ref(0);
  const bottomScrollMargin = ref(0);
  const scrollTop = ref(0);
  const virtualContentOffset = ref(0);
  let viewportResizeObserver: ResizeObserver | null = null;

  const gridGap = computed(() => getFileBrowserGridGap(!!options.increaseFileViewGaps?.()));
  const gridColumnCount = computed(() => getGridColumnCount(viewportWidth.value, gridGap.value));

  const rows = computed<FileBrowserVirtualRow[]>(() => {
    return createFileBrowserVirtualRows({
      entries: options.entries.value,
      layout: options.layout(),
      viewportWidth: viewportWidth.value,
      entryDescription: options.entryDescription,
      increaseFileViewGaps: options.increaseFileViewGaps?.(),
      grouping: options.grouping(),
      getEntryRank: options.entryRank?.(),
      isPinned: options.pinnedMatcher?.value,
    });
  });

  const totalSize = computed(() => {
    const lastRow = rows.value[rows.value.length - 1];
    return (lastRow ? getRowEnd(lastRow) : 0) + bottomScrollMargin.value;
  });

  const visibleRows = computed(() => {
    const virtualScrollTop = Math.max(0, scrollTop.value - virtualContentOffset.value);
    const rowItems = rows.value;
    const visibleRange = computeVerticalVirtualRange({
      items: rowItems,
      overscanPx: VIRTUAL_OVERSCAN_PX,
      scrollTop: virtualScrollTop,
      viewportHeight: viewportHeight.value,
    });

    return rowItems.slice(visibleRange.start, visibleRange.end);
  });

  const firstEntryPathInView = computed(() => {
    const virtualScrollTop = Math.max(0, scrollTop.value - virtualContentOffset.value);
    const entryRows = visibleRows.value.filter(row => row.type === 'list-entry' || row.type === 'grid-items');
    const firstRow = entryRows.find(row => row.start >= virtualScrollTop) ?? entryRows[0];

    return firstRow ? getVirtualRowEntries([firstRow])[0]?.path ?? null : null;
  });

  const activeGridSectionRow = computed(() => {
    if (options.layout() !== 'grid') {
      return null;
    }

    let activeRow: FileBrowserGridSectionVirtualRow | null = null;
    const virtualScrollTop = Math.max(0, scrollTop.value - virtualContentOffset.value);

    for (const row of rows.value) {
      if (row.start > virtualScrollTop) {
        break;
      }

      if (row.type === 'grid-section') {
        activeRow = row;
      }
    }

    return activeRow;
  });

  const offsetY = computed(() => visibleRows.value[0]?.start ?? 0);

  const spacerStyle = computed(() => ({
    height: `${totalSize.value}px`,
  }));

  const windowStyle = computed(() => ({
    transform: `translate3d(0, ${offsetY.value}px, 0)`,
  }));

  function updateViewportSize() {
    const viewport = scrollViewportRef.value;

    if (!viewport) {
      viewportHeight.value = 0;
      viewportWidth.value = 0;
      virtualContentOffset.value = 0;
      scrollTop.value = 0;
      return;
    }

    const fileBrowser = viewport.closest<HTMLElement>(FILE_BROWSER_SELECTOR);
    const statusBar = fileBrowser?.querySelector<HTMLElement>(STATUS_BAR_SELECTOR);

    viewportHeight.value = viewport.clientHeight;
    viewportWidth.value = resolveViewportContentWidth(viewport);
    virtualContentOffset.value = getVirtualContentOffset(viewport);
    bottomScrollMargin.value = getStatusBarOverlap(viewport, statusBar);
    scrollTop.value = Math.max(0, viewport.scrollTop);
  }

  function disconnectViewportResizeObserver() {
    viewportResizeObserver?.disconnect();
    viewportResizeObserver = null;
  }

  function observeViewportSize() {
    disconnectViewportResizeObserver();

    const viewport = scrollViewportRef.value;

    if (!viewport || typeof ResizeObserver === 'undefined') {
      updateViewportSize();
      return;
    }

    viewportResizeObserver = new ResizeObserver(updateViewportSize);
    viewportResizeObserver.observe(viewport);

    const contentInner = viewport.querySelector<HTMLElement>(CONTENT_INNER_SELECTOR);

    if (contentInner) {
      viewportResizeObserver.observe(contentInner);
    }

    updateViewportSize();
  }

  function scheduleViewportSizeUpdate() {
    nextTick(() => {
      updateViewportSize();
      requestAnimationFrame(updateViewportSize);
    });
  }

  function setScrollViewportRef(element: Element | ComponentPublicInstance | null) {
    const viewport = resolveElement(element);

    if (scrollViewportRef.value === viewport) {
      return;
    }

    scrollViewportRef.value = viewport;
    observeViewportSize();
  }

  function handleScroll(event: Event) {
    const target = event.currentTarget;

    if (target instanceof HTMLElement) {
      const viewport = resolveScrollViewportElement(target);

      if (scrollViewportRef.value !== viewport) {
        scrollViewportRef.value = viewport;
        observeViewportSize();
      }

      scrollTop.value = Math.max(0, viewport.scrollTop);
    }
  }

  function entryPathsMatch(left: string, right: string): boolean {
    return normalizePath(left) === normalizePath(right);
  }

  function getEntryElement(path: string): HTMLElement | null {
    const viewport = scrollViewportRef.value;

    if (!viewport) {
      return null;
    }

    const normalizedPath = normalizePath(path);
    const candidates = path === normalizedPath ? [path] : [normalizedPath, path];

    for (const candidate of [...new Set(candidates)]) {
      const match = viewport.querySelector<HTMLElement>(
        `[data-entry-path="${escapeCssAttribute(candidate)}"]`,
      );

      if (match) {
        return match;
      }
    }

    return null;
  }

  async function ensureEntryElementInView(
    path: string,
    row: FileBrowserVirtualRow,
    align: ScrollLogicalPosition,
  ) {
    await nextTick();

    const viewport = scrollViewportRef.value;
    const entryElement = getEntryElement(path);

    if (!viewport || !entryElement) {
      return;
    }

    const viewportRect = viewport.getBoundingClientRect();
    const entryRect = entryElement.getBoundingClientRect();
    const minVisibleTop = viewportRect.top + getRowScrollMarginTop(row, virtualContentOffset.value);
    const maxVisibleBottom = viewportRect.bottom - bottomScrollMargin.value;
    let scrollAdjustment = 0;

    if (align === 'center') {
      const viewportCenter = minVisibleTop + (maxVisibleBottom - minVisibleTop) / 2;
      const entryCenter = entryRect.top + entryRect.height / 2;
      scrollAdjustment = entryCenter - viewportCenter;
    }
    else if (align === 'start') {
      scrollAdjustment = entryRect.top - minVisibleTop;
    }
    else if (align === 'end') {
      scrollAdjustment = entryRect.bottom - maxVisibleBottom;
    }
    else if (entryRect.top < minVisibleTop) {
      scrollAdjustment = entryRect.top - minVisibleTop;
    }
    else if (entryRect.bottom > maxVisibleBottom) {
      scrollAdjustment = entryRect.bottom - maxVisibleBottom;
    }

    if (scrollAdjustment !== 0) {
      setScrollTop(scrollTop.value + scrollAdjustment);
      await nextTick();
    }
  }

  function findRowByPath(path: string): FileBrowserVirtualRow | null {
    return rows.value.find((row) => {
      if (row.type === 'list-entry') {
        return entryPathsMatch(row.entry.path, path);
      }

      if (row.type === 'grid-items') {
        return row.entries.some(entry => entryPathsMatch(entry.path, path));
      }

      return false;
    }) ?? null;
  }

  function getMaxScrollTop() {
    const viewport = scrollViewportRef.value;
    const virtualMaxScrollTop = Math.max(0, virtualContentOffset.value + totalSize.value - viewportHeight.value);
    const browserMaxScrollTop = viewport ? Math.max(0, viewport.scrollHeight - viewport.clientHeight) : 0;

    return Math.max(virtualMaxScrollTop, browserMaxScrollTop);
  }

  function setScrollTop(nextScrollTop: number) {
    const viewport = scrollViewportRef.value;

    if (!viewport) {
      return;
    }

    const maxScrollTop = getMaxScrollTop();
    const normalizedScrollTop = Math.min(Math.max(0, nextScrollTop), maxScrollTop);
    viewport.scrollTop = normalizedScrollTop;
    scrollTop.value = normalizedScrollTop;
  }

  async function scrollToRow(row: FileBrowserVirtualRow, align: ScrollLogicalPosition = 'nearest') {
    const currentViewportHeight = viewportHeight.value;
    const currentScrollTop = scrollTop.value;
    const rowStart = virtualContentOffset.value + row.start;
    const rowEnd = virtualContentOffset.value + getRowEnd(row);
    const scrollMarginTop = getRowScrollMarginTop(row, virtualContentOffset.value);
    const scrollMarginBottom = bottomScrollMargin.value;

    if (align === 'center') {
      setScrollTop(rowStart - (currentViewportHeight - row.size) / 2);
    }
    else if (align === 'end') {
      setScrollTop(rowEnd - currentViewportHeight + scrollMarginBottom);
    }
    else if (align === 'start') {
      setScrollTop(rowStart - scrollMarginTop);
    }
    else if (rowStart < currentScrollTop + scrollMarginTop) {
      setScrollTop(rowStart - scrollMarginTop);
    }
    else if (rowEnd > currentScrollTop + currentViewportHeight - scrollMarginBottom) {
      setScrollTop(rowEnd - currentViewportHeight + scrollMarginBottom);
    }

    await nextTick();
  }

  async function scrollToPath(path: string, align: ScrollLogicalPosition = 'nearest'): Promise<boolean> {
    const row = findRowByPath(path);

    if (!row) {
      return false;
    }

    for (let attemptIndex = 0; attemptIndex < SCROLL_TO_PATH_DOM_SYNC_ATTEMPTS; attemptIndex += 1) {
      await scrollToRow(row, align);
      await nextTick();
      await new Promise<void>((resolveFrame) => {
        requestAnimationFrame(() => resolveFrame());
      });

      const entryElement = getEntryElement(path);

      if (entryElement) {
        await ensureEntryElementInView(path, row, align);
        return true;
      }
    }

    return false;
  }

  async function scrollToIndex(index: number, align: ScrollLogicalPosition = 'nearest'): Promise<boolean> {
    const entry = options.entries.value[index];

    if (!entry) {
      return false;
    }

    return scrollToPath(entry.path, align);
  }

  function getGridNavigationEntry(path: string, direction: 'up' | 'down'): DirEntry | null {
    return getFileBrowserGridNavigationEntry(rows.value, path, direction);
  }

  watch(rows, () => {
    const viewport = scrollViewportRef.value;

    if (!viewport) {
      return;
    }

    if (scrollTop.value > getMaxScrollTop()) {
      setScrollTop(getMaxScrollTop());
    }
  });

  watch(options.entries, () => {
    scheduleViewportSizeUpdate();
  });

  watch(() => options.layout(), () => {
    scheduleViewportSizeUpdate();
  });

  watch(() => options.increaseFileViewGaps?.(), () => {
    scheduleViewportSizeUpdate();
  });

  onBeforeUnmount(() => {
    disconnectViewportResizeObserver();
  });

  return {
    scrollViewportRef,
    viewportHeight,
    viewportWidth,
    scrollTop,
    virtualContentOffset,
    gridColumnCount,
    gridGap,
    rows,
    visibleRows,
    firstEntryPathInView,
    activeGridSectionRow,
    totalSize,
    offsetY,
    spacerStyle,
    windowStyle,
    setScrollViewportRef,
    setScrollTop,
    scheduleViewportSizeUpdate,
    handleScroll,
    getEntryElement,
    scrollToPath,
    scrollToIndex,
    getGridNavigationEntry,
  };
}
