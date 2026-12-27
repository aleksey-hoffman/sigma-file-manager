// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { ReadDirOptions } from '@/types/dir-entry';
import type {
  ListSortColumn,
  ListSortDirection,
} from '@/types/user-settings';
import { MEDIA_LIST_COLUMN_IDS } from '@/utils/media-details';
import { isRecycleBinVirtualPath } from '@/utils/virtual-path-constants';

export const FILE_BROWSER_SORT_COLUMNS: readonly ListSortColumn[] = [
  'name',
  'items',
  'size',
  'modified',
  'created',
  'tags',
  'kind',
  'links',
  'linkStatus',
  ...MEDIA_LIST_COLUMN_IDS,
];

const RECYCLE_BIN_SORT_COLUMNS: readonly ListSortColumn[] = [
  'name',
  'originalLocation',
  'deletedAt',
  'size',
  'kind',
];

export const FILE_BROWSER_SORT_COLUMN_LABEL_KEYS: Record<ListSortColumn, string> = {
  name: 'fileProperties.name',
  items: 'fileProperties.items',
  size: 'fileProperties.size',
  modified: 'fileProperties.modified',
  created: 'fileProperties.created',
  tags: 'fileProperties.tags',
  kind: 'fileProperties.kind',
  links: 'fileProperties.links',
  linkStatus: 'fileProperties.linkStatus',
  dimensions: 'mediaDetails.dimensions',
  duration: 'mediaDetails.duration',
  dateTaken: 'mediaDetails.dateTaken',
  camera: 'mediaDetails.camera',
  artist: 'mediaDetails.artist',
  album: 'mediaDetails.album',
  bitrate: 'mediaDetails.bitrate',
  originalLocation: 'recycleBin.originalLocation',
  deletedAt: 'recycleBin.dateDeleted',
};

export type FileBrowserListColumnLabelId = ListSortColumn | 'linkTarget';

export type NavigatorSortLayout = 'list' | 'grid' | 'compact-list' | undefined;

export type NavigatorSortSettingKeys = {
  column: 'navigator.listSortColumn' | 'navigator.gridSortColumn';
  direction: 'navigator.listSortDirection' | 'navigator.gridSortDirection';
};

export type NavigatorSortSettings = {
  column: ListSortColumn | null;
  direction: ListSortDirection;
};

export type NavigatorSortSource = {
  listSortColumn: ListSortColumn | null;
  listSortDirection: ListSortDirection;
  gridSortColumn: ListSortColumn | null;
  gridSortDirection: ListSortDirection;
  showHiddenFiles: boolean;
};

export type NavigatorSortSettingsPatch = {
  listSortColumn?: ListSortColumn | null;
  listSortDirection?: ListSortDirection;
  gridSortColumn?: ListSortColumn | null;
  gridSortDirection?: ListSortDirection;
};

export function getFileBrowserSortColumns(path: string): readonly ListSortColumn[] {
  return isRecycleBinVirtualPath(path) ? RECYCLE_BIN_SORT_COLUMNS : FILE_BROWSER_SORT_COLUMNS;
}

export function isListSortColumn(value: string): value is ListSortColumn {
  return FILE_BROWSER_SORT_COLUMNS.includes(value as ListSortColumn);
}

export function isLinkMetadataSortColumn(column: ListSortColumn | null): boolean {
  return column === 'kind' || column === 'links' || column === 'linkStatus';
}

export function getFileBrowserListColumnLabelKey(columnId: FileBrowserListColumnLabelId): string {
  if (columnId === 'linkTarget') {
    return 'fileProperties.linkTarget';
  }

  return FILE_BROWSER_SORT_COLUMN_LABEL_KEYS[columnId];
}

export function getFileBrowserListColumnLabel(
  translate: (key: string) => string,
  columnId: FileBrowserListColumnLabelId,
): string {
  return translate(getFileBrowserListColumnLabelKey(columnId));
}

export function getNavigatorSortSettingsForLayout(
  source: NavigatorSortSource,
  layout: NavigatorSortLayout,
): NavigatorSortSettings {
  if (layout === 'grid') {
    return {
      column: source.gridSortColumn,
      direction: source.gridSortDirection,
    };
  }

  return {
    column: source.listSortColumn,
    direction: source.listSortDirection,
  };
}

export function getResolvedNavigatorSortColumn(
  source: NavigatorSortSource,
  layout: NavigatorSortLayout,
): ListSortColumn {
  return getNavigatorSortSettingsForLayout(source, layout).column ?? 'name';
}

export function getFileBrowserSortReadDirOptions(
  source: NavigatorSortSource,
  layout: NavigatorSortLayout,
): ReadDirOptions {
  const activeSortColumn = getNavigatorSortSettingsForLayout(source, layout).column;

  return {
    includeShortcutTargets: activeSortColumn === 'linkStatus',
    includeHardLinkCounts: isLinkMetadataSortColumn(activeSortColumn),
    includeItemCounts: activeSortColumn === 'items',
    includeHiddenItemCounts: source.showHiddenFiles,
  };
}

export function getNavigatorSortSettingKeys(layout: NavigatorSortLayout): NavigatorSortSettingKeys {
  if (layout === 'grid') {
    return {
      column: 'navigator.gridSortColumn',
      direction: 'navigator.gridSortDirection',
    };
  }

  return {
    column: 'navigator.listSortColumn',
    direction: 'navigator.listSortDirection',
  };
}

export function getAriaSort(
  column: ListSortColumn,
  sortColumn: ListSortColumn | null,
  direction: ListSortDirection,
): 'ascending' | 'descending' | 'none' {
  if (column !== sortColumn) {
    return 'none';
  }

  return direction === 'asc' ? 'ascending' : 'descending';
}

export function getNextNavigatorSortDirection(direction: ListSortDirection): ListSortDirection {
  return direction === 'asc' ? 'desc' : 'asc';
}

export function getNavigatorSortColumnChangePatch(
  source: NavigatorSortSource,
  layout: NavigatorSortLayout,
  column: ListSortColumn,
): NavigatorSortSettingsPatch {
  const currentColumn = getNavigatorSortSettingsForLayout(source, layout).column;

  if (layout === 'grid') {
    return currentColumn === column
      ? { gridSortColumn: column }
      : {
          gridSortColumn: column,
          gridSortDirection: 'asc',
        };
  }

  return currentColumn === column
    ? { listSortColumn: column }
    : {
        listSortColumn: column,
        listSortDirection: 'asc',
      };
}

export function getNavigatorSortStoreUpdates(
  patch: NavigatorSortSettingsPatch,
): Array<{
  key: NavigatorSortSettingKeys['column'] | NavigatorSortSettingKeys['direction'];
  value: ListSortColumn | ListSortDirection;
}> {
  const updates: Array<{
    key: NavigatorSortSettingKeys['column'] | NavigatorSortSettingKeys['direction'];
    value: ListSortColumn | ListSortDirection;
  }> = [];

  if (patch.listSortColumn !== undefined && patch.listSortColumn !== null) {
    updates.push({
      key: 'navigator.listSortColumn',
      value: patch.listSortColumn,
    });
  }

  if (patch.listSortDirection !== undefined) {
    updates.push({
      key: 'navigator.listSortDirection',
      value: patch.listSortDirection,
    });
  }

  if (patch.gridSortColumn !== undefined && patch.gridSortColumn !== null) {
    updates.push({
      key: 'navigator.gridSortColumn',
      value: patch.gridSortColumn,
    });
  }

  if (patch.gridSortDirection !== undefined) {
    updates.push({
      key: 'navigator.gridSortDirection',
      value: patch.gridSortDirection,
    });
  }

  return updates;
}

export function getNavigatorSortColumnChangeUpdates(
  source: NavigatorSortSource,
  layout: NavigatorSortLayout,
  column: ListSortColumn,
): Array<{
  key: NavigatorSortSettingKeys['column'] | NavigatorSortSettingKeys['direction'];
  value: ListSortColumn | ListSortDirection;
}> {
  return getNavigatorSortStoreUpdates(getNavigatorSortColumnChangePatch(source, layout, column));
}
