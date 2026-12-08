// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { pluralRules } from '../plural-rules';

describe('plural rules', () => {
  it.each([
    [0, 0],
    [1, 1],
    [2, 2],
    [4, 2],
    [5, 3],
    [11, 3],
    [14, 3],
    [21, 1],
    [22, 2],
    [111, 3],
    [112, 3],
    [121, 1],
  ])('ru picks form %i -> %i', (count, expectedIndex) => {
    expect(pluralRules.ru(count, 4)).toBe(expectedIndex);
  });

  it.each([
    [0, 0],
    [1, 1],
    [2, 2],
    [3, 3],
    [4, 3],
    [5, 4],
    [11, 4],
    [101, 1],
    [102, 2],
    [103, 3],
    [111, 4],
  ])('sl picks form %i -> %i', (count, expectedIndex) => {
    expect(pluralRules.sl(count, 5)).toBe(expectedIndex);
  });
});
