// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';

type StartupPrefetchedCommands = Record<string, Promise<unknown> | undefined>;

declare global {
  interface Window {
    __SFM_STARTUP_PREFETCH__?: StartupPrefetchedCommands;
  }
}

/**
 * index.html starts these commands while the app's modules are still loading.
 * Each prefetched result is used once; later calls ask the backend again.
 */
export function invokeWithStartupPrefetch<T>(command: string): Promise<T> {
  const prefetchedCommands = typeof window === 'undefined'
    ? undefined
    : window.__SFM_STARTUP_PREFETCH__;
  const prefetchedResult = prefetchedCommands?.[command];

  if (prefetchedCommands && prefetchedResult) {
    delete prefetchedCommands[command];
    return prefetchedResult as Promise<T>;
  }

  return invoke<T>(command);
}
