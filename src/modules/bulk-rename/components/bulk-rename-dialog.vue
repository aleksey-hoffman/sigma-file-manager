<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useEventListener } from '@vueuse/core';
import {
  computed, nextTick, ref, toRef, useTemplateRef, watch,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { PlusIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { renameEntries } from '@/composables/rename-entries';
import { useBulkRenameStore } from '@/stores/runtime/bulk-rename';
import { useOperationHistoryStore } from '@/stores/runtime/operation-history';
import { useBulkRename } from '../composables/use-bulk-rename';
import { RULE_ICONS } from '../rule-icons';
import type { RenameRuleType } from '../types';
import BulkRenamePreview from './bulk-rename-preview.vue';
import BulkRenameRuleCard from './bulk-rename-rule-card.vue';

const RULE_TYPES = Object.keys(RULE_ICONS) as RenameRuleType[];

const { t } = useI18n();
const bulkRenameStore = useBulkRenameStore();
const {
  rules,
  ruleErrors,
  order,
  rows,
  changedCount,
  problemCount,
  hasSeveralFolders,
  isReadingDisk,
  update,
  readDisk,
  addRule,
  removeRule,
  moveRule,
  setIncluded,
  reset,
  getRenames,
} = useBulkRename(toRef(bulkRenameStore, 'entries'));

const rulesRef = useTemplateRef<HTMLElement>('rules-list');
const previewRef = useTemplateRef<InstanceType<typeof BulkRenamePreview>>('preview');
const isSubmitting = ref(false);

const canRename = computed(() => (
  ruleErrors.value.size === 0 && problemCount.value === 0 && changedCount.value > 0
));

const statusText = computed(() => {
  if (ruleErrors.value.size > 0) {
    return t('bulkRename.fixRule');
  }

  if (problemCount.value > 0) {
    return t('bulkRename.problemCount', problemCount.value);
  }

  return changedCount.value > 0 ? '' : t('bulkRename.nothingChanges');
});

function handleOpenChange(open: boolean) {
  if (!open) {
    bulkRenameStore.close();
  }
}

function focusRule(index: number) {
  rulesRef.value
    ?.querySelectorAll('.bulk-rename-rule')
    .item(index)
    ?.querySelector<HTMLElement>('input, [role="combobox"]')
    ?.focus();
}

function focusFirstRule(event: Event) {
  event.preventDefault();
  focusRule(0);
}

async function handleAddRule(type: RenameRuleType) {
  addRule(type);
  await nextTick();
  focusRule(rules.value.length - 1);
}

async function submit() {
  if (isSubmitting.value) {
    return;
  }

  isSubmitting.value = true;

  try {
    // Files can come and go while the dialog is open.
    await readDisk();
    update();

    if (canRename.value && bulkRenameStore.isOpen) {
      bulkRenameStore.close();
      void renameEntries(getRenames());
    }
  }
  finally {
    isSubmitting.value = false;
  }
}

function handleRuleKeydown(event: KeyboardEvent) {
  if (event.key === 'Enter' && !event.isComposing && event.target instanceof HTMLInputElement) {
    event.preventDefault();
    update();

    if (canRename.value) {
      void submit();
    }
  }
}

watch(() => bulkRenameStore.isOpen, (isOpen) => {
  if (isOpen) {
    useOperationHistoryStore().hideToasts();
    reset();
    previewRef.value?.reset();
  }
}, { immediate: true });

useEventListener(window, 'focus', () => {
  if (bulkRenameStore.isOpen && !isReadingDisk.value) {
    void readDisk();
  }
});
</script>

<template>
  <Dialog
    :open="bulkRenameStore.isOpen"
    @update:open="handleOpenChange"
  >
    <DialogContent
      class="bulk-rename-dialog"
      @open-auto-focus="focusFirstRule"
    >
      <DialogHeader>
        <DialogTitle>{{ t('bulkRename.renameNItems', rows.length) }}</DialogTitle>
        <DialogDescription class="bulk-rename-dialog__description">
          {{ t('bulkRename.description') }}
        </DialogDescription>
      </DialogHeader>

      <div class="bulk-rename-dialog__body">
        <div
          ref="rules-list"
          class="bulk-rename-dialog__rules"
          @keydown="handleRuleKeydown"
        >
          <BulkRenameRuleCard
            v-for="(rule, index) in rules"
            :key="rule.id"
            v-model:rule="rules[index]"
            v-model:order="order"
            :error="ruleErrors.get(rule.id)"
            :is-first="index === 0"
            :is-last="index === rules.length - 1"
            @move="distance => moveRule(rule.id, distance)"
            @remove="removeRule(rule.id)"
          />
          <div
            class="bulk-rename-dialog__add"
            role="group"
            :aria-label="t('bulkRename.addRule')"
          >
            <span class="bulk-rename-dialog__add-label">{{ t('bulkRename.addRule') }}</span>
            <button
              v-for="type in RULE_TYPES"
              :key="type"
              type="button"
              class="bulk-rename-dialog__add-button"
              :data-rule-type="type"
              @click="handleAddRule(type)"
            >
              <PlusIcon :size="12" />
              {{ t(`bulkRename.rules.${type}`) }}
            </button>
          </div>
        </div>

        <BulkRenamePreview
          ref="preview"
          :rows="rows"
          :shows-folders="hasSeveralFolders"
          @set-included="setIncluded"
        />
      </div>

      <DialogFooter class="bulk-rename-dialog__footer">
        <div
          class="bulk-rename-dialog__status"
          :class="{ 'bulk-rename-dialog__status--error': ruleErrors.size > 0 || problemCount > 0 }"
          role="status"
        >
          {{ statusText }}
          <Button
            v-if="problemCount > 0 && ruleErrors.size === 0"
            variant="outline"
            size="xs"
            @click="previewRef?.showProblems()"
          >
            {{ t('bulkRename.showProblems') }}
          </Button>
        </div>
        <Button
          variant="outline"
          @click="bulkRenameStore.close"
        >
          {{ t('common.cancel') }}
        </Button>
        <Button
          class="bulk-rename-dialog__submit"
          :disabled="!canRename || isSubmitting"
          @click="submit"
        >
          {{ t('bulkRename.renameNItems', changedCount) }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>

<style>
.bulk-rename-dialog.sigma-ui-dialog-content {
  width: calc(100vw - 32px);
  max-width: 1080px;
  height: min(760px, calc(100vh - 64px));
  grid-template-columns: minmax(0, 1fr);
  grid-template-rows: auto minmax(0, 1fr) auto;
}

.bulk-rename-dialog__description {
  margin: 0;
}

.bulk-rename-dialog__body {
  display: grid;
  min-height: 0;
  gap: 16px;
  grid-template-columns: 340px minmax(0, 1fr);
  grid-template-rows: minmax(0, 1fr);
}

.bulk-rename-dialog__rules {
  display: flex;
  overflow: hidden auto;
  flex-direction: column;

  /* Room for the focus rings, which would be cut off otherwise. */
  padding: 3px;
  margin: -3px;
  gap: 8px;
  scrollbar-color: hsl(var(--border)) transparent;
  scrollbar-gutter: stable;
  scrollbar-width: thin;
}

.bulk-rename-dialog__add {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.bulk-rename-dialog__add-label {
  width: 100%;
  margin-top: 4px;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
}

.bulk-rename-dialog__add-button {
  display: flex;
  height: 28px;
  align-items: center;
  padding: 0 10px;
  border: 1px dashed hsl(var(--foreground) / 25%);
  border-radius: var(--radius-sm);
  font-size: 12px;
  gap: 4px;
}

.bulk-rename-dialog__add-button:hover {
  background-color: hsl(var(--foreground) / 6%);
}

.bulk-rename-dialog__add-button:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
}

.bulk-rename-dialog__footer {
  align-items: center;
  gap: 8px;
}

.bulk-rename-dialog__status {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-wrap: wrap;
  align-items: center;
  color: hsl(var(--muted-foreground));
  font-size: 13px;
  gap: 8px;
}

.bulk-rename-dialog__status--error {
  color: hsl(var(--destructive));
}

@media (width <= 760px) {
  .bulk-rename-dialog.sigma-ui-dialog-content {
    height: calc(100vh - 32px);
    padding: 16px;
  }

  .bulk-rename-dialog__body {
    gap: 12px;
    grid-template-columns: minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr) minmax(0, 1fr);
  }

  .bulk-rename-dialog__footer {
    flex-flow: row wrap;
    justify-content: flex-end;
  }
}

@media (height <= 520px) {
  .bulk-rename-dialog__description {
    display: none;
  }
}
</style>
