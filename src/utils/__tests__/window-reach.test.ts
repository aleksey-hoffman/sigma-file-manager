// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it, vi } from 'vitest';
import { isTitleBarReachable, type Frame } from '@/utils/window-reach';

vi.mock('@tauri-apps/api/window', () => ({
  availableMonitors: vi.fn(),
}));

const primary: Frame = {
  x: 0,
  y: 0,
  width: 1920,
  height: 1080,
};
const left: Frame = {
  x: -2560,
  y: -200,
  width: 2560,
  height: 1440,
};

function createWindowFrame(x: number, y: number): Frame {
  return {
    x,
    y,
    width: 1280,
    height: 720,
  };
}

describe('isTitleBarReachable', () => {
  it('follows a monitor with negative coordinates being connected and disconnected', () => {
    const windowOnLeftMonitor = createWindowFrame(-2000, -100);

    expect(isTitleBarReachable(windowOnLeftMonitor, [primary, left])).toBe(true);
    expect(isTitleBarReachable(windowOnLeftMonitor, [primary])).toBe(false);
  });

  it('rejects a window whose title bar is above or below the monitor', () => {
    expect(isTitleBarReachable(createWindowFrame(100, -300), [primary])).toBe(false);
    expect(isTitleBarReachable(createWindowFrame(100, 1070), [primary])).toBe(false);
  });

  it('accepts a maximized window, which starts slightly outside the monitor', () => {
    expect(isTitleBarReachable({
      x: -8,
      y: -8,
      width: 1936,
      height: 1096,
    }, [primary])).toBe(true);
  });
});
