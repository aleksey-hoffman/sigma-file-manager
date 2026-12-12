// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import normalizePath, { canonicalizePath, getPathDisplayValue } from '@/utils/normalize-path';
import { basenameFromPath } from '@/utils/source-display-name';

export function lockedPathLabel(itemPath: string, targetPaths: string[], caseInsensitive: boolean): string {
  const item = normalizePath(itemPath);
  const comparableItem = caseInsensitive ? item.toLowerCase() : item;

  for (const targetPath of targetPaths) {
    const target = canonicalizePath(targetPath);
    const comparableTarget = caseInsensitive ? target.toLowerCase() : target;
    const targetName = basenameFromPath(target) || getPathDisplayValue(targetPath);
    const prefix = comparableTarget.endsWith('/') ? comparableTarget : `${comparableTarget}/`;

    if (canonicalizePath(comparableItem) === comparableTarget) {
      return targetName;
    }

    if (comparableItem.startsWith(prefix) && prefix !== '/') {
      return `${targetName}/${item.slice(prefix.length)}`;
    }
  }

  return getPathDisplayValue(item);
}
