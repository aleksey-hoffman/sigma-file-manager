// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import type { SkippedShellExtension } from '@/types/user-settings';

/** An extension that got stuck only once is given another chance after the app restarts. */
const HANGS_BEFORE_ALWAYS_SKIPPED = 2;

const stuckInThisSession = new Set<string>();

export type ShellExtension = Pick<SkippedShellExtension, 'id' | 'name'>;

export async function applySkippedShellExtensions(): Promise<void> {
  const { skippedShellExtensions } = useUserSettingsStore().userSettings.navigator;
  const extensionIds = skippedShellExtensions
    .filter(extension => extension.hangCount >= HANGS_BEFORE_ALWAYS_SKIPPED || stuckInThisSession.has(extension.id))
    .map(extension => extension.id);

  try {
    await invoke('set_skipped_shell_extensions', { extensionIds });
  }
  catch (error) {
    console.error('Failed to apply skipped shell extensions:', error);
  }
}

async function saveSkippedShellExtensions(extensions: SkippedShellExtension[]): Promise<void> {
  await useUserSettingsStore().set('navigator.skippedShellExtensions', extensions);
  await applySkippedShellExtensions();
}

export async function rememberStuckShellExtensions(stuckExtensions: ShellExtension[]): Promise<void> {
  if (stuckExtensions.length === 0) {
    return;
  }

  const extensions = [...useUserSettingsStore().userSettings.navigator.skippedShellExtensions];

  for (const { id, name } of stuckExtensions) {
    stuckInThisSession.add(id);
    const knownIndex = extensions.findIndex(extension => extension.id === id);

    if (knownIndex >= 0) {
      extensions[knownIndex] = {
        ...extensions[knownIndex],
        hangCount: extensions[knownIndex].hangCount + 1,
      };
    }
    else {
      extensions.push({
        id,
        name,
        hangCount: 1,
      });
    }
  }

  await saveSkippedShellExtensions(extensions);
}

export async function allowShellExtension(extensionId: string): Promise<void> {
  stuckInThisSession.delete(extensionId);
  const extensions = useUserSettingsStore().userSettings.navigator.skippedShellExtensions;
  await saveSkippedShellExtensions(extensions.filter(extension => extension.id !== extensionId));
}
