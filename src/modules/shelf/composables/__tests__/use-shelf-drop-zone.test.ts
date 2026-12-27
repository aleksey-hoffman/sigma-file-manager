// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';
import { defineComponent, h, ref } from 'vue';
import { useFileBrowserDragSession } from '@/modules/navigator/components/file-browser/composables/use-file-browser-drag-session';
import { createPathDirEntry } from '@/utils/create-path-dir-entry';
import { useShelfDropZone } from '../use-shelf-drop-zone';
import { useShelfItemDrag } from '../use-shelf-item-drag';

const { addEntriesMock, addPathsMock, dragDrop, virtualFiles } = vi.hoisted(() => ({
  addEntriesMock: vi.fn(),
  addPathsMock: vi.fn(),
  dragDrop: { emit: null as unknown as (payload: unknown) => void },
  virtualFiles: { count: 0 },
}));

vi.mock('@crabnebula/tauri-plugin-drag', () => ({ startDrag: vi.fn() }));
vi.mock('@tauri-apps/api/path', async importOriginal => ({
  ...await importOriginal<object>(),
  resolveResource: vi.fn(),
}));
vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({ onFocusChanged: async () => () => {} }),
}));
vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: () => ({
    onDragDropEvent: async (listener: (event: { payload: unknown }) => void) => {
      dragDrop.emit = payload => listener({ payload });

      return () => {};
    },
  }),
}));
vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: (key: string, count: number) => `${key}:${count}` }),
}));
vi.mock('@/composables/use-virtual-files-drag', () => ({
  useVirtualFilesDrag: () => ({ getVirtualFileCount: () => virtualFiles.count }),
}));
vi.mock('@/stores/runtime/drop-overlay', async () => {
  const { defineStore } = await import('pinia');
  return { useDropOverlayStore: defineStore('drop-overlay', () => ({ isBackgroundManagerOpen: ref(false) })) };
});
vi.mock('@/stores/runtime/shelf', () => ({
  useShelfStore: () => ({
    canAdd: () => true,
    addEntries: addEntriesMock,
    addPaths: addPathsMock,
  }),
}));

enableAutoUnmount(afterEach);

const zoneRect = new DOMRect(4, 100, 36, 200);
const insideZone = {
  x: 20,
  y: 150,
};
const outsideZone = {
  x: 400,
  y: 150,
};

async function mountZone() {
  let zone!: ReturnType<typeof useShelfDropZone>;
  const element = document.createElement('div');
  element.getBoundingClientRect = () => zoneRect;
  mount(defineComponent({
    setup() {
      zone = useShelfDropZone(ref(element));
      return () => h('div');
    },
  }));
  await flushPromises();
  return zone;
}

function moveTo({ x, y }: typeof insideZone, type = 'mousemove') {
  window.dispatchEvent(new MouseEvent(type, {
    clientX: x,
    clientY: y,
  }));
}

describe('useShelfDropZone', () => {
  const dropHandler = vi.fn();
  const { startDragSession, cancelDrag } = useFileBrowserDragSession();
  const items = [createPathDirEntry('C:/a.txt', true), createPathDirEntry('C:/b.txt', true)];

  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
    virtualFiles.count = 0;
    document.elementFromPoint = () => null;
  });

  afterEach(cancelDrag);

  function startDrag() {
    startDragSession({
      sourcePaneId: 0,
      items,
      operationType: 'move',
      cursorX: 0,
      cursorY: 0,
      dropHandler,
    });
  }

  it('takes files dragged inside the app without moving them', async () => {
    const zone = await mountZone();
    startDrag();
    moveTo(outsideZone);
    expect(zone.itemCount.value).toBe(2);
    expect(zone.isOver.value).toBe(false);

    moveTo(insideZone);
    expect(zone.isOver.value).toBe(true);
    moveTo(insideZone, 'mouseup');

    expect(addEntriesMock).toHaveBeenCalledWith(items);
    expect(dropHandler).not.toHaveBeenCalled();
    expect(zone.isReceiving.value).toBe(false);
  });

  it('does not offer the shelf to items dragged from the shelf', async () => {
    const zone = await mountZone();
    useShelfItemDrag(vi.fn()).handleItemMouseDown(new MouseEvent('mousedown', {
      clientX: 300,
      clientY: 300,
    }), () => items);
    moveTo(outsideZone);
    moveTo(insideZone);

    expect(useFileBrowserDragSession().dragState.value.isActive).toBe(true);
    expect(zone.isReceiving.value).toBe(false);
    moveTo(insideZone, 'mouseup');
    expect(addEntriesMock).not.toHaveBeenCalled();
  });

  it('takes files from another app only when they are dropped on the zone', async () => {
    const zone = await mountZone();
    const paths = ['C:/a.txt'];

    for (const position of [outsideZone, insideZone]) {
      dragDrop.emit({
        type: 'enter',
        paths,
        position: outsideZone,
      });
      expect(zone.isReceiving.value).toBe(true);
      dragDrop.emit({
        type: 'drop',
        paths,
        position,
      });
      expect(zone.isReceiving.value).toBe(false);
    }

    expect(addPathsMock).toHaveBeenCalledTimes(1);
    expect(addPathsMock).toHaveBeenCalledWith(paths);
  });

  it('does not take files that exist only inside another app', async () => {
    const zone = await mountZone();
    virtualFiles.count = 1;
    dragDrop.emit({
      type: 'enter',
      paths: ['C:/Temp/staged.eml'],
      position: insideZone,
    });
    expect(zone.isReceiving.value).toBe(false);
    expect(zone.isDragActive.value).toBe(true);
    dragDrop.emit({
      type: 'drop',
      paths: ['C:/Temp/staged.eml'],
      position: insideZone,
    });
    expect(addPathsMock).not.toHaveBeenCalled();
    expect(zone.isDragActive.value).toBe(false);
  });
});
