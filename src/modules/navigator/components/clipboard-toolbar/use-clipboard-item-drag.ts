// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed } from 'vue';
import type { DirEntry } from '@/types/dir-entry';
import { useDragActivation } from '@/composables/use-drag-activation';
import { useFileBrowserDragSession } from '@/modules/navigator/components/file-browser/composables/use-file-browser-drag-session';
import { useClipboardStore } from '@/stores/runtime/clipboard';
import type { ClipboardToolbarItem } from './clipboard-toolbar-items';

export const CLIPBOARD_ITEM_DRAG_SOURCE_ID = -1;

export function useClipboardItemDragActive() {
  const dragSession = useFileBrowserDragSession();
  return computed(() => dragSession.dragState.value.isActive
    && dragSession.isActiveForSource(CLIPBOARD_ITEM_DRAG_SOURCE_ID));
}

function createSystemImageDragEntry(name: string, path: string): DirEntry {
  return {
    name,
    ext: 'png',
    path,
    size: 0,
    item_count: null,
    modified_time: 0,
    accessed_time: 0,
    created_time: 0,
    mime: 'image/png',
    is_file: true,
    is_dir: false,
    is_symlink: false,
    is_hidden: false,
    link_type: null,
    link_target: null,
    link_status: null,
    hard_link_count: null,
  };
}

export function useClipboardItemDrag(
  transferItemTo: (item: ClipboardToolbarItem, destinationPath: string) => Promise<void>,
) {
  const dragSession = useFileBrowserDragSession();
  const clipboardStore = useClipboardStore();
  const isDraggingItem = useClipboardItemDragActive();
  const { trackDragActivation } = useDragActivation();

  function getDragEntry(item: ClipboardToolbarItem): DirEntry | null {
    if (item.entry) {
      return item.entry;
    }

    const savedImagePath = clipboardStore.clipboardImage?.tempPath;

    if (!savedImagePath) {
      return null;
    }

    return createSystemImageDragEntry(item.name, savedImagePath);
  }

  function handleItemMouseDown(item: ClipboardToolbarItem, event: MouseEvent) {
    if (event.button !== 0 || (event.target as Element | null)?.closest('button')) {
      return;
    }

    event.preventDefault();
    trackDragActivation(event, moveEvent => startItemDrag(item, moveEvent));
  }

  function startItemDrag(item: ClipboardToolbarItem, event: MouseEvent): boolean {
    const dragEntry = getDragEntry(item);

    if (!dragEntry) {
      clipboardStore.ensureSystemClipboardImageSaved();
      return false;
    }

    const itemOperationType = item.kind === 'system-image' || !clipboardStore.isMoveOperation
      ? 'copy'
      : 'move';

    dragSession.startDragSession({
      sourcePaneId: CLIPBOARD_ITEM_DRAG_SOURCE_ID,
      items: [dragEntry],
      operationType: itemOperationType,
      lockedOperationType: itemOperationType,
      cursorX: event.clientX,
      cursorY: event.clientY,
      dropHandler: (_items, destinationPath) => transferItemTo(item, destinationPath),
    });

    return true;
  }

  return {
    isDraggingItem,
    handleItemMouseDown,
  };
}
