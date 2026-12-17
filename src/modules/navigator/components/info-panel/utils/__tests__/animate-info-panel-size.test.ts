// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it, vi } from 'vitest';
import { animatePanelSize, getPanelSizeEaseProgress } from '../animate-info-panel-size';

describe('animatePanelSize', () => {
  it('passes through intermediate widths and settles on the rounded target with motion enabled', async () => {
    vi.useFakeTimers();

    try {
      const resize = vi.fn();
      const settled = animatePanelSize({
        getSize: () => 270,
        resize,
      }, 312.8, 160);
      vi.advanceTimersToNextFrame();

      expect(resize.mock.lastCall?.[0]).toBeGreaterThan(270);
      expect(resize.mock.lastCall?.[0]).toBeLessThan(313);

      vi.runAllTimers();
      await settled;
      expect(resize).toHaveBeenLastCalledWith(313);
    }
    finally {
      vi.useRealTimers();
    }
  });

  it('resizes synchronously without waiting for a frame when motion is disabled', async () => {
    const panel = {
      getSize: () => 270,
      resize: vi.fn(),
    };

    const settled = animatePanelSize(panel, 312.8, 0);
    expect(panel.resize).toHaveBeenCalledWith(313);
    await settled;
  });
});

describe('getPanelSizeEaseProgress', () => {
  it('stays on the target once the animation finishes', () => {
    expect(getPanelSizeEaseProgress(0)).toBe(0);
    expect(getPanelSizeEaseProgress(1)).toBe(1);
  });

  it('moves in one direction and does not pass the target', () => {
    let previous = 0;

    for (let step = 0; step <= 20; step += 1) {
      const progress = getPanelSizeEaseProgress(step / 20);

      expect(progress).toBeGreaterThanOrEqual(previous);
      expect(progress).toBeLessThanOrEqual(1);
      previous = progress;
    }
  });
});
