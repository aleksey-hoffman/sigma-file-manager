<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { ScrollAreaRoot, ScrollAreaViewport } from 'reka-ui';
import { CopyIcon, ShieldIcon, TriangleAlertIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import FileUnlockPathText from '@/modules/file-unlock/components/file-unlock-path-text.vue';
import { ScrollBar } from '@/components/ui/scroll-area';
import { useVerticalVirtualList } from '@/composables/use-vertical-virtual-list';
import { useFailedItemsStore, type FailedItem } from '@/stores/runtime/failed-items';
import { copyTextWithToast } from '@/utils/copy-text-with-toast';
import { getPathDisplayValue } from '@/utils/normalize-path';

const ROW_HEIGHT_PX = 48;

const { t } = useI18n();
const failedItemsStore = useFailedItemsStore();

const items = computed(() => failedItemsStore.failedItems.items);
const {
  visibleItems,
  spacerStyle,
  windowStyle,
  setScrollViewportRef,
  handleScroll,
} = useVerticalVirtualList<FailedItem>({
  items,
  getItemSize: () => ROW_HEIGHT_PX,
});

const description = computed(() => {
  const { count } = failedItemsStore.failedItems;
  const summary = t('failedItems.count', count);

  return items.value.length < count
    ? `${summary} · ${t('failedItems.firstShown', { count: items.value.length.toLocaleString() })}`
    : summary;
});

function handleOpenChange(open: boolean) {
  if (!open) {
    failedItemsStore.close();
  }
}

function focusList(event: Event) {
  event.preventDefault();

  if (event.target instanceof HTMLElement) {
    event.target.querySelector<HTMLElement>('.sigma-ui-scroll-area__viewport')?.focus();
  }
}

function retry() {
  failedItemsStore.close();
  failedItemsStore.failedItems.retryAsAdministrator?.();
}

function copyList() {
  const text = items.value
    .map(item => [getPathDisplayValue(item.path), item.reason].filter(Boolean).join('\t'))
    .join('\n');
  void copyTextWithToast(text, t('failedItems.listCopied'), '');
}
</script>

<template>
  <Dialog
    :open="failedItemsStore.isOpen"
    @update:open="handleOpenChange"
  >
    <DialogContent
      class="failed-items-dialog"
      @open-auto-focus="focusList"
    >
      <DialogHeader>
        <DialogTitle class="failed-items-dialog__title">
          <TriangleAlertIcon :size="18" />
          {{ t('failedItems.title') }}
        </DialogTitle>
        <DialogDescription>{{ description }}</DialogDescription>
      </DialogHeader>

      <ScrollAreaRoot class="sigma-ui-scroll-area failed-items-dialog__list">
        <ScrollAreaViewport
          :ref="setScrollViewportRef"
          class="sigma-ui-scroll-area__viewport"
          tabindex="0"
          @scroll.passive="handleScroll"
        >
          <div
            role="list"
            :aria-label="t('failedItems.title')"
            :style="spacerStyle"
          >
            <div
              role="presentation"
              :style="windowStyle"
            >
              <div
                v-for="{ item, index, size } in visibleItems"
                :key="index"
                class="failed-items-dialog__item"
                role="listitem"
                :aria-posinset="index + 1"
                :aria-setsize="items.length"
                :style="{ height: `${size}px` }"
              >
                <FileUnlockPathText
                  v-if="item.path"
                  class="failed-items-dialog__path"
                  :title="getPathDisplayValue(item.path)"
                  :text="getPathDisplayValue(item.path)"
                />
                <span
                  class="failed-items-dialog__reason"
                  :title="item.reason"
                >{{ item.reason }}</span>
              </div>
            </div>
          </div>
        </ScrollAreaViewport>
        <ScrollBar orientation="vertical" />
      </ScrollAreaRoot>

      <DialogFooter>
        <Button
          variant="outline"
          @click="copyList"
        >
          <CopyIcon :size="14" />
          {{ t('failedItems.copyList') }}
        </Button>
        <Button
          v-if="failedItemsStore.failedItems.retryAsAdministrator"
          variant="outline"
          @click="retry"
        >
          <ShieldIcon :size="14" />
          {{ t('failedItems.retryAsAdministrator') }}
        </Button>
        <Button @click="failedItemsStore.close">
          {{ t('common.close') }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>

<style>
.failed-items-dialog.sigma-ui-dialog-content {
  max-width: 640px;
  max-height: min(720px, calc(100vh - 64px));
  grid-template-columns: minmax(0, 1fr);
  grid-template-rows: auto minmax(0, 1fr) auto;
}

.failed-items-dialog__title {
  display: flex;
  align-items: center;
  gap: 8px;
}

.failed-items-dialog__list {
  display: flex;
  min-height: 0;
  flex-direction: column;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-sm);
}

.failed-items-dialog__list:has(.sigma-ui-scroll-area__viewport:focus-visible) {
  border-color: hsl(var(--ring));
}

.failed-items-dialog__item {
  display: flex;
  box-sizing: border-box;
  flex-direction: column;
  justify-content: center;
  padding: 0 12px;
  border-bottom: 1px solid hsl(var(--border) / 50%);
  gap: 2px;
  user-select: text;
}

.failed-items-dialog__path {
  font-size: 13px;
}

.failed-items-dialog__reason {
  overflow: hidden;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
