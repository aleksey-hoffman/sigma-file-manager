// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { summarizeToastPaths } from '../toast-paths';

describe('summarizeToastPaths', () => {
  it('shows the shared folder once when several items are moved', () => {
    const summary = summarizeToastPaths({
      sources: ['S:/Pictures/a.jpg', 'S:/Pictures/b.jpg', 'S:/Pictures/c.jpg', 'S:/Pictures/d.jpg'],
      destination: 'S:/Projects',
    });

    expect(summary.items.map(item => item.name)).toEqual(['a.jpg', 'b.jpg', 'c.jpg']);
    expect(summary.hiddenItemCount).toBe(1);
    expect(summary.sourceDirectory).toBe('S:/Pictures');
    expect(summary.destinationDirectory).toBe('S:/Projects');
  });

  it('shows both names and one folder for a rename', () => {
    const summary = summarizeToastPaths({
      sources: ['S:/Pictures/a.jpg'],
      destination: 'S:/Pictures/b.jpg',
    });

    expect(summary.items).toEqual([{
      path: 'S:/Pictures/a.jpg',
      name: 'a.jpg',
      newName: 'b.jpg',
    }]);
    expect(summary.sourceDirectory).toBe('S:/Pictures');
    expect(summary.destinationDirectory).toBeUndefined();
  });

  it('shows the folders and one name when a single item keeps its name', () => {
    const summary = summarizeToastPaths({
      sources: ['S:/Pictures/a.jpg'],
      destination: 'S:/Projects/a.jpg',
    });

    expect(summary.items[0].newName).toBeUndefined();
    expect(summary.destinationDirectory).toBe('S:/Projects');
  });

  it('keeps the folder in each line when the items come from different folders', () => {
    const summary = summarizeToastPaths({ sources: ['S:/Pictures/a.jpg', 'S:/Documents/b.txt'] });

    expect(summary.items.map(item => item.name)).toEqual(['S:/Pictures/a.jpg', 'S:/Documents/b.txt']);
    expect(summary.sourceDirectory).toBeUndefined();
  });
});
