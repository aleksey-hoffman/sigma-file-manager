// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { isInsideArchive } from '@/utils/archive-paths';
import { getPathsOnDisk } from '@/utils/archive-temp-copies';

export interface OpenPathDefaultResult {
  success: boolean;
  error?: string | null;
}

export interface PictureOrder {
  column: 'name' | 'kind' | 'size' | 'modified' | 'created';
  isAscending: boolean;
}

const DEFAULT_PICTURE_ORDER: PictureOrder = {
  column: 'name',
  isAscending: true,
};

/** Windows only, for any file. If it is a picture, the viewer can then go to the next one in the folder. */
export async function openFileWithNeighbors(filePath: string, order: PictureOrder = DEFAULT_PICTURE_ORDER): Promise<void> {
  if (isInsideArchive(filePath)) {
    await openPathsDefault([filePath]);
    return;
  }

  const isOpened = await invoke<boolean>('open_picture_with_neighbors', {
    filePath,
    order,
  }).catch(() => false);

  if (!isOpened) {
    await openPathsDefault([filePath]);
  }
}

export async function openPathsDefault(filePaths: string[]): Promise<void> {
  const pathsOnDisk = await getPathsOnDisk(filePaths);

  if (!pathsOnDisk) {
    return;
  }

  const result = await invoke<OpenPathDefaultResult>('open_with_default', {
    filePaths: pathsOnDisk,
  });

  if (!result.success) {
    throw new Error(result.error ?? 'Failed to open path');
  }
}

export async function openPathDefault(filePath: string): Promise<void> {
  await openPathsDefault([filePath]);
}
