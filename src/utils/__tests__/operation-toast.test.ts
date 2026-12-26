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

describe('summarizeMovedPaths', () => {
  it('shows the full new path of a single moved item', async () => {
    const { summarizeMovedPaths } = await loadOperationToast();
    expect(summarizeMovedPaths([{
      from: 'C:/one/a.txt',
      to: 'C:/two/a (1).txt',
    }])).toEqual({
      sources: ['C:/one/a.txt'],
      destination: 'C:/two/a (1).txt',
    });
  });

  it('shows the destination folder only when all items went to the same one', async () => {
    const { summarizeMovedPaths } = await loadOperationToast();
    const movedPaths = [
      {
        from: 'C:/one/a.txt',
        to: 'C:/target/a.txt',
      },
      {
        from: 'C:/two/b.txt',
        to: 'C:/target/b.txt',
      },
    ];
    expect(summarizeMovedPaths(movedPaths)).toEqual({
      sources: ['C:/one/a.txt', 'C:/two/b.txt'],
      destination: 'C:/target',
    });
    expect(summarizeMovedPaths([...movedPaths, {
      from: 'C:/one/c.txt',
      to: 'C:/other/c.txt',
    }])?.destination).toBeUndefined();
  });

  it('shows nothing when no item was moved', async () => {
    const { summarizeMovedPaths } = await loadOperationToast();
    expect(summarizeMovedPaths([])).toBeUndefined();
  });
});
