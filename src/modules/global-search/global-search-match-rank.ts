// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { DirEntry } from '@/types/dir-entry';
import type { FileBrowserEntryRank } from '@/modules/navigator/components/file-browser/file-browser-entry-groups';

const QUERY_TOKEN_SEPARATOR = /[\s._-]+/;
const LITERAL_MATCH_RANK = 0;
const TYPO_TOLERANT_MATCH_RANK = 1;

export function createGlobalSearchMatchRank(query: string): FileBrowserEntryRank {
  const queryTokens = query
    .trim()
    .toLowerCase()
    .split(QUERY_TOKEN_SEPARATOR)
    .filter(token => token.length > 0);

  return (entry: DirEntry) => {
    const name = entry.name.toLowerCase();
    return queryTokens.every(token => name.includes(token)) ? LITERAL_MATCH_RANK : TYPO_TOLERANT_MATCH_RANK;
  };
}

export function getBestGlobalSearchMatchRank(
  entries: readonly DirEntry[],
  getEntryRank: FileBrowserEntryRank,
): number {
  return entries.reduce(
    (bestRank, entry) => Math.min(bestRank, getEntryRank(entry)),
    TYPO_TOLERANT_MATCH_RANK,
  );
}
