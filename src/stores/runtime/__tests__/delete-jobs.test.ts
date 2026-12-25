// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { createPinia, setActivePinia } from 'pinia';
import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { useDeleteJobsStore } from '@/stores/runtime/delete-jobs';
import { useStatusCenterStore } from '@/stores/runtime/status-center';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));
vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));
vi.mock('@/utils/operation-toast', () => ({
  showOperationToast: vi.fn(),
  showOperationErrorToast: vi.fn(),
}));

describe('trash check', () => {
  let finishCheck: (unavailablePaths: string[]) => void;

  beforeEach(() => {
    vi.useFakeTimers();
    setActivePinia(createPinia());
    vi.mocked(invoke).mockReturnValue(new Promise((resolve) => {
      finishCheck = resolve;
    }));
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('shows a slow check as pending until it ends', async () => {
    const statusCenterStore = useStatusCenterStore();
    const result = useDeleteJobsStore().checkTrash(['C:/large']);

    expect(statusCenterStore.activeOperations).toEqual([]);
    vi.advanceTimersByTime(1000);
    expect(statusCenterStore.activeOperations).toHaveLength(1);

    finishCheck(['C:/large']);
    expect(await result).toEqual(['C:/large']);
    expect(statusCenterStore.activeOperations).toEqual([]);
  });

  it('stops the delete when the check is cancelled', async () => {
    const deleteJobsStore = useDeleteJobsStore();
    const result = deleteJobsStore.checkTrash(['C:/large']);
    vi.advanceTimersByTime(1000);
    const [operation] = useStatusCenterStore().activeOperations;

    expect(await deleteJobsStore.cancelJob(operation.id)).toBe(true);
    finishCheck([]);
    expect(await result).toBeNull();
  });
});
