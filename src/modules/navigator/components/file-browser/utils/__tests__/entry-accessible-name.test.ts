// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { createPathDirEntry } from '@/utils/create-path-dir-entry';
import { getEntryAccessibleName } from '../entry-accessible-name';

describe('getEntryAccessibleName', () => {
  it('names the states that are only visible, and leaves out unknown values', () => {
    const entry = {
      ...createPathDirEntry('C:/plans.txt', true),
      is_hidden: true,
      is_online_only: true,
    };
    const options = {
      entry,
      clipboardType: 'move',
      size: '2 KB',
      date: 'Yesterday',
      translate: (key: string) => key.split('.').at(-1) ?? key,
    };

    expect(getEntryAccessibleName(options)).toBe('plans.txt, file, hidden, cut, onlineOnly, 2 KB, Yesterday');
    expect(getEntryAccessibleName({
      ...options,
      entry: createPathDirEntry('C:/plans', false),
      clipboardType: undefined,
      size: '—',
      date: '',
    })).toBe('plans, folder');
  });
});
