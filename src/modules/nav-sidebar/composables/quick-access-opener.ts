// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { InjectionKey } from 'vue';

export interface QuickAccessOpener {
  openPath: (path: string, isFile: boolean) => void;
  currentPath: () => string;
  opensTags: boolean;
}

/** Lets a window that is not the navigator (the file dialog picker) open Quick Access items itself. */
export const quickAccessOpenerKey: InjectionKey<QuickAccessOpener> = Symbol('quickAccessOpener');
