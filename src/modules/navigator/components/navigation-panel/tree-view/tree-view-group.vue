<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { onBeforeUnmount, ref } from 'vue';
import { ChevronRightIcon, CircleUserRoundIcon } from '@lucide/vue';
import { useDirectoryTreeContext } from './directory-tree-context';
import type { DirectoryTreeGroupRow } from './utils/directory-tree';

const props = defineProps<{
  row: DirectoryTreeGroupRow;
  rowIndex: number;
  label: string;
}>();

const directoryTree = useDirectoryTreeContext();
const rowRef = ref<HTMLElement | null>(null);

function handleRowKeyDown(event: KeyboardEvent) {
  if (event.ctrlKey || event.altKey || event.metaKey || event.shiftKey) {
    return;
  }

  if (event.key !== 'Enter' && event.key !== ' ') {
    return;
  }

  event.preventDefault();
  event.stopPropagation();
  directoryTree.toggleGroup(props.row);
}

onBeforeUnmount(() => {
  if (rowRef.value && rowRef.value === document.activeElement) {
    directoryTree.handleFocusedRowRemoved(props.row.key);
  }
});
</script>

<template>
  <div
    ref="rowRef"
    class="tree-view-group"
    role="treeitem"
    tabindex="-1"
    :aria-expanded="row.isExpanded"
    :aria-level="row.depth + 1"
    :data-tree-row-index="rowIndex"
    @click="directoryTree.toggleGroup(row)"
    @keydown="handleRowKeyDown"
  >
    <span
      class="tree-view-group__chevron"
      aria-hidden="true"
    >
      <ChevronRightIcon
        :size="14"
        class="tree-view-group__chevron-icon"
        :class="{ 'tree-view-group__chevron-icon--expanded': row.isExpanded }"
      />
    </span>
    <CircleUserRoundIcon
      :size="16"
      class="tree-view-group__icon"
      aria-hidden="true"
    />
    <span class="tree-view-group__label">{{ label }}</span>
  </div>
</template>

<style scoped>
.tree-view-group {
  display: flex;
  height: var(--tree-view-row-height);
  align-items: center;
  padding: 0 8px 0 4px;
  border-radius: var(--radius-sm);
  cursor: default;
  gap: 4px;
  user-select: none;
}

.tree-view-group:hover {
  background-color: hsl(var(--foreground) / 5%);
}

.tree-view-group:focus {
  outline: none;
}

.tree-view-group:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: -2px;
}

.tree-view-group__chevron {
  display: flex;
  width: 16px;
  height: 16px;
  flex: 0 0 16px;
  align-items: center;
  justify-content: center;
  color: hsl(var(--foreground) / 55%);
}

.tree-view-group__chevron-icon {
  transition: transform var(--motion-quick) var(--motion-ease);
}

.tree-view-group__chevron-icon--expanded {
  transform: rotate(90deg);
}

.tree-view-group__icon {
  flex: 0 0 auto;
  color: hsl(var(--icon));
}

.tree-view-group__label {
  overflow: hidden;
  min-width: 0;
  flex: 1;
  color: hsl(var(--foreground));
  font-size: 0.8125rem;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
