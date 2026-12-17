// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import type { DirEntry } from '@/types/dir-entry';
import {
  getFileBrowserEntryOrder,
  getFileBrowserEntrySections,
} from '@/modules/navigator/components/file-browser/file-browser-entry-groups';
import { sortFileBrowserEntries } from '@/modules/navigator/components/file-browser/utils/file-browser-sort';
import { createGlobalSearchMatchRank } from '../global-search-match-rank';

function createEntry(name: string, isDirectory = false): DirEntry {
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
  };
}

const budgetSearchResults = sortFileBrowserEntries([
  createEntry('widget', true),
  createEntry('budget-from-other-app.txt'),
  createEntry('Nuget', true),
  createEntry('my-budget', true),
  createEntry('budgte.txt'),
], 'name', 'asc');

describe('global search match rank', () => {
  it('lists literal name matches before typo-tolerant ones', () => {
    const getEntryRank = createGlobalSearchMatchRank('budget');

    expect(getFileBrowserEntryOrder(budgetSearchResults, 'kind', { getEntryRank }).map(entry => entry.name)).toEqual([
      'my-budget',
      'Nuget',
      'widget',
      'budget-from-other-app.txt',
      'budgte.txt',
    ]);
  });

  it('moves a group with a literal match above groups without one', () => {
    const fuzzyFolderResults = budgetSearchResults.filter(entry => entry.name !== 'my-budget');
    const getEntryRank = createGlobalSearchMatchRank('budget');

    expect(getFileBrowserEntrySections(fuzzyFolderResults, 'kind', { getEntryRank }).map(section => ({
      id: section.id,
      names: section.entries.map(entry => entry.name),
    }))).toEqual([
      {
        id: 'others',
        names: ['budget-from-other-app.txt', 'budgte.txt'],
      },
      {
        id: 'dirs',
        names: ['Nuget', 'widget'],
      },
    ]);
  });

  it('matches every query word separately and ignores case', () => {
    const getEntryRank = createGlobalSearchMatchRank('Plan budget');

    expect(getEntryRank(createEntry('budget_plan_2026.xlsx'))).toBeLessThan(
      getEntryRank(createEntry('budget-2026.xlsx')),
    );
  });
});
