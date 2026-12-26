// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { getPathLeafName, joinPath } from '@/utils/normalize-path';
import { arePathsEquivalent } from '@/utils/file-operation-paths';

export type TopLevelNameConflictItem = {
  sourcePath: string;
  destinationPath: string;
  name: string;
};

export function splitTopLevelSamePathSources(
  sourcePaths: string[],
  destinationPath: string,
): {
  samePathSourcePaths: string[];
  remainingSourcePaths: string[];
} {
  const samePathSourcePaths: string[] = [];
  const remainingSourcePaths: string[] = [];

  for (const sourcePath of sourcePaths) {
    const name = getPathLeafName(sourcePath);

    if (name && arePathsEquivalent(sourcePath, joinPath(destinationPath, name))) {
      samePathSourcePaths.push(sourcePath);
    }
    else {
      remainingSourcePaths.push(sourcePath);
    }
  }

  return {
    samePathSourcePaths,
    remainingSourcePaths,
  };
}

export function haveDuplicateNames(sourcePaths: string[]): boolean {
  const names = new Set(sourcePaths.map(sourcePath => getPathLeafName(sourcePath).toLowerCase()));
  return names.size < sourcePaths.length;
}

export async function getTopLevelNameConflicts(
  sourcePaths: string[],
  destinationPath: string,
): Promise<TopLevelNameConflictItem[]> {
  if (sourcePaths.length === 0) {
    return [];
  }

  return await invoke<TopLevelNameConflictItem[]>('existing_transfer_targets', {
    sources: sourcePaths,
    destination: destinationPath,
  });
}
