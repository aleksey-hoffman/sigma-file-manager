// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { createMovedPathResolver } from '@/utils/file-operation-paths';
import { rekeyPathMap } from '@/utils/rekey-path-map';

describe('rekeyPathMap', () => {
  it('lets two folders trade places', () => {
    const map = new Map([['/a', 1], ['/a/x', 2], ['/b', 3], ['/c', 4]]);
    const resolvePath = createMovedPathResolver([
      {
        from: '/a',
        to: '/b',
      },
      {
        from: '/b',
        to: '/a',
      },
    ]);

    expect(rekeyPathMap(map, resolvePath)).toBe(true);
    expect(Object.fromEntries(map)).toEqual({
      '/b': 1,
      '/b/x': 2,
      '/a': 3,
      '/c': 4,
    });
  });

  it('prefers the closest renamed folder', () => {
    const resolvePath = createMovedPathResolver([
      {
        from: '/a',
        to: '/n',
      },
      {
        from: '/a/x',
        to: '/n/y',
      },
    ]);

    expect(resolvePath('/a/x/1')).toBe('/n/y/1');
    expect(resolvePath('/a/z')).toBe('/n/z');
    expect(resolvePath('/ab')).toBeNull();
  });
});
