<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import type { ListReorderableColumnId } from '@/types/user-settings';
import type { ItemTag } from '@/types/user-stats';
import { Skeleton } from '@/components/ui/skeleton';
import { ItemTagsField } from '@/components/ui/tag-selector';
import type { DirEntry } from '@/types/dir-entry';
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

const columnClass = computed(() => `file-browser-list-view__entry-${props.columnId}`);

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
    <template v-if="props.columnId === 'items'">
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
    <template v-else-if="props.columnId === 'modified'">
      <span
        v-if="props.row.modifiedDate.showHoverSwap"
        class="file-browser-list-view__date-hover file-browser-list-view__date-hover--relative"
      >
        <span class="file-browser-list-view__date-hover-primary">{{ props.row.modifiedDate.primary }}</span>
        <span class="file-browser-list-view__date-hover-absolute">{{ props.row.modifiedDate.absolute }}</span>
      </span>
      <span
        v-else
        class="file-browser-list-view__date-hover"
      >{{ props.row.modifiedDate.primary }}</span>
    </template>
    <template v-else-if="props.columnId === 'created'">
      <span
        v-if="props.row.createdDate.showHoverSwap"
        class="file-browser-list-view__date-hover file-browser-list-view__date-hover--relative"
      >
        <span class="file-browser-list-view__date-hover-primary">{{ props.row.createdDate.primary }}</span>
        <span class="file-browser-list-view__date-hover-absolute">{{ props.row.createdDate.absolute }}</span>
      </span>
      <span
        v-else
        class="file-browser-list-view__date-hover"
      >{{ props.row.createdDate.primary }}</span>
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
    <template v-else-if="props.columnId === 'deletedAt'">
      <span
        v-if="props.row.deletedDate.showHoverSwap"
        class="file-browser-list-view__date-hover file-browser-list-view__date-hover--relative"
      >
        <span class="file-browser-list-view__date-hover-primary">{{ props.row.deletedDate.primary }}</span>
        <span class="file-browser-list-view__date-hover-absolute">{{ props.row.deletedDate.absolute }}</span>
      </span>
      <span
        v-else
        class="file-browser-list-view__date-hover"
      >{{ props.row.deletedDate.primary }}</span>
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
  </span>
</template>

<style scoped>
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
