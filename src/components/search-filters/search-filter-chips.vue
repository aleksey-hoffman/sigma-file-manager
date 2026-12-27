<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { XIcon } from '@lucide/vue';
import { isolateLeftToRight } from '@/utils/bidi';
import {
  getSearchKindAliases,
  getSearchKindIcon,
  getSearchKindLabel,
} from '@/utils/search-filter-labels';
import {
  getSearchKindState,
  parseSearchQuery,
  removeSearchFilterValue,
  toggleSearchKind,
  type SearchFilterKey,
  type SearchKind,
} from '@/utils/search-filters';

const QUICK_KINDS: readonly SearchKind[] = ['folder', 'document', 'image', 'video', 'audio', 'archive'];

const props = defineProps<{
  query: string;
}>();

const emit = defineEmits<{
  'update:query': [query: string];
}>();

const { t } = useI18n();

const filters = computed(() => parseSearchQuery(props.query, getSearchKindAliases()).filters);

const kindChips = computed(() => QUICK_KINDS.map(kind => ({
  kind,
  label: getSearchKindLabel(kind),
  state: getSearchKindState(filters.value, kind),
})));

type ValueChip = {
  id: string;
  key: SearchFilterKey;
  value: string;
  isNegated: boolean;
  label: string;
};

/** Filters that have no chip of their own, such as extensions, get one while they are active. */
const valueChips = computed<ValueChip[]>(() => {
  const chips = new Map<string, ValueChip>();

  for (const { key, isNegated, values } of filters.value) {
    for (const { value } of values) {
      if (value === null || (key === 'kind' && QUICK_KINDS.includes(value as SearchKind))) continue;

      const id = `${isNegated ? '-' : ''}${key}:${value}`;
      chips.set(id, {
        id,
        key,
        value,
        isNegated,
        label: key === 'kind' ? getSearchKindLabel(value as SearchKind) : `.${value}`,
      });
    }
  }

  return [...chips.values()];
});

function getChipLabel(label: string, isExcluded: boolean): string {
  return isExcluded ? t('searchFilters.excluded', { name: label }) : label;
}

/** Keeps the dot of an extension on its left in right-to-left languages. */
function getChipText(chip: ValueChip): string {
  return getChipLabel(chip.key === 'ext' ? isolateLeftToRight(chip.label) : chip.label, chip.isNegated);
}

function toggleKind(kind: SearchKind) {
  emit('update:query', toggleSearchKind(props.query, kind, getSearchKindAliases()));
}

function removeValue(chip: ValueChip) {
  emit('update:query', removeSearchFilterValue(props.query, chip, getSearchKindAliases()));
}
</script>

<template>
  <div
    class="search-filter-chips"
    role="group"
    :aria-label="t('searchFilters.title')"
  >
    <button
      v-for="chip in kindChips"
      :key="chip.kind"
      type="button"
      class="search-filter-chips__chip"
      :class="`search-filter-chips__chip--${chip.state}`"
      :aria-pressed="chip.state !== 'none'"
      :data-kind="chip.kind"
      @click="toggleKind(chip.kind)"
    >
      <component
        :is="getSearchKindIcon(chip.kind)"
        :size="14"
        aria-hidden="true"
      />
      {{ getChipLabel(chip.label, chip.state === 'excluded') }}
    </button>
    <button
      v-for="chip in valueChips"
      :key="chip.id"
      type="button"
      class="search-filter-chips__chip"
      :class="`search-filter-chips__chip--${chip.isNegated ? 'excluded' : 'included'}`"
      :aria-label="t('searchFilters.removeFilter', { name: getChipLabel(chip.label, chip.isNegated) })"
      @click="removeValue(chip)"
    >
      {{ getChipText(chip) }}
      <XIcon
        :size="12"
        aria-hidden="true"
      />
    </button>
  </div>
</template>

<style scoped>
.search-filter-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.search-filter-chips__chip {
  display: inline-flex;
  max-width: 100%;
  height: 26px;
  align-items: center;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-full);
  background-color: transparent;
  color: hsl(var(--muted-foreground));
  cursor: pointer;
  font-size: 12px;
  gap: 5px;
  padding-inline: 10px;
  transition: background-color var(--motion-quick) var(--motion-ease), color var(--motion-quick) var(--motion-ease);
  white-space: nowrap;
}

.search-filter-chips__chip:hover {
  background-color: hsl(var(--secondary));
  color: hsl(var(--foreground));
}

.search-filter-chips__chip:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: 1px;
}

.search-filter-chips__chip--included {
  border-color: hsl(var(--primary) / 45%);
  background-color: hsl(var(--primary) / 15%);
  color: hsl(var(--foreground));
}

.search-filter-chips__chip--included:hover {
  background-color: hsl(var(--primary) / 22%);
}

.search-filter-chips__chip--excluded {
  border-style: dashed;
  border-color: hsl(var(--destructive) / 60%);
  background-color: hsl(var(--destructive) / 10%);
  color: hsl(var(--foreground));
}

.search-filter-chips__chip--excluded:hover {
  background-color: hsl(var(--destructive) / 18%);
}
</style>
