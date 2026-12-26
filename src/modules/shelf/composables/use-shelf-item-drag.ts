// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed } from 'vue';
import { useDragActivation } from '@/composables/use-drag-activation';
import { useFileBrowserDragSession } from '@/modules/navigator/components/file-browser/composables/use-file-browser-drag-session';
import type { DirEntry } from '@/types/dir-entry';
import type { CopyMoveOperationType } from '@/utils/copy-move-operation';

const SHELF_DRAG_SOURCE_ID = -2;

export function useShelfItemDragActive() {
  const dragSession = useFileBrowserDragSession();
  return computed(() => dragSession.dragState.value.isActive
    && dragSession.isActiveForSource(SHELF_DRAG_SOURCE_ID));
}

export function useShelfItemDrag(
  transferEntries: (entries: DirEntry[], destinationPath: string, operation: CopyMoveOperationType) => Promise<void>,
) {
  const dragSession = useFileBrowserDragSession();
  const { trackDragActivation } = useDragActivation();

  function handleItemMouseDown(event: MouseEvent, getDragEntries: () => DirEntry[]) {
    if (event.button !== 0 || (event.target as Element | null)?.closest('button')) {
      return;
    }

    event.preventDefault();
    trackDragActivation(event, (moveEvent) => {
      const items = getDragEntries();

      if (items.length > 0) {
        dragSession.startDragSession({
          sourcePaneId: SHELF_DRAG_SOURCE_ID,
          items,
          operationType: moveEvent.shiftKey ? 'copy' : 'move',
          cursorX: moveEvent.clientX,
          cursorY: moveEvent.clientY,
          dropHandler: transferEntries,
        });
      }

      return true;
    });
  }

  return { handleItemMouseDown };
}
