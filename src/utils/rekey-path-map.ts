// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { PathResolver } from '@/utils/file-operation-paths';

export function rekeyPathMap<T>(
  map: Map<string, T>,
  resolvePath: PathResolver,
  updateValue?: (value: T, nextPath: string) => T,
): boolean {
  const movedEntries: [string, T][] = [];

  for (const [key, value] of [...map]) {
    const nextKey = resolvePath(key);

    if (nextKey && nextKey !== key) {
      map.delete(key);
      movedEntries.push([nextKey, updateValue ? updateValue(value, nextKey) : value]);
    }
  }

  for (const [key, value] of movedEntries) {
    map.set(key, value);
  }

  return movedEntries.length > 0;
}
