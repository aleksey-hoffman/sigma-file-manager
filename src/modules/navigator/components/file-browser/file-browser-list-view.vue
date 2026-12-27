<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { storeToRefs } from 'pinia';
import { useI18n } from 'vue-i18n';
import { computed, ref } from 'vue';
import { LinkIcon } from '@lucide/vue';
import type { DirEntry } from '@/types/dir-entry';
import { formatBytes } from './utils';
import { useClipboardStore } from '@/stores/runtime/clipboard';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useLinkMetadataStore } from '@/stores/runtime/link-metadata';
import { useItemCountsStore } from '@/stores/runtime/item-counts';
import { useMediaDetailsStore } from '@/stores/runtime/media-details';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { usePlatformStore } from '@/stores/runtime/platform';
import FileBrowserEntryIcon from './file-browser-entry-icon.vue';
import FileBrowserOnlineOnlyIcon from './file-browser-online-only-icon.vue';
import { useRelativeDateDisplayClock } from '@/composables/use-relative-date-display';
import { getEntryAccessibleName } from './utils/entry-accessible-name';
import { useFileBrowserContext } from './composables/use-file-browser-context';
import { useFileBrowserTags } from './composables/use-file-browser-tags';
import {
  DIR_SIZE_HINT_MESSAGE_KEYS,
  getKnownDirSizeBytes,
  getSettledDirSizeDisplay,
  UNKNOWN_DIR_SIZE,
} from '@/utils/dir-size-display';
import { getOriginalLocationDisplay } from '@/utils/trash-entry';
import {
  useFileBrowserVisibleListColumns,
  type FileBrowserVisibleOptionalListColumn,
} from './composables/use-file-browser-visible-list-columns';
import FileBrowserListViewColumnCell from './file-browser-list-view-column-cell.vue';
import FileBrowserGridSectionBar from './file-browser-grid-section-bar.vue';
import type {
  FileBrowserListSectionVirtualRow,
  FileBrowserListVirtualRow,
} from './composables/use-file-browser-virtual-layout';
import type { ItemTag } from '@/types/user-stats';
import type { MediaDetails } from '@/types/media-details';
import type { MediaListColumnId } from '@/types/user-settings';
import {
  getDirEntryKindKey,
  getDirEntryLinksDisplay,
  getDirEntryLinkStatusKey,
} from '@/utils/dir-entry-link-metadata';
import { getMediaColumnText, getMediaDateTimestamp, MEDIA_LIST_COLUMN_IDS } from '@/utils/media-details';
import {
  formatAbsoluteDateDisplay,
  formatRelativeDateDisplay,
} from '@/utils/relative-date-display';

interface FileBrowserListDateDisplay {
  primary: string;
  absolute: string;
  showHoverSwap: boolean;
}

interface FileBrowserListTagBadge {
  id: string;
  name: string;
  style: Record<string, string>;
}

interface FileBrowserListSizeDisplay {
  display: string | null;
  title?: string;
  isLoadingWithProgress: boolean;
  isSkeletonVisible: boolean;
}

interface FileBrowserListSectionDisplayRow {
  kind: 'section';
  key: string;
  ariaRowIndex: number;
  label: string;
  count: number;
  icon: FileBrowserListSectionVirtualRow['icon'];
  entryStyle: Record<string, string>;
}

type FileBrowserListVisibleRow = FileBrowserListSectionDisplayRow | (FileBrowserListDisplayRow & {
  kind: 'entry';
});

interface FileBrowserListDisplayRow extends FileBrowserListVirtualRow {
  entry: DirEntry;
  entryDescription: string | undefined;
  accessibleName: string;
  ariaRowIndex: number;
  isTabStop: boolean;
  entryStyle: Record<string, string>;
  isSelected: boolean;
  isDimmed: boolean;
  isInClipboard: boolean;
  clipboardType: string | undefined;
  itemsDisplay: string;
  sizeDisplay: string | null;
  sizeTitle: string | undefined;
  isDirLoadingWithProgress: boolean;
  isSizeSkeletonVisible: boolean;
  modifiedDate: FileBrowserListDateDisplay;
  createdDate: FileBrowserListDateDisplay;
  originalLocation: string;
  deletedDate: FileBrowserListDateDisplay;
  selectedTagIds: string[];
  tagBadges: FileBrowserListTagBadge[];
  tagSummary: string;
  isTagSelectorMounted: boolean;
  kindLabel: string;
  linksDisplay: string;
  linkStatusLabel: string;
  isLinkSkeletonVisible: boolean;
  isMediaLoading: boolean;
  takenDate: FileBrowserListDateDisplay;
  mediaTexts: Partial<Record<MediaListColumnId, string>>;
  linkTargetKindLabel: string;
  memoKey: string;
}

const emptyDateDisplay: FileBrowserListDateDisplay = {
  primary: '',
  absolute: '',
  showHoverSwap: false,
};

const emptySizeDisplay: FileBrowserListSizeDisplay = {
  display: null,
  isLoadingWithProgress: false,
  isSkeletonVisible: false,
};

const props = withDefaults(defineProps<{
  trackRelativeTime?: boolean;
}>(), {
  trackRelativeTime: true,
});

const ctx = useFileBrowserContext();

const clipboardStore = useClipboardStore();
const dirSizesStore = useDirSizesStore();
const linkMetadataStore = useLinkMetadataStore();
const itemCountsStore = useItemCountsStore();
const mediaDetailsStore = useMediaDetailsStore();
const userSettingsStore = useUserSettingsStore();
const platformStore = usePlatformStore();
const { clipboardItems, clipboardType, showClipboardUi } = storeToRefs(clipboardStore);
const { t, locale } = useI18n();
const activeTagSelectorPath = ref<string | null>(null);

const {
  columnVisibility,
  visibleListColumns,
  visibleOptionalListColumns,
  visibleListColumnOrderKey,
} = useFileBrowserVisibleListColumns();

function getOptionalColumnId(column: FileBrowserVisibleOptionalListColumn) {
  return column.id;
}

const showModifiedColumn = computed(() => columnVisibility.value.modified);
const showCreatedColumn = computed(() => columnVisibility.value.created);
const showDeletedAtColumn = computed(() => columnVisibility.value.deletedAt === true);
const showTakenColumn = computed(() => columnVisibility.value.dateTaken === true);
const visibleMediaColumnIds = computed(() => MEDIA_LIST_COLUMN_IDS.filter(columnId => columnVisibility.value[columnId]));
const shouldTrackListRelativeTime = computed(() => {
  return props.trackRelativeTime
    && (showModifiedColumn.value || showCreatedColumn.value || showDeletedAtColumn.value || showTakenColumn.value)
    && ctx.entries.value.some(entry => (
      entry.modified_time > 0 || entry.created_time > 0 || (entry.trash_metadata?.deleted_at ?? 0) > 0
    ));
});
const { clockRef: listModifiedClock } = useRelativeDateDisplayClock(shouldTrackListRelativeTime);
const visibleColumnMemoKey = computed(() => {
  const visible = columnVisibility.value;

  return [
    visibleListColumnOrderKey.value,
    visible.items && 'items',
    visible.size && 'size',
    visible.modified && 'modified',
    visible.created && 'created',
    visible.tags && 'tags',
    visible.kind && 'kind',
    visible.links && 'links',
    visible.linkStatus && 'linkStatus',
    visible.linkTarget && 'linkTarget',
    visible.originalLocation && 'originalLocation',
    visible.deletedAt && 'deletedAt',
    ...visibleMediaColumnIds.value,
  ].filter(Boolean).join('|');
});
const {
  availableTags,
  getEntryTagIds,
  getEntryTags,
  toggleTagForEntries,
  createTagForEntries,
  renameTag,
  updateTagColor,
  setTags,
} = useFileBrowserTags();

const clipboardPathsMap = computed(() => {
  if (!showClipboardUi.value) {
    return new Map<string, string>();
  }

  const map = new Map<string, string>();

  for (const item of clipboardItems.value) {
    map.set(item.path, clipboardType.value || '');
  }

  return map;
});

function getEntrySizeDisplay(entry: DirEntry): FileBrowserListSizeDisplay {
  if (entry.is_file) {
    return {
      display: formatBytes(entry.size),
      isLoadingWithProgress: false,
      isSkeletonVisible: false,
    };
  }

  const knownSize = getKnownDirSizeBytes(entry);

  if (knownSize !== null) {
    return {
      display: formatBytes(knownSize),
      isLoadingWithProgress: false,
      isSkeletonVisible: false,
    };
  }

  const sizeInfo = dirSizesStore.getSize(entry.path);

  if (!sizeInfo) {
    return {
      display: UNKNOWN_DIR_SIZE,
      isLoadingWithProgress: false,
      isSkeletonVisible: false,
    };
  }

  const settledSize = getSettledDirSizeDisplay(sizeInfo);

  if (settledSize) {
    return {
      display: settledSize.text,
      title: settledSize.hint ? t(DIR_SIZE_HINT_MESSAGE_KEYS[settledSize.hint]) : undefined,
      isLoadingWithProgress: dirSizesStore.isRefreshing(entry.path),
      isSkeletonVisible: false,
    };
  }

  if (sizeInfo.status === 'Loading') {
    if (sizeInfo.size > 0) {
      return {
        display: formatBytes(sizeInfo.size),
        isLoadingWithProgress: true,
        isSkeletonVisible: false,
      };
    }

    return {
      display: null,
      isLoadingWithProgress: false,
      isSkeletonVisible: true,
    };
  }

  return {
    display: formatBytes(sizeInfo.size),
    isLoadingWithProgress: false,
    isSkeletonVisible: false,
  };
}

function getItemsDisplay(entry: DirEntry): string {
  if (entry.is_file) {
    return '—';
  }

  return entry.item_count !== null ? t('common.itemCount', { count: entry.item_count }) : '—';
}

function getLinkStatusDisplay(entry: DirEntry): string {
  const statusKey = getDirEntryLinkStatusKey(entry);

  return statusKey ? t(statusKey) : '—';
}

function getDateDisplay(timestamp: number): FileBrowserListDateDisplay {
  const absolute = formatAbsoluteDateDisplay(
    timestamp,
    userSettingsStore.userSettings.dateTime,
    locale.value,
  );
  const primary = formatRelativeDateDisplay({
    timestamp,
    referenceNowMs: listModifiedClock.value,
    dateTimeOptions: userSettingsStore.userSettings.dateTime,
    appLocale: locale.value,
    translate: t,
  });

  return {
    primary,
    absolute,
    showHoverSwap: timestamp > 0 && primary !== absolute,
  };
}

function createTagBadge(tag: ItemTag): FileBrowserListTagBadge {
  return {
    id: tag.id,
    name: tag.name,
    style: {
      backgroundColor: `${tag.color}25`,
      color: tag.color,
    },
  };
}

function getEntryTagSummary(tags: ItemTag[], selectedTagIds: string[]): string {
  if (tags.length > 0) {
    return tags.map(tag => tag.name).join(', ');
  }

  if (selectedTagIds.length > 0) {
    return selectedTagIds.join(', ');
  }

  return t('tags.title');
}

function getMediaTexts(details: MediaDetails | null | undefined): Partial<Record<MediaListColumnId, string>> {
  const texts: Partial<Record<MediaListColumnId, string>> = {};

  for (const columnId of visibleMediaColumnIds.value) {
    const text = columnId === 'dateTaken' ? null : getMediaColumnText(details, columnId, locale.value, t);

    if (text) {
      texts[columnId] = text;
    }
  }

  return texts;
}

function getTakenDate(details: MediaDetails | null | undefined): FileBrowserListDateDisplay {
  const timestamp = details ? getMediaDateTimestamp(details) : 0;

  return timestamp
    ? getDateDisplay(timestamp)
    : {
        ...emptyDateDisplay,
        primary: '—',
      };
}

async function handleToggleEntryTag(entry: DirEntry, tagId: string) {
  await toggleTagForEntries([entry], tagId);
}

async function handleCreateEntryTag(entry: DirEntry, name: string) {
  await createTagForEntries([entry], name);
}

function openEntryTagSelector(entryPath: string) {
  activeTagSelectorPath.value = entryPath;
}

function handleEntryTagsOpenChange(entryPath: string, open: boolean) {
  if (!open && activeTagSelectorPath.value === entryPath) {
    activeTagSelectorPath.value = null;
  }
}

function handleEntryKeydown(event: KeyboardEvent, entry: DirEntry): void {
  if (event.code === 'Space') {
    event.preventDefault();
    return;
  }

  if (event.key === 'Enter' && event.altKey && platformStore.isWindows) {
    event.preventDefault();
    event.stopPropagation();

    const entriesForProperties = ctx.selectedEntries.value.length > 0
      ? [...ctx.selectedEntries.value]
      : [entry];

    void ctx.openProperties(entriesForProperties);
  }
}

function getEntryStyle(row: FileBrowserListVirtualRow): Record<string, string> {
  return {
    height: `${row.size}px`,
  };
}

/** Screen readers count from one, and the header is the first row. */
function getAriaRowIndex(rowIndex: number): number {
  return rowIndex + 2;
}

function createDisplayRow(row: FileBrowserListVirtualRow): FileBrowserListDisplayRow {
  const visible = columnVisibility.value;
  const entry = itemCountsStore.mergeEntry(linkMetadataStore.mergeEntry(row.entry), ctx.showHiddenFiles.value);
  const sizeDisplay = visible.size ? getEntrySizeDisplay(entry) : emptySizeDisplay;
  const selectedTagIds = visible.tags ? getEntryTagIds(entry) : [];
  const selectedTags = visible.tags ? getEntryTags(entry) : [];
  const tagBadges = selectedTags.map(createTagBadge);
  const entryDescription = ctx.entryDescription?.(entry);
  const clipboardPathType = clipboardPathsMap.value.get(entry.path) || undefined;
  const isSelected = ctx.isEntrySelected(entry);
  const isDimmed = ctx.isEntryDimmed(entry);
  const kindLabel = visible.kind ? t(getDirEntryKindKey(entry)) : '';
  const linkTargetKindLabel = visible.linkTarget && entry.link_type ? t(getDirEntryKindKey(entry)) : '';
  const isMetadataColumnVisible = visible.links || visible.linkStatus;
  const itemsDisplay = visible.items ? getItemsDisplay(entry) : '';
  const modifiedDate = visible.modified ? getDateDisplay(entry.modified_time) : emptyDateDisplay;
  const createdDate = visible.created ? getDateDisplay(entry.created_time) : emptyDateDisplay;
  const originalLocation = visible.originalLocation ? getOriginalLocationDisplay(entry, t) : '';
  const deletedDate = visible.deletedAt ? getDateDisplay(entry.trash_metadata?.deleted_at ?? 0) : emptyDateDisplay;
  const isLinkSkeletonVisible = isMetadataColumnVisible && linkMetadataStore.isSkeletonVisible(entry.path);
  const linksDisplay = visible.links ? getDirEntryLinksDisplay(entry) : '';
  const linkStatusLabel = visible.linkStatus ? getLinkStatusDisplay(entry) : '';
  const mediaDetails = visibleMediaColumnIds.value.length > 0 ? mediaDetailsStore.getDetails(entry) : null;
  const isMediaLoading = mediaDetails === undefined;
  const mediaTexts = getMediaTexts(mediaDetails);
  const takenDate = visible.dateTaken ? getTakenDate(mediaDetails) : emptyDateDisplay;
  const isTagSelectorMounted = visible.tags && activeTagSelectorPath.value === entry.path;
  const tagSummary = visible.tags ? getEntryTagSummary(selectedTags, selectedTagIds) : '';
  const shownDate = [modifiedDate, deletedDate, createdDate].find(date => date.absolute);
  const accessibleName = getEntryAccessibleName({
    entry,
    clipboardType: clipboardPathType,
    size: sizeDisplay.display,
    date: shownDate?.primary ?? '',
    tags: selectedTags.map(tag => tag.name),
    description: entryDescription,
    translate: t,
  });
  const ariaRowIndex = getAriaRowIndex(row.rowIndex);
  const isTabStop = ctx.tabStopPath.value === row.entry.path;
  const memoParts = [
    accessibleName,
    ariaRowIndex,
    isTabStop ? 'tab-stop' : '',
    visibleColumnMemoKey.value,
    row.key,
    row.size,
    entry.name,
    entry.path,
    entry.is_dir ? 'dir' : 'file',
    entry.is_hidden ? 'hidden' : '',
    entry.is_online_only ? 'online-only' : '',
    entry.link_target ?? '',
    linkTargetKindLabel,
    entry.link_status ?? '',
    entryDescription ?? '',
    isSelected ? 'selected' : '',
    clipboardPathType ?? '',
    itemsDisplay,
    sizeDisplay.display ?? '',
    sizeDisplay.title ?? '',
    sizeDisplay.isLoadingWithProgress ? 'loading-size' : '',
    sizeDisplay.isSkeletonVisible ? 'size-skeleton' : '',
    modifiedDate.primary,
    modifiedDate.absolute,
    createdDate.primary,
    createdDate.absolute,
    originalLocation,
    deletedDate.primary,
    deletedDate.absolute,
    selectedTagIds.join(','),
    selectedTags.map(tag => `${tag.id}:${tag.name}:${tag.color}`).join(','),
    tagSummary,
    kindLabel,
    linksDisplay,
    linkStatusLabel,
    isLinkSkeletonVisible ? 'link-skeleton' : '',
    isMediaLoading ? 'media-loading' : '',
    takenDate.primary,
    takenDate.absolute,
    JSON.stringify(mediaTexts),
    isTagSelectorMounted ? 'tags-open' : '',
    isDimmed ? 'dimmed' : '',
  ];

  return {
    ...row,
    entry,
    entryDescription,
    accessibleName,
    ariaRowIndex,
    isTabStop,
    entryStyle: getEntryStyle(row),
    isSelected,
    isDimmed,
    isInClipboard: clipboardPathType !== undefined,
    clipboardType: clipboardPathType,
    itemsDisplay,
    sizeDisplay: sizeDisplay.display,
    sizeTitle: sizeDisplay.title,
    isDirLoadingWithProgress: sizeDisplay.isLoadingWithProgress,
    isSizeSkeletonVisible: sizeDisplay.isSkeletonVisible,
    modifiedDate,
    createdDate,
    originalLocation,
    deletedDate,
    selectedTagIds,
    tagBadges,
    tagSummary,
    isTagSelectorMounted,
    kindLabel,
    linksDisplay,
    linkStatusLabel,
    isLinkSkeletonVisible,
    isMediaLoading,
    takenDate,
    mediaTexts,
    linkTargetKindLabel,
    memoKey: memoParts.join('|'),
  };
}

const visibleRows = computed<FileBrowserListVisibleRow[]>(() => {
  const rows: FileBrowserListVisibleRow[] = [];

  for (const row of ctx.visibleVirtualRows.value) {
    if (row.type === 'list-section') {
      rows.push({
        kind: 'section',
        key: row.key,
        ariaRowIndex: getAriaRowIndex(row.rowIndex),
        label: row.labelKey ? t(row.labelKey) : '',
        count: row.count,
        icon: row.icon,
        entryStyle: {
          height: `${row.size}px`,
          paddingTop: `${row.contentPaddingTop}px`,
        },
      });
      continue;
    }

    if (row.type === 'list-entry') {
      rows.push({
        kind: 'entry',
        ...createDisplayRow(row),
      });
    }
  }

  return rows;
});
</script>

<template>
  <div
    class="file-browser-list-view"
    @contextmenu.self="ctx.handleBackgroundContextMenu"
  >
    <div
      class="file-browser-list-view__column-width-sizer"
      aria-hidden="true"
    >
      <span
        v-for="column in visibleListColumns"
        :key="column.id"
      />
    </div>
    <div
      :key="ctx.currentPath.value"
      class="file-browser-list-view__list file-browser-list-view__list--animate"
      :style="ctx.virtualSpacerStyle.value"
      :data-virtual-total-rows="ctx.virtualRows.value.length"
      :data-virtual-visible-rows="visibleRows.length"
    >
      <div
        class="file-browser-list-view__virtual-window"
        :style="ctx.virtualWindowStyle.value"
      >
        <div
          v-for="row in visibleRows"
          :key="row.key"
          v-memo="row.kind === 'section' ? [row.key, row.label, row.count, row.ariaRowIndex] : [row.memoKey]"
          class="file-browser-list-view__virtual-row"
        >
          <div
            v-if="row.kind === 'section'"
            role="row"
            :aria-rowindex="row.ariaRowIndex"
            class="file-browser-list-view__section"
            :style="row.entryStyle"
          >
            <FileBrowserGridSectionBar
              role="gridcell"
              :aria-colspan="visibleListColumns.length"
              :label="row.label"
              :count="row.count"
              :icon="row.icon"
            />
          </div>
          <div
            v-else
            role="row"
            :tabindex="row.isTabStop ? 0 : -1"
            :aria-rowindex="row.ariaRowIndex"
            :aria-selected="row.isSelected"
            :aria-label="row.accessibleName"
            class="file-browser-list-view__entry"
            :class="{
              'file-browser-list-view__entry--dir': row.entry.is_dir,
              'file-browser-list-view__entry--file': row.entry.is_file,
              'file-browser-list-view__entry--hidden': row.entry.is_hidden,
              'file-browser-list-view__entry--dimmed': row.isDimmed,
            }"
            :style="row.entryStyle"
            :data-entry-path="row.entry.path"
            :data-selected="row.isSelected || undefined"
            :data-in-clipboard="row.isInClipboard || undefined"
            :data-clipboard-type="row.clipboardType"
            :data-link-status="row.entry.link_status || undefined"
            :data-drop-target="(row.entry.is_dir && !row.entry.trash_metadata) || undefined"
            @mousedown="ctx.onEntryMouseDown(row.entry, $event)"
            @mouseup="ctx.onEntryMouseUp(row.entry, $event)"
            @focus="ctx.handleEntryFocus(row.entry, $event)"
            @contextmenu="ctx.handleEntryContextMenu(row.entry)"
            @keydown="handleEntryKeydown($event, row.entry)"
          >
            <div
              role="gridcell"
              class="file-browser-list-view__entry-name"
            >
              <FileBrowserEntryIcon
                :entry="row.entry"
                :size="18"
                class="file-browser-list-view__entry-icon"
                :class="{ 'file-browser-list-view__entry-icon--folder': row.entry.is_dir }"
              />
              <div class="file-browser-list-view__entry-name-content">
                <div class="file-browser-list-view__entry-name-row">
                  <span class="file-browser-list-view__entry-text"><bdi>{{ row.entry.name }}</bdi></span>
                  <FileBrowserOnlineOnlyIcon v-if="row.entry.is_online_only" />
                  <span
                    v-if="columnVisibility.linkTarget && row.entry.link_target"
                    class="file-browser-list-view__entry-link-target"
                  >
                    <LinkIcon
                      :size="11"
                      class="file-browser-list-view__entry-link-target-icon"
                    />
                    <span
                      v-if="row.entry.link_type"
                      class="file-browser-list-view__entry-link-target-type"
                    >
                      {{ row.linkTargetKindLabel }}:
                    </span>
                    <span class="file-browser-list-view__entry-link-target-text">
                      <bdi>{{ row.entry.link_target }}</bdi>
                    </span>
                  </span>
                </div>
                <span
                  v-if="row.entryDescription"
                  class="file-browser-list-view__entry-description"
                >{{ row.entryDescription }}</span>
              </div>
            </div>
            <FileBrowserListViewColumnCell
              v-for="column in visibleOptionalListColumns"
              :key="column.id"
              :column-id="getOptionalColumnId(column)"
              :row="row"
              :available-tags="availableTags"
              @toggle-tag="handleToggleEntryTag"
              @create-tag="handleCreateEntryTag"
              @rename-tag="renameTag"
              @update-tag-color="updateTagColor"
              @reorder-tags="setTags"
              @tags-open-change="handleEntryTagsOpenChange"
              @open-tag-selector="openEntryTagSelector"
            />
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.file-browser-list-view {
  display: flex;
  flex: 1;
  flex-direction: column;
}

.file-browser-list-view__column-width-sizer {
  display: grid;
  overflow: hidden;
  width: max-content;
  min-width: 100%;
  height: 0;
  padding: 0 var(--file-browser-list-row-padding-x);
  border: 0;
  margin: 0;
  column-gap: var(--file-browser-list-column-gap);
  grid-template-columns: var(--file-browser-list-columns);
  padding-inline-end: calc(var(--file-browser-list-row-padding-x) + var(--file-browser-list-columns-button-width));
  pointer-events: none;
  visibility: hidden;
}

.file-browser-list-view__list {
  position: relative;
  display: flex;
  flex-direction: column;
}

.file-browser-list-view__virtual-window {
  position: absolute;
  display: flex;
  flex-direction: column;
  inset-inline: 0;
  will-change: transform;
}

/* Not "display: contents", WebKit doesn't expose rows inside of it to screen readers */
.file-browser-list-view__virtual-row {
  width: 100%;
  flex-shrink: 0;
}

.file-browser-list-view__section {
  display: flex;
  width: 100%;
  box-sizing: border-box;
  flex-shrink: 0;
  align-items: center;
  padding-bottom: 2px;
  background-color: hsl(var(--background-3));
}

.file-browser-list-view__section :deep(.file-browser-grid-section-bar) {
  width: 100%;
  box-sizing: border-box;
}

.file-browser-list-view__list--animate {
  animation: sigma-ui-fade-in var(--motion-standard) var(--motion-ease);
}

.file-browser-list-view__entry {
  position: relative;
  display: grid;
  width: max-content;
  min-width: 100%;
  min-height: var(--navigator-list-view-entry-height);
  padding: var(--file-browser-list-row-padding-y) var(--file-browser-list-row-padding-x);
  border: none;
  border-bottom: 1px solid hsl(var(--border) / 50%);
  background: transparent;
  color: hsl(var(--foreground));
  column-gap: var(--file-browser-list-column-gap);
  contain: layout paint style;
  cursor: default;
  font-size: 13px;
  grid-template-columns: var(--file-browser-list-columns);
  padding-inline-end: calc(var(--file-browser-list-row-padding-x) + var(--file-browser-list-columns-button-width));
  scroll-margin-top: var(--file-browser-list-header-height);
  text-align: start;
  user-select: none;
}

.file-browser-list-view__entry:focus-visible {
  outline: none;
}

.file-browser-list-view__entry--hidden {
  opacity: 0.5;
}

.file-browser-list-view__entry--dimmed {
  opacity: 0.4;
}

.file-browser-list-view__entry[data-link-status="broken"] .file-browser-list-view__entry-icon,
.file-browser-list-view__entry[data-link-status="broken"] .file-browser-list-view__entry-text {
  color: hsl(var(--dangerous));
}

.file-browser-list-view__entry[data-link-status="broken"] .file-browser-list-view__entry-text {
  text-decoration: line-through;
  text-decoration-color: hsl(var(--dangerous) / 70%);
  text-decoration-thickness: 1px;
}

.file-browser-list-view__entry-name {
  position: relative;
  z-index: 1;
  display: flex;
  overflow: hidden;
  align-items: center;
  gap: 10px;
}

.file-browser-list-view__entry-icon {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}

.file-browser-list-view__entry-icon--folder {
  color: hsl(var(--primary));
}

.file-browser-list-view__entry-name-content {
  display: flex;
  overflow: hidden;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 2px;
}

.file-browser-list-view__entry-name-row {
  display: flex;
  overflow: hidden;
  min-width: 0;
  align-items: baseline;
  gap: 8px;
}

.file-browser-list-view__entry-text {
  overflow: hidden;
  min-width: 0;
  flex-shrink: 0;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-browser-list-view__entry-description,
.file-browser-list-view__entry-link-target {
  overflow: hidden;
  color: hsl(var(--muted-foreground));
  font-size: 11px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-browser-list-view__entry-link-target {
  display: inline-flex;
  min-width: 0;
  flex: 1;
  align-items: center;
  gap: 4px;
  opacity: 0.85;
}

.file-browser-list-view__entry-link-target-icon {
  flex-shrink: 0;
}

.file-browser-list-view__entry-link-target-type {
  flex-shrink: 0;
  font-weight: 500;
}

.file-browser-list-view__entry-link-target-text {
  overflow: hidden;
  min-width: 0;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-browser-list-view__entry-link-target-skeleton {
  width: 180px;
  height: 10px;
}

:deep(.file-browser-list-view__metadata-skeleton) {
  width: 42px;
  height: 10px;
}

:deep(.file-browser-list-view__column-value) {
  overflow: hidden;
  min-width: 42px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-browser-list-view__entry-kind,
.file-browser-list-view__entry-links,
.file-browser-list-view__entry-linkStatus,
.file-browser-list-view__entry-items,
.file-browser-list-view__entry-size,
.file-browser-list-view__entry-modified,
.file-browser-list-view__entry-created,
.file-browser-list-view__entry-originalLocation,
.file-browser-list-view__entry-deletedAt,
.file-browser-list-view__entry-media,
.file-browser-list-view__entry-tags {
  position: relative;
  z-index: 1;
  overflow: hidden;
  align-content: center;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-browser-list-view__entry-tags {
  display: flex;
  align-items: center;
}

.file-browser-list-view__entry-tags :deep(.item-tags-field) {
  height: 100%;
}

.file-browser-list-view__entry-size {
  display: flex;
  align-items: center;
  gap: 6px;
}

.file-browser-list-view__entry-links,
.file-browser-list-view__entry-linkStatus {
  display: flex;
  align-items: center;
}

.file-browser-list-view__entry-links :deep(.file-browser-list-view__column-value),
.file-browser-list-view__entry-linkStatus :deep(.file-browser-list-view__column-value) {
  flex: 1;
}

:deep(.file-browser-list-view__size-skeleton) {
  width: 50px;
  height: 12px;
}

:deep(.file-browser-list-view__date-hover) {
  display: inline-block;
  max-width: 100%;
  vertical-align: bottom;
}

:deep(.file-browser-list-view__date-hover--relative) {
  display: inline-grid;
  cursor: default;
  grid-template-columns: max-content;
  grid-template-rows: max-content;
}

:deep(.file-browser-list-view__date-hover-primary),
:deep(.file-browser-list-view__date-hover-absolute) {
  grid-area: 1 / 1;
  place-self: start;
  pointer-events: none;
  transition: opacity var(--motion-standard) var(--motion-ease);
}

:deep(.file-browser-list-view__date-hover-primary) {
  opacity: 1;
}

:deep(.file-browser-list-view__date-hover-absolute) {
  opacity: 0;
}

:deep(.file-browser-list-view__date-hover--relative:hover .file-browser-list-view__date-hover-primary) {
  opacity: 0;
}

:deep(.file-browser-list-view__date-hover--relative:hover .file-browser-list-view__date-hover-absolute) {
  opacity: 1;
}

.file-browser-list-view__entry::before,
.file-browser-list-view__entry::after {
  position: absolute;
  z-index: 0;
  content: "";
  inset: 0;
  pointer-events: none;
}

.file-browser-list-view__entry::before {
  opacity: 0;
}

.file-browser-list-view__entry[data-selected]::before {
  background-color: hsl(var(--primary) / 12%);
  box-shadow: inset 0 0 0 1px hsl(var(--primary) / 40%);
  opacity: 1;
}

.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"]::before {
  background-color: hsl(var(--success) / 6%);
  box-shadow: inset 0 0 0 1px hsl(var(--success) / 30%), inset 3px 0 0 0 hsl(var(--success) / 50%);
  opacity: 1;
}

.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"]::before {
  background-color: hsl(var(--dangerous) / 6%);
  box-shadow: inset 0 0 0 1px hsl(var(--dangerous) / 30%), inset 3px 0 0 0 hsl(var(--dangerous) / 50%);
  opacity: 1;
}

.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="copy"]::before {
  background-color: hsl(var(--success) / 10%);
  box-shadow: inset 0 0 0 1px hsl(var(--success) / 50%), inset 3px 0 0 0 hsl(var(--success) / 70%);
  opacity: 1;
}

.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"]::before {
  background-color: hsl(var(--dangerous) / 10%);
  box-shadow: inset 0 0 0 1px hsl(var(--dangerous) / 50%), inset 3px 0 0 0 hsl(var(--dangerous) / 70%);
  opacity: 1;
}

.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-text,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-items,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-kind,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-links,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-size,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-modified,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-created,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-originalLocation,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-deletedAt,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-media,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-linkStatus,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-tags,
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-tags :deep(.item-tags-field__static),
.file-browser-list-view__entry[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-tags :deep(.tag-selector__trigger) {
  color: hsl(var(--dangerous));
}

.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-text,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-items,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-size,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-modified,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-created,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-originalLocation,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-deletedAt,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-media,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-tags,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-tags :deep(.item-tags-field__static),
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="copy"] .file-browser-list-view__entry-tags :deep(.tag-selector__trigger) {
  color: hsl(var(--success));
}

.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-text,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-items,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-size,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-modified,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-created,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-originalLocation,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-deletedAt,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-media,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-tags,
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-tags :deep(.item-tags-field__static),
.file-browser-list-view__entry[data-in-clipboard][data-clipboard-type="move"] .file-browser-list-view__entry-tags :deep(.tag-selector__trigger) {
  color: hsl(var(--dangerous));
}

.file-browser-list-view__entry::after {
  background-color: hsl(var(--foreground) / 5%);
  opacity: 0;
  transition: opacity var(--hover-transition-duration-out) var(--hover-transition-easing-out);
}

.file-browser-list-view__entry:hover::after {
  opacity: 1;
  transition: opacity var(--hover-transition-duration-in);
}

.file-browser-list-view__entry[data-drag-over]::after {
  background-color: var(--drop-target-background);
  opacity: 1;
  outline: var(--drop-target-outline);
  outline-offset: var(--drop-target-outline-offset);
  transition: opacity var(--hover-transition-duration-in);
}

.file-browser-list-view__header-size--with-info {
  display: flex;
  align-items: center;
  cursor: help;
  gap: 4px;
}

</style>
