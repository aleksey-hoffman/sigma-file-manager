// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, ref, watch } from 'vue';

export function useShelfSelection(visiblePaths: () => string[], shelfPaths: () => string[]) {
  const selectedPaths = ref(new Set<string>());
  let rangeAnchorPath: string | null = null;

  const hasSelection = computed(() => selectedPaths.value.size > 0);
  const areAllVisibleSelected = computed(() => {
    const paths = visiblePaths();
    return paths.length > 0 && paths.every(path => selectedPaths.value.has(path));
  });

  function toggle(path: string, extendRange: boolean) {
    const nextPaths = new Set(selectedPaths.value);
    const paths = visiblePaths();
    const anchorIndex = rangeAnchorPath === null ? -1 : paths.indexOf(rangeAnchorPath);
    const pathIndex = paths.indexOf(path);

    if (extendRange && anchorIndex !== -1 && pathIndex !== -1) {
      const [startIndex, endIndex] = [anchorIndex, pathIndex].sort((first, second) => first - second);

      for (const rangePath of paths.slice(startIndex, endIndex + 1)) {
        nextPaths.add(rangePath);
      }
    }
    else if (nextPaths.has(path)) {
      nextPaths.delete(path);
    }
    else {
      nextPaths.add(path);
    }

    rangeAnchorPath = path;
    selectedPaths.value = nextPaths;
  }

  function selectAll() {
    selectedPaths.value = new Set([...selectedPaths.value, ...visiblePaths()]);
  }

  function clearSelection() {
    rangeAnchorPath = null;
    selectedPaths.value = new Set();
  }

  function toggleAll() {
    if (areAllVisibleSelected.value) {
      clearSelection();
    }
    else {
      selectAll();
    }
  }

  watch(shelfPaths, (paths) => {
    const remainingPaths = new Set(paths);
    const nextPaths = [...selectedPaths.value].filter(path => remainingPaths.has(path));

    if (nextPaths.length !== selectedPaths.value.size) {
      selectedPaths.value = new Set(nextPaths);
    }
  });

  return {
    selectedPaths,
    hasSelection,
    areAllVisibleSelected,
    toggle,
    toggleAll,
    selectAll,
    clearSelection,
  };
}
