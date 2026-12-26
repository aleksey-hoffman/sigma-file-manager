// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { markRaw } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { FilePlusIcon, FolderPlusIcon } from '@lucide/vue';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { createRecordStep } from '@/composables/file-operation-undo';
import { i18n } from '@/localization';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useOperationHistoryStore } from '@/stores/runtime/operation-history';

interface CreatedItems {
  createdPaths: string[];
  error: string | null;
  undoId: number | null;
}

/** Creates an item with this name in each folder and returns the paths of the new items. */
export async function createEntry(
  name: string,
  itemType: 'directory' | 'file',
  directoryPaths: string[],
): Promise<string[]> {
  const isDirectory = itemType === 'directory';
  let created: CreatedItems;

  try {
    created = await invoke<CreatedItems>('create_items', {
      directoryPaths,
      name,
      isDirectory,
    });
  }
  catch (error) {
    created = {
      createdPaths: [],
      error: String(error),
      undoId: null,
    };
  }

  const { createdPaths, error, undoId } = created;

  if (createdPaths.length === 0) {
    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          type: 'error',
          title: i18n.global.t(isDirectory
            ? 'fileBrowser.newItem.createDirectoryFailed'
            : 'fileBrowser.newItem.createFileFailed'),
          description: error ?? '',
        },
      },
    });
    return [];
  }

  useDirSizesStore().invalidate(directoryPaths);
  const title = i18n.global.t(isDirectory
    ? 'fileBrowser.newItem.directoryCreated'
    : 'fileBrowser.newItem.fileCreated');
  const undoStep = undoId === null ? null : createRecordStep({ recordId: undoId }, { title });
  useOperationHistoryStore().record(undoStep, {
    icon: isDirectory ? FolderPlusIcon : FilePlusIcon,
    title,
    paths: { sources: createdPaths },
  });
  return createdPaths;
}
