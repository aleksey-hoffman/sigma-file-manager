// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import type { RenameFolder, RenameItem, RenameTargets } from '../../types';
import { createDiskState, planRenames } from '../plan-renames';

function items(...paths: string[]): RenameItem[] {
  return paths.map((path) => {
    const slashIndex = path.lastIndexOf('/');

    return {
      path,
      name: path.slice(slashIndex + 1),
      folderPath: path.slice(0, slashIndex),
      isFolder: false,
      modifiedTime: 0,
    };
  });
}

function plan(
  renamedItems: RenameItem[],
  newNames: string[],
  folder: Partial<RenameFolder> = {},
  excludedPaths: string[] = [],
) {
  const targets: RenameTargets = {
    folders: [{
      path: '/a',
      names: renamedItems.filter(item => item.folderPath === '/a').map(item => item.name),
      ignoresCase: false,
      hasWindowsNames: false,
      maxNameBytes: 255,
      ...folder,
    }],
    items: renamedItems.map(() => ({
      exists: true,
      version: null,
    })),
  };

  return planRenames(
    renamedItems,
    new Set(excludedPaths),
    newNames,
    createDiskState(renamedItems, targets),
  );
}

function problems(...args: Parameters<typeof plan>) {
  return plan(...args).map(row => row.problem?.kind ?? null);
}

describe('planRenames', () => {
  it('allows swaps, chains and new letter case', () => {
    expect(problems(items('/a/1', '/a/2'), ['2', '1'])).toEqual([null, null]);
    expect(problems(items('/a/1', '/a/2'), ['2', '3'])).toEqual([null, null]);
    expect(problems(items('/a/x'), ['X'], { ignoresCase: true })).toEqual([null]);
  });

  it('finds the same new name within the batch', () => {
    expect(problems(items('/a/1', '/a/2', '/a/3'), ['x', 'x', 'X'])).toEqual(['duplicate', 'duplicate', null]);
    expect(problems(items('/a/1', '/a/2'), ['x', 'X'], { ignoresCase: true })).toEqual(['duplicate', 'duplicate']);
    expect(problems(items('/a/1', '/b/2'), ['x', 'x'])).toEqual([null, null]);
  });

  it('finds names that are taken on the disk or by an item that keeps its name', () => {
    expect(problems(items('/a/1'), ['other'], { names: ['1', 'other'] })).toEqual(['taken']);
    expect(problems(items('/a/1', '/a/2'), ['2', '2'])).toEqual(['taken', null]);
    expect(problems(items('/a/1', '/a/2'), ['2'], {}, ['/a/2'])).toEqual(['taken', null]);
  });

  it('gives excluded items no new name', () => {
    const rows = plan(items('/a/1', '/a/2', '/a/3'), ['x', 'y'], {}, ['/a/2']);
    expect(rows.map(row => row.newName)).toEqual(['x', '2', 'y']);
    expect(rows.map(row => row.isChanged)).toEqual([true, false, true]);
  });

  it('reports an item that is gone', () => {
    const [item] = items('/a/1');
    const disk = createDiskState([item], {
      folders: [],
      items: [{
        exists: false,
        version: null,
      }],
    });

    expect(planRenames([item], new Set(), ['2'], disk)[0].problem).toEqual({ kind: 'missing' });
    expect(planRenames([item], new Set(), ['1'], disk)[0].problem).toBeNull();
  });

  it('plans 10,000 items in the blink of an eye', () => {
    const manyItems = items(...Array.from({ length: 10_000 }, (_value, index) => `/a/file ${index}.txt`));
    const newNames = manyItems.map((_item, index) => `${index + 1}.txt`);
    const startedAt = performance.now();

    expect(plan(manyItems, newNames).every(row => row.isChanged && !row.problem)).toBe(true);
    expect(performance.now() - startedAt).toBeLessThan(1000);
  });
});
