// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export const DIR_CHANGE_EVENT = 'dir-change';
export const DIR_WATCHER_DEBOUNCE_MS = 500;
export const DIR_WATCHER_MAX_WAIT_MS = 2000;

export type DirChangePayload = {
  watchedPath: string;
  changedPath: string;
  kind: string;
};
