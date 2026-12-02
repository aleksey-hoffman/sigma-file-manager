// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { DirEntry } from '@/types/dir-entry';
import type { ListSortColumn, ListSortDirection } from '@/types/user-settings';
import {
  sortFileBrowserEntries,
  type FileBrowserEntrySortTagContext,
} from '@/modules/navigator/components/file-browser/utils/file-browser-sort';
import { normalizePathForComparison } from '@/utils/file-operation-paths';
import { isAlwaysHiddenWindowsSystemEntry } from '@/utils/is-always-hidden-windows-system-entry';
import { getNavigableParentPath } from '@/utils/virtual-locations';

export type DirectoryTreeOrder
  = | { kind: 'name' }
    | {
      kind: 'folder-sort';
      column: ListSortColumn | null;
      direction: ListSortDirection;
      tagContext: FileBrowserEntrySortTagContext;
    };

/** User folders expand on their own, so opening Downloads in its group leaves the drive tree as it is. */
export type DirectoryTreeScope = 'locations' | 'user-directories';

export type DirectoryTreeEntryRow = {
  kind: 'entry';
  key: string;
  entry: DirEntry;
  scope: DirectoryTreeScope;
  /** A drive or a user folder: the top of a subtree, never dragged anywhere. */
  isRoot: boolean;
  label?: string;
  depth: number;
  parentIndex: number;
  isExpanded: boolean;
  subtreeEndIndex: number;
};

export type DirectoryTreeGroupRow = {
  kind: 'group';
  key: string;
  depth: number;
  parentIndex: number;
  isExpanded: boolean;
  subtreeEndIndex: number;
};

export type DirectoryTreeEmptyRow = {
  kind: 'empty';
  key: string;
  depth: number;
  parentIndex: number;
};

export type DirectoryTreeRow = DirectoryTreeEntryRow | DirectoryTreeEmptyRow | DirectoryTreeGroupRow;

export type DirectoryTreeRoot = {
  entry: DirEntry;
  label?: string;
};

type DirectoryTreeExpansion = {
  isExpanded: (path: string, scope: DirectoryTreeScope) => boolean;
  getChildren: (path: string) => readonly DirEntry[] | undefined;
};

export const USER_DIRECTORIES_GROUP_KEY = 'user-directories';

const directoryNameCollator = new Intl.Collator(undefined, {
  numeric: true,
  sensitivity: 'base',
});

export function getDirectoryTreeAncestorPaths(path: string, platform: string | null): string[] {
  const ancestors: string[] = [];
  const seenPaths = new Set<string>();
  let currentPath: string | null = path;

  while (currentPath) {
    const comparisonKey = normalizePathForComparison(currentPath);

    if (seenPaths.has(comparisonKey)) {
      break;
    }

    seenPaths.add(comparisonKey);
    ancestors.push(currentPath);
    currentPath = getNavigableParentPath(currentPath, platform);
  }

  ancestors.reverse();
  return ancestors;
}

function isHiddenDirectoryEntry(entry: DirEntry): boolean {
  return entry.is_hidden || entry.name.startsWith('.');
}

function sortDirectoryTreeEntries(entries: DirEntry[], order: DirectoryTreeOrder): DirEntry[] {
  switch (order.kind) {
    case 'name':
      return [...entries].sort((left, right) => directoryNameCollator.compare(left.name, right.name));
    case 'folder-sort':
      return sortFileBrowserEntries(
        entries,
        order.column ?? 'name',
        order.direction,
        order.tagContext,
      );

    default: {
      const unhandledOrder: never = order;
      return unhandledOrder;
    }
  }
}

export function toDirectoryTreeEntries(
  entries: readonly DirEntry[],
  showHiddenFiles: boolean,
  order: DirectoryTreeOrder,
): DirEntry[] {
  const directories = entries
    .filter(entry => entry.is_dir)
    .filter(entry => !entry.name.startsWith('.sfm-rename-'))
    .filter(entry => !isAlwaysHiddenWindowsSystemEntry(entry.path, entry.name))
    .filter(entry => showHiddenFiles || !isHiddenDirectoryEntry(entry));

  return sortDirectoryTreeEntries(directories, order);
}

function appendDirectoryTreeRows(
  rows: DirectoryTreeRow[],
  roots: readonly DirectoryTreeRoot[],
  placement: {
    depth: number;
    parentIndex: number;
    parentKey: string;
    scope: DirectoryTreeScope;
  },
  expansion: DirectoryTreeExpansion,
) {
  function appendEntries(
    entries: readonly DirectoryTreeRoot[],
    depth: number,
    parentIndex: number,
    parentKey: string,
    isRoot: boolean,
  ) {
    for (const { entry, label } of entries) {
      const index = rows.length;
      const key = `${parentKey}\n${entry.path}`;
      const expanded = expansion.isExpanded(entry.path, placement.scope);
      const row: DirectoryTreeEntryRow = {
        kind: 'entry',
        key,
        entry,
        scope: placement.scope,
        isRoot,
        label,
        depth,
        parentIndex,
        isExpanded: expanded,
        subtreeEndIndex: index + 1,
      };
      rows.push(row);

      const children = expanded ? expansion.getChildren(entry.path) : undefined;

      if (!children) {
        continue;
      }

      if (children.length === 0) {
        rows.push({
          kind: 'empty',
          key: `${key}\n`,
          depth: depth + 1,
          parentIndex: index,
        });
      }
      else {
        appendEntries(children.map(child => ({ entry: child })), depth + 1, index, key, false);
      }

      row.subtreeEndIndex = rows.length;
    }
  }

  appendEntries(roots, placement.depth, placement.parentIndex, placement.parentKey, true);
}

export function flattenDirectoryTree(
  rootEntries: readonly DirEntry[],
  isExpanded: (path: string) => boolean,
  getChildren: (path: string) => readonly DirEntry[] | undefined,
): DirectoryTreeRow[] {
  const rows: DirectoryTreeRow[] = [];
  appendDirectoryTreeRows(
    rows,
    rootEntries.map(entry => ({ entry })),
    {
      depth: 0,
      parentIndex: -1,
      parentKey: '',
      scope: 'locations',
    },
    {
      isExpanded: path => isExpanded(path),
      getChildren,
    },
  );
  return rows;
}

/** The user folders group (when there are user folders) above the drives. */
export function buildNavigationTreeRows(options: {
  userDirectories: readonly DirectoryTreeRoot[];
  isUserDirectoriesGroupOpen: boolean;
  locationEntries: readonly DirEntry[];
} & DirectoryTreeExpansion): DirectoryTreeRow[] {
  const rows: DirectoryTreeRow[] = [];

  if (options.userDirectories.length > 0) {
    const groupRow: DirectoryTreeGroupRow = {
      kind: 'group',
      key: USER_DIRECTORIES_GROUP_KEY,
      depth: 0,
      parentIndex: -1,
      isExpanded: options.isUserDirectoriesGroupOpen,
      subtreeEndIndex: 1,
    };
    rows.push(groupRow);

    if (options.isUserDirectoriesGroupOpen) {
      appendDirectoryTreeRows(
        rows,
        options.userDirectories,
        {
          depth: 1,
          parentIndex: 0,
          parentKey: USER_DIRECTORIES_GROUP_KEY,
          scope: 'user-directories',
        },
        options,
      );
    }

    groupRow.subtreeEndIndex = rows.length;
  }

  appendDirectoryTreeRows(
    rows,
    options.locationEntries.map(entry => ({ entry })),
    {
      depth: 0,
      parentIndex: -1,
      parentKey: '',
      scope: 'locations',
    },
    options,
  );
  return rows;
}
