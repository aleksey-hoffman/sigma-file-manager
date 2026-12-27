// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export interface NameDiff {
  prefix: string;
  removed: string;
  added: string;
  suffix: string;
}

const LOW_SURROGATE = /[\uDC00-\uDFFF]/;

/** Finds the part that differs. Everything before and after it is the same in both names. */
export function diffNames(oldName: string, newName: string): NameDiff {
  const maxLength = Math.min(oldName.length, newName.length);
  let start = 0;

  while (start < maxLength && oldName[start] === newName[start]) {
    start += 1;
  }

  while (start > 0 && (LOW_SURROGATE.test(oldName[start] ?? '') || LOW_SURROGATE.test(newName[start] ?? ''))) {
    start -= 1;
  }

  let end = 0;

  while (end < maxLength - start && oldName.at(-1 - end) === newName.at(-1 - end)) {
    end += 1;
  }

  while (end > 0 && LOW_SURROGATE.test(oldName.at(-end) ?? '')) {
    end -= 1;
  }

  return {
    prefix: oldName.slice(0, start),
    removed: oldName.slice(start, oldName.length - end),
    added: newName.slice(start, newName.length - end),
    suffix: oldName.slice(oldName.length - end),
  };
}
