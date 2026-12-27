<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import type { ListReorderableColumnId, MediaListColumnId } from '@/types/user-settings';
import type { ItemTag } from '@/types/user-stats';
import { Skeleton } from '@/components/ui/skeleton';
import { ItemTagsField } from '@/components/ui/tag-selector';
import type { DirEntry } from '@/types/dir-entry';
import { isMediaListColumnId } from '@/utils/media-details';
import FileBrowserListSizeSpinner from './file-browser-list-size-spinner.vue';
import FileBrowserListSizeValue from './file-browser-list-size-value.vue';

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

interface FileBrowserListViewColumnRow {
  entry: DirEntry;
  itemsDisplay: string;
  sizeDisplay: string | null;
  sizeTitle?: string;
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
}

const props = defineProps<{
  columnId: ListReorderableColumnId;
  row: FileBrowserListViewColumnRow;
  availableTags: ItemTag[];
}>();

const emit = defineEmits<{
  toggleTag: [entry: DirEntry, tagId: string];
  createTag: [entry: DirEntry, name: string];
  renameTag: [tagId: string, name: string];
  updateTagColor: [tagId: string, color: string];
  reorderTags: [tags: ItemTag[]];
  tagsOpenChange: [entryPath: string, open: boolean];
  openTagSelector: [entryPath: string];
}>();

// The folder an item came from says the most, so a long location loses its middle, not its end.
const locationParts = computed(() => {
  const location = props.row.originalLocation;
  const folderStart = Math.max(location.lastIndexOf('/'), 0);

  return {
    start: location.slice(0, folderStart),
    folder: location.slice(folderStart),
  };
});

const dateDisplay = computed(() => {
  switch (props.columnId) {
    case 'modified':
      return props.row.modifiedDate;
    case 'created':
      return props.row.createdDate;
    case 'deletedAt':
      return props.row.deletedDate;
    case 'dateTaken':
      return props.row.takenDate;
    default:
      return null;
  }
});

const mediaText = computed(() => {
  return isMediaListColumnId(props.columnId) ? props.row.mediaTexts[props.columnId] : undefined;
});

const columnClass = computed(() => [
  `file-browser-list-view__entry-${props.columnId}`,
  isMediaListColumnId(props.columnId) && 'file-browser-list-view__entry-media',
]);

const tagsColumnInteractionAttrs = computed(() => {
  if (props.columnId !== 'tags') {
    return {};
  }

  return {
    onMousedown: (event: MouseEvent) => event.stopPropagation(),
    onMouseup: (event: MouseEvent) => event.stopPropagation(),
    onClick: (event: MouseEvent) => event.stopPropagation(),
    onContextmenu: (event: MouseEvent) => event.stopPropagation(),
  };
});
</script>

<template>
  <span
    role="gridcell"
    :class="columnClass"
    v-bind="tagsColumnInteractionAttrs"
  >
    <Skeleton
      v-if="props.columnId === 'dateTaken' && props.row.isMediaLoading"
      class="file-browser-list-view__media-skeleton"
    />
    <template v-else-if="props.columnId === 'items'">
      {{ props.row.itemsDisplay }}
    </template>
    <template v-else-if="props.columnId === 'size'">
      <FileBrowserListSizeSpinner
        v-if="props.row.isDirLoadingWithProgress"
        v-memo="[props.row.isDirLoadingWithProgress]"
      />
      <Skeleton
        v-if="props.row.isSizeSkeletonVisible"
        class="file-browser-list-view__size-skeleton"
      />
      <FileBrowserListSizeValue
        v-else
        :display="props.row.sizeDisplay"
        :title="props.row.sizeTitle"
      />
    </template>
    <template v-else-if="dateDisplay">
      <span
        v-if="dateDisplay.showHoverSwap"
        class="file-browser-list-view__date-hover file-browser-list-view__date-hover--relative"
      >
        <span class="file-browser-list-view__date-hover-primary">{{ dateDisplay.primary }}</span>
        <span class="file-browser-list-view__date-hover-absolute">{{ dateDisplay.absolute }}</span>
      </span>
      <span
        v-else
        class="file-browser-list-view__date-hover"
      >{{ dateDisplay.primary }}</span>
    </template>
    <template v-else-if="props.columnId === 'originalLocation'">
      <span
        class="file-browser-list-view__location"
        dir="ltr"
        :title="props.row.originalLocation"
      >
        <span
          v-if="locationParts.start"
          class="file-browser-list-view__location-start"
        >{{ locationParts.start }}</span>
        <span class="file-browser-list-view__location-folder">{{ locationParts.folder }}</span>
      </span>
    </template>
    <template v-else-if="props.columnId === 'tags'">
      <ItemTagsField
        :tags="props.availableTags"
        :selected-tag-ids="props.row.selectedTagIds"
        :is-selector-mounted="props.row.isTagSelectorMounted"
        :tag-summary="props.row.tagSummary"
        @open="emit('openTagSelector', props.row.entry.path)"
        @open-change="open => emit('tagsOpenChange', props.row.entry.path, open)"
        @toggle-tag="tagId => emit('toggleTag', props.row.entry, tagId)"
        @create-tag="name => emit('createTag', props.row.entry, name)"
        @rename-tag="(tagId, name) => emit('renameTag', tagId, name)"
        @update-tag-color="(tagId, color) => emit('updateTagColor', tagId, color)"
        @reorder-tags="nextTags => emit('reorderTags', nextTags)"
      />
    </template>
    <template v-else-if="props.columnId === 'kind'">
      {{ props.row.kindLabel }}
    </template>
    <template v-else-if="props.columnId === 'links'">
      <Skeleton
        v-if="props.row.isLinkSkeletonVisible"
        class="file-browser-list-view__metadata-skeleton"
      />
      <span
        v-else
        class="file-browser-list-view__column-value"
      >{{ props.row.linksDisplay }}</span>
    </template>
    <template v-else-if="props.columnId === 'linkStatus'">
      <Skeleton
        v-if="props.row.isLinkSkeletonVisible"
        class="file-browser-list-view__metadata-skeleton"
      />
      <span
        v-else
        class="file-browser-list-view__column-value"
      >{{ props.row.linkStatusLabel }}</span>
    </template>
    <template v-else>
      <Skeleton
        v-if="props.row.isMediaLoading"
        class="file-browser-list-view__media-skeleton"
      />
      <bdi
        v-else
        :title="mediaText"
      >{{ mediaText ?? '—' }}</bdi>
    </template>
  </span>
</template>

<style scoped>
/* Most files are read within a few milliseconds, the placeholder would only flash. */
.file-browser-list-view__media-skeleton {
  width: 60px;
  max-width: 100%;
  height: 10px;
  animation:
    file-browser-list-view-media-skeleton-delay 200ms,
    sigma-ui-skeleton-pulse 2s cubic-bezier(0.4, 0, 0.6, 1) infinite;
}

@keyframes file-browser-list-view-media-skeleton-delay {
  from,
  to {
    visibility: hidden;
  }
}

.file-browser-list-view__location {
  display: inline-flex;
  max-width: 100%;
  vertical-align: bottom;
}

.file-browser-list-view__location-start,
.file-browser-list-view__location-folder {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-browser-list-view__location-start {
  min-width: 0;
}

.file-browser-list-view__location-folder {
  max-width: calc(100% - 24px);
  flex-shrink: 0;
}
</style>
