// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// Bound the whole entrance, including long lists and items loaded in batches.
const maxStaggerIndex = 6;

export function getStaggerSlideUpBinding(index: number) {
  return {
    class: 'animate-stagger-slide-up',
    style: { '--stagger-index': Math.min(Math.max(0, index), maxStaggerIndex) },
  };
}
