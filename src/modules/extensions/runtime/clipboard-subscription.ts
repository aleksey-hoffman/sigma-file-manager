// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { ensureClipboardChangeBridge } from '@/modules/extensions/api/clipboard-change-bridge';
import type { Disposable } from '@/types/extension';

export async function subscribeClipboard(
  resources: Map<string, Disposable>,
  id: string,
  attach: () => Disposable,
) {
  resources.get(id)?.dispose();
  // Reserve the slot synchronously. An unsubscribe, replacement or teardown
  // can remove it while the native watcher is starting.
  const pending = { dispose() {} };
  resources.set(id, pending);

  try {
    await ensureClipboardChangeBridge();
    if (resources.get(id) === pending) resources.set(id, attach());
  }
  finally {
    if (resources.get(id) === pending) resources.delete(id);
  }
}
