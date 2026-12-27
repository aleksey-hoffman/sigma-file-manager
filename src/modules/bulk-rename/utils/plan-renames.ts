// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { normalizePathForComparison } from '@/utils/file-operation-paths';
import { canonicalizePath } from '@/utils/normalize-path';
import { shouldFoldPathCaseForComparison } from '@/utils/path-comparison-volume-cache';
import { getPlatformInfo } from '@/utils/platform-info';
import type { RenameFolder, RenameItem, RenameRow, RenameTargets } from '../types';
import { findNameProblem } from './find-name-problem';

interface FolderRules extends Pick<RenameFolder, 'hasWindowsNames' | 'maxNameBytes'> {
  toKey: (name: string) => string;
  takenNames: Set<string>;
}

/** What is known about the disk. Creating it once keeps the plan fast while the user is typing. */
export interface DiskState {
  folders: Map<string, FolderRules>;
  missingPaths: Set<string>;
}

function createFolderRules(folder: RenameFolder): FolderRules {
  function toKey(name: string) {
    return folder.ignoresCase ? name.normalize('NFC').toLowerCase() : name;
  }

  return {
    hasWindowsNames: folder.hasWindowsNames,
    maxNameBytes: folder.maxNameBytes,
    toKey,
    takenNames: new Set(folder.names?.map(toKey)),
  };
}

export function createDiskState(items: readonly RenameItem[], targets: RenameTargets | null): DiskState {
  const folders = new Map((targets?.folders ?? []).map(
    folder => [normalizePathForComparison(folder.path), createFolderRules(folder)],
  ));

  for (const { folderPath } of items) {
    const key = normalizePathForComparison(folderPath);

    if (!folders.has(key)) {
      folders.set(key, createFolderRules({
        path: folderPath,
        names: null,
        ignoresCase: shouldFoldPathCaseForComparison(canonicalizePath(folderPath)),
        hasWindowsNames: getPlatformInfo().isWindows,
        maxNameBytes: null,
      }));
    }
  }

  return {
    folders,
    missingPaths: new Set(items.filter((_item, index) => targets?.items[index]?.exists === false).map(item => item.path)),
  };
}

function findConflicts(rows: RenameRow[], rules: FolderRules) {
  const takenNames = new Set(rules.takenNames);
  const wantedNames = new Map<string, number>();
  const changedRows = rows.filter(row => row.isChanged);

  for (const row of rows) {
    if (row.isChanged) {
      takenNames.delete(rules.toKey(row.item.name));
    }
  }

  for (const row of rows) {
    if (!row.isChanged) {
      takenNames.add(rules.toKey(row.item.name));
    }
  }

  for (const row of changedRows) {
    const key = rules.toKey(row.newName);
    wantedNames.set(key, (wantedNames.get(key) ?? 0) + 1);
  }

  for (const row of changedRows) {
    const key = rules.toKey(row.newName);

    if (row.problem) {
      continue;
    }

    if (takenNames.has(key)) {
      row.problem = { kind: 'taken' };
    }
    else if ((wantedNames.get(key) ?? 0) > 1) {
      row.problem = { kind: 'duplicate' };
    }
  }
}

/** `newNames` has one name for each item that is not excluded. */
export function planRenames(
  items: readonly RenameItem[],
  excludedPaths: ReadonlySet<string>,
  newNames: readonly string[],
  disk: DiskState,
): RenameRow[] {
  const rowsByFolder = new Map<string, RenameRow[]>();
  const folderKeys = new Map<string, string>();
  let includedCount = 0;

  const rows = items.map((item): RenameRow => {
    const isExcluded = excludedPaths.has(item.path);
    const newName = isExcluded ? item.name : newNames[includedCount++];
    let folderKey = folderKeys.get(item.folderPath);

    if (folderKey === undefined) {
      folderKey = normalizePathForComparison(item.folderPath);
      folderKeys.set(item.folderPath, folderKey);
      rowsByFolder.set(folderKey, rowsByFolder.get(folderKey) ?? []);
    }

    const row: RenameRow = {
      item,
      newName,
      isExcluded,
      isChanged: newName !== item.name,
      problem: null,
    };

    if (row.isChanged) {
      row.problem = disk.missingPaths.has(item.path)
        ? { kind: 'missing' }
        : findNameProblem(newName, item.name, disk.folders.get(folderKey)!);
    }

    rowsByFolder.get(folderKey)!.push(row);
    return row;
  });

  for (const [folderKey, folderRows] of rowsByFolder) {
    findConflicts(folderRows, disk.folders.get(folderKey)!);
  }

  return rows;
}
