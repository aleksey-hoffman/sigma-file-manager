// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { shallowRef } from 'vue';
import type { AnimationMode } from '@/types/user-settings';

const timings = {
  none: {
    quick: 0,
    standard: 0,
    layout: 0,
    stagger: 0,
  },
  short: {
    quick: 80,
    standard: 120,
    layout: 160,
    stagger: 8,
  },
  long: {
    quick: 120,
    standard: 180,
    layout: 240,
    stagger: 12,
  },
};

// One set of timings per window for CSS, Web Animations and scripted layout changes.
export const motion = shallowRef(timings.none);
export const motionCurve = {
  x1: 0.16,
  y1: 1,
  x2: 0.3,
  y2: 1,
};
export const motionEase = `cubic-bezier(${motionCurve.x1}, ${motionCurve.y1}, ${motionCurve.x2}, ${motionCurve.y2})`;

export function normalizeAnimationMode(value: unknown): AnimationMode {
  return value === 'short' || value === 'long' ? value : 'none';
}

export function applyMotion(mode: AnimationMode) {
  motion.value = timings[mode];

  if (typeof document === 'undefined') {
    return;
  }

  const root = document.documentElement;
  root.dataset.animations = mode;
  root.style.setProperty('--motion-ease', motionEase);

  for (const [name, milliseconds] of Object.entries(motion.value)) {
    root.style.setProperty(`--motion-${name}`, `${milliseconds}ms`);
  }
}
