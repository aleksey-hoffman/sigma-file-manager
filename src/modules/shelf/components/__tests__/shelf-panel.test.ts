// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';
import { defineComponent, h, ref } from 'vue';
import { Popover } from '@/components/ui/popover';
import { TooltipProvider } from '@/components/ui/tooltip';
import { useFileBrowserDragSession } from '@/modules/navigator/components/file-browser/composables/use-file-browser-drag-session';
import { createPathDirEntry } from '@/utils/create-path-dir-entry';
import ShelfPanel from '../shelf-panel.vue';

const { contextMenuActionMock, shelf } = vi.hoisted(() => ({
  contextMenuActionMock: vi.fn(),
  shelf: {
    items: [] as {
      path: string;
      isMissing: boolean;
    }[],
  },
}));

vi.mock('@crabnebula/tauri-plugin-drag', () => ({ startDrag: vi.fn() }));
vi.mock('@tauri-apps/api/path', () => ({ resolveResource: vi.fn() }));
vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({ onFocusChanged: async () => () => {} }),
}));
vi.mock('vue-i18n', () => ({ useI18n: () => ({ t: (key: string) => key }) }));
vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));
vi.mock('vue-router', () => ({ useRouter: () => ({}) }));
vi.mock('@/utils/open-navigator-directory', () => ({ openNavigatorContainingDirectory: vi.fn() }));
vi.mock('@/stores/storage/user-settings', () => ({ useUserSettingsStore: () => ({ userSettings: {} }) }));
vi.mock('@/stores/storage/user-stats', () => ({ useUserStatsStore: () => ({}) }));
vi.mock('@/stores/runtime/shelf', () => ({ useShelfStore: () => ({ isPanelOpen: true }) }));
vi.mock('@/composables/use-text-direction', () => ({ useTextDirection: () => ({ inlineEndSide: ref('right') }) }));
vi.mock('@/composables/use-dir-entry-actions', () => ({
  useDirEntryActions: () => ({
    handleContextMenuAction: contextMenuActionMock,
    deleteConfirm: {
      isOpen: ref(false),
      pendingPaths: ref([]),
      isProtected: ref(false),
      isTrashUnavailable: ref(false),
    },
  }),
}));
vi.mock('@/modules/navigator/composables/use-entry-image-preview', () => ({
  useEntryImagePreview: () => ({
    getImagePreviewSrc: () => undefined,
    shouldShowImageFallback: () => false,
    cancelImagePreviews: vi.fn(),
  }),
}));
vi.mock('@/modules/navigator/components/file-browser/delete-confirm-dialog.vue', () => ({ default: { render: () => null } }));
vi.mock('../shelf-action-bar.vue', () => ({ default: { render: () => null } }));
vi.mock('../shelf-item-actions.vue', () => ({ default: { render: () => null } }));
vi.mock('../shelf-item-card.vue', () => ({
  default: {
    props: ['isSelected'],
    emits: ['toggle'],
    template: '<button class="card" :data-selected="isSelected" @click="$emit(\'toggle\', false)" />',
  },
}));
vi.mock('../../composables/use-shelf-entries', () => ({
  useShelfEntries: () => ({
    shelfEntries: ref(shelf.items.map(item => ({
      ...item,
      entry: createPathDirEntry(item.path, true),
    }))),
  }),
}));

enableAutoUnmount(afterEach);

async function openPanel() {
  const isDragActive = ref(false);
  mount(defineComponent({
    setup: () => () => h(TooltipProvider, () => h(Popover, { open: true }, () => h(ShelfPanel, {
      transferEntries: vi.fn(),
      isDragActive: isDragActive.value,
      pinned: false,
    }))),
  }), { attachTo: document.body });
  await flushPromises();
  document.querySelector<HTMLElement>('.shelf-panel__body')!.focus();
  return { isDragActive };
}

function press(key: string, options: KeyboardEventInit = {}) {
  document.activeElement!.dispatchEvent(new KeyboardEvent('keydown', {
    key,
    bubbles: true,
    cancelable: true,
    ...options,
  }));
}

function pressCopy() {
  press('c', {
    code: 'KeyC',
    ctrlKey: true,
  });
}

describe('ShelfPanel shortcuts', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    contextMenuActionMock.mockClear();
    shelf.items = [];
  });

  it.each([
    ['the shelf is empty', []],
    ['every item is missing', [{
      path: 'C:/gone.txt',
      isMissing: true,
    }]],
  ])('leaves the clipboard alone when %s', async (_case, items) => {
    shelf.items = items;
    await openPanel();
    pressCopy();
    expect(contextMenuActionMock).not.toHaveBeenCalled();
  });

  it('copies the items that are available', async () => {
    shelf.items = [{
      path: 'C:/here.txt',
      isMissing: false,
    }];
    await openPanel();
    pressCopy();
    expect(contextMenuActionMock).toHaveBeenCalledWith('copy', [expect.objectContaining({ path: 'C:/here.txt' })]);
  });

  it('cancels the drag with Escape before it clears the selection', async () => {
    shelf.items = [{
      path: 'C:/here.txt',
      isMissing: false,
    }];
    const { isDragActive } = await openPanel();
    const card = document.querySelector<HTMLElement>('.card')!;
    card.click();
    await flushPromises();
    const { dragState, startDragSession } = useFileBrowserDragSession();
    startDragSession({
      sourcePaneId: -2,
      items: [createPathDirEntry('C:/here.txt', true)],
      operationType: 'move',
      cursorX: 0,
      cursorY: 0,
      dropHandler: vi.fn(),
    });
    isDragActive.value = true;
    await flushPromises();

    press('Escape');
    isDragActive.value = false;
    await flushPromises();
    expect(dragState.value.isActive).toBe(false);
    expect(card.dataset.selected).toBe('true');

    press('Escape');
    await flushPromises();
    expect(card.dataset.selected).toBe('false');
  });
});
