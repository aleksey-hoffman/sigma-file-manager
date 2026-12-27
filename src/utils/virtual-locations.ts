// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { rememberArchiveListing } from '@/utils/archive-paths';
import type { DirContents, DirEntry, ReadDirOptions } from '@/types/dir-entry';
import type { DriveInfo } from '@/types/drive-info';
import normalizePath, {
  canonicalizePath,
  getParentPath,
  getPathDisplayName,
  isUncShareRootPath,
  isWslPath,
} from '@/utils/normalize-path';
import { isProtectedSystemPath } from '@/utils/is-protected-system-path';
import {
  isUnderUnixSystemMount,
  isWindowsLocationsScopePath,
} from '@/utils/system-mount-roots';
import {
  getUncServerName,
  isLocationsVirtualPath,
  isRecycleBinVirtualPath,
  isVirtualDirectoryPath,
  isVirtualLocationPath,
  isWslHostVirtualPath,
  LOCATIONS_VIRTUAL_PATH,
  RECYCLE_BIN_VIRTUAL_PATH,
  WSL_HOST_VIRTUAL_PATH,
} from '@/utils/virtual-path-constants';
import { createDriveEntryMetadata } from '@/utils/drive-icon';

export {
  getUncServerName,
  isLocationsVirtualPath,
  isRecycleBinVirtualPath,
  isVirtualDirectoryPath,
  isVirtualLocationPath,
  isWslHostVirtualPath,
  LOCATIONS_VIRTUAL_PATH,
  RECYCLE_BIN_VIRTUAL_PATH,
  WSL_HOST_VIRTUAL_PATH,
} from '@/utils/virtual-path-constants';

export function virtualLocationPathExists(path: string): boolean {
  return isVirtualDirectoryPath(path);
}

export function getVirtualLocationDisplayName(path: string, translate: (key: string) => string): string | null {
  if (isVirtualLocationPath(path)) {
    return getPathDisplayName(path, translate);
  }

  if (isWslHostVirtualPath(path)) {
    return getPathDisplayName(WSL_HOST_VIRTUAL_PATH);
  }

  return getUncServerName(path);
}

export function driveInfoToDirEntry(drive: DriveInfo): DirEntry {
  const normalizedPath = normalizePath(drive.path);
  const displayName = drive.name.trim() || getPathDisplayName(normalizedPath) || normalizedPath;

  return {
    name: displayName,
    path: normalizedPath,
    is_file: false,
    is_dir: true,
    is_hidden: false,
    is_symlink: false,
    size: drive.total_space,
    item_count: null,
    created_time: 0,
    modified_time: 0,
    accessed_time: 0,
    ext: null,
    mime: null,
    drive_metadata: createDriveEntryMetadata(drive),
  };
}

export function createDirectoryEntry(path: string, name: string, itemCount: number | null = null): DirEntry {
  return {
    name,
    path,
    is_file: false,
    is_dir: true,
    is_hidden: false,
    is_symlink: false,
    size: 0,
    item_count: itemCount,
    created_time: 0,
    modified_time: 0,
    accessed_time: 0,
    ext: null,
    mime: null,
  };
}

export function createLocationsDirEntry(): DirEntry {
  return createDirectoryEntry(LOCATIONS_VIRTUAL_PATH, '');
}

export function createWslHostDirEntry(distributionCount: number | null = null): DirEntry {
  return createDirectoryEntry(
    WSL_HOST_VIRTUAL_PATH,
    getPathDisplayName(WSL_HOST_VIRTUAL_PATH),
    distributionCount,
  );
}

export function isWslDistributionDrive(drive: DriveInfo): boolean {
  const normalizedPath = normalizePath(drive.path);
  return isWslPath(normalizedPath) && isUncShareRootPath(normalizedPath);
}

export function getWslDistributionDrives(drives: DriveInfo[]): DriveInfo[] {
  return drives.filter(drive => isWslDistributionDrive(drive));
}

export function buildLocationsDirectoryFromDrives(drives: DriveInfo[]): DirContents {
  return buildDirectory(LOCATIONS_VIRTUAL_PATH, drives.map(driveInfoToDirEntry));
}

function buildDirectory(path: string, entries: DirEntry[]): DirContents {
  const directoryCount = entries.length;

  return {
    path,
    entries,
    total_count: directoryCount,
    dir_count: directoryCount,
    file_count: 0,
    opened_directory_times: {
      modified_time: 0,
      accessed_time: 0,
      created_time: 0,
    },
  };
}

function formatLocationsEntryDisplaySignature(entry: DirEntry): string {
  return [
    normalizePath(entry.path),
    entry.name,
    String(entry.size),
    entry.drive_metadata?.drive_type ?? '',
    entry.drive_metadata?.is_removable ? '1' : '0',
    entry.item_count === null ? '' : String(entry.item_count),
  ].join('\x1f');
}

export function getLocationsDriveListDisplaySignature(drives: DriveInfo[]): string {
  return buildLocationsDirectoryFromDrives(drives).entries
    .map(entry => formatLocationsEntryDisplaySignature(entry))
    .sort()
    .join('\0');
}

export function getLocationsEntriesDisplaySignature(entries: DirEntry[]): string {
  return entries
    .map(entry => formatLocationsEntryDisplaySignature(entry))
    .sort()
    .join('\0');
}

export async function readLocationsDirectory(): Promise<DirContents> {
  const drives = await invoke<DriveInfo[]>('get_system_drives');
  return buildLocationsDirectoryFromDrives(drives);
}

export function buildWslHostDirectoryFromDrives(drives: DriveInfo[]): DirContents {
  return buildDirectory(WSL_HOST_VIRTUAL_PATH, getWslDistributionDrives(drives).map(driveInfoToDirEntry));
}

export async function readWslHostDirectory(): Promise<DirContents> {
  const drives = await invoke<DriveInfo[]>('get_system_drives');
  return buildWslHostDirectoryFromDrives(drives);
}

export function buildVirtualDirectoryFromDrives(path: string, drives: DriveInfo[]): DirContents | null {
  if (isLocationsVirtualPath(path)) {
    return buildLocationsDirectoryFromDrives(drives);
  }

  if (isWslHostVirtualPath(path)) {
    return buildWslHostDirectoryFromDrives(drives);
  }

  return null;
}

export async function resolveDirectoryContents(
  path: string,
  options?: ReadDirOptions,
): Promise<DirContents> {
  if (isLocationsVirtualPath(path)) {
    return readLocationsDirectory();
  }

  if (isRecycleBinVirtualPath(path)) {
    return invoke<DirContents>('read_recycle_bin');
  }

  if (isWslHostVirtualPath(path)) {
    return readWslHostDirectory();
  }

  const host = getUncServerName(path);

  if (host) {
    const server = `//${host}`;
    const shares = await invoke<string[]>('list_server_shares', { host });
    return buildDirectory(server, shares.map(name => createDirectoryEntry(`${server}/${name}`, name)));
  }

  const contents = await invoke<DirContents>('read_dir', {
    path,
    options,
  });
  rememberArchiveListing(contents);
  return contents;
}

export async function resolveDirEntry(
  path: string,
  timeoutMs?: number,
): Promise<DirEntry | null> {
  if (isLocationsVirtualPath(path)) {
    return createLocationsDirEntry();
  }

  if (isRecycleBinVirtualPath(path)) {
    return createDirectoryEntry(RECYCLE_BIN_VIRTUAL_PATH, '');
  }

  if (isWslHostVirtualPath(path)) {
    return createWslHostDirEntry();
  }

  const host = getUncServerName(path);

  if (host) {
    return createDirectoryEntry(`//${host}`, host);
  }

  try {
    return await invoke<DirEntry>('get_dir_entry_with_timeout', {
      path,
      timeoutMs,
    });
  }
  catch {
    return null;
  }
}

export async function getLocationsDrivePaths(): Promise<string[]> {
  const contents = await readLocationsDirectory();
  return contents.entries.map(entry => entry.path);
}

export function getNavigableParentPath(path: string, platform: string | null): string | null {
  const normalizedPath = normalizePath(path);

  if (isVirtualLocationPath(normalizedPath)) {
    return null;
  }

  if (isWslHostVirtualPath(normalizedPath) || (platform === 'windows' && getUncServerName(normalizedPath))) {
    return LOCATIONS_VIRTUAL_PATH;
  }

  const canonicalPath = canonicalizePath(normalizedPath);

  if (platform === 'windows'
    && isWslPath(canonicalPath)
    && isUncShareRootPath(canonicalPath)) {
    return WSL_HOST_VIRTUAL_PATH;
  }

  if (isProtectedSystemPath(canonicalPath, platform)) {
    return LOCATIONS_VIRTUAL_PATH;
  }

  return getParentPath(normalizedPath);
}

export function shouldPrependLocationsCrumb(path: string, platform: string | null): boolean {
  const normalizedPath = normalizePath(path);

  if (isLocationsVirtualPath(normalizedPath)) {
    return true;
  }

  if (platform === 'windows') {
    return isWindowsLocationsScopePath(normalizedPath);
  }

  return isUnderUnixSystemMount(normalizedPath);
}
