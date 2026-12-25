// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { createEventHook } from '@vueuse/core';
import { normalizePathForComparison } from '@/utils/file-operation-paths';
import type { MovedPathPair } from '@/stores/runtime/clipboard';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useWorkspacesStore } from '@/stores/storage/workspaces';

const pathsMoved = createEventHook<Set<string>>();
export const onPathsMoved = pathsMoved.on;

export async function notifyPathsMoved(paths: string[]): Promise<void> {
  await pathsMoved.trigger(new Set(paths.map(normalizePathForComparison)));
}

export async function recordMovedPaths(movedPaths: MovedPathPair[]): Promise<void> {
  await notifyPathsMoved(movedPaths.map(pair => pair.from));
  useWorkspacesStore().handlePathsMoved(movedPaths);
  await useUserStatsStore().handlePathsMoved(movedPaths);
  await useUserSettingsStore().handlePathsMoved(movedPaths);
}
