// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export interface WaitForIdleOptions {
  delayMs?: number;
  timeoutMs: number;
}

/** WebKit webviews have no requestIdleCallback, so there the wait ends after the delay. */
export function waitForIdle(options: WaitForIdleOptions): Promise<void> {
  return new Promise((resolve) => {
    setTimeout(() => {
      if (typeof requestIdleCallback === 'function') {
        requestIdleCallback(() => resolve(), { timeout: options.timeoutMs });
        return;
      }

      resolve();
    }, options.delayMs ?? 0);
  });
}
