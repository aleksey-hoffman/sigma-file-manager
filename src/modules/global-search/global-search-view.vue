<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  computed,
  onMounted,
  onActivated,
  ref,
  watch,
} from 'vue';
import { useRoute } from 'vue-router';
import { useI18n } from 'vue-i18n';
import {
  ChevronDownIcon, HardDriveIcon, LoaderCircleIcon, SearchIcon, SettingsIcon, SlidersHorizontalIcon, UsbIcon, XIcon,
} from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { EmptyState } from '@/components/ui/empty-state';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import {
  NumberField, NumberFieldContent, NumberFieldDecrement,
  NumberFieldIncrement, NumberFieldInput,
} from '@/components/ui/number-field';
import { useGlobalSearchStore } from '@/stores/runtime/global-search';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { openSettingsTab } from '@/modules/settings/utils/open-settings';
import { getDriveByPath } from '@/modules/home/composables/use-drives';
import type { DirEntry } from '@/types/dir-entry';
import type { DriveInfo } from '@/types/drive-info';
import FileBrowser from '@/modules/navigator/components/file-browser/file-browser.vue';
import { SEARCH_CONSTANTS } from '@/constants';
import SearchFilterChips from '@/components/search-filters/search-filter-chips.vue';
import SearchFilterHint from '@/components/search-filters/search-filter-hint.vue';
import { isolateLeftToRight } from '@/utils/bidi';
import { getSearchKindAliases } from '@/utils/search-filter-labels';
import { getHiddenSearchFilterType, parseSearchQuery } from '@/utils/search-filters';
import SearchQueryInput from './components/search-query-input.vue';
import { createGlobalSearchMatchRank } from './global-search-match-rank';

type FileBrowserInstance = InstanceType<typeof FileBrowser>;

const emit = defineEmits<{
  'close': [];
  'openEntry': [entry: DirEntry];
  'update:selectedEntries': [entries: DirEntry[]];
}>();

const route = useRoute();
const globalSearchStore = useGlobalSearchStore();
const userSettingsStore = useUserSettingsStore();
const { t } = useI18n();

const inputRef = ref<InstanceType<typeof SearchQueryInput> | null>(null);
const isSuggestingFilters = ref(false);
const showOptions = ref(false);

const resultLimit = computed(() => userSettingsStore.userSettings.globalSearch.resultLimit);
const includeFiles = computed(() => userSettingsStore.userSettings.globalSearch.includeFiles);
const includeDirectories = computed(() => userSettingsStore.userSettings.globalSearch.includeDirectories);
const exactMatch = computed(() => userSettingsStore.userSettings.globalSearch.exactMatch);
const typoTolerance = computed(() => userSettingsStore.userSettings.globalSearch.typoTolerance);
const scanDepth = computed(() => userSettingsStore.userSettings.globalSearch.scanDepth);

function openSearchSettings() {
  void openSettingsTab('search');
}

function setResultLimit(value: string | number | undefined) {
  const limit = Math.max(
    SEARCH_CONSTANTS.MIN_RESULT_LIMIT,
    Math.min(SEARCH_CONSTANTS.MAX_RESULT_LIMIT, Math.floor(Number(value ?? SEARCH_CONSTANTS.DEFAULT_RESULT_LIMIT))),
  );
  userSettingsStore.set('globalSearch.resultLimit', limit);
}

function setIncludeFiles(value: boolean | 'indeterminate') {
  if (typeof value === 'boolean') {
    userSettingsStore.set('globalSearch.includeFiles', value);
  }
}

function setIncludeDirectories(value: boolean | 'indeterminate') {
  if (typeof value === 'boolean') {
    userSettingsStore.set('globalSearch.includeDirectories', value);
  }
}

function setExactMatch(value: boolean | 'indeterminate') {
  if (typeof value === 'boolean') {
    userSettingsStore.set('globalSearch.exactMatch', value);
  }
}

function setTypoTolerance(value: boolean | 'indeterminate') {
  if (typeof value === 'boolean') {
    userSettingsStore.set('globalSearch.typoTolerance', value);
  }
}

function toggleOptions() {
  showOptions.value = !showOptions.value;
}

const collapsedDrives = ref<Set<string>>(new Set());

const hasIndexData = computed(() => globalSearchStore.indexedItemCount > 0);
const showScanProgress = computed(() => globalSearchStore.scanPhase !== 'idle' && globalSearchStore.totalDrivesCount > 0);
const isCommitting = computed(() => globalSearchStore.scanPhase === 'committing' || globalSearchStore.isCommitting);
const isCanceling = computed(() => globalSearchStore.scanPhase === 'canceling');
const scanStatusText = computed(() => {
  if (isCommitting.value) return t('globalSearch.indexStatus.committing');
  if (isCanceling.value) return t('statusCenter.operationStatusShort.cancelling');
  return globalSearchStore.isParallelScan ? t('globalSearch.scanningInParallel') : t('globalSearch.driveScanInProgress');
});

function formatRelativeTime(timestamp: number): string {
  const now = Date.now();
  const diff = now - timestamp;
  const seconds = Math.floor(diff / 1000);
  const minutes = Math.floor(seconds / 60);
  const hours = Math.floor(minutes / 60);
  const days = Math.floor(hours / 24);

  if (seconds < 60) return t('relativeTime.justNow');
  if (minutes < 60) return t('relativeTime.minutesAgo', minutes);
  if (hours < 24) return t('relativeTime.hoursAgo', hours);
  if (days < 7) return t('relativeTime.daysAgo', days);

  return new Date(timestamp).toLocaleDateString();
}

const lastScanLabel = computed(() => {
  if (!globalSearchStore.lastScanTime) return null;

  const label = t('globalSearch.searchStats.indexed', { time: formatRelativeTime(globalSearchStore.lastScanTime) });
  return label.charAt(0).toLowerCase() + label.slice(1);
});

type GroupedResults = {
  driveRoot: string;
  driveInfo: DriveInfo | null;
  entries: DirEntry[];
};

function getDriveRoot(path: string): string {
  if (/^[a-zA-Z]:/.test(path)) {
    return path.substring(0, 2).toUpperCase() + '/';
  }

  const parts = path.split('/').filter(Boolean);

  if (parts.length > 0) {
    return '/' + parts[0];
  }

  return '/';
}

const getEntryMatchRank = computed(() => createGlobalSearchMatchRank(
  globalSearchStore.results,
  userSettingsStore.userSettings.navigator.listSortColumn,
  parseSearchQuery(globalSearchStore.resultsQuery, getSearchKindAliases()).text === '',
));

const groupedResults = computed<GroupedResults[]>(() => {
  const groups = new Map<string, DirEntry[]>();

  for (const entry of globalSearchStore.results) {
    const driveRoot = getDriveRoot(entry.path);
    const existing = groups.get(driveRoot);

    if (existing) {
      existing.push(entry);
    }
    else {
      groups.set(driveRoot, [entry]);
    }
  }

  const getEntryRank = getEntryMatchRank.value;

  return Array.from(groups.entries())
    .map(([driveRoot, entries]) => ({
      driveRoot,
      entries,
      bestRank: Math.min(...entries.map(getEntryRank)),
    }))
    .sort((groupA, groupB) => groupA.bestRank - groupB.bestRank || groupA.driveRoot.localeCompare(groupB.driveRoot))
    .map(({ driveRoot, entries }) => ({
      driveRoot,
      driveInfo: getDriveByPath(driveRoot),
      entries,
    }));
});

const FILTER_EXAMPLES = [
  {
    query: 'kind:image',
    labelKey: 'searchFilters.examples.kind',
  },
  {
    query: 'ext:pdf',
    labelKey: 'searchFilters.examples.extension',
  },
  {
    query: '-ext:tmp',
    labelKey: 'searchFilters.examples.exclude',
  },
];

const activeFilters = computed(() => {
  const { filters } = globalSearchStore.parsedQuery;
  const usableFilters = filters.filter(filter => filter.values.some(({ value }) => value !== null));
  // The word joiner keeps the minus on the same line as the filter it belongs to.
  return usableFilters
    .map(filter => globalSearchStore.query.slice(filter.start, filter.end).replace(/^-/, '-\u2060'))
    .join('  ');
});

/** The option that hides everything the filters ask for, such as folders for `kind:folder`. */
const hiddenFilterType = computed(() => getHiddenSearchFilterType(globalSearchStore.filterRules, {
  files: includeFiles.value,
  directories: includeDirectories.value,
}));

const emptyDescription = computed(() => {
  if (hiddenFilterType.value) {
    return hiddenFilterType.value === 'files' ? t('searchFilters.filesHidden') : t('searchFilters.foldersHidden');
  }

  return activeFilters.value
    ? t('searchFilters.activeFilters', { filters: isolateLeftToRight(activeFilters.value) })
    : undefined;
});

function showHiddenFilterType() {
  if (hiddenFilterType.value === 'files') setIncludeFiles(true);
  else setIncludeDirectories(true);
}

function updateQuery(query: string) {
  globalSearchStore.setQuery(query);
  focusInput();
}

function removeFilters() {
  updateQuery(globalSearchStore.parsedQuery.text);
}

const totalResultsCount = computed(() => globalSearchStore.results.length);

watch([exactMatch, typoTolerance, resultLimit, includeFiles, includeDirectories], () => {
  if (globalSearchStore.hasSearchTerms) {
    globalSearchStore.search();
  }
});

function toggleDriveCollapse(driveRoot: string) {
  if (collapsedDrives.value.has(driveRoot)) {
    collapsedDrives.value.delete(driveRoot);
  }
  else {
    collapsedDrives.value.add(driveRoot);
  }
}

function isDriveCollapsed(driveRoot: string): boolean {
  return collapsedDrives.value.has(driveRoot);
}

function getEntryDescription(entry: DirEntry): string | undefined {
  return entry.path;
}

const searchFileBrowserRefs = ref<Map<string, FileBrowserInstance>>(new Map());
const activeSearchDriveRoot = ref<string | null>(null);

function setSearchFileBrowserRef(element: FileBrowserInstance | null, driveRoot: string) {
  if (element) {
    searchFileBrowserRefs.value.set(driveRoot, element);
  }
  else {
    searchFileBrowserRefs.value.delete(driveRoot);
  }
}

function handleSearchSelectionChange(entries: DirEntry[], driveRoot: string) {
  if (entries.length > 0) {
    activeSearchDriveRoot.value = driveRoot;

    searchFileBrowserRefs.value.forEach((fileBrowser, key) => {
      if (key !== driveRoot) {
        fileBrowser.clearSelection();
      }
    });

    emit('update:selectedEntries', entries);
  }
  else if (driveRoot === activeSearchDriveRoot.value) {
    activeSearchDriveRoot.value = null;
    emit('update:selectedEntries', []);
  }
}

function getActiveFileBrowser(): FileBrowserInstance | undefined {
  if (activeSearchDriveRoot.value) {
    return searchFileBrowserRefs.value.get(activeSearchDriveRoot.value);
  }

  return undefined;
}

function clearSelections() {
  searchFileBrowserRefs.value.forEach(fileBrowser => fileBrowser.clearSelection());
  activeSearchDriveRoot.value = null;
}

type ResultNavigationMethod = 'navigateUp' | 'navigateDown' | 'navigateLeft' | 'navigateRight';

function getVisibleFileBrowsers(): FileBrowserInstance[] {
  return groupedResults.value
    .map(group => searchFileBrowserRefs.value.get(group.driveRoot))
    .filter(fileBrowser => fileBrowser !== undefined);
}

function navigateResults(method: ResultNavigationMethod, extendSelection = false) {
  const activeFileBrowser = getActiveFileBrowser();

  if (!activeFileBrowser) return;

  const isForward = method === 'navigateDown' || method === 'navigateRight';
  const { entries, selectedEntries } = activeFileBrowser;
  const edgeEntry = isForward ? entries[entries.length - 1] : entries[0];
  const isAtEdge = selectedEntries.length === 1 && selectedEntries[0].path === edgeEntry?.path;

  if (!isAtEdge || extendSelection) {
    activeFileBrowser[method](extendSelection);
    return;
  }

  const fileBrowsers = getVisibleFileBrowsers();
  const nextFileBrowser = fileBrowsers[fileBrowsers.indexOf(activeFileBrowser) + (isForward ? 1 : -1)];

  if (nextFileBrowser) {
    nextFileBrowser[method]();
  }
  else if (!isForward) {
    clearSelections();
    emit('update:selectedEntries', []);
    focusInput();
  }
}

function handleInputKeydown(event: KeyboardEvent) {
  const [firstFileBrowser] = getVisibleFileBrowsers();
  const areResultsCurrent = globalSearchStore.resultsQuery === globalSearchStore.query.trim();

  if (!firstFileBrowser || !areResultsCurrent) return;

  if (event.key === 'ArrowDown') {
    event.preventDefault();
    clearSelections();
    firstFileBrowser.navigateDown();
  }
  else if (event.key === 'Enter') {
    event.preventDefault();
    handleSearchEntryOpen(firstFileBrowser.entries[0]);
  }
}

defineExpose({
  getActiveFileBrowser,
  clearSelections,
  navigateResults,
});

function handleSearchEntryOpen(entry: DirEntry) {
  emit('openEntry', entry);
}

function handleClose() {
  emit('close');
}

function clearQuery() {
  globalSearchStore.clearQuery();
  inputRef.value?.focus();
}

function focusInput() {
  setTimeout(() => {
    inputRef.value?.focus();
  }, 0);
}

watch(() => globalSearchStore.isOpen, async (isOpen) => {
  if (isOpen) {
    showOptions.value = true;
    await globalSearchStore.refreshStatus();
    globalSearchStore.startStatusPolling();
    focusInput();
  }
}, { immediate: true });

watch(() => route.name, async (routeName) => {
  if (routeName === 'navigator' && globalSearchStore.isOpen) {
    await globalSearchStore.refreshStatus();
    globalSearchStore.startStatusPolling();
  }
});

onActivated(async () => {
  if (globalSearchStore.isOpen) {
    await globalSearchStore.refreshStatus();
    globalSearchStore.startStatusPolling();
  }
});

onMounted(() => {
  focusInput();
});

</script>

<template>
  <div class="global-search-view">
    <div class="global-search-view__header">
      <div class="global-search-view__search-container">
        <SearchIcon
          v-if="!globalSearchStore.isSearching"
          :size="18"
          class="global-search-view__search-icon"
        />
        <LoaderCircleIcon
          v-else
          :size="18"
          class="global-search-view__search-icon global-search-view__search-icon--loading"
        />
        <SearchQueryInput
          ref="inputRef"
          :query="globalSearchStore.query"
          :placeholder="t('globalSearch.title')"
          :disabled="!hasIndexData && globalSearchStore.scanPhase === 'idle'"
          @update:query="globalSearchStore.setQuery"
          @update:suggesting="isSuggestingFilters = $event"
          @keydown="handleInputKeydown"
        />
        <Button
          v-if="globalSearchStore.query"
          variant="ghost"
          size="icon"
          class="global-search-view__clear-button"
          :aria-label="t('globalSearch.clearSearchField')"
          @click="clearQuery"
        >
          <XIcon :size="16" />
        </Button>
      </div>
      <div class="global-search-view__header-actions">
        <Button
          variant="ghost"
          size="icon"
          class="global-search-view__options-toggle"
          :data-active="showOptions || undefined"
          @click="toggleOptions"
        >
          <SlidersHorizontalIcon :size="18" />
        </Button>
        <Button
          variant="outline"
          size="icon"
          class="global-search-view__close"
          @click="handleClose"
        >
          <XIcon :size="18" />
        </Button>
      </div>
    </div>

    <div
      v-if="hasIndexData"
      class="global-search-view__filters"
    >
      <SearchFilterChips
        :query="globalSearchStore.query"
        @update:query="updateQuery"
      />
      <SearchFilterHint
        v-if="!isSuggestingFilters"
        :query="globalSearchStore.query"
        @update:query="updateQuery"
      />
    </div>

    <div
      v-if="showOptions"
      class="global-search-view__options"
    >
      <div class="global-search-view__options-group">
        <span class="global-search-view__options-group-title">{{ t('globalSearch.results') }}</span>
        <div class="global-search-view__options-row">
          <Checkbox
            id="include-files"
            :model-value="includeFiles"
            @update:model-value="setIncludeFiles"
          />
          <Label
            for="include-files"
            class="global-search-view__option-label"
          >
            {{ t('globalSearch.showFiles') }}
          </Label>
        </div>
        <div class="global-search-view__options-row">
          <Checkbox
            id="include-directories"
            :model-value="includeDirectories"
            @update:model-value="setIncludeDirectories"
          />
          <Label
            for="include-directories"
            class="global-search-view__option-label"
          >
            {{ t('globalSearch.showDirectories') }}
          </Label>
        </div>
      </div>

      <div class="global-search-view__options-group">
        <span class="global-search-view__options-group-title">{{ t('common.options') }}</span>
        <div class="global-search-view__options-row">
          <Checkbox
            id="exact-match"
            :model-value="exactMatch"
            @update:model-value="setExactMatch"
          />
          <Label
            for="exact-match"
            class="global-search-view__option-label"
          >
            {{ t('globalSearch.exactMatch') }}
          </Label>
        </div>
        <div class="global-search-view__options-row">
          <Checkbox
            id="typo-tolerance"
            :model-value="typoTolerance"
            @update:model-value="setTypoTolerance"
          />
          <Label
            for="typo-tolerance"
            class="global-search-view__option-label"
          >
            {{ t('globalSearch.typoTolerance') }}
          </Label>
        </div>
      </div>

      <div class="global-search-view__options-group">
        <span class="global-search-view__options-group-title">{{ t('settings.globalSearch.resultLimit') }}</span>
        <NumberField
          :model-value="resultLimit"
          class="global-search-view__options-limit-field"
          :min="10"
          :max="500"
          :step="10"
          @update:model-value="setResultLimit"
        >
          <NumberFieldContent>
            <NumberFieldDecrement />
            <NumberFieldInput />
            <NumberFieldIncrement />
          </NumberFieldContent>
        </NumberField>
      </div>
    </div>

    <div class="global-search-view__content">
      <div
        v-if="showScanProgress"
        class="global-search-view__scan-status"
      >
        <div class="global-search-view__scan-info">
          <span class="global-search-view__scan-text">
            {{ scanStatusText }}
          </span>
          <span
            v-if="globalSearchStore.currentDriveRoot && !isCommitting && !isCanceling && !globalSearchStore.isParallelScan"
            class="global-search-view__scan-drive"
          >
            {{ globalSearchStore.currentDriveRoot }}
          </span>
        </div>
        <div class="global-search-view__scan-items">
          {{ t('globalSearch.indexedItems') }}: {{ globalSearchStore.scanIndexedItemCount.toLocaleString() }}
        </div>
        <div
          v-if="globalSearchStore.currentScanPath"
          class="global-search-view__scan-debug-path"
        >
          {{ globalSearchStore.currentScanPath }}
        </div>
      </div>

      <div
        v-if="globalSearchStore.results.length > 0"
        class="global-search-view__results-header"
      >
        {{ t('globalSearch.searchStats.foundOnDrives', { items: t('common.itemCount', totalResultsCount), count: groupedResults.length }) }}
      </div>

      <ScrollArea class="global-search-view__results">
        <div class="global-search-view__results-inner">
          <EmptyState
            v-if="!hasIndexData && !globalSearchStore.isScanInProgress && !globalSearchStore.isCommitting"
            :icon="SearchIcon"
            :title="t('globalSearch.searchDataIncomplete')"
            :description="t('globalSearch.noDrivesSelected')"
            :bordered="false"
          />

          <div
            v-else-if="!globalSearchStore.hasSearchTerms"
            class="global-search-view__empty"
          >
            <SearchIcon
              :size="48"
              class="global-search-view__empty-icon"
            />
            <span class="global-search-view__empty-title">
              {{ t('globalSearch.title') }}
            </span>
            <span class="global-search-view__empty-description">
              {{ t('globalSearch.searchStats.itemsIndexed', { count: globalSearchStore.indexedItemCount.toLocaleString() }, globalSearchStore.indexedItemCount) }}
              ({{ t('globalSearch.searchStats.searchingLevelsDeep', scanDepth) }}<template v-if="lastScanLabel">, {{ lastScanLabel }}</template>)
            </span>
            <div class="global-search-view__examples">
              <span class="global-search-view__empty-description">{{ t('searchFilters.examples.title') }}</span>
              <button
                v-for="example in FILTER_EXAMPLES"
                :key="example.query"
                type="button"
                class="global-search-view__example"
                @click="updateQuery(`${example.query} `)"
              >
                <bdi class="global-search-view__example-query">{{ example.query }}</bdi>
                {{ t(example.labelKey) }}
              </button>
            </div>
            <Button
              variant="outline"
              class="global-search-view__settings-button"
              @click="openSearchSettings"
            >
              <SettingsIcon :size="14" />
              {{ t('globalSearch.showSearchSettings') }}
            </Button>
          </div>

          <EmptyState
            v-else-if="globalSearchStore.results.length === 0 && !globalSearchStore.isSearching"
            :icon="SearchIcon"
            :title="t('globalSearch.searchStats.nothingFound')"
            :description="emptyDescription"
            :bordered="false"
          >
            <template #footer>
              <div class="global-search-view__empty-actions">
                <Button
                  v-if="hiddenFilterType"
                  class="global-search-view__settings-button"
                  @click="showHiddenFilterType"
                >
                  {{ hiddenFilterType === 'files' ? t('globalSearch.showFiles') : t('globalSearch.showDirectories') }}
                </Button>
                <Button
                  v-if="activeFilters"
                  variant="outline"
                  class="global-search-view__settings-button"
                  @click="removeFilters"
                >
                  <XIcon :size="14" />
                  {{ t('searchFilters.removeAll') }}
                </Button>
                <Button
                  variant="outline"
                  class="global-search-view__settings-button"
                  @click="openSearchSettings"
                >
                  <SettingsIcon :size="14" />
                  {{ t('globalSearch.showSearchSettings') }}
                </Button>
              </div>
            </template>
          </EmptyState>

          <template v-else-if="globalSearchStore.results.length > 0">
            <div
              v-for="group in groupedResults"
              :key="group.driveRoot"
              class="global-search-view__drive-group"
            >
              <button
                class="global-search-view__drive-header"
                @click="toggleDriveCollapse(group.driveRoot)"
              >
                <component
                  :is="group.driveInfo?.is_removable ? UsbIcon : HardDriveIcon"
                  :size="16"
                  class="global-search-view__drive-icon"
                />
                <span class="global-search-view__drive-name">
                  {{ group.driveInfo?.name || group.driveRoot }}
                </span>
                <span class="global-search-view__drive-count">
                  {{ t('common.itemCount', group.entries.length) }}
                </span>
                <ChevronDownIcon
                  :size="16"
                  class="global-search-view__drive-chevron"
                  :class="{ 'global-search-view__drive-chevron--collapsed': isDriveCollapsed(group.driveRoot) }"
                />
              </button>

              <div
                v-if="!isDriveCollapsed(group.driveRoot)"
                class="global-search-view__list"
              >
                <FileBrowser
                  :ref="(element: any) => setSearchFileBrowserRef(element as FileBrowserInstance, group.driveRoot)"
                  :external-entries="group.entries"
                  :base-path="group.driveRoot"
                  layout="list"
                  :hide-toolbar="true"
                  :hide-status-bar="true"
                  :track-relative-time="false"
                  :entry-description="getEntryDescription"
                  :entry-rank="getEntryMatchRank"
                  @open-entry="handleSearchEntryOpen"
                  @update:selected-entries="(entries: DirEntry[]) => handleSearchSelectionChange(entries, group.driveRoot)"
                />
              </div>
            </div>
          </template>
        </div>
      </ScrollArea>
    </div>
  </div>
</template>

<style scoped>
.global-search-view {
  --results-header-height: 36px;
  --search-scroll-gutter: 18px;

  display: flex;
  height: 100%;
  flex-direction: column;
  border: 1px dashed hsl(var(--border));
}

.global-search-view__header {
  display: flex;
  align-items: center;
  padding: 8px;
  padding-bottom: 0;
  gap: 12px;
}

.global-search-view__search-container {
  position: relative;
  display: flex;
  flex: 1;
  align-items: center;
}

.global-search-view__search-icon {
  position: absolute;
  z-index: 1;
  color: hsl(var(--muted-foreground));
  inset-inline-start: 12px;
  pointer-events: none;
}

.global-search-view__search-icon--loading {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  from {
    transform: rotate(0deg);
  }

  to {
    transform: rotate(360deg);
  }
}

.global-search-view__clear-button {
  position: absolute;
  width: 32px;
  height: 32px;
  inset-inline-end: 4px;
}

.global-search-view__filters {
  display: flex;
  flex-direction: column;
  padding: 8px 8px 0;
  gap: 8px;
}

.global-search-view__content {
  display: flex;
  overflow: hidden;
  min-width: 0;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  padding: 0 8px;
  padding-right: 0;
}

.global-search-view__scan-status {
  display: flex;
  overflow: hidden;
  min-width: 0;
  max-width: 100%;
  flex-direction: column;
  padding: 12px 16px;
  background-color: hsl(var(--primary) / 5%);
  gap: 8px;
}

.global-search-view__scan-info {
  display: flex;
  min-width: 0;
  flex-wrap: wrap;
  align-items: center;
  font-size: 13px;
  gap: 8px;
}

.global-search-view__scan-text {
  color: hsl(var(--muted-foreground));
}

.global-search-view__scan-drive {
  overflow: hidden;
  min-width: 0;
  max-width: 100%;
  padding: 2px 8px;
  border-radius: var(--radius-sm);
  background-color: hsl(var(--primary) / 15%);
  color: hsl(var(--primary));
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace;
  font-size: 12px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.global-search-view__scan-items {
  color: hsl(var(--muted-foreground));
  font-size: 12px;
}

.global-search-view__scan-debug-path {
  display: -webkit-box;
  overflow: hidden;
  width: 100%;
  min-width: 0;
  max-width: 100%;
  height: 36px;
  -webkit-box-orient: vertical;
  color: hsl(var(--muted-foreground));
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace;
  font-size: 11px;
  -webkit-line-clamp: 2;
  line-height: 18px;
  overflow-wrap: anywhere;
  white-space: normal;
  word-break: break-all;
}

.global-search-view__results {
  flex: 1;
}

.global-search-view__results-inner {
  display: flex;
  min-height: 100%;
  flex-direction: column;
  padding-right: var(--search-scroll-gutter);
  gap: 2px;
}

.global-search-view__empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 64px 16px;
  gap: 12px;
  text-align: center;
}

.global-search-view__empty-icon {
  color: hsl(var(--muted-foreground) / 30%);
}

.global-search-view__empty-title {
  color: hsl(var(--foreground));
  font-size: 16px;
  font-weight: 500;
}

.global-search-view__empty-description {
  color: hsl(var(--muted-foreground));
  font-size: 13px;
}

.global-search-view__examples {
  display: flex;
  max-width: 100%;
  flex-direction: column;
  align-items: stretch;
  margin-top: 8px;
  gap: 4px;
}

.global-search-view__example {
  display: flex;
  align-items: center;
  border: none;
  border-radius: var(--radius-sm);
  background-color: transparent;
  color: hsl(var(--muted-foreground));
  cursor: pointer;
  font-size: 13px;
  gap: 10px;
  padding-block: 6px;
  padding-inline: 10px;
}

.global-search-view__example:hover {
  background-color: hsl(var(--secondary));
}

.global-search-view__example:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
}

.global-search-view__example-query {
  border-radius: var(--radius-xs);
  background-color: hsl(var(--primary) / 12%);
  color: hsl(var(--foreground));
  font-weight: 500;
  padding-block: 2px;
  padding-inline: 6px;
}

.global-search-view__empty-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  column-gap: 8px;
}

.global-search-view__settings-button {
  margin-top: 8px;
  gap: 6px;
}

.global-search-view__header-actions {
  display: flex;
  align-items: center;
  gap: 4px;
}

.global-search-view__options-toggle {
  color: hsl(var(--muted-foreground));
}

.global-search-view__options-toggle[data-active] {
  background-color: hsl(var(--primary) / 10%);
  color: hsl(var(--primary));
}

.global-search-view__options {
  display: flex;
  flex-wrap: wrap;
  padding: 12px 16px;
  border-radius: var(--radius-sm);
  border-bottom: 1px solid hsl(var(--border));
  margin: 8px 0 16px;
  background-color: hsl(var(--muted) / 30%);
  gap: 24px;
}

.global-search-view__options-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.global-search-view__options-group-title {
  color: hsl(var(--muted-foreground));
  font-size: 11px;
  font-weight: 500;
  text-transform: uppercase;
}

.global-search-view__options-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.global-search-view__option-label {
  cursor: pointer;
  font-size: 13px;
  font-weight: 400;
}

.global-search-view__options-limit-field {
  width: 120px;
}

.global-search-view__results-header {
  height: var(--results-header-height);
  padding: 0 2px;
  background-color: transparent;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  font-weight: 500;
  line-height: var(--results-header-height);
}

.global-search-view__drive-header {
  position: sticky;
  z-index: 5;
  top: 0;
  display: flex;
  width: 100%;
  align-items: center;
  padding: 12px 16px;
  border: none;
  border-radius: var(--radius-sm);
  background-color: hsl(var(--background-2));
  color: hsl(var(--foreground));
  cursor: pointer;
  font-size: 13px;
  font-weight: 500;
  gap: 10px;
  text-align: left;
}

.global-search-view__drive-header:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: -2px;
}

.global-search-view__drive-icon {
  flex-shrink: 0;
  color: hsl(var(--primary));
}

.global-search-view__drive-name {
  flex: 1;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, "Liberation Mono", "Courier New", monospace;
}

.global-search-view__drive-count {
  padding: 2px 8px;
  border-radius: 9999px;
  background-color: hsl(var(--secondary));
  color: hsl(var(--muted-foreground));
  font-size: 11px;
  font-weight: 500;
}

.global-search-view__drive-chevron {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
  transition: transform var(--motion-quick) var(--motion-ease);
}

.global-search-view__drive-chevron--collapsed {
  transform: rotate(-90deg);
}

.global-search-view__list {
  display: flex;
  flex-direction: column;
}

</style>
