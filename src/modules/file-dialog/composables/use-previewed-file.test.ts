// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { nextTick, ref, shallowRef } from 'vue';
import { UI_CONSTANTS } from '@/constants';
import type { DirEntry } from '@/types/dir-entry';
import { usePreviewedFile } from './use-previewed-file';

const photo = { path: 'C:/photo.png' } as DirEntry;
const drawing = { path: 'C:/drawing.png' } as DirEntry;

describe('usePreviewedFile', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('opens and closes only after a double click is over, but switches files at once', async () => {
    const selectedFile = shallowRef<DirEntry | undefined>();
    const previewedFile = usePreviewedFile(() => selectedFile.value, () => 'C:/');

    selectedFile.value = photo;
    await vi.advanceTimersByTimeAsync(UI_CONSTANTS.DOUBLE_CLICK_DELAY - 1);
    expect(previewedFile.value).toBeUndefined();
    await vi.advanceTimersByTimeAsync(1);
    expect(previewedFile.value).toBe(photo);

    selectedFile.value = drawing;
    await nextTick();
    expect(previewedFile.value).toBe(drawing);

    selectedFile.value = undefined;
    await vi.advanceTimersByTimeAsync(UI_CONSTANTS.DOUBLE_CLICK_DELAY - 1);
    expect(previewedFile.value).toBe(drawing);
    await vi.advanceTimersByTimeAsync(1);
    expect(previewedFile.value).toBeUndefined();
  });

  it('waits for the end of a drag', async () => {
    const selectedFile = shallowRef<DirEntry | undefined>();
    const previewedFile = usePreviewedFile(() => selectedFile.value, () => 'C:/');

    window.dispatchEvent(new Event('pointerdown'));
    selectedFile.value = photo;
    await vi.advanceTimersByTimeAsync(5000);
    expect(previewedFile.value).toBeUndefined();

    window.dispatchEvent(new Event('pointerup'));
    await vi.advanceTimersByTimeAsync(UI_CONSTANTS.DOUBLE_CLICK_DELAY);
    expect(previewedFile.value).toBe(photo);
  });

  it('closes at once when another folder opens', async () => {
    const selectedFile = shallowRef<DirEntry | undefined>(photo);
    const currentPath = ref('C:/');
    const previewedFile = usePreviewedFile(() => selectedFile.value, () => currentPath.value);
    selectedFile.value = drawing;
    await vi.advanceTimersByTimeAsync(UI_CONSTANTS.DOUBLE_CLICK_DELAY);

    selectedFile.value = undefined;
    currentPath.value = 'C:/Trips';
    await nextTick();
    expect(previewedFile.value).toBeUndefined();
  });
});
