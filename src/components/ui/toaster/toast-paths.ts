// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { OperationToastPaths } from '@/utils/operation-toast';
import { getParentDirectory, getPathLeafName } from '@/utils/normalize-path';
import { shortenPath } from '@/utils/shorten-path';

const VISIBLE_ITEMS_LIMIT = 3;

type ToastPathItem = {
  path: string;
  name: string;
  newName?: string;
};

export type ToastPathSummary = {
  items: ToastPathItem[];
  hiddenItemCount: number;
  sourceDirectory?: string;
  destinationDirectory?: string;
};

/** With one source, `destination` is the new path of the item. With several, it is the folder they went to. */
export function summarizeToastPaths({ sources, destination }: OperationToastPaths): ToastPathSummary {
  const isSingleItem = sources.length === 1;
  const sourceDirectories = new Set(sources.map(getParentDirectory));
  const sourceDirectory = sourceDirectories.size === 1 ? [...sourceDirectories][0] : undefined;
  const destinationDirectory = destination && isSingleItem ? getParentDirectory(destination) : destination;

  return {
    items: sources.slice(0, VISIBLE_ITEMS_LIMIT).map((path) => {
      const name = getPathLeafName(path);
      const newName = destination && isSingleItem ? getPathLeafName(destination) : name;

      return {
        path,
        name: sourceDirectory ? name : shortenPath(path),
        newName: newName === name ? undefined : newName,
      };
    }),
    hiddenItemCount: Math.max(sources.length - VISIBLE_ITEMS_LIMIT, 0),
    sourceDirectory,
    destinationDirectory: destinationDirectory === sourceDirectory ? undefined : destinationDirectory,
  };
}
