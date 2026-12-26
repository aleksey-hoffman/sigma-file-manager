// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { onBeforeUnmount } from 'vue';
import { UI_CONSTANTS } from '@/constants';

export function useDragActivation() {
  let mouseDownX = 0;
  let mouseDownY = 0;
  let activate: ((event: MouseEvent) => boolean) | null = null;

  /** The callback returns false when the drag can't start yet, to be called again on the next move. */
  function trackDragActivation(mouseDownEvent: MouseEvent, onActivate: (event: MouseEvent) => boolean) {
    mouseDownX = mouseDownEvent.clientX;
    mouseDownY = mouseDownEvent.clientY;
    activate = onActivate;
    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', stopTracking);
  }

  function handleMouseMove(event: MouseEvent) {
    const deltaX = Math.abs(event.clientX - mouseDownX);
    const deltaY = Math.abs(event.clientY - mouseDownY);

    if (deltaX <= UI_CONSTANTS.DRAG_ACTIVATION_THRESHOLD && deltaY <= UI_CONSTANTS.DRAG_ACTIVATION_THRESHOLD) {
      return;
    }

    if (activate?.(event)) {
      stopTracking();
    }
  }

  function stopTracking() {
    activate = null;
    window.removeEventListener('mousemove', handleMouseMove);
    window.removeEventListener('mouseup', stopTracking);
  }

  onBeforeUnmount(stopTracking);

  return { trackDragActivation };
}
