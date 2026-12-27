// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  provide, inject, type InjectionKey, type Ref, type ComputedRef, type ComponentPublicInstance,
} from 'vue';
import type { ConflictItem, ConflictResolutionPayload } from '@/stores/runtime/clipboard';
import type { DirEntry } from '@/types/dir-entry';
import type { NavigatorGrouping } from '@/types/user-settings';
import type { ContextMenuAction, ContextMenuState } from '@/modules/navigator/components/file-browser/types';
import type { LinkCreationKind } from '@/utils/link-operations';
import type {
  FileBrowserGridSectionVirtualRow,
  FileBrowserVirtualRow,
} from './use-file-browser-virtual-layout';

export interface FileBrowserContext {
  grouping: ComputedRef<NavigatorGrouping>;
  entries: ComputedRef<DirEntry[]>;
  directoryEntryCount: ComputedRef<number>;
  currentPath: ComputedRef<string>;
  showHiddenFiles: ComputedRef<boolean>;
  isLoading: Ref<boolean>;
  isLinkMetadataLoading: ComputedRef<boolean>;
  isMediaSortLoading: ComputedRef<boolean>;
  isDirectoryEmpty: ComputedRef<boolean>;
  error: Ref<string | null>;

  selectedEntries: Ref<DirEntry[]>;
  isEntrySelected: (entry: DirEntry) => boolean;
  isEntryDimmed: (entry: DirEntry) => boolean;
  contextMenu: Ref<ContextMenuState>;

  getImageThumbnail: (entry: DirEntry, maxDimension?: number) => string | undefined;
  getImageThumbnailPlaceholder: (entry: DirEntry, maxDimension?: number) => string | undefined;
  shouldShowImageThumbnailFallback: (entry: DirEntry, maxDimension?: number) => boolean;
  cancelImageThumbnail: (entry: DirEntry, maxDimension?: number) => void;
  getVideoThumbnail: (entry: DirEntry) => string | undefined;
  cancelVideoThumbnail: (entry: DirEntry) => void;
  getShellThumbnail: (entry: DirEntry) => string | undefined;
  cancelShellThumbnail: (entry: DirEntry) => void;
  setEntriesContainerRef: (element: Element | ComponentPublicInstance | null) => void;
  setScrollViewportRef: (element: Element | ComponentPublicInstance | null) => void;
  handleVirtualScroll: (event: Event) => void;
  virtualRows: ComputedRef<FileBrowserVirtualRow[]>;
  visibleVirtualRows: ComputedRef<FileBrowserVirtualRow[]>;
  tabStopPath: ComputedRef<string | null>;
  activeGridSectionRow: ComputedRef<FileBrowserGridSectionVirtualRow | null>;
  virtualTotalSize: ComputedRef<number>;
  virtualOffsetY: ComputedRef<number>;
  virtualSpacerStyle: ComputedRef<Record<string, string>>;
  virtualWindowStyle: ComputedRef<Record<string, string>>;
  virtualGridColumnCount: ComputedRef<number>;

  onEntryMouseDown: (entry: DirEntry, event: MouseEvent) => void;
  onEntryMouseUp: (entry: DirEntry, event: MouseEvent) => void;
  handleEntriesContainerPointerDown: (event: PointerEvent) => void;
  increaseFileViewGaps: ComputedRef<boolean>;
  handleEntryFocus: (entry: DirEntry, event: FocusEvent) => void;
  handleEntryContextMenu: (entry: DirEntry) => void;
  handleBackgroundContextMenu: () => void;
  closeContextMenu: () => void;
  onContextMenuAction: (action: ContextMenuAction) => void;
  openProperties: (entries: DirEntry[]) => Promise<void>;
  createLinksForEntries: (entries: DirEntry[], linkKind: LinkCreationKind, destinationPath?: string) => Promise<boolean>;
  openOpenWithDialog: (entries: DirEntry[]) => void;
  openNewItemDialog: (type: 'file' | 'directory', targetPaths?: string[]) => void;
  unlockCurrentArchive: () => Promise<void>;
  navigateToPath: (path: string) => Promise<void>;
  navigateToHome: () => void | Promise<void>;

  refresh: () => void;

  requestFocusEntryAfterRefresh: (parentDirectoryPath: string, entryPath: string) => void;

  entryDescription?: (entry: DirEntry) => string | undefined;
  requestConflictResolution: (
    loadConflicts: () => Promise<ConflictItem[]>,
  ) => Promise<ConflictResolutionPayload | null | undefined>;
  requestArchiveEncoding: (detectedEncoding?: string) => Promise<{ encoding: string | undefined } | null>;
}

export const FILE_BROWSER_CONTEXT_KEY: InjectionKey<FileBrowserContext> = Symbol('FileBrowserContext');

export function provideFileBrowserContext(context: FileBrowserContext): void {
  provide(FILE_BROWSER_CONTEXT_KEY, context);
}

export function useFileBrowserContext(): FileBrowserContext {
  const context = inject(FILE_BROWSER_CONTEXT_KEY);

  if (!context) {
    throw new Error('useFileBrowserContext must be used within a FileBrowser component that provides the context');
  }

  return context;
}
