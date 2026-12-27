// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import type { GlobalSearchResult } from '@/stores/runtime/global-search';
import {
  getFileBrowserEntryOrder,
  getFileBrowserEntrySections,
} from '@/modules/navigator/components/file-browser/file-browser-entry-groups';
import { sortFileBrowserEntries } from '@/modules/navigator/components/file-browser/utils/file-browser-sort';
import { createGlobalSearchMatchRank } from '../global-search-match-rank';

function createEntry(name: string, matchRank: number, isDirectory = false): GlobalSearchResult {
  return {
    name,
    ext: isDirectory ? null : name.split('.').pop() ?? null,
    path: `C:/items/${name}`,
    size: 0,
    item_count: null,
    modified_time: 0,
    accessed_time: 0,
    created_time: 0,
    mime: null,
    is_file: !isDirectory,
    is_dir: isDirectory,
    is_symlink: false,
    is_hidden: false,
    score: 0,
    match_rank: matchRank,
  };
}

const budgetSearchResults = sortFileBrowserEntries([
  createEntry('Budgets', 1, true),
  createEntry('a-budget-from-other-app.txt', 2),
  createEntry('budget', 0, true),
  createEntry('budgte.txt', 5),
  createEntry('my-budget', 2, true),
], 'name', 'asc') as GlobalSearchResult[];

function getOrder(sortColumn: 'name' | 'size') {
  return getFileBrowserEntryOrder(budgetSearchResults, 'none', {
    getEntryRank: createGlobalSearchMatchRank(budgetSearchResults, sortColumn),
  }).map(entry => entry.name);
}

describe('global search match rank', () => {
  it('lists better matches first when sorted by name', () => {
    expect(getOrder('name')).toEqual([
      'budget',
      'Budgets',
      'a-budget-from-other-app.txt',
      'my-budget',
      'budgte.txt',
    ]);
  });

  it('keeps the order of another sort column and only moves typo matches down', () => {
    expect(getOrder('size')).toEqual([
      'a-budget-from-other-app.txt',
      'budget',
      'Budgets',
      'my-budget',
      'budgte.txt',
    ]);
  });

  it('keeps the newest first when a filter without a name is sorted by name', () => {
    const newestFirst = [...budgetSearchResults].reverse();

    function getNames(sortColumn: 'name' | 'size') {
      return getFileBrowserEntryOrder(budgetSearchResults, 'none', {
        getEntryRank: createGlobalSearchMatchRank(newestFirst, sortColumn, true),
      }).map(entry => entry.name);
    }

    expect(getNames('name')).toEqual(newestFirst.map(entry => entry.name));
    expect(getNames('size')).toEqual(getOrder('size'));
  });

  it('moves a group with a better match above the others', () => {
    const results = budgetSearchResults.filter(entry => entry.is_file || entry.match_rank === 2);
    results.push(createEntry('widget', 5, true), createEntry('budget.txt', 0));
    const getEntryRank = createGlobalSearchMatchRank(results, 'name');

    expect(getFileBrowserEntrySections(results, 'kind', { getEntryRank }).map(section => section.id))
      .toEqual(['others', 'dirs']);
  });
});
