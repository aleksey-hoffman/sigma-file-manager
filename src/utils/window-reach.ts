// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { availableMonitors, type Window } from '@tauri-apps/api/window';

export interface Frame {
  x: number;
  y: number;
  width: number;
  height: number;
}

const MIN_REACHABLE_WIDTH = 100;
const MIN_REACHABLE_HEIGHT = 32;
/** Windows places the frame of a maximized window a few pixels outside the monitor. */
const TOP_EDGE_TOLERANCE = 16;

/** Whether enough of the title bar is on a monitor to drag the window with the mouse. */
export function isTitleBarReachable(windowFrame: Frame, monitorFrames: Frame[]): boolean {
  return monitorFrames.some((monitor) => {
    const visibleWidth = Math.min(windowFrame.x + windowFrame.width, monitor.x + monitor.width)
      - Math.max(windowFrame.x, monitor.x);

    return visibleWidth >= Math.min(MIN_REACHABLE_WIDTH, windowFrame.width)
      && windowFrame.y >= monitor.y - TOP_EDGE_TOLERANCE
      && windowFrame.y <= monitor.y + monitor.height - MIN_REACHABLE_HEIGHT;
  });
}

/** The monitor that held the window may have been disconnected since it was last shown. */
export async function centerWindowIfOutOfReach(window: Window): Promise<void> {
  const [position, size, monitors] = await Promise.all([
    window.outerPosition(),
    window.outerSize(),
    availableMonitors(),
  ]);

  const isReachable = isTitleBarReachable(
    {
      x: position.x,
      y: position.y,
      width: size.width,
      height: size.height,
    },
    monitors.map(monitor => ({
      x: monitor.position.x,
      y: monitor.position.y,
      width: monitor.size.width,
      height: monitor.size.height,
    })),
  );

  if (!isReachable) {
    await window.center();
  }
}
