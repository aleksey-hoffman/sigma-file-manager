// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { onUnmounted, watch, type ComputedRef, type Ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { usePlatformStore } from '@/stores/runtime/platform';
import type { DirContents, DirEntry } from '@/types/dir-entry';
import type { FileBrowserVirtualRow } from './use-file-browser-virtual-layout';
import { getVirtualRowEntries } from '../utils/file-browser-virtual-rows';

interface UseFileBrowserOutdatedFilesOptions {
  enabled: boolean;
  dirContents: Ref<DirContents | null>;
  visibleRows: ComputedRef<FileBrowserVirtualRow[]>;
}

type FileDetails = Pick<DirEntry, 'path' | 'size' | 'modified_time' | 'accessed_time' | 'created_time'>;

const VISIBLE_FILES_CHECK_DELAY_MS = 50;

/**
 * A Windows folder can list an old size and date for a file, for example when the file was changed
 * through another hard link. Files that come into view are read again and corrected.
 */
export function useFileBrowserOutdatedFiles(options: UseFileBrowserOutdatedFilesOptions): void {
  if (!options.enabled) {
    return;
  }

  const platformStore = usePlatformStore();
  const checkedEntries = new WeakSet<DirEntry>();
  let isChecking = false;
  let isDisposed = false;

  onUnmounted(() => {
    isDisposed = true;
  });

  function applyFileDetails(contents: DirContents, outdatedFiles: FileDetails[]) {
    const detailsByPath = new Map(outdatedFiles.map(details => [details.path, details]));

    options.dirContents.value = {
      ...contents,
      entries: contents.entries.map((entry) => {
        const details = detailsByPath.get(entry.path);
        return details
          ? {
              ...entry,
              ...details,
            }
          : entry;
      }),
    };
  }

  async function checkVisibleFiles(): Promise<void> {
    const contents = options.dirContents.value;

    if (isDisposed || isChecking || !contents || contents.archive || !platformStore.isWindows) {
      return;
    }

    const entries = getVirtualRowEntries(options.visibleRows.value).filter(entry =>
      entry.is_file && !entry.is_symlink && !entry.trash_metadata && !checkedEntries.has(entry));

    if (entries.length === 0) {
      return;
    }

    for (const entry of entries) {
      checkedEntries.add(entry);
    }

    isChecking = true;

    try {
      const outdatedFiles = await invoke<FileDetails[]>('get_outdated_file_details', {
        files: entries.map(entry => ({
          path: entry.path,
          size: entry.size,
          modified_time: entry.modified_time,
        })),
      });

      if (outdatedFiles.length > 0 && options.dirContents.value === contents) {
        applyFileDetails(contents, outdatedFiles);
      }
    }
    catch (error) {
      console.error('Failed to check visible files:', error);
    }
    finally {
      isChecking = false;
    }

    // The view can scroll while a slow drive answers.
    await checkVisibleFiles();
  }

  watch([options.visibleRows, options.dirContents], (_currentValue, _previousValue, onCleanup) => {
    const timer = setTimeout(checkVisibleFiles, VISIBLE_FILES_CHECK_DELAY_MS);

    onCleanup(() => {
      clearTimeout(timer);
    });
  }, { immediate: true });
}
