// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import type { SkippedShellExtension } from '@/types/user-settings';

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  navigator: { skippedShellExtensions: [] as SkippedShellExtension[] },
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));
vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({
    userSettings: { navigator: mocks.navigator },
    set: async (_path: string, extensions: SkippedShellExtension[]) => {
      mocks.navigator.skippedShellExtensions = extensions;
    },
  }),
}));

const archiver = {
  id: '{23170F69-40C1-278A-1000-000100020000}',
  name: 'Archiver',
};

async function startApp() {
  vi.resetModules();
  const app = await import('../skipped-shell-extensions');
  await app.applySkippedShellExtensions();
  return app;
}

function getSkippedIds(): string[] {
  return mocks.invoke.mock.lastCall?.[1].extensionIds;
}

beforeEach(() => {
  mocks.invoke.mockReset();
  mocks.navigator.skippedShellExtensions = [];
});

describe('skipped shell extensions', () => {
  it('gives an extension one more chance after a restart, then skips it for good', async () => {
    let app = await startApp();
    await app.rememberStuckShellExtensions([archiver]);
    expect(getSkippedIds()).toEqual([archiver.id]);

    app = await startApp();
    expect(getSkippedIds()).toEqual([]);
    await app.rememberStuckShellExtensions([archiver]);

    await startApp();
    expect(getSkippedIds()).toEqual([archiver.id]);
  });

  it('uses an extension again right after the user allows it', async () => {
    const app = await startApp();
    await app.rememberStuckShellExtensions([archiver]);
    await app.allowShellExtension(archiver.id);

    expect(getSkippedIds()).toEqual([]);
    expect(mocks.navigator.skippedShellExtensions).toEqual([]);
  });
});
