// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { GlobalSearchResult } from '@/stores/runtime/global-search';
import type { ListSortColumn } from '@/types/user-settings';
import type { FileBrowserEntryRank } from '@/modules/navigator/components/file-browser/file-browser-entry-groups';

const LITERAL_MATCH_RANK = 0;
const TYPO_MATCH_RANK = 5;

/** What a filter without a name found is all equally good, so the newest entries go first. */
function createNewestFirstRank(results: readonly GlobalSearchResult[]): FileBrowserEntryRank {
  const positions = new Map(results.map((result, index) => [result.path, index]));
  return entry => positions.get(entry.path) ?? results.length;
}

/**
 * Better matches go first while the list is unsorted or sorted by name. With another sort
 * column only the matches with typos stay below the rest, so the order the user picked is kept.
 */
export function createGlobalSearchMatchRank(
  results: readonly GlobalSearchResult[],
  sortColumn: ListSortColumn | null,
  isFilterOnly = false,
): FileBrowserEntryRank {
  if (isFilterOnly && (sortColumn === null || sortColumn === 'name')) {
    return createNewestFirstRank(results);
  }

  const matchRanks = new Map(results.map(result => [result.path, result.match_rank]));

  return (entry) => {
    const matchRank = matchRanks.get(entry.path) ?? TYPO_MATCH_RANK;

    if (sortColumn === null || sortColumn === 'name' || matchRank === TYPO_MATCH_RANK) {
      return matchRank;
    }

    return LITERAL_MATCH_RANK;
  };
}
