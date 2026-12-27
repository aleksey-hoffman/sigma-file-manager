// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';
import { defineComponent, h } from 'vue';
import { TooltipProvider } from '@/components/ui/tooltip';
import { useBulkRenameStore } from '@/stores/runtime/bulk-rename';
import { createPathDirEntry } from '@/utils/create-path-dir-entry';
import BulkRenameDialog from '../bulk-rename-dialog.vue';

const mocks = vi.hoisted(() => ({
  folderNames: [] as string[],
  readTargets: vi.fn(),
  renameEntries: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.readTargets }));
vi.mock('@/composables/rename-entries', () => ({ renameEntries: mocks.renameEntries }));
vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({ userSettings: { preventDropdownCloseFocusReturn: false } }),
}));
vi.mock('vue-i18n', async importOriginal => ({
  ...await importOriginal<typeof import('vue-i18n')>(),
  useI18n: () => ({ t: (key: string, value?: unknown) => typeof value === 'number' ? `${key} ${value}` : key }),
}));

enableAutoUnmount(afterEach);

function submitButton() {
  return document.querySelector<HTMLButtonElement>('.bulk-rename-dialog__submit')!;
}

function status() {
  return document.querySelector('.bulk-rename-dialog__status')!.textContent;
}

async function type(label: string, value: string) {
  const input = document.querySelector<HTMLInputElement>(`[aria-label="${label}"]`)!;
  input.value = value;
  input.dispatchEvent(new Event('input'));
  await flushPromises();
  await new Promise(resolve => setTimeout(resolve, 5));
}

async function openDialog(names: string[]) {
  mocks.folderNames = [...names];
  mount(defineComponent({
    setup: () => () => h(TooltipProvider, () => h(BulkRenameDialog)),
  }), { attachTo: document.body });
  useBulkRenameStore().open(names.map(name => createPathDirEntry(`/docs/${name}`, false)));
  await flushPromises();
}

beforeEach(() => {
  vi.clearAllMocks();
  setActivePinia(createPinia());
  mocks.readTargets.mockImplementation(async (_command, { paths }: { paths: string[] }) => ({
    folders: [{
      path: '/docs',
      names: mocks.folderNames,
      ignoresCase: false,
      hasWindowsNames: false,
      maxNameBytes: 255,
    }],
    items: paths.map((path, index) => ({
      exists: true,
      version: `${path}#${mocks.readTargets.mock.calls.length}.${index}`,
    })),
  }));
});

describe('bulk rename dialog', () => {
  it('starts with nothing to rename and says so', async () => {
    await openDialog(['a.txt', 'b.txt']);
    expect(submitButton().disabled).toBe(true);
    expect(status()).toContain('bulkRename.nothingChanges');
  });

  it('renames the changed items as they were when the dialog was opened', async () => {
    await openDialog(['a.txt', 'b.txt']);
    await type('bulkRename.find', 'a');
    await type('bulkRename.replaceWith', 'c');
    expect(submitButton().textContent).toContain('bulkRename.renameNItems 1');

    submitButton().click();
    await flushPromises();
    expect(mocks.renameEntries).toHaveBeenCalledWith([{
      path: '/docs/a.txt',
      newName: 'c.txt',
      version: '/docs/a.txt#1.0',
    }]);
    expect(useBulkRenameStore().isOpen).toBe(false);
  });

  it('stays open when a name was taken in the meantime', async () => {
    await openDialog(['a.txt', 'b.txt']);
    await type('bulkRename.find', 'a');
    await type('bulkRename.replaceWith', 'c');
    mocks.folderNames.push('c.txt');

    submitButton().click();
    await flushPromises();
    expect(mocks.renameEntries).not.toHaveBeenCalled();
    expect(useBulkRenameStore().isOpen).toBe(true);
    expect(submitButton().disabled).toBe(true);
    expect(status()).toContain('bulkRename.problemCount 1');
  });

  it('explains an invalid expression next to it', async () => {
    await openDialog(['a.txt', 'b.txt']);
    document.querySelector<HTMLElement>('[aria-label="bulkRename.regex"]')!.click();
    await type('bulkRename.find', '(');

    expect(document.querySelector('[role="alert"]')!.textContent).toContain('bulkRename.invalidRegex');
    expect(status()).toContain('bulkRename.fixRule');
    expect(submitButton().disabled).toBe(true);
  });
});
