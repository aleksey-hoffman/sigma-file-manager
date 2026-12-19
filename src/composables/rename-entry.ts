// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import type { FileOperationResult } from '@/stores/runtime/clipboard';
import { getParentDirectory, joinPath } from '@/utils/normalize-path';
import { recordRenamedPath, recordStrandedRename } from '@/composables/record-renamed-path';
import { showRenamedToast } from '@/composables/file-operation-undo';

export async function renameEntry(sourcePath: string, newName: string): Promise<FileOperationResult> {
  const result = await invoke<FileOperationResult>('rename_item', {
    sourcePath,
    newName,
  });

  if (result.success) {
    const newPath = joinPath(getParentDirectory(sourcePath), newName);
    showRenamedToast(sourcePath, newPath, result.moved_paths?.[0]?.version);
    await recordRenamedPath(sourcePath, newPath);
  }
  else {
    await recordStrandedRename(result);
  }

  return result;
}
