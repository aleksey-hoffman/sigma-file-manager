<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  computed,
  nextTick,
  onBeforeUnmount,
  ref,
  useId,
  watch,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { FunnelIcon } from '@lucide/vue';
import type { Component } from 'vue';
import { Input } from '@/components/ui/input';
import { useDismissalLayerStore } from '@/stores/runtime/dismissal-layer';
import {
  getSearchKindAliases,
  getSearchKindIcon,
  getSearchKindLabel,
} from '@/utils/search-filter-labels';
import {
  applySearchSuggestion,
  getSearchSuggestions,
  type SearchSuggestion,
} from '@/utils/search-filter-suggestions';
import { getSearchQueryParts, parseSearchQuery } from '@/utils/search-filters';

const SUGGESTIONS_LAYER_PRIORITY = 200;

const props = defineProps<{
  query: string;
  placeholder: string;
  disabled?: boolean;
}>();

const emit = defineEmits<{
  'update:query': [query: string];
  'update:suggesting': [isSuggesting: boolean];
  'keydown': [event: KeyboardEvent];
}>();

const { t } = useI18n();
const dismissalLayerStore = useDismissalLayerStore();
const listId = useId();

const inputRef = ref<InstanceType<typeof Input> | null>(null);
const highlightRef = ref<HTMLElement | null>(null);
const listRef = ref<HTMLElement | null>(null);
const caret = ref(0);
const isFocused = ref(false);
const dismissedQuery = ref<string | null>(null);
const activeIndex = ref(-1);
/** The visible text while an input method is composing, which `query` only gets once it's committed. */
const composingText = ref<string | null>(null);

const queryParts = computed(() => {
  const aliases = getSearchKindAliases();
  const text = composingText.value ?? props.query;
  return getSearchQueryParts(text, parseSearchQuery(text, aliases).filters, aliases);
});

const suggestions = computed(() => {
  if (!isFocused.value || dismissedQuery.value === props.query) return null;
  return getSearchSuggestions(props.query, caret.value, getSearchKindAliases());
});

const activeOptionId = computed(() => (
  suggestions.value && activeIndex.value >= 0 ? getOptionId(activeIndex.value) : undefined
));

function getInput(): HTMLInputElement | null {
  return inputRef.value?.$el ?? null;
}

function getOptionId(index: number): string {
  return `${listId}-${index}`;
}

function getSuggestionIcon(suggestion: SearchSuggestion): Component {
  if (suggestion.type === 'key') return FunnelIcon;
  return getSearchKindIcon(suggestion.kind ?? 'file');
}

function getSuggestionLabel(suggestion: SearchSuggestion): string {
  if (suggestion.type === 'key') {
    return suggestion.key === 'kind' ? t('searchFilters.byKind') : t('searchFilters.byExtension');
  }

  return suggestion.kind ? getSearchKindLabel(suggestion.kind) : '';
}

function getSuggestionText(suggestion: SearchSuggestion): string {
  return suggestion.type === 'key' ? suggestion.text : `${suggestion.type}:${suggestion.text}`;
}

function syncWithInput() {
  const input = getInput();
  if (!input) return;

  caret.value = input.selectionStart ?? input.value.length;

  if (highlightRef.value) {
    highlightRef.value.scrollLeft = input.scrollLeft;
  }
}

function handleUpdate(value: string | number | undefined) {
  dismissedQuery.value = null;
  emit('update:query', String(value ?? ''));
  syncWithInput();
}

async function handleInput(event: InputEvent) {
  if (!event.isComposing) return;

  composingText.value = getInput()?.value ?? null;
  await nextTick();
  syncWithInput();
}

function handleFocus() {
  isFocused.value = true;
  syncWithInput();
}

function closeSuggestions() {
  dismissedQuery.value = props.query;
}

async function acceptSuggestion(suggestion: SearchSuggestion) {
  if (!suggestions.value) return;

  const result = applySearchSuggestion(props.query, suggestions.value, suggestion);
  dismissedQuery.value = null;
  emit('update:query', result.query);
  await nextTick();
  focus(result.caret);
}

function focus(caretPosition?: number) {
  const input = getInput();
  if (!input) return;

  input.focus();

  if (caretPosition !== undefined) {
    input.setSelectionRange(caretPosition, caretPosition);
  }

  syncWithInput();
}

/** Returns whether the key was meant for the suggestions. */
function handleSuggestionKey(event: KeyboardEvent): boolean {
  if (!suggestions.value || event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) return false;

  const { items, mode, isUnfinished } = suggestions.value;

  if (event.key === 'Tab') {
    void acceptSuggestion(items[Math.max(activeIndex.value, 0)]);
    return true;
  }

  // The name of a filter can also be the beginning of a file name, so the other keys keep
  // working on the results until there is a colon.
  if (mode === 'key') return false;

  if (event.key === 'Enter' && (activeIndex.value >= 0 || isUnfinished)) {
    void acceptSuggestion(items[Math.max(activeIndex.value, 0)]);
    return true;
  }

  if (event.key === 'ArrowDown' && activeIndex.value < items.length - 1) {
    activeIndex.value += 1;
    return true;
  }

  if (event.key === 'ArrowUp') {
    activeIndex.value = activeIndex.value < 0 ? items.length - 1 : activeIndex.value - 1;
    return true;
  }

  return false;
}

function handleKeydown(event: KeyboardEvent) {
  if (event.isComposing) return;

  if (handleSuggestionKey(event)) {
    event.preventDefault();
    return;
  }

  emit('keydown', event);

  // Below the last suggestion are the results, if there are any.
  if (event.key === 'ArrowDown' && event.defaultPrevented) {
    closeSuggestions();
  }
  else if (event.key === 'ArrowDown' && suggestions.value?.mode === 'value') {
    event.preventDefault();
    activeIndex.value = 0;
  }
}

watch(() => suggestions.value?.items.map(getSuggestionText).join(' '), () => {
  activeIndex.value = -1;
});

watch(activeIndex, async (index) => {
  await nextTick();
  listRef.value?.children[index]?.scrollIntoView({ block: 'nearest' });
});

watch(() => props.query, async () => {
  await nextTick();
  syncWithInput();
});

const isSuggesting = computed(() => suggestions.value !== null);

watch(isSuggesting, (isOpen) => {
  emit('update:suggesting', isOpen);

  if (isOpen) {
    dismissalLayerStore.registerLayer('custom', closeSuggestions, SUGGESTIONS_LAYER_PRIORITY, listId);
  }
  else {
    dismissalLayerStore.unregisterLayer(listId);
  }
});

onBeforeUnmount(() => dismissalLayerStore.unregisterLayer(listId));

defineExpose({ focus });
</script>

<template>
  <div class="search-query-input">
    <Input
      ref="inputRef"
      :model-value="query"
      :placeholder="placeholder"
      :disabled="disabled"
      class="search-query-input__input"
      spellcheck="false"
      role="combobox"
      aria-autocomplete="list"
      :aria-label="placeholder"
      :aria-expanded="isSuggesting"
      :aria-controls="isSuggesting ? listId : undefined"
      :aria-activedescendant="activeOptionId"
      @update:model-value="handleUpdate"
      @input="handleInput"
      @compositionend="composingText = null"
      @keydown="handleKeydown"
      @keyup="syncWithInput"
      @click="syncWithInput"
      @select="syncWithInput"
      @scroll="syncWithInput"
      @focus="handleFocus"
      @blur="isFocused = false"
    />
    <div
      ref="highlightRef"
      class="search-query-input__highlight"
      aria-hidden="true"
    >
      <span
        v-for="(part, index) in queryParts"
        :key="index"
        :class="`search-query-input__part--${part.state}`"
      >{{ part.text }}</span>
    </div>
    <div
      v-if="suggestions"
      :id="listId"
      ref="listRef"
      role="listbox"
      class="search-query-input__suggestions"
      :aria-label="t('searchFilters.title')"
      @mousedown.prevent
    >
      <div
        v-for="(suggestion, index) in suggestions.items"
        :id="getOptionId(index)"
        :key="getSuggestionText(suggestion)"
        role="option"
        class="search-query-input__suggestion"
        :class="{ 'search-query-input__suggestion--active': index === activeIndex }"
        :aria-selected="index === activeIndex"
        @click="acceptSuggestion(suggestion)"
      >
        <component
          :is="getSuggestionIcon(suggestion)"
          :size="16"
          class="search-query-input__suggestion-icon"
          aria-hidden="true"
        />
        <bdi class="search-query-input__suggestion-text">{{ getSuggestionText(suggestion) }}</bdi>
        <span class="search-query-input__suggestion-label">{{ getSuggestionLabel(suggestion) }}</span>
        <kbd
          v-if="index === Math.max(activeIndex, 0)"
          class="search-query-input__suggestion-key"
          aria-hidden="true"
        >Tab</kbd>
      </div>
    </div>
  </div>
</template>

<style scoped>
.search-query-input {
  --search-query-padding: 40px;

  position: relative;
  min-width: 0;
  flex: 1;
}

.search-query-input__input {
  padding-inline: var(--search-query-padding);
}

.search-query-input__highlight {
  position: absolute;
  overflow: hidden;
  border: 1px solid transparent;
  color: transparent;
  font-size: 0.875rem;
  inset: 0;
  line-height: calc(var(--control-height) - 2px);
  margin-inline: var(--search-query-padding);
  pointer-events: none;
  white-space: pre;
}

.search-query-input__part--ready,
.search-query-input__part--unfinished,
.search-query-input__part--unknown {
  border-radius: 3px;
  padding-block: 2px;
}

.search-query-input__part--ready {
  background-color: hsl(var(--primary) / 12%);
  box-shadow: 0 0 0 1px hsl(var(--primary) / 45%);
}

.search-query-input__part--unfinished {
  background-color: hsl(var(--muted-foreground) / 18%);
}

.search-query-input__part--unknown {
  text-decoration: underline wavy hsl(var(--warning));
  text-underline-offset: 3px;
}

.search-query-input__suggestions {
  position: absolute;
  z-index: 20;
  overflow: auto;
  width: min(420px, 100%);
  max-height: min(340px, 50vh);
  padding: 4px;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius);
  background-color: hsl(var(--background));
  box-shadow: 0 18px 45px -12px rgb(0 0 0 / 35%), 0 8px 20px -10px rgb(0 0 0 / 28%);
  color: hsl(var(--popover-foreground));
  inset-block-start: calc(100% + 6px);
  inset-inline-start: 0;
}

.search-query-input__suggestion {
  display: flex;
  align-items: center;
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: 13px;
  gap: 10px;
  padding-block: 6px;
  padding-inline: 10px;
}

.search-query-input__suggestion:hover {
  background-color: hsl(var(--secondary) / 60%);
}

.search-query-input__suggestion--active,
.search-query-input__suggestion--active:hover {
  background-color: hsl(var(--secondary));
  color: hsl(var(--secondary-foreground));
}

.search-query-input__suggestion-icon {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}

.search-query-input__suggestion-text {
  flex-shrink: 0;
  font-weight: 500;
}

.search-query-input__suggestion-label {
  overflow: hidden;
  min-width: 0;
  flex: 1;
  color: hsl(var(--muted-foreground));
  text-overflow: ellipsis;
  white-space: nowrap;
}

.search-query-input__suggestion-key {
  flex-shrink: 0;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-xs);
  color: hsl(var(--muted-foreground));
  font-family: inherit;
  font-size: 11px;
  padding-inline: 5px;
}
</style>
