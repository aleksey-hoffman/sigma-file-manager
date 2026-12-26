// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import {
  getTopLevelNameConflicts,
  haveDuplicateNames,
  splitTopLevelSamePathSources,
} from '@/utils/top-level-name-conflicts';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

const invokeMock = vi.mocked(invoke);

describe('getTopLevelNameConflicts', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('does not silently treat an inaccessible destination as empty', async () => {
    invokeMock.mockRejectedValue(new Error('access denied'));
    await expect(getTopLevelNameConflicts(['/from/report'], '/protected')).rejects.toThrow('access denied');
  });
});

describe('haveDuplicateNames', () => {
  it('finds items from different folders that would end up with one name', () => {
    expect(haveDuplicateNames(['C:/first/Report.pdf', 'D:/second/report.pdf'])).toBe(true);
    expect(haveDuplicateNames(['C:/first/report.pdf', 'D:/second/report.txt'])).toBe(false);
  });
});

describe('splitTopLevelSamePathSources', () => {
  it('separates sources whose destination child path is the source path', () => {
    expect(splitTopLevelSamePathSources([
      'C:/example',
      'D:/other/example',
      'C:/file.txt',
    ], 'C:/')).toEqual({
      samePathSourcePaths: [
        'C:/example',
        'C:/file.txt',
      ],
      remainingSourcePaths: [
        'D:/other/example',
      ],
    });
  });

  it('does not treat same-name items from another directory as same-path items', () => {
    expect(splitTopLevelSamePathSources([
      'C:/source/images',
    ], 'C:/target')).toEqual({
      samePathSourcePaths: [],
      remainingSourcePaths: [
        'C:/source/images',
      ],
    });
  });
});
