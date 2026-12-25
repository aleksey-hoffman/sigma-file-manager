// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed } from 'vue';
import type { ListReorderableColumnId } from '@/types/user-settings';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import {
  getListColumnDefinition,
  normalizeListColumnOrder,
  type FileBrowserListColumnDefinition,
} from '../utils/file-browser-list-columns';
import { getFileBrowserListColumnSettings } from '../utils/file-browser-list-column-settings';
import { useFileBrowserContext } from './use-file-browser-context';

export type FileBrowserVisibleOptionalListColumn = FileBrowserListColumnDefinition & {
  id: ListReorderableColumnId;
};

export function useFileBrowserVisibleListColumns() {
  const userSettingsStore = useUserSettingsStore();
  const ctx = useFileBrowserContext();
  const columnSettings = computed(() => getFileBrowserListColumnSettings(
    userSettingsStore.userSettings.navigator,
    ctx.currentPath.value,
  ));
  const columnVisibility = computed(() => columnSettings.value.visibility);

  const visibleOptionalListColumns = computed<FileBrowserVisibleOptionalListColumn[]>(() => {
    return normalizeListColumnOrder(columnSettings.value.order)
      .filter(columnId => columnVisibility.value[columnId])
      .map(columnId => getListColumnDefinition(columnId) as FileBrowserVisibleOptionalListColumn);
  });

  const visibleListColumns = computed<FileBrowserListColumnDefinition[]>(() => {
    return [
      getListColumnDefinition('name'),
      ...visibleOptionalListColumns.value,
    ];
  });

  const visibleListColumnOrderKey = computed(() => {
    return columnSettings.value.order.join('|');
  });

  return {
    columnVisibility,
    visibleListColumns,
    visibleOptionalListColumns,
    visibleListColumnOrderKey,
  };
}
