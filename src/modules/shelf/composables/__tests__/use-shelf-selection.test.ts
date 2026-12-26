// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { nextTick, ref } from 'vue';
import { useShelfSelection } from '../use-shelf-selection';

function createSelection() {
  const shelfPaths = ref(['a', 'b', 'c', 'd']);
  const visiblePaths = ref([...shelfPaths.value]);
  return {
    shelfPaths,
    visiblePaths,
    ...useShelfSelection(() => visiblePaths.value, () => shelfPaths.value),
  };
}

describe('useShelfSelection', () => {
  it('extends the selection from the last clicked item in both directions', () => {
    const { selectedPaths, toggle } = createSelection();
    toggle('c', false);
    toggle('a', true);
    expect([...selectedPaths.value].sort()).toEqual(['a', 'b', 'c']);
  });

  it('selects one item when the last clicked one is filtered out', () => {
    const { selectedPaths, visiblePaths, toggle } = createSelection();
    toggle('a', false);
    visiblePaths.value = ['c', 'd'];
    toggle('d', true);
    expect([...selectedPaths.value]).toEqual(['a', 'd']);
  });

  it('forgets selected items that left the shelf', async () => {
    const { selectedPaths, shelfPaths, toggleAll, hasSelection } = createSelection();
    toggleAll();
    shelfPaths.value = ['b'];
    await nextTick();
    expect([...selectedPaths.value]).toEqual(['b']);
    shelfPaths.value = [];
    await nextTick();
    expect(hasSelection.value).toBe(false);
  });
});
