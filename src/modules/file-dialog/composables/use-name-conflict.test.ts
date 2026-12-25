// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { nextTick, ref } from 'vue';
import { useNameConflict } from './use-name-conflict';

const { getFreePath, isDirectory, pathExists } = vi.hoisted(() => ({
  getFreePath: vi.fn(async (path: string) => path.replace(/(\.[^.]+)$/, ' (2)$1')),
  isDirectory: vi.fn(async () => false),
  pathExists: vi.fn(),
}));

vi.mock('../api', () => ({
  getFreePath,
  isDirectory,
  pathExists,
}));

describe('useNameConflict', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('offers a free name for a taken one and drops the notice as soon as the name changes', async () => {
    pathExists.mockImplementation(async (path: string) => path === 'C:/a.png');
    const targetPath = ref<string | null>(null);
    const { nameConflict } = useNameConflict(targetPath);

    targetPath.value = 'C:/a.png';
    await vi.advanceTimersByTimeAsync(500);
    expect(nameConflict.value?.freePath).toBe('C:/a (2).png');

    targetPath.value = 'C:/ab.png';
    await nextTick();
    expect(nameConflict.value).toBeNull();
  });

  it('ignores a slow answer about a name that was replaced meanwhile', async () => {
    const answers = new Map<string, (exists: boolean) => void>();
    pathExists.mockImplementation((path: string) => new Promise((resolve) => {
      answers.set(path, resolve);
    }));
    const targetPath = ref<string | null>(null);
    const { nameConflict } = useNameConflict(targetPath);

    targetPath.value = 'C:/slow.png';
    await vi.advanceTimersByTimeAsync(500);
    targetPath.value = 'C:/taken.png';
    await vi.advanceTimersByTimeAsync(500);
    answers.get('C:/taken.png')?.(true);
    await vi.advanceTimersByTimeAsync(0);
    answers.get('C:/slow.png')?.(false);
    await vi.advanceTimersByTimeAsync(0);

    expect(nameConflict.value?.path).toBe('C:/taken.png');
  });

  it('does not count a notice that has just appeared as seen', async () => {
    pathExists.mockResolvedValue(true);
    const targetPath = ref<string | null>('C:/a.png');
    const { checkNameConflict, setWindowShown, wasConflictNoticed } = useNameConflict(targetPath);
    setWindowShown(true);

    await checkNameConflict();
    expect(wasConflictNoticed()).toBe(false);

    await vi.advanceTimersByTimeAsync(1000);
    await checkNameConflict();
    expect(wasConflictNoticed()).toBe(true);
  });

  it('counts a notice as seen only once the window has been visible for a while', async () => {
    pathExists.mockResolvedValue(true);
    const { checkNameConflict, setWindowShown, wasConflictNoticed } = useNameConflict(ref('C:/a.png'));

    await checkNameConflict();
    await vi.advanceTimersByTimeAsync(5000);
    setWindowShown(true);
    expect(wasConflictNoticed()).toBe(false);

    await vi.advanceTimersByTimeAsync(1000);
    expect(wasConflictNoticed()).toBe(true);
  });
});
