// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { watchDebounced } from '@vueuse/core';
import { computed, ref, shallowRef, type Ref } from 'vue';
import type { EntryRename } from '@/composables/rename-entries';
import type { DirEntry } from '@/types/dir-entry';
import { getParentDirectory } from '@/utils/normalize-path';
import type {
  RenameItem,
  RenameRow,
  RenameRule,
  RenameRuleType,
  RenameTargets,
} from '../types';
import { createDiskState, planRenames } from '../utils/plan-renames';
import { applyRules, createRule, type RuleError } from '../utils/rename-rules';

export const ITEM_ORDERS = ['shown', 'reversed', 'name', 'oldest', 'newest'] as const;
export type ItemOrder = typeof ITEM_ORDERS[number];

/** From here on a new preview takes long enough to be felt while typing. */
const MANY_ITEMS = 2000;
const TYPING_PAUSE_MS = 120;

const nameCollator = new Intl.Collator(undefined, {
  numeric: true,
  sensitivity: 'base',
});

const comparators: Partial<Record<ItemOrder, (left: RenameItem, right: RenameItem) => number>> = {
  name: (left, right) => nameCollator.compare(left.name, right.name),
  oldest: (left, right) => left.modifiedTime - right.modifiedTime,
  newest: (left, right) => right.modifiedTime - left.modifiedTime,
};

function toRenameItem(entry: DirEntry): RenameItem {
  return {
    path: entry.path,
    name: entry.name,
    folderPath: getParentDirectory(entry.path),
    isFolder: entry.is_dir,
    modifiedTime: entry.modified_time,
  };
}

export function useBulkRename(entries: Ref<DirEntry[]>) {
  let lastRuleId = 0;
  let loadGeneration = 0;
  const rules = ref<RenameRule[]>([]);
  const order = ref<ItemOrder>('shown');
  const excludedPaths = shallowRef<ReadonlySet<string>>(new Set());
  const targets = shallowRef<RenameTargets | null>(null);
  const isReadingDisk = ref(false);
  const rows = shallowRef<RenameRow[]>([]);
  const ruleErrors = shallowRef<Map<number, RuleError>>(new Map());
  /** Read once, so an item that was replaced since then is noticed. */
  let versions = new Map<string, string | null>();

  const shownItems = computed(() => entries.value.map(toRenameItem));
  const items = computed(() => {
    const comparator = comparators[order.value];

    if (comparator) {
      return [...shownItems.value].sort(comparator);
    }

    return order.value === 'reversed' ? [...shownItems.value].reverse() : shownItems.value;
  });
  const disk = computed(() => createDiskState(shownItems.value, targets.value));
  // A copy has all properties of the rules as dependencies.
  const currentRules = computed(() => rules.value.map(rule => ({ ...rule })));

  const changedCount = computed(() => rows.value.filter(row => row.isChanged).length);
  const problemCount = computed(() => rows.value.filter(row => row.problem).length);
  const hasSeveralFolders = computed(() => new Set(shownItems.value.map(item => item.folderPath)).size > 1);

  function update() {
    const includedItems = items.value.filter(item => !excludedPaths.value.has(item.path));
    const { names, errors } = applyRules(includedItems, currentRules.value);
    ruleErrors.value = errors;
    rows.value = planRenames(items.value, excludedPaths.value, names, disk.value);
  }

  watchDebounced([items, currentRules, excludedPaths, disk], update, {
    debounce: () => items.value.length > MANY_ITEMS ? TYPING_PAUSE_MS : 0,
  });

  async function readDisk() {
    const generation = ++loadGeneration;
    const paths = shownItems.value.map(item => item.path);
    isReadingDisk.value = true;

    try {
      const result = await invoke<RenameTargets>('read_rename_targets', { paths });

      if (generation !== loadGeneration) {
        return;
      }

      targets.value = result;

      if (versions.size === 0) {
        versions = new Map(paths.map((path, index) => [path, result.items[index]?.version ?? null]));
      }
    }
    catch (error) {
      // Nothing gets replaced without the preview either, the items would only fail later.
      console.error('Failed to read the folders of the renamed items:', error);
    }
    finally {
      if (generation === loadGeneration) {
        isReadingDisk.value = false;
      }
    }
  }

  function addRule(type: RenameRuleType) {
    rules.value.push(createRule(type, ++lastRuleId));
  }

  function removeRule(id: number) {
    rules.value = rules.value.filter(rule => rule.id !== id);
  }

  function moveRule(id: number, distance: -1 | 1) {
    const index = rules.value.findIndex(rule => rule.id === id);
    const [rule] = rules.value.splice(index, 1);
    rules.value.splice(index + distance, 0, rule);
  }

  function setIncluded(paths: string[], isIncluded: boolean) {
    const nextPaths = new Set(excludedPaths.value);

    for (const path of paths) {
      if (isIncluded) {
        nextPaths.delete(path);
      }
      else {
        nextPaths.add(path);
      }
    }

    excludedPaths.value = nextPaths;
  }

  function reset() {
    rules.value = [];
    order.value = 'shown';
    excludedPaths.value = new Set();
    targets.value = null;
    versions = new Map();
    addRule('replace');
    update();
    void readDisk();
  }

  function getRenames(): EntryRename[] {
    return rows.value.filter(row => row.isChanged).map(({ item, newName }) => ({
      path: item.path,
      newName,
      version: versions.get(item.path) ?? null,
    }));
  }

  return {
    rules,
    ruleErrors,
    order,
    rows,
    changedCount,
    problemCount,
    hasSeveralFolders,
    isReadingDisk,
    update,
    readDisk,
    addRule,
    removeRule,
    moveRule,
    setIncluded,
    reset,
    getRenames,
  };
}
