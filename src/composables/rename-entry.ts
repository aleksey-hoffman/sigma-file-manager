// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { PencilLineIcon } from '@lucide/vue';
import { i18n } from '@/localization';
import type { RecordedOperationResult } from '@/stores/runtime/clipboard';
import { useOperationHistoryStore } from '@/stores/runtime/operation-history';
import { getParentDirectory, joinPath } from '@/utils/normalize-path';
import { recordRenamedPath, recordStrandedRename } from '@/composables/record-renamed-path';
import { createRecordStep } from '@/composables/file-operation-undo';

export async function renameEntry(sourcePath: string, newName: string): Promise<RecordedOperationResult> {
  const result = await invoke<RecordedOperationResult>('rename_item', {
    sourcePath,
    newName,
  });

  if (result.success) {
    const newPath = joinPath(getParentDirectory(sourcePath), newName);
    const title = i18n.global.t('notifications.renamed');
    const undoStep = result.undo_id === null
      ? null
      : createRecordStep({ recordId: result.undo_id }, {
          title,
          isRename: true,
        });
    useOperationHistoryStore().record(undoStep, {
      icon: PencilLineIcon,
      title,
      paths: {
        sources: [sourcePath],
        destination: newPath,
      },
    });
    await recordRenamedPath(sourcePath, newPath);
  }
  else {
    await recordStrandedRename(result);
  }

  return result;
}
