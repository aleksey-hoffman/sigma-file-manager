// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { isArchiveFileName } from '@/utils/archive-name';
import { getPathsOnDisk } from '@/utils/archive-temp-copies';
import { getPathLeafName } from '@/utils/normalize-path';

export interface NavigableItemTarget {
  targetPath: string;
  opensAsFile: boolean;
}

export async function resolveWindowsDirectoryShortcutPath(path: string): Promise<string | null> {
  try {
    return await invoke<string | null>('resolve_windows_directory_shortcut', { path });
  }
  catch (error) {
    console.error('Failed to resolve Windows directory shortcut:', error);
    return null;
  }
}

/** Without `browseArchives` an archive is a file like any other. */
export async function resolveNavigableItemTarget(path: string, isFile: boolean): Promise<NavigableItemTarget>;
/** Returns null when an archive inside of another one couldn't be copied out, which the user was told about. */
export async function resolveNavigableItemTarget(
  path: string,
  isFile: boolean,
  options: { browseArchives: boolean },
): Promise<NavigableItemTarget | null>;

export async function resolveNavigableItemTarget(
  path: string,
  isFile: boolean,
  options: { browseArchives: boolean } = { browseArchives: false },
): Promise<NavigableItemTarget | null> {
  if (!isFile) {
    return {
      targetPath: path,
      opensAsFile: false,
    };
  }

  if (
    options.browseArchives
    && isArchiveFileName(getPathLeafName(path))
    && useUserSettingsStore().userSettings.navigator.browseArchives
  ) {
    const pathsOnDisk = await getPathsOnDisk([path], { readOnly: false });

    return pathsOnDisk && {
      targetPath: pathsOnDisk[0],
      opensAsFile: false,
    };
  }

  if (!path.toLowerCase().endsWith('.lnk')) {
    return {
      targetPath: path,
      opensAsFile: true,
    };
  }

  const resolvedDirectoryShortcutPath = await resolveWindowsDirectoryShortcutPath(path);

  if (resolvedDirectoryShortcutPath) {
    return {
      targetPath: resolvedDirectoryShortcutPath,
      opensAsFile: false,
    };
  }

  return {
    targetPath: path,
    opensAsFile: true,
  };
}
