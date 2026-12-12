// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { markRaw } from 'vue';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { i18n } from '@/localization';

export type UndoAction = () => Promise<void>;

export type OperationToastPaths = {
  sources: string[];
  destination?: string;
};

type LastUndo = {
  undo: UndoAction;
  toastId: string | number;
};

const UNDO_TOAST_DURATION_MS = 8000;

let lastUndo: LastUndo | null = null;
let runningUndoCount = 0;

async function runUndo(undo: UndoAction) {
  if (lastUndo?.undo === undo) {
    lastUndo = null;
  }

  runningUndoCount += 1;

  try {
    await undo();
  }
  catch (error) {
    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          title: i18n.global.t('notifications.undoFailed'),
          description: error instanceof Error ? error.message : String(error),
        },
      },
      duration: 5000,
    });
  }
  finally {
    runningUndoCount -= 1;
  }
}

export function undoLastOperation(): boolean {
  if (!lastUndo) {
    return false;
  }

  const { undo, toastId } = lastUndo;
  toast.dismiss(toastId);
  void runUndo(undo);
  return true;
}

export function showOperationToast(options: {
  title: string;
  description?: string;
  paths?: OperationToastPaths;
  duration?: number;
  undo?: UndoAction | null;
}) {
  const { title, description = '', paths, undo } = options;

  const toastId = toast.custom(markRaw(ToastStatic), {
    componentProps: {
      data: {
        title,
        description,
        paths,
        ...(undo && {
          actionText: i18n.global.t('notifications.undo'),
          onAction: () => {
            toast.dismiss(toastId);
            void runUndo(undo);
          },
        }),
      },
    },
    duration: undo ? UNDO_TOAST_DURATION_MS : options.duration,
  });

  if (undo && runningUndoCount === 0) {
    lastUndo = {
      undo,
      toastId,
    };
  }
}
