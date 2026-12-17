// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { getBinaryLookupVersion } from '@/modules/extensions/utils/binary-metadata';

describe('binary metadata helpers', () => {
  it('uses storageVersion for filesystem lookups', () => {
    expect(getBinaryLookupVersion({
      version: '1.2.3',
      storageVersion: '1.2.0',
    })).toBe('1.2.0');

    expect(getBinaryLookupVersion({
      version: '1.2.3',
    })).toBe('1.2.3');

    expect(getBinaryLookupVersion({
      version: '1.2.3',
      storageVersion: null,
    })).toBeUndefined();
  });
});
