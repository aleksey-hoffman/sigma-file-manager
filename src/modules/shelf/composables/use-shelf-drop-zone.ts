// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  computed,
  onBeforeUnmount,
  onMounted,
  ref,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { storeToRefs } from 'pinia';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import {
  isPointInItemDropTarget,
  registerItemDropTarget,
  type ItemDropTarget,
} from '@/composables/use-drop-target-registry';
import { useVirtualFilesDrag } from '@/composables/use-virtual-files-drag';
import { useFileBrowserDragSession } from '@/modules/navigator/components/file-browser/composables/use-file-browser-drag-session';
import { useDropOverlayStore } from '@/stores/runtime/drop-overlay';
import { useShelfStore } from '@/stores/runtime/shelf';
import { toLogicalPosition } from '@/utils/drag-position';
import { useShelfItemDragActive } from './use-shelf-item-drag';

export function useShelfDropZone(elementRef: ItemDropTarget['elementRef']) {
  const { t } = useI18n();
  const shelfStore = useShelfStore();
  const { isBackgroundManagerOpen } = storeToRefs(useDropOverlayStore());
  const { dragState } = useFileBrowserDragSession();
  const { getVirtualFileCount } = useVirtualFilesDrag();
  const isShelfItemDragActive = useShelfItemDragActive();
  const isExternalDragActive = ref(false);
  const externalItemCount = ref(0);
  const isExternalDragOver = ref(false);
  let unlistenDragDrop: (() => void) | null = null;
  let isUnmounted = false;

  const target: ItemDropTarget = {
    elementRef,
    canDrop: items => !isShelfItemDragActive.value && shelfStore.canAdd(items),
    getLabel,
    onDrop: items => void shelfStore.addEntries(items),
  };

  const itemCount = computed(() => {
    if (externalItemCount.value > 0) {
      return externalItemCount.value;
    }

    const { isActive, items } = dragState.value;
    return isActive && target.canDrop(items) ? items.length : 0;
  });
  const isDragActive = computed(() => isExternalDragActive.value || dragState.value.isActive);
  const isReceiving = computed(() => itemCount.value > 0);
  const isOver = computed(() => isExternalDragOver.value || Boolean(dragState.value.itemDropLabel));

  function getLabel(count: number): string {
    return t('shelf.addItems', count);
  }

  function updateIsExternalDragOver(physicalPosition: {
    x: number;
    y: number;
  }) {
    const { x, y } = toLogicalPosition(physicalPosition.x, physicalPosition.y);
    isExternalDragOver.value = externalItemCount.value > 0 && isPointInItemDropTarget(target, x, y);
  }

  function resetExternalDrag() {
    isExternalDragActive.value = false;
    externalItemCount.value = 0;
    isExternalDragOver.value = false;
  }

  const unregisterDropTarget = registerItemDropTarget(target);

  onMounted(async () => {
    const unlisten = await getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (isBackgroundManagerOpen.value) {
        return;
      }

      switch (payload.type) {
        case 'enter':
          isExternalDragActive.value = true;
          // Files that exist only inside another app are staged in a temporary folder and removed after the drop.
          externalItemCount.value = getVirtualFileCount() > 0 ? 0 : payload.paths.length;
          updateIsExternalDragOver(payload.position);
          break;
        case 'over':
          updateIsExternalDragOver(payload.position);
          break;

        case 'drop': {
          updateIsExternalDragOver(payload.position);
          const isDroppedHere = isExternalDragOver.value;
          resetExternalDrag();

          if (isDroppedHere) {
            void shelfStore.addPaths(payload.paths);
          }

          break;
        }

        case 'leave':
          resetExternalDrag();
          break;
      }
    });

    if (isUnmounted) {
      unlisten();
    }
    else {
      unlistenDragDrop = unlisten;
    }
  });

  onBeforeUnmount(() => {
    isUnmounted = true;
    unregisterDropTarget();
    unlistenDragDrop?.();
  });

  return {
    itemCount,
    isDragActive,
    isReceiving,
    isOver,
    isExternalDragOver,
    getLabel,
  };
}
