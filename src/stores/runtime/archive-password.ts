// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { getErrorText, isArchivePasswordError, translateArchiveErrorMessage } from '@/utils/translate-archive-error-message';

interface PasswordRequest {
  archivePath: string;
  answer: (isUnlocked: boolean) => void;
}

/** The backend keeps the passwords until the app closes, so each archive asks only once. */
export const useArchivePasswordStore = defineStore('archive-password', () => {
  const requests = ref<PasswordRequest[]>([]);
  const isChecking = ref(false);
  const error = ref('');
  const pendingUnlocks = new Map<string, Promise<boolean>>();
  const archivePath = computed(() => requests.value[0]?.archivePath ?? null);

  /** Asks for the password until it fits. Resolves to false when the user gives up. */
  function unlock(path: string): Promise<boolean> {
    const pendingUnlock = pendingUnlocks.get(path);

    if (pendingUnlock) {
      return pendingUnlock;
    }

    const unlocking = new Promise<boolean>((resolve) => {
      requests.value.push({
        archivePath: path,
        answer: resolve,
      });
    }).finally(() => pendingUnlocks.delete(path));

    pendingUnlocks.set(path, unlocking);
    return unlocking;
  }

  function answer(isUnlocked: boolean) {
    error.value = '';
    requests.value.shift()?.answer(isUnlocked);
  }

  async function submit(password: string): Promise<void> {
    const path = archivePath.value;

    if (!path || !password || isChecking.value) {
      return;
    }

    isChecking.value = true;
    error.value = '';

    try {
      await invoke('unlock_archive', {
        archivePath: path,
        password,
      });

      if (archivePath.value === path) {
        answer(true);
      }
    }
    catch (unlockError) {
      if (archivePath.value === path) {
        error.value = translateArchiveErrorMessage(getErrorText(unlockError));
      }
    }
    finally {
      isChecking.value = false;
    }
  }

  function clearError() {
    error.value = '';
  }

  /** Runs the task again with the password when the archive needs one. Returns null when the user gives up. */
  async function runUnlocked<Result>(path: string, task: () => Promise<Result>): Promise<Result | null> {
    try {
      return await task();
    }
    catch (taskError) {
      if (!isArchivePasswordError(taskError)) {
        throw taskError;
      }

      return await unlock(path) ? await task() : null;
    }
  }

  return {
    archivePath,
    isChecking,
    error,
    unlock,
    answer,
    submit,
    clearError,
    runUnlocked,
  };
});
