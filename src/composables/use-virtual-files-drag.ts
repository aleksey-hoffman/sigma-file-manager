// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { markRaw, onMounted } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { i18n } from '@/localization';

let currentDragVirtualFileCount = 0;
let isCurrentDropClaimed = false;
let listenersPromise: Promise<unknown> | null = null;

export function discardStagedVirtualFiles(paths: string[]): Promise<void> {
  return invoke<void>('discard_staged_virtual_files', { paths }).catch((error) => {
    console.error('Failed to remove staged virtual files:', error);
  });
}

function ensureVirtualFilesListeners() {
  listenersPromise ??= Promise.all([
    listen<{ count: number }>('app://virtual-files-drag-enter', (event) => {
      currentDragVirtualFileCount = event.payload.count;
      isCurrentDropClaimed = false;
    }),
    listen<{ paths: string[] }>('tauri://drag-drop', (event) => {
      const paths = event.payload.paths;

      if (currentDragVirtualFileCount === 0 || paths.length === 0) {
        return;
      }

      setTimeout(() => {
        if (!isCurrentDropClaimed) {
          void discardStagedVirtualFiles(paths);
        }
      }, 0);
    }),
    listen<{ error: string }>('app://virtual-files-drop-failed', (event) => {
      toast.custom(markRaw(ToastStatic), {
        componentProps: {
          data: {
            type: 'error',
            title: i18n.global.t('fileBrowser.copyFailed'),
            description: event.payload.error,
          },
        },
        duration: 5000,
      });
    }),
  ]);
}

export function useVirtualFilesDrag() {
  onMounted(ensureVirtualFilesListeners);

  function getVirtualFileCount(): number {
    return currentDragVirtualFileCount;
  }

  async function claimVirtualFileDrop(paths: string[], copy: () => unknown): Promise<void> {
    isCurrentDropClaimed = true;

    try {
      await copy();
    }
    finally {
      await discardStagedVirtualFiles(paths);
    }
  }

  return {
    getVirtualFileCount,
    claimVirtualFileDrop,
  };
}
