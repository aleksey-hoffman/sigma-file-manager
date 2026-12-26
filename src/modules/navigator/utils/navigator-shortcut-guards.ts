// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { useDismissalLayerStore } from '@/stores/runtime/dismissal-layer';
import type { ShortcutHandler } from '@/stores/runtime/shortcuts';

export function hasBlockingDismissalLayersForNavigatorShortcuts(): boolean {
  const dismissalLayerStore = useDismissalLayerStore();

  for (const layer of dismissalLayerStore.layers.values()) {
    if (layer.type !== 'filter') {
      return true;
    }
  }

  return false;
}

export function hasBlockingRekaDismissableLayersForNavigatorShortcuts(
  options: { allowFileSelectionMenus?: boolean } = {},
): boolean {
  const nodes = document.querySelectorAll('[data-dismissable-layer]');
  const areMenusAllowed = options.allowFileSelectionMenus === true
    && document.querySelector('[data-file-selection-menu]') !== null;

  for (const node of nodes) {
    const isNonBlockingLayer = node.matches('.sigma-ui-tooltip-content')
      || node.closest('[data-file-browser-toolbar-filter-popover]') !== null
      || (node.matches('.shelf-panel--pinned') && !node.contains(document.activeElement))
      || (areMenusAllowed && node.matches('[role="menu"]'));

    if (!isNonBlockingLayer) {
      return true;
    }
  }

  return false;
}

export function blockShortcutUnderOpenLayers(
  handler: ShortcutHandler,
  options?: { allowFileSelectionMenus?: boolean },
): ShortcutHandler {
  return event => hasBlockingRekaDismissableLayersForNavigatorShortcuts(options) ? false : handler(event);
}

export function isExtendSelectionShortcutEvent(
  event?: KeyboardEvent | MouseEvent,
): boolean {
  return event instanceof KeyboardEvent && event.shiftKey;
}
