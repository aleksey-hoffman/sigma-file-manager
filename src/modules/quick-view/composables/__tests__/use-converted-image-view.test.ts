// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineComponent, nextTick, ref } from 'vue';
import { mount } from '@vue/test-utils';
import {
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import { useConvertedImageView } from '../use-converted-image-view';

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: mocks.invoke,
  convertFileSrc: (path: string) => `asset://${path}`,
}));

vi.mock('@/stores/runtime/quick-view', () => ({
  isHttpOrHttpsUrl: (value: string) => /^https?:\/\//i.test(value),
  getFileExtension: (path: string) => path.split('.').pop()?.toLowerCase() ?? '',
}));

function createDeferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason: unknown) => void;
  const promise = new Promise<T>((promiseResolve, promiseReject) => {
    resolve = promiseResolve;
    reject = promiseReject;
  });

  return {
    promise,
    resolve,
    reject,
  };
}

function mountConvertedImageView(path: ReturnType<typeof ref<string | null>>) {
  let composable!: ReturnType<typeof useConvertedImageView>;

  mount(defineComponent({
    setup() {
      composable = useConvertedImageView(() => path.value ?? null);
      return {};
    },
    template: '<div />',
  }));

  return composable;
}

async function flushPromises() {
  await Promise.resolve();
  await nextTick();
}

describe('useConvertedImageView', () => {
  beforeEach(() => {
    mocks.invoke.mockReset();
  });

  it('keeps the view of the current file when an older request finishes last', async () => {
    const firstRequest = createDeferred<string>();
    const secondRequest = createDeferred<string>();
    mocks.invoke
      .mockReturnValueOnce(firstRequest.promise)
      .mockReturnValueOnce(secondRequest.promise);

    const path = ref<string | null>('C:/photos/first.cr3');
    const convertedImageView = mountConvertedImageView(path);

    path.value = 'C:/photos/second.nef';
    await nextTick();

    secondRequest.resolve('C:/cache/second.jpg');
    await flushPromises();
    firstRequest.resolve('C:/cache/first.jpg');
    await flushPromises();

    expect(convertedImageView.viewSrc.value).toBe('asset://C:/cache/second.jpg');
    expect(convertedImageView.isLoading.value).toBe(false);
  });

  it('reports a failure only for the current file', async () => {
    const firstRequest = createDeferred<string>();
    mocks.invoke
      .mockReturnValueOnce(firstRequest.promise)
      .mockResolvedValueOnce('C:/cache/second.jpg');

    const path = ref<string | null>('C:/photos/first.orf');
    const convertedImageView = mountConvertedImageView(path);

    path.value = 'C:/photos/second.orf';
    await flushPromises();
    firstRequest.reject(new Error('RAW image has no usable embedded preview'));
    await flushPromises();

    expect(convertedImageView.hasFailed.value).toBe(false);
    expect(convertedImageView.viewSrc.value).toBe('asset://C:/cache/second.jpg');
  });
});
