// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export function toLogicalPosition(physicalX: number, physicalY: number): {
  x: number;
  y: number;
} {
  const scaleFactor = window.devicePixelRatio || 1;

  return {
    x: physicalX / scaleFactor,
    y: physicalY / scaleFactor,
  };
}
