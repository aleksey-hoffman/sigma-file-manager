<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import type { FileDialogControl, FileDialogControlValue } from '../types';

const props = defineProps<{
  controls: FileDialogControl[];
  values: Map<number, FileDialogControlValue>;
}>();

const emit = defineEmits<{
  change: [value: FileDialogControlValue];
}>();

interface ControlGroup {
  id: number;
  label: string;
  members: FileDialogControl[];
}

const groups = computed<ControlGroup[]>(() => {
  const visibleControls = props.controls.filter(control => control.visible);
  const result: ControlGroup[] = [];

  for (const control of visibleControls) {
    if (control.kind === 'visualGroup') {
      result.push({
        id: control.id,
        label: control.label,
        members: [],
      });
    }
    else if (control.groupId !== null && result.some(group => group.id === control.groupId)) {
      result.find(group => group.id === control.groupId)!.members.push(control);
    }
    else {
      result.push({
        id: control.id,
        label: '',
        members: [control],
      });
    }
  }

  return result;
});

function valueOf(control: FileDialogControl): FileDialogControlValue {
  return props.values.get(control.id) ?? {
    id: control.id,
    selectedItem: control.selectedItem,
    checked: control.checked,
    text: control.text,
  };
}

function visibleItems(control: FileDialogControl) {
  return control.items.filter(item => item.visible);
}

function selectItem(control: FileDialogControl, itemId: unknown) {
  emit('change', {
    ...valueOf(control),
    selectedItem: Number(itemId),
  });
}

function setChecked(control: FileDialogControl, checked: boolean | 'indeterminate') {
  emit('change', {
    ...valueOf(control),
    checked: checked === true,
  });
}

function setText(control: FileDialogControl, text: string | number) {
  emit('change', {
    ...valueOf(control),
    text: String(text),
  });
}
</script>

<template>
  <div class="file-dialog-controls">
    <div
      v-for="group in groups"
      :key="group.id"
      class="file-dialog-controls__group"
    >
      <span
        v-if="group.label"
        class="file-dialog-controls__group-label"
      >{{ group.label.replace(/:\s*$/, '') }}</span>
      <template
        v-for="control in group.members"
        :key="control.id"
      >
        <span
          v-if="control.kind === 'text'"
          class="file-dialog-controls__text"
        >{{ control.label }}</span>
        <Select
          v-else-if="control.kind === 'comboBox'"
          :model-value="valueOf(control).selectedItem ?? undefined"
          :disabled="!control.enabled"
          @update:model-value="selectItem(control, $event)"
        >
          <SelectTrigger class="file-dialog-controls__select">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="item in visibleItems(control)"
              :key="item.id"
              :value="item.id"
              :disabled="!item.enabled"
            >
              {{ item.label }}
            </SelectItem>
          </SelectContent>
        </Select>
        <div
          v-else-if="control.kind === 'radioButtonList'"
          class="file-dialog-controls__radio-list"
          role="radiogroup"
        >
          <label
            v-for="item in visibleItems(control)"
            :key="item.id"
            class="file-dialog-controls__radio"
          >
            <input
              type="radio"
              :name="`file-dialog-control-${control.id}`"
              :checked="valueOf(control).selectedItem === item.id"
              :disabled="!control.enabled || !item.enabled"
              @change="selectItem(control, item.id)"
            >
            {{ item.label }}
          </label>
        </div>
        <label
          v-else-if="control.kind === 'checkButton'"
          class="file-dialog-controls__check"
        >
          <Checkbox
            :model-value="valueOf(control).checked"
            :disabled="!control.enabled"
            @update:model-value="setChecked(control, $event)"
          />
          {{ control.label }}
        </label>
        <Input
          v-else-if="control.kind === 'editBox'"
          class="file-dialog-controls__edit"
          :model-value="valueOf(control).text"
          :disabled="!control.enabled"
          @update:model-value="setText(control, $event ?? '')"
        />
        <span
          v-else-if="control.kind === 'separator'"
          class="file-dialog-controls__separator"
        />
      </template>
    </div>
  </div>
</template>

<style scoped>
.file-dialog-controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem 1.25rem;
}

.file-dialog-controls__group {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.file-dialog-controls__group-label,
.file-dialog-controls__text {
  color: hsl(var(--muted-foreground));
  font-size: 0.8125rem;
}

.file-dialog-controls__select {
  min-width: 10rem;
  height: 2rem;
}

.file-dialog-controls__edit {
  width: 12rem;
  height: 2rem;
}

.file-dialog-controls__radio-list {
  display: flex;
  gap: 0.75rem;
}

.file-dialog-controls__radio,
.file-dialog-controls__check {
  display: flex;
  align-items: center;
  font-size: 0.8125rem;
  gap: 0.375rem;
}

.file-dialog-controls__separator {
  width: 1px;
  height: 1.25rem;
  background-color: hsl(var(--border));
}
</style>
