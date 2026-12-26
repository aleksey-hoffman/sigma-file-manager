// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { mount, type VueWrapper } from '@vue/test-utils';
import {
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import { defineComponent, nextTick } from 'vue';
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import { blockShortcutUnderOpenLayers } from '../navigator-shortcut-guards';

vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({ userSettings: {} }),
}));

const LAYERS = {
  popover: '<Popover open><PopoverTrigger /><PopoverContent><button>Reset</button></PopoverContent></Popover>',
  filterPopover: '<Popover open><PopoverTrigger /><PopoverContent data-file-browser-toolbar-filter-popover /></Popover>',
  pinnedShelf: '<Popover open><PopoverTrigger /><PopoverContent class="shelf-panel--pinned"><button>Clear</button></PopoverContent></Popover>',
  menu: '<DropdownMenu open><DropdownMenuContent><DropdownMenuItem>New file</DropdownMenuItem></DropdownMenuContent></DropdownMenu>',
  fileSelectionMenu: '<DropdownMenu open><DropdownMenuContent data-file-selection-menu><DropdownMenuItem>Copy</DropdownMenuItem></DropdownMenuContent></DropdownMenu>',
  tooltip: '<TooltipProvider><Tooltip open><TooltipTrigger /><TooltipContent>Hint</TooltipContent></Tooltip></TooltipProvider>',
};

let mountedWrappers: VueWrapper[] = [];

async function openLayers(...layerNames: (keyof typeof LAYERS)[]) {
  for (const layerName of layerNames) {
    mountedWrappers.push(mount(defineComponent({
      components: {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuItem,
        Popover,
        PopoverContent,
        PopoverTrigger,
        Tooltip,
        TooltipContent,
        TooltipProvider,
        TooltipTrigger,
      },
      template: LAYERS[layerName],
    }), { attachTo: document.body }));
  }

  await nextTick();
  await nextTick();
  expect(document.querySelectorAll('[data-dismissable-layer]')).toHaveLength(layerNames.length);
}

function runShortcut(options?: { allowFileSelectionMenus?: boolean }) {
  const handler = vi.fn(() => true);
  const result = blockShortcutUnderOpenLayers(handler, options)();
  expect(handler).toHaveBeenCalledTimes(result === false ? 0 : 1);
  return result;
}

describe('blockShortcutUnderOpenLayers', () => {
  beforeEach(() => {
    vi.stubGlobal('ResizeObserver', class {
      observe() {}
      unobserve() {}
      disconnect() {}
    });
  });

  afterEach(() => {
    mountedWrappers.forEach(wrapper => wrapper.unmount());
    mountedWrappers = [];
    document.body.replaceChildren();
    vi.unstubAllGlobals();
  });

  it('passes the event to the handler and returns its result', () => {
    const event = new KeyboardEvent('keydown', { key: 'Delete' });
    const handler = vi.fn(() => true);

    expect(blockShortcutUnderOpenLayers(handler)(event)).toBe(true);
    expect(handler).toHaveBeenCalledWith(event);
  });

  it.each(['popover', 'menu'] as const)('blocks the shortcut under an open %s', async (layerName) => {
    await openLayers(layerName);

    expect(runShortcut()).toBe(false);
    expect(runShortcut({ allowFileSelectionMenus: true })).toBe(false);
  });

  it.each(['filterPopover', 'tooltip'] as const)('keeps the shortcut working under an open %s', async (layerName) => {
    await openLayers(layerName);

    expect(runShortcut()).toBe(true);
  });

  it('blocks the shortcut under a pinned shelf only while the focus is in it', async () => {
    await openLayers('pinnedShelf');
    const clearButton = document.querySelector<HTMLElement>('.shelf-panel--pinned button')!;

    clearButton.focus();
    expect(runShortcut()).toBe(false);
    clearButton.blur();
    expect(runShortcut()).toBe(true);
  });

  it('runs only the shortcuts allowed in a file selection menu', async () => {
    await openLayers('fileSelectionMenu');

    expect(runShortcut()).toBe(false);
    expect(runShortcut({ allowFileSelectionMenus: true })).toBe(true);
  });

  it('treats a submenu of a file selection menu as part of it', async () => {
    await openLayers('fileSelectionMenu', 'menu');

    expect(runShortcut({ allowFileSelectionMenus: true })).toBe(true);
  });

  it('blocks the shortcut under a popover opened from a file selection menu', async () => {
    await openLayers('fileSelectionMenu', 'popover');

    expect(runShortcut({ allowFileSelectionMenus: true })).toBe(false);
  });
});
