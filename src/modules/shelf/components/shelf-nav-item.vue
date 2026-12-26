<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, provide, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { PopoverAnchor } from 'reka-ui';
import { InboxIcon } from '@lucide/vue';
import { CONTEXT_MENU_OPEN_COUNT_KEY } from '@/components/dir-entry-interactive';
import { Popover } from '@/components/ui/popover';
import NavSidebarButton from '@/modules/nav-sidebar/components/nav-sidebar-button.vue';
import FileBrowserConflictDialog from '@/modules/navigator/components/file-browser/file-browser-conflict-dialog.vue';
import FileBrowserTopLevelConflictDialog from '@/modules/navigator/components/file-browser/file-browser-top-level-conflict-dialog.vue';
import { useShelfStore } from '@/stores/runtime/shelf';
import { useShortcutsStore } from '@/stores/runtime/shortcuts';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { isDialogOpened } from '@/utils/dom-interaction-state';
import { useShelfDropZone } from '../composables/use-shelf-drop-zone';
import { useShelfTransfer } from '../composables/use-shelf-transfer';
import ShelfPanel from './shelf-panel.vue';

const MAX_BADGE_COUNT = 99;
const MAX_DROPPED_COUNT = 999;

const { t } = useI18n();
const shelfStore = useShelfStore();
const shortcutsStore = useShortcutsStore();
const userStatsStore = useUserStatsStore();
const zoneRef = ref<HTMLElement | null>(null);
const slotRef = ref<HTMLElement | null>(null);
const isPinned = ref(false);
const contextMenuOpenCount = ref(0);
provide(CONTEXT_MENU_OPEN_COUNT_KEY, contextMenuOpenCount);

const {
  itemCount: droppedItemCount,
  isDragActive,
  isReceiving,
  isOver,
  isExternalDragOver,
  getLabel,
} = useShelfDropZone(zoneRef);

const {
  transferEntries,
  conflictDialogState,
  handleConflictResolution,
  handleConflictCancel,
  topLevelNameConflictDialogState,
  handleTopLevelNameConflictRename,
  handleTopLevelNameConflictMerge,
  handleTopLevelNameConflictCancel,
} = useShelfTransfer();

const shelfCount = computed(() => userStatsStore.shelf.length);
const badgeLabel = computed(() => shelfCount.value > MAX_BADGE_COUNT ? `${MAX_BADGE_COUNT}+` : String(shelfCount.value));
const droppedCountLabel = computed(() => droppedItemCount.value > MAX_DROPPED_COUNT
  ? `${MAX_DROPPED_COUNT}+`
  : `+${droppedItemCount.value}`);

function handleInteractOutside(event: CustomEvent<{ originalEvent: Event }>) {
  const interactionTarget = event.detail.originalEvent.target as Element | null;

  if (
    isPinned.value
    || contextMenuOpenCount.value > 0
    || isDialogOpened()
    || slotRef.value?.contains(interactionTarget)
    || interactionTarget?.closest('[data-sonner-toaster]')
  ) {
    event.preventDefault();
  }
}
</script>

<template>
  <div
    ref="zoneRef"
    class="shelf-nav-item"
  >
    <Popover v-model:open="shelfStore.isPanelOpen">
      <PopoverAnchor as-child>
        <div
          ref="slotRef"
          class="shelf-nav-item__slot"
        >
          <NavSidebarButton
            :icon="InboxIcon"
            :title="t('shelf.title')"
            :shortcut="shortcutsStore.getShortcutLabel('toggleShelf')"
            :is-active="shelfStore.isPanelOpen"
            :aria-label="t('shelf.title')"
            :aria-expanded="shelfStore.isPanelOpen"
            aria-haspopup="dialog"
            data-e2e-shelf-button
            @click="shelfStore.togglePanel"
          />
          <span
            v-if="shelfCount > 0 && !isReceiving"
            :key="shelfCount"
            class="shelf-nav-item__badge"
            aria-hidden="true"
          >{{ badgeLabel }}</span>
        </div>
      </PopoverAnchor>
      <ShelfPanel
        v-model:pinned="isPinned"
        :transfer-entries="transferEntries"
        :is-drag-active="isDragActive"
        @interact-outside="handleInteractOutside"
      />
    </Popover>
    <Transition name="shelf-nav-item-zone">
      <div
        v-if="isReceiving"
        class="shelf-nav-item__zone"
        :class="{ 'shelf-nav-item__zone--over': isOver }"
      >
        <span
          class="shelf-nav-item__zone-count"
          dir="ltr"
        >{{ droppedCountLabel }}</span>
        <InboxIcon
          :size="18"
          class="shelf-nav-item__zone-icon"
        />
        <span
          v-if="isExternalDragOver"
          class="shelf-nav-item__zone-label"
        >{{ getLabel(droppedItemCount) }}</span>
      </div>
    </Transition>
  </div>

  <FileBrowserConflictDialog
    v-model:open="conflictDialogState.isOpen"
    :conflicts="conflictDialogState.conflicts"
    :operation-type="conflictDialogState.operationType || 'copy'"
    :is-checking-conflicts="conflictDialogState.isCheckingConflicts"
    @resolve="handleConflictResolution"
    @cancel="handleConflictCancel"
  />
  <FileBrowserTopLevelConflictDialog
    v-model:open="topLevelNameConflictDialogState.isOpen"
    :conflicts="topLevelNameConflictDialogState.conflicts"
    @rename="handleTopLevelNameConflictRename"
    @merge="handleTopLevelNameConflictMerge"
    @cancel="handleTopLevelNameConflictCancel"
  />
</template>

<style scoped>
.shelf-nav-item {
  position: relative;
  display: flex;
  min-height: 36px;
  flex: 1 0 auto;
  flex-direction: column;
  align-items: center;
  justify-content: flex-end;
  padding: 4px;
}

.shelf-nav-item__slot {
  position: relative;
}

.shelf-nav-item__badge {
  position: absolute;
  top: -5px;
  display: flex;
  min-width: 15px;
  height: 15px;
  align-items: center;
  justify-content: center;
  padding: 0 4px;
  border-radius: 8px;
  animation: sigma-ui-fade-in-scale var(--motion-standard) var(--motion-ease);
  background-color: hsl(var(--primary));
  color: hsl(var(--primary-foreground));
  font-size: 9.5px;
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  inset-inline-end: -6px;
  line-height: 1;
  pointer-events: none;
}

.shelf-nav-item__zone {
  position: absolute;
  z-index: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  border: 1px dashed hsl(var(--primary) / 55%);
  border-radius: var(--radius-sm);
  background-color: hsl(var(--background-2));
  color: hsl(var(--primary));
  inset: 2px 4px;
  pointer-events: none;
  transition:
    background-color var(--motion-quick) var(--motion-ease),
    border-color var(--motion-quick) var(--motion-ease);
}

.shelf-nav-item__zone--over {
  border-color: hsl(var(--primary));
  background-color: color-mix(in srgb, hsl(var(--primary)) 18%, hsl(var(--background-2)));
}

.shelf-nav-item__zone-count {
  margin-bottom: 4px;
  font-size: 12px;
  font-variant-numeric: tabular-nums;
  font-weight: 600;
  line-height: 1.2;
}

.shelf-nav-item__zone-label {
  position: absolute;
  top: 50%;
  padding: 6px 10px;
  border: 1px solid hsl(var(--primary) / 30%);
  border-radius: var(--radius-sm);
  background-color: hsl(var(--popover));
  color: hsl(var(--popover-foreground));
  font-size: 12px;
  font-weight: 500;
  inset-inline-start: calc(100% + 10px);
  transform: translateY(-50%);
  white-space: nowrap;
}

.shelf-nav-item-zone-enter-active,
.shelf-nav-item-zone-leave-active {
  transition: opacity var(--motion-quick) var(--motion-ease);
}

.shelf-nav-item-zone-enter-from,
.shelf-nav-item-zone-leave-to {
  opacity: 0;
}

@media (height <= 460px) {
  .shelf-nav-item__zone-icon {
    display: none;
  }

  .shelf-nav-item__zone-count {
    margin-bottom: 0;
  }
}
</style>
