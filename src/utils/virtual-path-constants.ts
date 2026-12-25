// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { getPlatformInfo, isPlatformInfoInitialized } from '@/utils/platform-info';

export const LOCATIONS_VIRTUAL_PATH = 'sfm://locations';
export const RECYCLE_BIN_VIRTUAL_PATH = 'sfm://recycle-bin';
export const WSL_HOST_VIRTUAL_PATH = '//wsl.localhost';

export function isLocationsVirtualPath(path: string): boolean {
  return path.replace(/\\/g, '/') === LOCATIONS_VIRTUAL_PATH;
}

export function isRecycleBinVirtualPath(path: string): boolean {
  return path.replace(/\\/g, '/') === RECYCLE_BIN_VIRTUAL_PATH;
}

/** Whether the path is a place that exists only in the app, so the file system can't be asked about it. */
export function isVirtualLocationPath(path: string): boolean {
  return isLocationsVirtualPath(path) || isRecycleBinVirtualPath(path);
}

export function isWslHostVirtualPath(path: string): boolean {
  const normalizedPath = path.replace(/\\/g, '/').replace(/\/+$/, '').toLowerCase();

  return normalizedPath === WSL_HOST_VIRTUAL_PATH || normalizedPath === '//wsl$';
}

export function getUncServerName(path: string): string | null {
  if (!/^[\\/]{2}/.test(path) || (isPlatformInfoInitialized() && !getPlatformInfo().isWindows)) {
    return null;
  }

  const host = path.replace(/\\/g, '/').match(/^\/\/([\p{L}\p{N}_-]+(?:\.[\p{L}\p{N}_-]+)*)\/*$/u)?.[1];

  return host && host.length <= 255 && !isWslHostVirtualPath(path) ? host : null;
}

export function isVirtualDirectoryPath(path: string): boolean {
  return isVirtualLocationPath(path) || isWslHostVirtualPath(path) || getUncServerName(path) !== null;
}
