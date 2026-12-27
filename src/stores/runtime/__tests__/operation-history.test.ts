// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { createPinia, setActivePinia } from 'pinia';
import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import {
  useOperationHistoryStore,
  type HistoryStep,
  type HistoryStepResult,
} from '@/stores/runtime/operation-history';
import type { OperationToastOptions } from '@/utils/operation-toast';

const mocks = vi.hoisted(() => ({
  toasts: [] as OperationToastOptions[],
  errors: [] as { title: string }[],
  dismiss: vi.fn(),
}));

vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));
vi.mock('@/components/ui/toaster', () => ({ toast: { dismiss: mocks.dismiss } }));
vi.mock('@/utils/operation-toast', () => ({
  describeFailedItems: () => 'details',
  showOperationToast: (options: OperationToastOptions) => `toast-${mocks.toasts.push(options)}`,
  showOperationErrorToast: (options: { title: string }) => mocks.errors.push(options),
}));

const log: string[] = [];

/** A step that can always be taken back and done again. */
function createStep(title: string): HistoryStep {
  const step: HistoryStep = {
    title,
    run: async (direction) => {
      log.push(`${direction} ${title}`);
      return { reverse: step };
    },
  };
  return step;
}

function createFailingStep(title: string, kind: 'changed' | null, result: HistoryStepResult = {}): HistoryStep {
  const step: HistoryStep = {
    title,
    run: async (direction) => {
      log.push(`${direction} ${title}`);
      return {
        remaining: step,
        failedItems: {
          items: [{
            path: '/a',
            reason: 'reason',
            kind,
          }],
          count: 1,
        },
        ...result,
      };
    },
  };
  return step;
}

beforeEach(() => {
  setActivePinia(createPinia());
  log.length = 0;
  mocks.toasts.length = 0;
  mocks.errors.length = 0;
  mocks.dismiss.mockClear();
});

describe('operation history', () => {
  it('goes back and forth through several operations', async () => {
    const history = useOperationHistoryStore();
    history.record(createStep('copy'));
    history.record(createStep('move'));

    history.undo();
    history.undo();
    await history.undo();
    expect(log).toEqual(['undo move', 'undo copy']);
    expect(mocks.toasts.at(-1)?.title).toBe('notifications.nothingToUndo');

    log.length = 0;
    history.redo();
    history.redo();
    await history.undo();
    expect(log).toEqual(['redo copy', 'redo move', 'undo move']);
  });

  it('forgets what could be redone after a new operation', async () => {
    const history = useOperationHistoryStore();
    history.record(createStep('copy'));
    await history.undo();
    const redoToast = mocks.toasts.at(-1);
    history.record(createStep('rename'));
    expect(mocks.dismiss).toHaveBeenCalledWith('toast-1');

    redoToast?.action?.run();
    await history.redo();
    expect(log).toEqual(['undo copy']);
  });

  it('undoes the operation of the toast, and never the same one twice', async () => {
    const history = useOperationHistoryStore();
    history.record(createStep('trash'), { title: 'trashed' });
    history.record(createStep('move'), { title: 'moved' });

    mocks.toasts[0].action?.run();
    mocks.toasts[0].action?.run();
    await history.undo();

    expect(log).toEqual(['undo trash', 'undo move']);
  });

  it('keeps an operation without a record out of the history', async () => {
    const history = useOperationHistoryStore();
    history.record(createStep('move'), { title: 'moved' });
    history.record(null, { title: 'deleted' });

    expect(mocks.toasts[1].action).toBeUndefined();
    await history.undo();
    expect(log).toEqual(['undo move']);
  });

  it('gives a failed undo one more try, unless trying again is useless', async () => {
    const history = useOperationHistoryStore();
    history.record(createStep('oldest'));
    history.record(createFailingStep('changed', 'changed'));
    history.record(createFailingStep('in use', null));

    for (let count = 0; count < 4; count += 1) {
      await history.undo();
    }

    expect(log).toEqual(['undo in use', 'undo in use', 'undo changed', 'undo oldest']);
    expect(mocks.errors.map(error => error.title)).toEqual(Array(3).fill('notifications.undoFailed'));
  });

  it('can redo the part that was undone and undo the part that is left after a cancel', async () => {
    const history = useOperationHistoryStore();
    history.record(createFailingStep('move', null, {
      isCancelled: true,
      failedItems: undefined,
      remaining: createStep('rest'),
      reverse: createStep('done part'),
    }));

    await history.undo();
    history.redo();
    await history.undo();
    expect(log).toEqual(['undo move', 'redo done part', 'undo done part']);
    await history.undo();
    expect(log.at(-1)).toBe('undo rest');
  });

  it('goes on after a step that throws', async () => {
    const history = useOperationHistoryStore();
    history.record(createStep('older'));
    history.record({
      title: 'broken',
      run: () => Promise.reject(new Error('too old')),
    });

    history.undo();
    await history.undo();
    expect(mocks.errors).toHaveLength(1);
    expect(log).toEqual(['undo older']);
  });

  it('can hide the toasts and still undo', async () => {
    const store = useOperationHistoryStore();
    log.length = 0;
    store.record(createStep('copy'), { title: 'copy' });
    const toastId = `toast-${mocks.toasts.length}`;

    store.hideToasts();
    expect(mocks.dismiss).toHaveBeenCalledWith(toastId);
    await store.undo();
    expect(log).toEqual(['undo copy']);
  });
});
