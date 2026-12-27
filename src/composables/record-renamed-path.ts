// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { useClipboardStore, type FileOperationResult } from '@/stores/runtime/clipboard';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useGlobalSearchStore } from '@/stores/runtime/global-search';
import { useItemCountsStore } from '@/stores/runtime/item-counts';
import { useLinkMetadataStore } from '@/stores/runtime/link-metadata';
import { useMediaDetailsStore } from '@/stores/runtime/media-details';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import type { RenamedPath } from '@/utils/file-operation-paths';
import { getParentDirectory } from '@/utils/normalize-path';

/** The renames happened at the same time, so items can have traded names. */
export async function recordRenamedPaths(renamedPaths: RenamedPath[]): Promise<void> {
  const workspacesStore = useWorkspacesStore();

  workspacesStore.handlePathsRenamed(renamedPaths);
  await useUserStatsStore().handlePathsMoved(renamedPaths);
  await useUserSettingsStore().handlePathsMoved(renamedPaths);
  useDirSizesStore().remapPaths(renamedPaths);
  useItemCountsStore().remapPaths(renamedPaths);
  useLinkMetadataStore().remapPaths(renamedPaths);
  useMediaDetailsStore().remapPaths(renamedPaths);
  useClipboardStore().remapPaths(renamedPaths);
  useGlobalSearchStore().remapResults(renamedPaths);
  workspacesStore.handleDirectoryContentsChanged([
    ...new Set(renamedPaths.flatMap(({ from, to }) => [getParentDirectory(from), getParentDirectory(to)])),
  ]);
}

export async function recordRenamedPath(oldPath: string, newPath: string): Promise<void> {
  await recordRenamedPaths([{
    from: oldPath,
    to: newPath,
  }]);
}

export async function recordStrandedRename(result: FileOperationResult): Promise<void> {
  const stranded = result.moved_paths?.[0];

  if (!stranded?.from || !stranded.to || stranded.from === stranded.to) {
    return;
  }

  await recordRenamedPath(stranded.from, stranded.to);
}
