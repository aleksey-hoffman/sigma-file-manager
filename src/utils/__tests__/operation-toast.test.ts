// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';

type ToastOptions = {
  componentProps: {
    data: {
      title: string;
      actionText?: string;
      onAction?: () => void;
      secondaryActionText?: string;
      onSecondaryAction?: () => void;
      description?: string;
    };
  };
};

const mocks = vi.hoisted(() => ({
  shownToasts: [] as ToastOptions[],
  dismiss: vi.fn(),
  invoke: vi.fn(),
  openUnlock: vi.fn(),
  openFailedItems: vi.fn(),
  platform: { isWindows: true },
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));
vi.mock('@/stores/runtime/platform', () => ({ usePlatformStore: () => mocks.platform }));
vi.mock('@/stores/runtime/file-unlock', () => ({ useFileUnlockStore: () => ({ open: mocks.openUnlock }) }));

vi.mock('@/stores/runtime/failed-items', () => ({ useFailedItemsStore: () => ({ open: mocks.openFailedItems }) }));

vi.mock('@/components/ui/toaster', () => ({
  ToastStatic: {},
  toast: {
    custom: (_component: unknown, options: ToastOptions) => {
      mocks.shownToasts.push(options);
      return `toast-${mocks.shownToasts.length}`;
    },
    dismiss: mocks.dismiss,
  },
}));
vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));

async function loadOperationToast() {
  vi.resetModules();
  return import('@/utils/operation-toast');
}

function flushPromises() {
  return new Promise(resolve => setTimeout(resolve, 0));
}

beforeEach(() => {
  mocks.shownToasts.length = 0;
  mocks.platform.isWindows = true;
  vi.clearAllMocks();
});

describe('undoLastOperation', () => {
  it('runs the last undo after its toast is gone and closes the toast', async () => {
    const { showOperationToast, undoLastOperation } = await loadOperationToast();
    const undo = vi.fn().mockResolvedValue(undefined);

    showOperationToast({
      title: 'trashed',
      undo,
    });

    expect(undoLastOperation()).toBe(true);
    expect(undo).toHaveBeenCalledTimes(1);
    expect(mocks.dismiss).toHaveBeenCalledWith('toast-1');
  });

  it('does nothing when no operation can be undone', async () => {
    const { showOperationToast, undoLastOperation } = await loadOperationToast();

    expect(undoLastOperation()).toBe(false);

    showOperationToast({
      title: 'deleted',
      undo: null,
    });

    expect(undoLastOperation()).toBe(false);
  });

  it('forgets the undo once it has run', async () => {
    const { showOperationToast, undoLastOperation } = await loadOperationToast();
    const undo = vi.fn().mockResolvedValue(undefined);

    showOperationToast({
      title: 'renamed',
      undo,
    });
    undoLastOperation();

    expect(undoLastOperation()).toBe(false);
    expect(undo).toHaveBeenCalledTimes(1);
  });

  it('forgets the undo when it was run from the toast button', async () => {
    const { showOperationToast, undoLastOperation } = await loadOperationToast();
    const undo = vi.fn().mockResolvedValue(undefined);

    showOperationToast({
      title: 'renamed',
      undo,
    });
    mocks.shownToasts[0].componentProps.data.onAction?.();

    expect(undoLastOperation()).toBe(false);
    expect(undo).toHaveBeenCalledTimes(1);
  });

  it('forgets the undo when it fails and reports the failure', async () => {
    const { showOperationToast, undoLastOperation } = await loadOperationToast();
    const undo = vi.fn().mockRejectedValue(new Error('not in trash'));

    showOperationToast({
      title: 'trashed',
      undo,
    });
    undoLastOperation();
    await flushPromises();

    expect(undoLastOperation()).toBe(false);
    expect(mocks.shownToasts.at(-1)?.componentProps.data.title).toBe('notifications.undoFailed');
  });

  it('undoes the newest undoable operation and keeps it across operations without undo', async () => {
    const { showOperationToast, undoLastOperation } = await loadOperationToast();
    const olderUndo = vi.fn().mockResolvedValue(undefined);
    const newerUndo = vi.fn().mockResolvedValue(undefined);

    showOperationToast({
      title: 'trashed',
      undo: olderUndo,
    });
    showOperationToast({
      title: 'moved',
      undo: newerUndo,
    });
    showOperationToast({
      title: 'copied',
      undo: null,
    });
    undoLastOperation();

    expect(newerUndo).toHaveBeenCalledTimes(1);
    expect(olderUndo).not.toHaveBeenCalled();
  });

  it('keeps the newest undo when the button of an older toast is used', async () => {
    const { showOperationToast, undoLastOperation } = await loadOperationToast();
    const olderUndo = vi.fn().mockResolvedValue(undefined);
    const newerUndo = vi.fn().mockResolvedValue(undefined);

    showOperationToast({
      title: 'trashed',
      undo: olderUndo,
    });
    showOperationToast({
      title: 'moved',
      undo: newerUndo,
    });
    mocks.shownToasts[0].componentProps.data.onAction?.();
    undoLastOperation();

    expect(olderUndo).toHaveBeenCalledTimes(1);
    expect(newerUndo).toHaveBeenCalledTimes(1);
  });

  it('does not keep the reverse action offered after an undo', async () => {
    const { showOperationToast, undoLastOperation } = await loadOperationToast();
    const redo = vi.fn().mockResolvedValue(undefined);
    const undo = vi.fn(async () => {
      showOperationToast({
        title: 'moved back',
        undo: redo,
      });
    });

    showOperationToast({
      title: 'moved',
      undo,
    });
    undoLastOperation();
    await flushPromises();

    expect(undoLastOperation()).toBe(false);
    expect(redo).not.toHaveBeenCalled();
    expect(mocks.shownToasts.at(-1)?.componentProps.data.onAction).toBeTypeOf('function');
  });
});

describe('showOperationErrorToast', () => {
  it('offers the whole list when several items failed, next to what holds one of them', async () => {
    const { showOperationErrorToast } = await loadOperationToast();
    const failedItems = {
      items: [
        {
          path: 'C:/data/secret.txt',
          reason: 'Not enough quota. (os error 1816)',
        },
        {
          path: 'C:/data/report.docx',
          reason: 'The file is being used by another process. (os error 32)',
        },
      ],
      count: 2,
    };

    showOperationErrorToast({
      title: 'Copy failed',
      error: 'text without codes',
      paths: ['C:/data'],
      failedItems,
    });

    const data = mocks.shownToasts[0].componentProps.data;
    expect(data.actionText).toBe('failedItems.show');
    data.onAction?.();
    expect(mocks.openFailedItems).toHaveBeenCalledWith(failedItems);
    expect(data.secondaryActionText).toBe('fileUnlock.showProcesses');
  });

  it('offers to show what holds the items and opens the ones that still exist', async () => {
    const { showOperationErrorToast } = await loadOperationToast();
    mocks.invoke.mockImplementation((_command: string, args: { path: string }) => Promise.resolve(args.path !== 'C:/data/deleted.txt'));

    showOperationErrorToast({
      title: 'Failed to delete items',
      error: 'The process cannot access the file because it is being used by another process. (os error 32)',
      paths: ['C:/data/deleted.txt', 'C:/data/report.docx'],
    });

    const data = mocks.shownToasts[0].componentProps.data;
    expect(data.actionText).toBe('fileUnlock.showProcesses');
    data.onAction?.();
    await flushPromises();
    expect(mocks.openUnlock).toHaveBeenCalledWith(['C:/data/report.docx']);
    expect(mocks.dismiss).toHaveBeenCalledWith('toast-1');
  });

  it('offers it when Windows denies access to a folder', async () => {
    const { showOperationErrorToast } = await loadOperationToast();
    mocks.invoke.mockResolvedValue([false, true]);

    showOperationErrorToast({
      title: 'Move failed',
      error: 'Access is denied. (os error 5)',
      paths: ['C:/data/report.docx', 'C:/data/Assets'],
    });
    await flushPromises();

    expect(mocks.invoke).toHaveBeenCalledWith('paths_are_directories', { paths: ['C:/data/report.docx', 'C:/data/Assets'] });
    expect(mocks.shownToasts[0].componentProps.data.actionText).toBe('fileUnlock.showProcesses');
  });

  it('shows a plain error when access to a file is denied or the folder check fails', async () => {
    const { showOperationErrorToast } = await loadOperationToast();
    mocks.invoke.mockResolvedValueOnce([false]);
    showOperationErrorToast({
      title: 'Move failed',
      error: 'Access is denied. (os error 5)',
      paths: ['C:/data/report.docx'],
    });
    await flushPromises();
    expect(mocks.shownToasts[0].componentProps.data.actionText).toBeUndefined();

    mocks.invoke.mockRejectedValueOnce(new Error('ipc failed'));
    showOperationErrorToast({
      title: 'Move failed',
      error: 'Access is denied. (os error 5)',
      paths: ['C:/data/Assets'],
    });
    await flushPromises();
    expect(mocks.shownToasts[1].componentProps.data.actionText).toBeUndefined();
  });

  it('treats os error 5 as an I/O error outside Windows', async () => {
    const { showOperationErrorToast } = await loadOperationToast();
    mocks.platform.isWindows = false;

    showOperationErrorToast({
      title: 'Move failed',
      error: 'Input/output error (os error 5)',
      paths: ['/home/user/Assets'],
    });
    await flushPromises();

    expect(mocks.invoke).not.toHaveBeenCalled();
    expect(mocks.shownToasts[0].componentProps.data.actionText).toBeUndefined();
  });
});
