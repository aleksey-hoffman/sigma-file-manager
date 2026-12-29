// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { nextTick } from 'vue';
import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { createPinia, setActivePinia } from 'pinia';
import { USER_SETTINGS_SCHEMA_VERSION } from '@/stores/schemas/user-settings';
import { createDefaultTerminalSettings } from '@/utils/default-terminal';
import {
  USER_SETTINGS_INFO_PANEL_SHOW_CHANGED_EVENT,
  USER_SETTINGS_THEME_CHANGED_EVENT,
  useUserSettingsStore,
} from '@/stores/storage/user-settings';
import type { StartupStorageFileBootstrap } from '@/stores/storage/utils/startup-storage-bootstrap';
import type { NavigatorFolderSettingsMap, Theme } from '@/types/user-settings';
import { normalizePathForComparison } from '@/utils/file-operation-paths';
import { usePlatformStore } from '@/stores/runtime/platform';

type SettingsEventCallback = (event: {
  payload: {
    theme?: Theme;
    show?: boolean;
  };
}) => void;

const {
  emitMock,
  lazyStoreConstructorMock,
  lazyStoreSaveMock,
  lazyStoreSetMock,
  listenMock,
  themeEventCallbacks,
  webviewSetZoomMock,
} = vi.hoisted(() => ({
  emitMock: vi.fn(),
  lazyStoreConstructorMock: vi.fn(),
  lazyStoreSaveMock: vi.fn(),
  lazyStoreSetMock: vi.fn(),
  listenMock: vi.fn(),
  themeEventCallbacks: new Map<string, SettingsEventCallback>(),
  webviewSetZoomMock: vi.fn(),
}));

vi.mock('@tauri-apps/plugin-store', () => ({
  LazyStore: class {
    constructor(path: string, options?: unknown) {
      lazyStoreConstructorMock(path, options);
    }

    async onKeyChange() {
      return vi.fn();
    }

    async save(): Promise<void> {
      await lazyStoreSaveMock();
    }

    async set(key: string, value: unknown): Promise<void> {
      await lazyStoreSetMock(key, value);
    }

    async entries(): Promise<[string, unknown][]> {
      return [];
    }
  },
}));

vi.mock('@tauri-apps/api/event', () => ({
  emit: emitMock,
  listen: listenMock,
}));

vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: () => ({
    setZoom: webviewSetZoomMock,
  }),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/api/path', () => ({
  appDataDir: vi.fn(),
}));

vi.mock('@/stores/storage/user-paths', () => ({
  useUserPathsStore: () => ({
    customPaths: {
      appUserDataSettingsPath: '/tmp/user-data/user-settings.json',
    },
  }),
}));

function createUserSettingsBootstrap(theme: Theme): StartupStorageFileBootstrap {
  return {
    path: '/tmp/user-data/user-settings.json',
    status: 'ready',
    data: {
      __schemaVersion: USER_SETTINGS_SCHEMA_VERSION,
      theme,
    },
    schemaVersion: USER_SETTINGS_SCHEMA_VERSION,
    error: null,
    recovery: null,
  };
}

describe('user settings theme sync', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    document.documentElement.className = '';
    document.documentElement.style.cssText = '';
    emitMock.mockReset().mockResolvedValue(undefined);
    lazyStoreSaveMock.mockReset();
    lazyStoreSetMock.mockReset();
    webviewSetZoomMock.mockReset();
    themeEventCallbacks.clear();
    listenMock.mockReset().mockImplementation(async (
      eventName: string,
      callback: SettingsEventCallback,
    ) => {
      themeEventCallbacks.set(eventName, callback);

      return vi.fn();
    });

    Object.defineProperty(window, 'matchMedia', {
      configurable: true,
      writable: true,
      value: vi.fn(() => ({
        matches: false,
        addEventListener: vi.fn(),
      })),
    });
  });

  describe('theme transition', () => {
    const startViewTransitionMock = vi.fn((applyThemeChange: () => void) => {
      applyThemeChange();
      return {
        ready: Promise.resolve(),
        skipTransition: vi.fn(),
      };
    });

    beforeEach(() => {
      startViewTransitionMock.mockClear();
      Object.defineProperty(document, 'startViewTransition', {
        configurable: true,
        writable: true,
        value: startViewTransitionMock,
      });
      Object.defineProperty(document.documentElement, 'animate', {
        configurable: true,
        writable: true,
        value: vi.fn(() => ({
          finished: Promise.resolve(),
          cancel: vi.fn(),
        })),
      });
    });

    afterEach(() => {
      Reflect.deleteProperty(document, 'startViewTransition');
      Reflect.deleteProperty(document.documentElement, 'animate');
    });

    it('applies theme changes immediately for existing settings without a motion preference', async () => {
      const userSettingsStore = useUserSettingsStore();

      await userSettingsStore.init(createUserSettingsBootstrap('dark'));
      await userSettingsStore.set('theme', 'light');
      await nextTick();

      expect(startViewTransitionMock).not.toHaveBeenCalled();
      expect(document.documentElement.classList.contains('dark')).toBe(false);
    });

    it('animates theme changes after opting in', async () => {
      const userSettingsStore = useUserSettingsStore();

      await userSettingsStore.init(createUserSettingsBootstrap('dark'));
      await userSettingsStore.set('animations', 'short');
      await userSettingsStore.set('theme', 'light');
      await nextTick();

      expect(startViewTransitionMock).toHaveBeenCalledTimes(1);
    });

    it('changes the theme without a view transition when webview compositing is off', async () => {
      usePlatformStore().webviewCompositingDisabled = true;
      const userSettingsStore = useUserSettingsStore();

      await userSettingsStore.init(createUserSettingsBootstrap('dark'));
      await userSettingsStore.set('animations', 'short');
      await userSettingsStore.set('theme', 'light');
      await nextTick();

      expect(startViewTransitionMock).not.toHaveBeenCalled();
      expect(document.documentElement.classList.contains('dark')).toBe(false);
    });
  });

  it('saves the schema version on a new install so that later starts do not migrate it', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init({
      ...createUserSettingsBootstrap('dark'),
      status: 'missing',
      data: null,
      schemaVersion: null,
    });

    expect(lazyStoreSetMock).toHaveBeenCalledWith('__schemaVersion', USER_SETTINGS_SCHEMA_VERSION);
  });

  it('broadcasts theme changes to secondary windows', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createUserSettingsBootstrap('dark'));
    emitMock.mockClear();

    await userSettingsStore.set('theme', 'light');

    expect(emitMock).toHaveBeenCalledWith(USER_SETTINGS_THEME_CHANGED_EVENT, { theme: 'light' });
  });

  it('keeps the last page in the store and leaves the file write to auto-save', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createUserSettingsBootstrap('dark'));
    lazyStoreSaveMock.mockClear();
    lazyStoreSetMock.mockClear();

    await userSettingsStore.setWithDelayedSave('lastRoute', {
      name: 'settings',
      fullPageId: '',
    });

    expect(userSettingsStore.userSettings.lastRoute.name).toBe('settings');
    expect(lazyStoreSetMock).toHaveBeenCalledWith('lastRoute', {
      name: 'settings',
      fullPageId: '',
    });
    expect(lazyStoreSaveMock).not.toHaveBeenCalled();
    const storeOptions = lazyStoreConstructorMock.mock.lastCall?.[1] as { autoSave?: unknown } | undefined;
    expect(storeOptions?.autoSave).toBeGreaterThan(0);
  });

  it('saves the last page once when the window loses focus', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createUserSettingsBootstrap('dark'));
    window.dispatchEvent(new Event('blur'));
    await nextTick();
    lazyStoreSaveMock.mockClear();
    window.dispatchEvent(new Event('blur'));
    await nextTick();
    expect(lazyStoreSaveMock).not.toHaveBeenCalled();

    await userSettingsStore.setWithDelayedSave('lastRoute', {
      name: 'settings',
      fullPageId: '',
    });
    window.dispatchEvent(new Event('blur'));
    window.dispatchEvent(new Event('blur'));
    await nextTick();

    expect(lazyStoreSaveMock).toHaveBeenCalledTimes(1);
  });

  it('applies theme changes from other windows without writing them back', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createUserSettingsBootstrap('dark'));
    emitMock.mockClear();
    lazyStoreSaveMock.mockClear();
    lazyStoreSetMock.mockClear();

    themeEventCallbacks.get(USER_SETTINGS_THEME_CHANGED_EVENT)?.({
      payload: {
        theme: 'light',
      },
    });
    await nextTick();

    expect(userSettingsStore.userSettings.theme).toBe('light');
    expect(lazyStoreSetMock).not.toHaveBeenCalled();
    expect(lazyStoreSaveMock).not.toHaveBeenCalled();
    expect(emitMock).not.toHaveBeenCalled();
  });
});

describe('user settings folder settings path lifecycle', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    emitMock.mockReset().mockResolvedValue(undefined);
    lazyStoreSaveMock.mockReset();
    lazyStoreSetMock.mockReset();
    webviewSetZoomMock.mockReset();
    themeEventCallbacks.clear();
    listenMock.mockReset().mockImplementation(async (
      eventName: string,
      callback: SettingsEventCallback,
    ) => {
      themeEventCallbacks.set(eventName, callback);

      return vi.fn();
    });

    Object.defineProperty(window, 'matchMedia', {
      configurable: true,
      writable: true,
      value: vi.fn(() => ({
        matches: false,
        addEventListener: vi.fn(),
      })),
    });
  });

  it('remaps folder settings when a directory is renamed', async () => {
    const userSettingsStore = useUserSettingsStore();
    await userSettingsStore.init(createUserSettingsBootstrap('dark'));

    const folderSettings = {
      layout: 'grid' as const,
      listSortColumn: 'modified' as const,
      listSortDirection: 'desc' as const,
      gridSortColumn: 'name' as const,
      gridSortDirection: 'asc' as const,
      showHiddenFiles: true,
      grouping: 'kind' as const,
    };

    await userSettingsStore.set('navigator.folderSettings', {
      'C:/Users/aleks/Old': folderSettings,
      'C:/Users/aleks/Old/Nested': folderSettings,
    });

    await userSettingsStore.handlePathsMoved([{
      from: 'C:/Users/aleks/Old',
      to: 'C:/Users/aleks/New',
    }]);

    expect(userSettingsStore.userSettings.navigator.folderSettings).toEqual({
      'C:/Users/aleks/New': folderSettings,
      'C:/Users/aleks/New/Nested': folderSettings,
    });
  });

  it('removes folder settings when a directory is deleted', async () => {
    const userSettingsStore = useUserSettingsStore();
    await userSettingsStore.init(createUserSettingsBootstrap('dark'));

    const folderSettings = {
      layout: 'list' as const,
      listSortColumn: null,
      listSortDirection: 'asc' as const,
      gridSortColumn: 'name' as const,
      gridSortDirection: 'asc' as const,
      showHiddenFiles: false,
      grouping: 'none' as const,
    };

    await userSettingsStore.set('navigator.folderSettings', {
      'C:/Users/aleks/Deleted': folderSettings,
      'C:/Users/aleks/Keep': folderSettings,
    });

    await userSettingsStore.handlePathsDeleted(['C:/Users/aleks/Deleted']);

    expect(userSettingsStore.userSettings.navigator.folderSettings).toEqual({
      [normalizePathForComparison('C:/Users/aleks/Keep')]: folderSettings,
    });
  });

  it('does not fill other folder snapshots from current global values when remapping', async () => {
    const userSettingsStore = useUserSettingsStore();
    await userSettingsStore.init(createUserSettingsBootstrap('dark'));

    const partialSettings = {
      layout: 'list',
    };
    const fullSettings = {
      layout: 'grid' as const,
      listSortColumn: 'modified' as const,
      listSortDirection: 'desc' as const,
      gridSortColumn: 'name' as const,
      gridSortDirection: 'asc' as const,
      showHiddenFiles: true,
      grouping: 'modified' as const,
    };

    await userSettingsStore.set('navigator.folderSettings', {
      'C:/Users/aleks/Old': fullSettings,
      'C:/Users/aleks/Keep': partialSettings,
    } as unknown as NavigatorFolderSettingsMap);

    await userSettingsStore.handlePathsMoved([{
      from: 'C:/Users/aleks/Old',
      to: 'C:/Users/aleks/New',
    }]);

    expect(userSettingsStore.userSettings.navigator.folderSettings).toEqual({
      'C:/Users/aleks/New': fullSettings,
      'C:/Users/aleks/Keep': partialSettings,
    });
  });
});

describe('user settings infusion blend settings', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    emitMock.mockReset().mockResolvedValue(undefined);
    listenMock.mockReset().mockResolvedValue(vi.fn());
    Object.defineProperty(window, 'matchMedia', {
      configurable: true,
      writable: true,
      value: vi.fn(() => ({
        matches: false,
        addEventListener: vi.fn(),
      })),
    });
  });

  function createBootstrap(data: Record<string, unknown>): StartupStorageFileBootstrap {
    return {
      path: '/tmp/user-data/user-settings.json',
      status: 'ready',
      data: {
        __schemaVersion: USER_SETTINGS_SCHEMA_VERSION,
        ...data,
      },
      schemaVersion: USER_SETTINGS_SCHEMA_VERSION,
      error: null,
      recovery: null,
    };
  }

  it('loads old settings without blend target and fill color unchanged', async () => {
    const userSettingsStore = useUserSettingsStore();
    await userSettingsStore.init(createBootstrap({
      'infusion.pages.global.mixBlendMode': 'overlay',
      'infusion.pages.global.opacity': 25,
      'infusion.pages.global.blur': 12,
    }));

    const globalPage = userSettingsStore.userSettings.infusion.pages[''];

    expect(globalPage.mixBlendMode).toBe('overlay');
    expect(globalPage.opacity).toBe(25);
    expect(globalPage.blur).toBe(12);
    expect(globalPage.blendTarget).toBe('ui');
    expect(globalPage.blendTint).toBe('#3b82f6');
    expect(userSettingsStore.userSettings.infusion.pages.home.mixBlendMode).toBe('normal');
  });

  it('loads saved blend target and fill color', async () => {
    const userSettingsStore = useUserSettingsStore();
    await userSettingsStore.init(createBootstrap({
      'infusion.pages.home.mixBlendMode': 'plus-lighter',
      'infusion.pages.home.blendTarget': 'fill',
      'infusion.pages.home.blendTint': '#EC4899',
    }));

    expect(userSettingsStore.userSettings.infusion.pages.home).toMatchObject({
      mixBlendMode: 'plus-lighter',
      blendTarget: 'fill',
      blendTint: '#ec4899',
    });
  });

  it('replaces invalid blend values with safe ones', async () => {
    const userSettingsStore = useUserSettingsStore();
    await userSettingsStore.init(createBootstrap({
      'infusion.pages.global.mixBlendMode': 'hue',
      'infusion.pages.global.blendTarget': 'everything',
      'infusion.pages.global.blendTint': 'url(javascript:alert(1))',
      'infusion.pages.navigator.mixBlendMode': 'pigment',
      'infusion.pages.navigator.blendTint': '#fff',
    }));

    expect(userSettingsStore.userSettings.infusion.pages['']).toMatchObject({
      mixBlendMode: 'color',
      blendTarget: 'ui',
      blendTint: '#3b82f6',
    });
    expect(userSettingsStore.userSettings.infusion.pages.navigator).toMatchObject({
      mixBlendMode: 'normal',
      blendTarget: 'ui',
      blendTint: '#3b82f6',
    });
  });
});

describe('user settings info panel visibility', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    emitMock.mockReset().mockResolvedValue(undefined);
    lazyStoreSaveMock.mockReset();
    lazyStoreSetMock.mockReset();
    webviewSetZoomMock.mockReset();
    themeEventCallbacks.clear();
    listenMock.mockReset().mockImplementation(async (
      eventName: string,
      callback: SettingsEventCallback,
    ) => {
      themeEventCallbacks.set(eventName, callback);

      return vi.fn();
    });

    Object.defineProperty(window, 'matchMedia', {
      configurable: true,
      writable: true,
      value: vi.fn(() => ({
        matches: false,
        addEventListener: vi.fn(),
      })),
    });
  });

  it('shows the info panel when saved settings never stored a choice', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createUserSettingsBootstrap('dark'));

    expect(userSettingsStore.userSettings.navigator.infoPanel.show).toBe(true);
    expect(lazyStoreSetMock).not.toHaveBeenCalledWith('navigator.infoPanel.show', false);
    expect(lazyStoreSetMock).not.toHaveBeenCalledWith('navigator.infoPanel.show', true);
  });

  it('keeps a saved hidden info panel', async () => {
    const userSettingsStore = useUserSettingsStore();
    const bootstrap = createUserSettingsBootstrap('dark');

    if (bootstrap.data) {
      bootstrap.data['navigator.infoPanel.show'] = false;
    }

    await userSettingsStore.init(bootstrap);

    expect(userSettingsStore.userSettings.navigator.infoPanel.show).toBe(false);
    expect(lazyStoreSetMock).not.toHaveBeenCalledWith('navigator.infoPanel.show', true);
  });

  it('broadcasts info panel visibility to other windows', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createUserSettingsBootstrap('dark'));
    emitMock.mockClear();

    await userSettingsStore.set('navigator.infoPanel.show', false);

    expect(userSettingsStore.userSettings.navigator.infoPanel.show).toBe(false);
    expect(lazyStoreSetMock).toHaveBeenCalledWith('navigator.infoPanel.show', false);
    expect(emitMock).toHaveBeenCalledWith(USER_SETTINGS_INFO_PANEL_SHOW_CHANGED_EVENT, { show: false });
  });

  it('applies info panel visibility from other windows without writing it back', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init(createUserSettingsBootstrap('dark'));
    emitMock.mockClear();
    lazyStoreSaveMock.mockClear();
    lazyStoreSetMock.mockClear();

    themeEventCallbacks.get(USER_SETTINGS_INFO_PANEL_SHOW_CHANGED_EVENT)?.({
      payload: {
        show: false,
      },
    });
    await nextTick();

    expect(userSettingsStore.userSettings.navigator.infoPanel.show).toBe(false);
    expect(lazyStoreSetMock).not.toHaveBeenCalled();
    expect(lazyStoreSaveMock).not.toHaveBeenCalled();
    expect(emitMock).not.toHaveBeenCalled();
  });
});

describe('default terminal setting', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    emitMock.mockReset().mockResolvedValue(undefined);
    lazyStoreSaveMock.mockReset();
    lazyStoreSetMock.mockReset();
    webviewSetZoomMock.mockReset();
    themeEventCallbacks.clear();
    listenMock.mockReset().mockImplementation(async (
      eventName: string,
      callback: SettingsEventCallback,
    ) => {
      themeEventCallbacks.set(eventName, callback);
      return vi.fn();
    });
    Object.defineProperty(window, 'matchMedia', {
      configurable: true,
      writable: true,
      value: vi.fn(() => ({
        matches: false,
        addEventListener: vi.fn(),
      })),
    });
  });

  it('keeps the system terminal when stored settings do not mention one', async () => {
    const userSettingsStore = useUserSettingsStore();

    expect(userSettingsStore.userSettings.terminal).toEqual(createDefaultTerminalSettings());

    await userSettingsStore.init(createUserSettingsBootstrap('dark'));

    expect(userSettingsStore.userSettings.terminal).toEqual({
      mode: 'system',
      terminalId: '',
      customCommand: '',
      customArgs: '',
    });
    expect(lazyStoreSetMock).not.toHaveBeenCalledWith('terminal.mode', 'system');
  });

  it('keeps a saved custom terminal instead of resetting it', async () => {
    const userSettingsStore = useUserSettingsStore();

    await userSettingsStore.init({
      path: '/tmp/user-data/user-settings.json',
      status: 'ready',
      data: {
        '__schemaVersion': USER_SETTINGS_SCHEMA_VERSION,
        'terminal.mode': 'custom',
        'terminal.customCommand': 'kitty',
        'terminal.customArgs': '--directory {directory}',
      },
      schemaVersion: USER_SETTINGS_SCHEMA_VERSION,
      error: null,
      recovery: null,
    });

    expect(userSettingsStore.userSettings.terminal).toEqual({
      mode: 'custom',
      terminalId: '',
      customCommand: 'kitty',
      customArgs: '--directory {directory}',
    });
  });
});
