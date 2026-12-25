<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  DialogFooter,
} from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { getPathDisplayValue } from '@/utils/normalize-path';

const props = defineProps<{
  open: boolean;
  paths: string[];
  protectedItems?: boolean;
  trashUnavailable?: boolean;
  title?: string;
  itemCount?: number;
  note?: string;
  confirmText?: string;
}>();

const emit = defineEmits<{
  'update:open': [boolean];
  'confirm': [];
}>();

const { t } = useI18n();

const MAX_VISIBLE_PATHS = 4;

const dialogTitle = computed(() => {
  if (props.protectedItems) {
    return t('fileBrowser.deleteDialog.protectedTitle');
  }

  return props.title ?? t('fileBrowser.deleteDialog.title');
});

const singlePathDisplay = computed(() => {
  if (props.paths.length !== 1) {
    return '';
  }

  return getPathDisplayValue(props.paths[0]);
});

const bodyPrimaryMultiple = computed(() => {
  const count = props.itemCount ?? props.paths.length;

  if (count === 0 || props.paths.length === 1) {
    return '';
  }

  return t('fileBrowser.deleteDialog.description', {
    count,
  });
});

function onRequestClose() {
  emit('update:open', false);
}

function onConfirm() {
  emit('confirm');
}
</script>

<template>
  <Dialog
    :open="props.open"
    @update:open="emit('update:open', $event)"
  >
    <DialogContent
      :key="String(protectedItems)"
      class="delete-confirm-dialog"
    >
      <DialogHeader>
        <DialogTitle>{{ dialogTitle }}</DialogTitle>
        <DialogDescription
          v-if="protectedItems"
          class="delete-confirm-dialog__body"
        >
          <span>{{ t('fileBrowser.deleteDialog.protectedDescription') }}</span>
          <code
            v-for="path in paths.slice(0, MAX_VISIBLE_PATHS)"
            :key="path"
            class="delete-confirm-dialog__path"
          >{{ getPathDisplayValue(path) }}</code>
          <span v-if="paths.length > MAX_VISIBLE_PATHS">
            {{ t('topLevelConflictDialog.moreItems', paths.length - MAX_VISIBLE_PATHS) }}
          </span>
        </DialogDescription>
        <DialogDescription
          v-else
          class="delete-confirm-dialog__body"
        >
          <span
            v-if="props.paths.length === 1"
            class="delete-confirm-dialog__primary"
          >
            <i18n-t
              keypath="fileBrowser.deleteDialog.descriptionSingle"
              tag="span"
            >
              <template #path>
                <code class="delete-confirm-dialog__path">{{ singlePathDisplay }}</code>
              </template>
            </i18n-t>
          </span>
          <span
            v-else
            class="delete-confirm-dialog__primary"
          >{{ bodyPrimaryMultiple }}</span>
          <span v-if="trashUnavailable">{{ t('fileBrowser.deleteDialog.trashUnavailable') }}</span>
          <span v-if="note">{{ note }}</span>
          <span class="delete-confirm-dialog__secondary">{{ t('fileBrowser.deleteDialog.confirm') }}</span>
        </DialogDescription>
      </DialogHeader>
      <DialogFooter class="delete-confirm-dialog__footer">
        <Button
          variant="outline"
          @click="onRequestClose"
        >
          {{ t('common.cancel') }}
        </Button>
        <Button
          variant="destructive"
          @click="onConfirm"
        >
          {{ confirmText ?? t('fileBrowser.actions.delete') }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>

<style scoped>
.delete-confirm-dialog__body {
  display: flex;
  max-height: 50vh;
  flex-direction: column;
  gap: 0.75rem;
  overflow-y: auto;
}

.delete-confirm-dialog__primary {
  color: hsl(var(--foreground));
}

.delete-confirm-dialog__path {
  padding: 0.125rem 0.375rem;
  border-radius: var(--radius-sm);
  background-color: hsl(var(--muted));
  font-family: var(--font-mono);
  font-size: 0.875em;
  overflow-wrap: anywhere;
}

.delete-confirm-dialog__secondary {
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
}

.delete-confirm-dialog :deep(.delete-confirm-dialog__footer) {
  width: 100%;
  align-items: flex-end;
  gap: 0.5rem;
}
</style>
