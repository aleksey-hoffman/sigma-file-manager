// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { getPlatformInfo, isPlatformInfoInitialized } from '@/utils/platform-info';
import { isLocationsVirtualPath, isRecycleBinVirtualPath } from '@/utils/virtual-path-constants';

function backslashIsPathSeparator(): boolean {
  return !isPlatformInfoInitialized() || getPlatformInfo().isWindows;
}

export default function normalizePath(path: string): string {
  return backslashIsPathSeparator() ? path.replace(/\\/g, '/') : path;
}

export function canonicalizePath(path: string): string {
  const normalizedPath = normalizePath(path);
  return normalizedPath.replace(/\/+$/, '') || (normalizedPath.startsWith('/') ? '/' : '');
}

export function stripTrailingSlashesPreservingRoot(path: string): string {
  return canonicalizePath(path);
}

export function isUnixFilesystemRoot(path: string): boolean {
  return canonicalizePath(path) === '/';
}

export function isUncPath(path: string): boolean {
  const normalizedPath = normalizePath(path);
  return normalizedPath.startsWith('//') && !normalizedPath.startsWith('///');
}

export function isWslPath(path: string): boolean {
  const normalizedPath = normalizePath(path).toLowerCase();

  if (!isUncPath(normalizedPath)) {
    return false;
  }

  const firstSegment = normalizedPath.slice(2).split('/').filter(Boolean)[0] ?? '';
  return firstSegment === 'wsl.localhost' || firstSegment === 'wsl$';
}

export function isWslHostRootUncPath(path: string): boolean {
  const normalizedPath = canonicalizePath(path).toLowerCase();

  if (!isUncPath(normalizedPath)) {
    return false;
  }

  const segments = normalizedPath.slice(2).split('/').filter(Boolean);

  if (segments.length !== 1) {
    return false;
  }

  return segments[0] === 'wsl.localhost' || segments[0] === 'wsl$';
}

export function isWindowsDriveRootPath(path: string): boolean {
  const normalizedPath = canonicalizePath(path);
  return /^[A-Za-z]:$/.test(normalizedPath);
}

export function isUncShareRootPath(path: string): boolean {
  const normalizedPath = canonicalizePath(path);

  if (!isUncPath(normalizedPath)) {
    return false;
  }

  return normalizedPath.slice(2).split('/').filter(Boolean).length === 2;
}

export function getPathSegments(path: string): string[] {
  return canonicalizePath(path).split('/').filter(Boolean);
}

export function getAddressBarSegments(path: string): string[] {
  const canonicalPath = canonicalizePath(path);

  if (isUnixFilesystemRoot(canonicalPath)) {
    return ['/'];
  }

  return getPathSegments(canonicalPath);
}

export function getPathLeafName(path: string): string {
  const canonicalPath = canonicalizePath(path);

  if (!canonicalPath) {
    return '';
  }

  const pathSegments = getPathSegments(canonicalPath);
  return pathSegments[pathSegments.length - 1] || canonicalPath;
}

export function getParentPath(path: string): string | null {
  const canonicalPath = canonicalizePath(path);

  if (!canonicalPath || isUnixFilesystemRoot(canonicalPath)) {
    return null;
  }

  if (isUncPath(canonicalPath)) {
    const pathSegments = canonicalPath.slice(2).split('/').filter(Boolean);

    if (pathSegments.length <= 1) {
      return null;
    }

    return `//${pathSegments.slice(0, -1).join('/')}`;
  }

  const slashIndex = canonicalPath.lastIndexOf('/');

  if (slashIndex < 0) {
    return null;
  }

  if (slashIndex === 0) {
    return '/';
  }

  const parentPath = canonicalPath.substring(0, slashIndex);
  return parentPath.endsWith(':') ? `${parentPath}/` : parentPath;
}

export function getParentDirectory(filePath: string): string {
  return getParentPath(filePath) ?? canonicalizePath(filePath);
}

export function joinPath(parentPath: string, childName: string): string {
  const canonicalParentPath = canonicalizePath(parentPath);
  const trimmedChildName = childName.replace(/^\/+|\/+$/g, '');

  if (!trimmedChildName) {
    return canonicalParentPath;
  }

  if (!canonicalParentPath) {
    return trimmedChildName;
  }

  if (isUnixFilesystemRoot(canonicalParentPath)) {
    return `/${trimmedChildName}`;
  }

  return `${canonicalParentPath}/${trimmedChildName}`;
}

export function resolveDotSegments(path: string): string {
  const normalizedPath = normalizePath(path);

  if (!/(^|\/)\.{1,2}(\/|$)/.test(normalizedPath)) {
    return path;
  }

  const root = /^(?:\/\/[^/]+(?:\/[^/]+)?|[A-Za-z]:|)(?=\/|$)/.exec(normalizedPath)?.[0] ?? '';
  const resolvedSegments: string[] = [];

  for (const segment of normalizedPath.slice(root.length).split('/')) {
    if (segment === '..') {
      resolvedSegments.pop();
    }
    else if (segment && segment !== '.') {
      resolvedSegments.push(segment);
    }
  }

  return `${root}/${resolvedSegments.join('/')}`;
}

export function isSameOrDescendantPath(childPath: string, parentPath: string): boolean {
  const canonicalChildPath = canonicalizePath(childPath);
  const canonicalParentPath = canonicalizePath(parentPath);

  if (!canonicalChildPath || !canonicalParentPath) {
    return false;
  }

  if (canonicalChildPath === canonicalParentPath) {
    return true;
  }

  if (isUnixFilesystemRoot(canonicalParentPath)) {
    return canonicalChildPath.startsWith('/');
  }

  return canonicalChildPath.startsWith(`${canonicalParentPath}/`);
}

export function getPathDisplayName(path: string, translate?: (key: string) => string): string {
  if (isLocationsVirtualPath(path)) {
    return translate?.('drives.locationsTitle') ?? 'Locations';
  }

  if (isRecycleBinVirtualPath(path)) {
    return translate?.('recycleBin.title') ?? 'Recycle bin';
  }

  const normalizedPath = normalizePath(path);

  if (!normalizedPath) {
    return '';
  }

  if (isUnixFilesystemRoot(normalizedPath)) {
    return '/';
  }

  const leafName = getPathLeafName(normalizedPath);
  return leafName || normalizedPath;
}

export function getPathDisplayValue(path: string): string {
  const normalizedPath = normalizePath(path);

  if (!normalizedPath) {
    return '';
  }

  if (isUnixFilesystemRoot(normalizedPath)) {
    return '/';
  }

  if (isWindowsDriveRootPath(normalizedPath) || isUncShareRootPath(normalizedPath)) {
    return canonicalizePath(normalizedPath);
  }

  return normalizedPath;
}
