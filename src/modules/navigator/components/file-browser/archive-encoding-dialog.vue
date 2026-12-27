<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
  DialogDescription,
  DialogFooter,
} from '@/components/ui/dialog';
import { Label } from '@/components/ui/label';
import { Button } from '@/components/ui/button';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectItemText,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import {
  ARCHIVE_ENCODING_SYSTEM_DEFAULT_VALUE,
  createArchiveEncodingSelectOptions,
  getSelectableArchiveEncodingValues,
} from '@/constants/archive-encoding-options';

export interface ArchiveEncodingChoice {
  encoding: string | undefined;
}

const props = defineProps<{
  open: boolean;
  detectedEncoding?: string;
}>();

const emit = defineEmits<{
  'update:open': [value: boolean];
  'confirm': [options: ArchiveEncodingChoice];
}>();

const { t } = useI18n();

const encoding = ref(ARCHIVE_ENCODING_SYSTEM_DEFAULT_VALUE);

const encodingOptions = computed(() => createArchiveEncodingSelectOptions(t));

const selectableEncodingValues = computed(() => getSelectableArchiveEncodingValues(encodingOptions.value));

function resolveInitialEncoding(detectedEncoding?: string): string {
  if (detectedEncoding && selectableEncodingValues.value.has(detectedEncoding)) {
    return detectedEncoding;
  }

  return ARCHIVE_ENCODING_SYSTEM_DEFAULT_VALUE;
}

watch(() => props.open, (open) => {
  if (open) {
    encoding.value = resolveInitialEncoding(props.detectedEncoding);
  }
});

function onOpenChange(open: boolean) {
  emit('update:open', open);
}

function handleConfirm() {
  emit('confirm', {
    encoding: encoding.value === ARCHIVE_ENCODING_SYSTEM_DEFAULT_VALUE ? undefined : encoding.value,
  });
}

function handleCancel() {
  emit('update:open', false);
}
</script>

<template>
  <Dialog
    :open="props.open"
    @update:open="onOpenChange"
  >
    <DialogContent class="archive-encoding-dialog">
      <DialogHeader>
        <DialogTitle>{{ t('archive.optionsDialog.encodingTitle') }}</DialogTitle>
        <DialogDescription>
          {{ t('archive.optionsDialog.encodingDescription') }}
        </DialogDescription>
      </DialogHeader>

      <div class="archive-encoding-dialog__fields">
        <div class="archive-encoding-dialog__field">
          <Label for="archive-encoding">
            {{ t('archive.optionsDialog.encodingLabel') }}
          </Label>
          <Select v-model="encoding">
            <SelectTrigger id="archive-encoding">
              <SelectValue :placeholder="t('archive.optionsDialog.encodingSystemDefault')" />
            </SelectTrigger>
            <SelectContent
              class="archive-encoding-dialog__encoding-select-content"
              :collision-padding="10"
            >
              <template
                v-for="opt in encodingOptions"
                :key="opt.value"
              >
                <div
                  v-if="opt.group"
                  class="archive-encoding-dialog__group-label"
                >
                  {{ t(`archive.optionsDialog.encodingGroup.${opt.group}`) }}
                </div>
                <SelectItem
                  v-else
                  :value="opt.value"
                  :disabled="opt.disabled"
                >
                  <SelectItemText>{{ opt.label }}</SelectItemText>
                </SelectItem>
              </template>
            </SelectContent>
          </Select>
        </div>
      </div>

      <DialogFooter>
        <Button
          variant="outline"
          @click="handleCancel"
        >
          {{ t('common.cancel') }}
        </Button>
        <Button @click="handleConfirm">
          {{ t('archive.optionsDialog.extract') }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>

<style>
.archive-encoding-dialog {
  width: 420px;
  max-width: calc(100vw - 32px);
  box-sizing: border-box;
  overflow-x: hidden;
}

.archive-encoding-dialog > * {
  min-width: 0;
}

.archive-encoding-dialog__fields {
  display: flex;
  flex-direction: column;
  padding: 8px 0;
  gap: 16px;
}

.archive-encoding-dialog__field {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.archive-encoding-dialog__group-label {
  padding: 6px 8px 2px;
  color: hsl(var(--muted-foreground));
  cursor: default;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  user-select: none;
}

.archive-encoding-dialog__encoding-select-content.sigma-ui-select-content {
  max-height: min(400px, var(--reka-select-content-available-height, 400px));
}
</style>
