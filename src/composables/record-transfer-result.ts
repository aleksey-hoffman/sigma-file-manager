// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { recordMovedPaths } from '@/composables/record-moved-paths';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import type { FileOperationResult } from '@/stores/runtime/clipboard';
import { getParentDirectory } from '@/utils/normalize-path';

export async function refreshTransferFolders(
  sourcePaths: string[],
  destinationPath: string,
  isMove: boolean,
  result: FileOperationResult,
) {
  const affected = new Set([destinationPath]);

  if (isMove) {
    for (const path of sourcePaths) affected.add(getParentDirectory(path));

    for (const pair of result.moved_paths ?? []) {
      affected.add(getParentDirectory(pair.from));
      affected.add(getParentDirectory(pair.to));
    }
  }

  const folders = [...affected];
  useWorkspacesStore().handleDirectoryContentsChanged(folders);
  await useDirSizesStore().invalidate(folders);
}

/** For a transfer whose page is gone. Otherwise the page that started it does this. */
export async function recordTransferResult(
  sourcePaths: string[],
  destinationPath: string,
  isMove: boolean,
  result: FileOperationResult,
) {
  if (isMove && result.moved_paths?.length) {
    await recordMovedPaths(result.moved_paths);
  }

  await refreshTransferFolders(sourcePaths, destinationPath, isMove, result);
}
