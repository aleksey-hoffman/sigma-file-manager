// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { diffNames } from '../diff-names';

describe('diffNames', () => {
  it.each([
    ['IMG_1.jpg', 'Trip 1.jpg', 'IMG_', 'Trip '],
    ['a.txt', 'a.txt', '', ''],
    ['aa', 'aaa', '', 'a'],
    ['aaa', 'aa', 'a', ''],
    ['😀.txt', '😁.txt', '😀', '😁'],
    ['abc', 'xyz', 'abc', 'xyz'],
  ])('%s to %s', (oldName, newName, removed, added) => {
    const diff = diffNames(oldName, newName);

    expect(diff.removed).toBe(removed);
    expect(diff.added).toBe(added);
    expect(diff.prefix + diff.removed + diff.suffix).toBe(oldName);
    expect(diff.prefix + diff.added + diff.suffix).toBe(newName);
  });
});
