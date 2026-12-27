// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { flushPromises, mount } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  hide: vi.fn(),
  listen: vi.fn(),
  quitAfterFileOperations: vi.fn(),
  saveWorkspaces: vi.fn(),
}));

vi.mock('vue-i18n', async importOriginal => ({
  ...await importOriginal<object>(),
  useI18n: () => ({ t: (key: string) => key }),
}));
vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));
vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({
    listen: mocks.listen,
    hide: mocks.hide,
  }),
}));
vi.mock('@/composables/use-main-window-close', () => ({
  quitAfterFileOperations: mocks.quitAfterFileOperations,
}));
vi.mock('@/stores/storage/workspaces', () => ({
  useWorkspacesStore: () => ({ saveWorkspaces: mocks.saveWorkspaces }),
}));

import QuitDialog from '@/modules/status-center/quit-dialog.vue';

async function askToQuit() {
  const wrapper = mount(QuitDialog, { attachTo: document.body });
  await flushPromises();
  mocks.listen.mock.calls[0]![1]();
  await flushPromises();
  return wrapper;
}

async function press(label: string) {
  const button = [...document.querySelectorAll('button')].find(element => element.textContent?.trim() === label);
  button!.click();
  await flushPromises();
}

describe('quit dialog', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    document.body.innerHTML = '';

    for (const mock of Object.values(mocks)) {
      mock.mockReset().mockResolvedValue(undefined);
    }
  });

  it('hides the window and quits when everything is finished', async () => {
    const wrapper = await askToQuit();
    await press('interruptedTransfers.quit.whenFinished');
    expect(mocks.hide).toHaveBeenCalledOnce();
    expect(mocks.quitAfterFileOperations).toHaveBeenCalledOnce();
    expect(mocks.invoke).not.toHaveBeenCalledWith('quit_now');
    wrapper.unmount();
  });

  it('saves the tabs and quits at once', async () => {
    mocks.saveWorkspaces.mockRejectedValue(new Error('disk full'));
    const wrapper = await askToQuit();
    await press('interruptedTransfers.quit.now');
    expect(mocks.invoke).toHaveBeenCalledWith('quit_now');
    wrapper.unmount();
  });

  it('tells the app when nothing should happen', async () => {
    const wrapper = await askToQuit();
    await press('common.cancel');
    expect(mocks.invoke).toHaveBeenCalledWith('keep_running');
    expect(mocks.invoke).not.toHaveBeenCalledWith('quit_now');
    expect(mocks.hide).not.toHaveBeenCalled();
    wrapper.unmount();
  });
});
