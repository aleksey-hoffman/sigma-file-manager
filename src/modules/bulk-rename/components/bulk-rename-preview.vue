<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useElementSize } from '@vueuse/core';
import { computed, ref, useTemplateRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { ScrollAreaRoot, ScrollAreaViewport } from 'reka-ui';
import { ArrowRightIcon, CircleAlertIcon } from '@lucide/vue';
import { Checkbox } from '@/components/ui/checkbox';
import { ScrollBar } from '@/components/ui/scroll-area';
import { useVerticalVirtualList } from '@/composables/use-vertical-virtual-list';
import { getPathDisplayValue } from '@/utils/normalize-path';
import type { RenameProblem, RenameRow } from '../types';
import { diffNames } from '../utils/diff-names';

type PreviewFilter = 'all' | 'changed' | 'unchanged' | 'problems';

const FILTERS: Record<PreviewFilter, (row: RenameRow) => boolean> = {
  all: () => true,
  changed: row => row.isChanged,
  unchanged: row => !row.isChanged,
  problems: row => row.problem !== null,
};
const FILTER_NAMES = Object.keys(FILTERS) as PreviewFilter[];

const NARROW_WIDTH_PX = 480;
const ROW_HEIGHT_PX = 44;
const NARROW_ROW_HEIGHT_PX = 64;

const props = defineProps<{
  rows: RenameRow[];
  showsFolders: boolean;
}>();

const emit = defineEmits<{
  setIncluded: [paths: string[], isIncluded: boolean];
}>();

const { t } = useI18n();
const filter = ref<PreviewFilter>('all');
const rootRef = useTemplateRef<HTMLElement>('root');
const { width } = useElementSize(rootRef);
const isNarrow = computed(() => width.value > 0 && width.value < NARROW_WIDTH_PX);

const counts = computed(() => {
  const changed = props.rows.filter(FILTERS.changed).length;

  return {
    all: props.rows.length,
    changed,
    unchanged: props.rows.length - changed,
    problems: props.rows.filter(FILTERS.problems).length,
  };
});

const filteredRows = computed(() => (
  filter.value === 'all' ? props.rows : props.rows.filter(FILTERS[filter.value])
));

const {
  visibleItems,
  spacerStyle,
  windowStyle,
  setScrollViewportRef,
  setScrollTop,
  handleScroll,
} = useVerticalVirtualList<RenameRow>({
  items: filteredRows,
  getItemSize: () => isNarrow.value ? NARROW_ROW_HEIGHT_PX : ROW_HEIGHT_PX,
});

const visibleRows = computed(() => visibleItems.value.map(virtualItem => ({
  ...virtualItem,
  diff: diffNames(virtualItem.item.item.name, virtualItem.item.newName),
})));

const includeAllState = computed(() => {
  const excludedCount = props.rows.filter(row => row.isExcluded).length;
  return excludedCount === 0 ? true : excludedCount === props.rows.length ? false : 'indeterminate';
});

function toggleAll() {
  emit('setIncluded', props.rows.map(row => row.item.path), includeAllState.value !== true);
}

function describeProblem(problem: RenameProblem): string {
  return t(`bulkRename.problems.${problem.kind}`, { character: problem.character });
}

function setFilter(nextFilter: PreviewFilter) {
  filter.value = nextFilter;
  setScrollTop(0);
}

watch(() => counts.value.problems, (problemCount) => {
  if (problemCount === 0 && filter.value === 'problems') {
    filter.value = 'all';
  }
});

defineExpose({
  showProblems: () => setFilter('problems'),
  reset: () => setFilter('all'),
});
</script>

<template>
  <section
    ref="root"
    class="bulk-rename-preview"
    :class="{ 'bulk-rename-preview--narrow': isNarrow }"
    :aria-label="t('bulkRename.preview')"
  >
    <div
      class="bulk-rename-preview__filters"
      role="group"
      :aria-label="t('bulkRename.preview')"
    >
      <Checkbox
        class="bulk-rename-preview__checkbox"
        :model-value="includeAllState"
        :aria-label="t('bulkRename.includeAll')"
        :title="t('bulkRename.includeAll')"
        @update:model-value="toggleAll"
      />
      <button
        v-for="name in FILTER_NAMES"
        :key="name"
        type="button"
        class="bulk-rename-preview__filter"
        :class="{ 'bulk-rename-preview__filter--problems': name === 'problems' && counts.problems > 0 }"
        :data-filter="name"
        :aria-pressed="filter === name"
        :disabled="name === 'problems' && counts.problems === 0"
        @click="setFilter(name)"
      >
        {{ t(`bulkRename.filters.${name}`) }}
        <span class="bulk-rename-preview__count">{{ counts[name].toLocaleString() }}</span>
      </button>
    </div>

    <ScrollAreaRoot class="sigma-ui-scroll-area bulk-rename-preview__list">
      <ScrollAreaViewport
        :ref="setScrollViewportRef"
        class="sigma-ui-scroll-area__viewport"
        tabindex="0"
        @scroll.passive="handleScroll"
      >
        <p
          v-if="filteredRows.length === 0"
          class="bulk-rename-preview__empty"
        >
          {{ t('bulkRename.noItems') }}
        </p>
        <div
          v-else
          role="list"
          :aria-label="t('bulkRename.preview')"
          :style="spacerStyle"
        >
          <div
            role="presentation"
            :style="windowStyle"
          >
            <div
              v-for="{ item: row, index, size, diff } in visibleRows"
              :key="row.item.path"
              class="bulk-rename-preview__row"
              :class="{
                'bulk-rename-preview__row--unchanged': !row.isChanged,
                'bulk-rename-preview__row--problem': row.problem,
              }"
              role="listitem"
              :aria-posinset="index + 1"
              :aria-setsize="filteredRows.length"
              :style="{ height: `${size}px` }"
            >
              <Checkbox
                class="bulk-rename-preview__checkbox"
                :model-value="!row.isExcluded"
                :aria-label="t('bulkRename.includeItem', { name: row.item.name })"
                @update:model-value="emit('setIncluded', [row.item.path], row.isExcluded)"
              />
              <div class="bulk-rename-preview__names">
                <div class="bulk-rename-preview__cell">
                  <bdi
                    class="bulk-rename-preview__name"
                    :title="row.item.name"
                  >{{ diff.prefix }}<del v-if="diff.removed">{{ diff.removed }}</del>{{ diff.suffix }}</bdi>
                  <bdi
                    v-if="showsFolders"
                    class="bulk-rename-preview__detail"
                    :title="getPathDisplayValue(row.item.folderPath)"
                  >{{ getPathDisplayValue(row.item.folderPath) }}</bdi>
                </div>
                <ArrowRightIcon
                  :size="14"
                  class="bulk-rename-preview__arrow"
                  aria-hidden="true"
                />
                <div class="bulk-rename-preview__cell">
                  <bdi
                    v-if="row.isChanged"
                    class="bulk-rename-preview__name"
                    :title="row.newName"
                  >{{ diff.prefix }}<ins v-if="diff.added">{{ diff.added }}</ins>{{ diff.suffix }}</bdi>
                  <span
                    v-else
                    class="bulk-rename-preview__name"
                  >{{ t(row.isExcluded ? 'bulkRename.excluded' : 'bulkRename.noChange') }}</span>
                  <span
                    v-if="row.problem"
                    class="bulk-rename-preview__detail bulk-rename-preview__detail--problem"
                    :title="describeProblem(row.problem)"
                  >
                    <CircleAlertIcon :size="12" />
                    {{ describeProblem(row.problem) }}
                  </span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </ScrollAreaViewport>
      <ScrollBar orientation="vertical" />
    </ScrollAreaRoot>
  </section>
</template>

<style>
.bulk-rename-preview {
  display: flex;
  overflow: hidden;
  min-width: 0;
  min-height: 0;
  flex-direction: column;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-md);
}

.bulk-rename-preview__filters {
  display: flex;
  flex-shrink: 0;
  flex-wrap: wrap;
  align-items: center;
  padding: 6px 12px;
  border-bottom: 1px solid hsl(var(--border));
  gap: 4px;
}

.bulk-rename-preview__checkbox {
  margin-inline-end: 8px;
}

.bulk-rename-preview__filter {
  display: flex;
  height: 26px;
  align-items: center;
  padding: 0 8px;
  border-radius: var(--radius-sm);
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  gap: 6px;
}

.bulk-rename-preview__filter:hover:not(:disabled) {
  background-color: hsl(var(--foreground) / 6%);
}

.bulk-rename-preview__filter[aria-pressed="true"] {
  background-color: hsl(var(--foreground) / 10%);
  color: hsl(var(--foreground));
}

.bulk-rename-preview__filter:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
}

.bulk-rename-preview__filter:disabled {
  opacity: 0.5;
}

.bulk-rename-preview__filter--problems {
  color: hsl(var(--destructive));
}

.bulk-rename-preview__count {
  font-variant-numeric: tabular-nums;
  opacity: 0.8;
}

.bulk-rename-preview__list {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
}

.bulk-rename-preview__list:has(.sigma-ui-scroll-area__viewport:focus-visible) {
  box-shadow: inset 0 0 0 1px hsl(var(--ring));
}

.bulk-rename-preview__empty {
  padding: 32px 16px;
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 13px;
  text-align: center;
}

.bulk-rename-preview__row {
  display: flex;
  box-sizing: border-box;
  align-items: center;
  padding: 0 12px;
  border-bottom: 1px solid hsl(var(--border) / 50%);
}

.bulk-rename-preview__row--problem {
  background-color: hsl(var(--destructive) / 8%);
}

.bulk-rename-preview__names {
  display: grid;
  min-width: 0;
  flex: 1;
  align-items: center;
  gap: 0 10px;
  grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
}

.bulk-rename-preview__cell {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 1px;
  user-select: text;
}

.bulk-rename-preview__name {
  overflow: hidden;
  font-size: 13px;
  text-align: start;
  text-overflow: ellipsis;
  white-space: pre;
}

.bulk-rename-preview__name del,
.bulk-rename-preview__name ins {
  border-radius: 2px;
  background-color: hsl(var(--destructive) / 20%);
  text-decoration-color: hsl(var(--destructive) / 70%);
}

.bulk-rename-preview__name ins {
  background-color: hsl(var(--success) / 30%);
  text-decoration: none;
}

.bulk-rename-preview__row--unchanged .bulk-rename-preview__name {
  color: hsl(var(--muted-foreground));
}

.bulk-rename-preview__arrow {
  color: hsl(var(--muted-foreground));
}

[dir="rtl"] .bulk-rename-preview__arrow {
  transform: scaleX(-1);
}

.bulk-rename-preview__detail {
  overflow: hidden;
  color: hsl(var(--muted-foreground));
  font-size: 11px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.bulk-rename-preview__detail--problem {
  color: hsl(var(--destructive));
}

.bulk-rename-preview__detail--problem svg {
  display: inline;
  margin-inline-end: 2px;
  vertical-align: -2px;
}

.bulk-rename-preview--narrow .bulk-rename-preview__names {
  gap: 2px 6px;
  grid-template-columns: auto minmax(0, 1fr);
}

.bulk-rename-preview--narrow .bulk-rename-preview__cell:first-child {
  grid-column: 1 / -1;
}

.bulk-rename-preview--narrow .bulk-rename-preview__cell:first-child .bulk-rename-preview__detail {
  display: none;
}
</style>
