<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { useRouter } from 'vue-router';
import { useEventListener } from '@vueuse/core';
import {
  BrushCleaningIcon,
  InboxIcon,
  PinIcon,
  PinOffIcon,
  SearchIcon,
} from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { PopoverContent } from '@/components/ui/popover';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useDirEntryActions } from '@/composables/use-dir-entry-actions';
import { useTextDirection } from '@/composables/use-text-direction';
import {
  CLIPBOARD_ITEM_PREVIEW_SIZE,
  MAX_VISIBLE_CLIPBOARD_ITEMS,
} from '@/modules/navigator/components/clipboard-toolbar/clipboard-toolbar-items';
import DeleteConfirmDialog from '@/modules/navigator/components/file-browser/delete-confirm-dialog.vue';
import { useEntryImagePreview } from '@/modules/navigator/composables/use-entry-image-preview';
import { useShelfStore } from '@/stores/runtime/shelf';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import type { DirEntry } from '@/types/dir-entry';
import type { CopyMoveOperationType } from '@/utils/copy-move-operation';
import { isInputFieldActive } from '@/utils/dom-interaction-state';
import { openNavigatorContainingDirectory } from '@/utils/open-navigator-directory';
import { useShelfEntries, type ShelfEntry } from '../composables/use-shelf-entries';
import { useShelfItemDrag } from '../composables/use-shelf-item-drag';
import { useShelfSelection } from '../composables/use-shelf-selection';
import ShelfActionBar from './shelf-action-bar.vue';
import ShelfItemActions from './shelf-item-actions.vue';
import ShelfItemCard from './shelf-item-card.vue';

const FILTER_MIN_ITEMS = 8;

const props = defineProps<{
  transferEntries: (entries: DirEntry[], destinationPath: string, operation: CopyMoveOperationType) => Promise<void>;
  isDragActive: boolean;
}>();

const emit = defineEmits<{
  interactOutside: [event: CustomEvent<{ originalEvent: Event }>];
}>();

const isPinned = defineModel<boolean>('pinned', { required: true });

const { t } = useI18n();
const router = useRouter();
const shelfStore = useShelfStore();
const userStatsStore = useUserStatsStore();
const { inlineEndSide } = useTextDirection();
const { handleContextMenuAction, deleteConfirm } = useDirEntryActions();
const {
  getImagePreviewSrc,
  shouldShowImageFallback,
  cancelImagePreviews,
} = useEntryImagePreview(CLIPBOARD_ITEM_PREVIEW_SIZE);
const { shelfEntries } = useShelfEntries(() => shelfStore.isPanelOpen);
const { handleItemMouseDown } = useShelfItemDrag(props.transferEntries);

const bodyRef = ref<HTMLElement | null>(null);
const filterQuery = ref('');
const isFilterShown = computed(() => shelfEntries.value.length >= FILTER_MIN_ITEMS || Boolean(filterQuery.value));

const matchingEntries = computed(() => {
  const normalizedQuery = filterQuery.value.trim().toLowerCase();

  return normalizedQuery
    ? shelfEntries.value.filter(shelfEntry => shelfEntry.path.toLowerCase().includes(normalizedQuery))
    : shelfEntries.value;
});
const displayedEntries = computed(() => matchingEntries.value.slice(0, MAX_VISIBLE_CLIPBOARD_ITEMS));
const hiddenEntryCount = computed(() => matchingEntries.value.length - displayedEntries.value.length);

const {
  selectedPaths,
  hasSelection,
  areAllVisibleSelected,
  toggle,
  toggleAll,
  selectAll,
  clearSelection,
} = useShelfSelection(
  () => matchingEntries.value.map(shelfEntry => shelfEntry.path),
  () => shelfEntries.value.map(shelfEntry => shelfEntry.path),
);

const selectedEntries = computed(() => shelfEntries.value.filter(shelfEntry => selectedPaths.value.has(shelfEntry.path)));
const targetEntries = computed(() => hasSelection.value ? selectedEntries.value : matchingEntries.value);
const availableTargetEntries = computed(() => getAvailableEntries(targetEntries.value));
const targetLabel = computed(() => hasSelection.value
  ? t('common.selectedItemCount', targetEntries.value.length)
  : t('common.itemCount', targetEntries.value.length));

function getAvailableEntries(entries: ShelfEntry[]): DirEntry[] {
  return entries.filter(shelfEntry => !shelfEntry.isMissing).map(shelfEntry => shelfEntry.entry);
}

function getEntriesActedOnWith(shelfEntry: ShelfEntry): DirEntry[] {
  return getAvailableEntries(selectedPaths.value.has(shelfEntry.path) ? selectedEntries.value : [shelfEntry]);
}

function transferTargets(destinationPath: string, operation: CopyMoveOperationType) {
  void props.transferEntries(availableTargetEntries.value, destinationPath, operation);
}

function removeEntries(entries: ShelfEntry[]) {
  void shelfStore.removeWithUndo(entries.map(shelfEntry => shelfEntry.path));
}

function handlePanelKeydown(event: KeyboardEvent): boolean {
  const isCommand = event.ctrlKey || event.metaKey;

  if (isCommand && event.code === 'KeyA') {
    selectAll();
  }
  else if (isCommand && event.code === 'KeyC') {
    if (availableTargetEntries.value.length > 0) {
      handleContextMenuAction('copy', availableTargetEntries.value);
    }
  }
  else if (event.key === 'Delete') {
    removeEntries(selectedEntries.value);
  }
  else if (event.key === 'Escape' && hasSelection.value && !props.isDragActive) {
    clearSelection();
  }
  else {
    return false;
  }

  return true;
}

// Shortcuts are handled while the event goes down to the document, so the panel has to act before that.
useEventListener(window, 'keydown', (event) => {
  if (!document.activeElement?.closest('.shelf-panel') || isInputFieldActive()) {
    return;
  }

  if (handlePanelKeydown(event)) {
    event.preventDefault();
    event.stopPropagation();
  }
}, { capture: true });

watch(() => shelfStore.isPanelOpen, (isOpen) => {
  if (!isOpen) {
    cancelImagePreviews(shelfEntries.value.map(shelfEntry => shelfEntry.entry));
    filterQuery.value = '';
    clearSelection();
  }
});
</script>

<template>
  <PopoverContent
    :side="inlineEndSide"
    align="end"
    :side-offset="12"
    :collision-padding="12"
    class="shelf-panel"
    :class="{
      'shelf-panel--dragging': props.isDragActive,
      'shelf-panel--pinned': isPinned,
    }"
    @open-auto-focus.prevent="bodyRef?.focus()"
    @interact-outside="emit('interactOutside', $event)"
  >
    <div
      ref="bodyRef"
      class="shelf-panel__body"
      tabindex="-1"
    >
      <div class="shelf-panel__header">
        <span class="shelf-panel__title">{{ t('shelf.title') }}</span>
        <Button
          v-if="shelfEntries.length > 0"
          variant="ghost"
          size="xs"
          class="shelf-panel__clear"
          @click="removeEntries(shelfEntries)"
        >
          <BrushCleaningIcon :size="14" />
          {{ t('shelf.clear') }}
        </Button>
        <Tooltip>
          <TooltipTrigger as-child>
            <Button
              variant="ghost"
              size="icon"
              class="shelf-panel__pin"
              :aria-label="t('shelf.keepOpen')"
              :aria-pressed="isPinned"
              @click="isPinned = !isPinned"
            >
              <PinOffIcon
                v-if="isPinned"
                :size="14"
              />
              <PinIcon
                v-else
                :size="14"
              />
            </Button>
          </TooltipTrigger>
          <TooltipContent>{{ t('shelf.keepOpen') }}</TooltipContent>
        </Tooltip>
      </div>

      <div
        v-if="shelfEntries.length === 0"
        class="shelf-panel__empty"
      >
        <InboxIcon
          :size="28"
          class="shelf-panel__empty-icon"
        />
        <span class="shelf-panel__empty-title">{{ t('shelf.empty') }}</span>
        <span>{{ t('shelf.emptyDescription') }}</span>
      </div>

      <template v-else>
        <div
          v-if="isFilterShown"
          class="shelf-panel__filter"
        >
          <SearchIcon
            :size="15"
            class="shelf-panel__filter-icon"
          />
          <Input
            v-model="filterQuery"
            :placeholder="t('filter.placeholder')"
            class="shelf-panel__filter-input"
          />
        </div>
        <div class="shelf-panel__toolbar">
          <label class="shelf-panel__select-all">
            <Checkbox
              :model-value="areAllVisibleSelected || (hasSelection && 'indeterminate')"
              :aria-label="areAllVisibleSelected ? t('fileBrowser.deselectAll') : t('fileBrowser.selectAll')"
              @update:model-value="toggleAll"
            />
            <span>{{ targetLabel }}</span>
          </label>
          <ShelfItemActions
            :entries="availableTargetEntries"
            :removable-count="targetEntries.length"
            @action="handleContextMenuAction($event, availableTargetEntries)"
            @remove="removeEntries(targetEntries)"
          />
        </div>
        <ScrollArea class="shelf-panel__scroll-area">
          <div
            v-if="displayedEntries.length > 0"
            class="shelf-panel__list"
          >
            <ShelfItemCard
              v-for="shelfEntry in displayedEntries"
              :key="shelfEntry.path"
              :shelf-entry="shelfEntry"
              :is-selected="selectedPaths.has(shelfEntry.path)"
              :menu-entries="getEntriesActedOnWith(shelfEntry)"
              :preview-src="getImagePreviewSrc(shelfEntry.entry)"
              :show-image-fallback="shouldShowImageFallback(shelfEntry.entry)"
              @toggle="toggle(shelfEntry.path, $event)"
              @drag-mouse-down="handleItemMouseDown($event, () => getEntriesActedOnWith(shelfEntry))"
              @open-location="openNavigatorContainingDirectory(router, shelfEntry.path)"
              @remove="userStatsStore.removeFromShelf([shelfEntry.path])"
            />
          </div>
          <div
            v-else
            class="shelf-panel__note"
          >
            {{ t('common.noMatchingItems') }}
          </div>
          <div
            v-if="hiddenEntryCount > 0"
            class="shelf-panel__note"
          >
            {{ t('fileBrowser.itemCountWithHidden', { count: matchingEntries.length, hidden: hiddenEntryCount }) }}
          </div>
        </ScrollArea>
        <ShelfActionBar
          :entries="availableTargetEntries"
          @transfer="transferTargets"
        />
      </template>
    </div>
  </PopoverContent>

  <DeleteConfirmDialog
    :open="deleteConfirm.isOpen.value"
    :paths="deleteConfirm.pendingPaths.value"
    :protected-items="deleteConfirm.isProtected.value"
    :trash-unavailable="deleteConfirm.isTrashUnavailable.value"
    @update:open="deleteConfirm.handleOpenChange"
    @confirm="deleteConfirm.handleConfirm"
  />
</template>

<style>
.sigma-ui-popover-content.shelf-panel {
  width: 340px;
  max-width: calc(100vw - 72px);
  padding: 0;
  transition: opacity var(--motion-quick) var(--motion-ease);
}

.shelf-panel--dragging {
  opacity: 0.35;
}

/* Overrides the inline style that the context menu triggers set on the items. */
.shelf-panel--dragging *,
.shelf-panel--dragging,
[data-reka-popper-content-wrapper]:has(> .shelf-panel--dragging) {
  pointer-events: none !important;
}

.shelf-panel__body {
  display: flex;
  max-height: var(--reka-popover-content-available-height, 100vh);
  flex-direction: column;
  outline: none;
}

.shelf-panel__header {
  display: flex;
  align-items: center;
  padding: 8px 8px 4px 12px;
  gap: 4px;
}

.shelf-panel__title {
  flex: 1;
  font-size: 13px;
  font-weight: 600;
}

.sigma-ui-button.shelf-panel__clear {
  font-size: 12px;
}

.shelf-panel__pin {
  width: 28px;
  height: 28px;
}

.shelf-panel__filter {
  position: relative;
  display: flex;
  align-items: center;
  padding: 4px 8px;
}

.shelf-panel__filter-icon {
  position: absolute;
  z-index: 1;
  color: hsl(var(--muted-foreground));
  inset-inline-start: 18px;
  pointer-events: none;
}

.shelf-panel__filter-input.sigma-ui-input {
  height: 32px;
  box-shadow: none;
  font-size: 12px;
  padding-inline-start: 32px;
}

.shelf-panel__toolbar {
  display: flex;
  align-items: center;
  padding-block: 2px;
  padding-inline: 16px 8px;
}

.shelf-panel__select-all {
  display: flex;
  flex: 1;
  align-items: center;
  color: hsl(var(--muted-foreground));
  cursor: pointer;
  font-size: 12px;
  gap: 10px;
  user-select: none;
}

.shelf-panel__scroll-area {
  display: flex;
  min-height: 0;
  flex-direction: column;
}

.shelf-panel__scroll-area .sigma-ui-scroll-area__viewport {
  max-height: min(400px, 60vh);
}

.shelf-panel__list {
  display: flex;
  flex-direction: column;
  padding: 0 8px 8px;
  gap: 2px;
}

.shelf-panel__note {
  padding: 8px 12px;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  text-align: center;
}

.shelf-panel__empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 20px 28px 28px;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  gap: 6px;
  line-height: 1.45;
  text-align: center;
}

.shelf-panel__empty-icon {
  opacity: 0.6;
}

.shelf-panel__empty-title {
  color: hsl(var(--foreground));
  font-size: 13px;
  font-weight: 500;
}
</style>
