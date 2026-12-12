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
      onAction?: () => void;
    };
  };
};

const mocks = vi.hoisted(() => ({
  shownToasts: [] as ToastOptions[],
  dismiss: vi.fn(),
}));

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
