// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { createPinia, setActivePinia } from 'pinia';
import type { DirContents, DirEntry } from '@/types/dir-entry';
import type { SplitViewMode } from '@/types/user-settings';
import type { Tab, TabGroup, Workspace } from '@/types/workspaces';
import * as pathComparisonCache from '@/utils/path-comparison-volume-cache';

const {
  closeWindowMock,
  currentWindowMock,
  invokeMock,
  lazyStoreGetMock,
  lazyStoreSaveMock,
  routerPushMock,
  toastCustomMock,
  userSettingsMock,
} = vi.hoisted(() => ({
  closeWindowMock: vi.fn(),
  currentWindowMock: { label: 'main' },
  invokeMock: vi.fn(),
  lazyStoreGetMock: vi.fn(),
  lazyStoreSaveMock: vi.fn(),
  routerPushMock: vi.fn(),
  toastCustomMock: vi.fn(),
  userSettingsMock: {
    navigator: {
      splitViewMode: 'split' as SplitViewMode,
      lastTabCloseBehavior: 'createDefaultTab' as 'createDefaultTab' | 'closeWindow' | 'navigateToHomePage',
      defaultDirectory: {
        kind: 'userHome' as 'userHome' | 'locations' | 'custom',
        customPath: '',
      },
    },
  },
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));

vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({
    label: currentWindowMock.label,
    close: closeWindowMock,
  }),
}));

vi.mock('@tauri-apps/plugin-store', () => ({
  LazyStore: class {
    async save(): Promise<void> {
      await lazyStoreSaveMock();
    }

    async get<T>(key: string): Promise<T | undefined> {
      return lazyStoreGetMock(key);
    }

    async set(): Promise<void> {}
  },
}));

vi.mock('vue-i18n', () => ({
  useI18n: () => ({
    t: (key: string) => key,
  }),
}));

vi.mock('@/router', () => ({
  default: {
    push: routerPushMock,
  },
}));

vi.mock('@/components/ui/toaster', () => ({
  toast: {
    custom: toastCustomMock,
  },
  ToastStatic: {},
}));

vi.mock('@/stores/storage/user-paths', () => ({
  useUserPathsStore: () => ({
    userPaths: {
      homeDir: 'C:/Users/aleks',
    },
    customPaths: {
      appUserDataWorkspacesPath: 'mock/user-workspaces.json',
    },
  }),
}));

vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({
    userSettings: userSettingsMock,
    set: async (key: string, value: SplitViewMode) => {
      if (key === 'navigator.splitViewMode') {
        userSettingsMock.navigator.splitViewMode = value;
      }
    },
  }),
}));

import { useWorkspacesStore } from '@/stores/storage/workspaces';

describe('workspaces storage duplicate tabs', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    closeWindowMock.mockReset();
    invokeMock.mockReset();
    lazyStoreGetMock.mockReset();
    lazyStoreSaveMock.mockReset();
    routerPushMock.mockReset();
    toastCustomMock.mockReset();
    userSettingsMock.navigator.lastTabCloseBehavior = 'createDefaultTab';
    userSettingsMock.navigator.defaultDirectory = {
      kind: 'userHome',
      customPath: '',
    };
  });

  it('closes duplicate single-tab groups for matching Windows paths and keeps the leftmost tab', async () => {
    const keepTab = createTab('keep-tab', 'C:\\Users\\aleks\\Projects\\');
    const duplicateTab = createTab('duplicate-tab', 'c:/users/aleks/projects');
    const thirdDuplicateTab = createTab('third-duplicate-tab', 'C:/USERS/ALEKS/PROJECTS///');
    const splitLeftTab = createTab('split-left-tab', 'C:/Users/aleks/Projects');
    const splitRightTab = createTab('split-right-tab', 'D:/Archive');
    const uniqueTab = createTab('unique-tab', 'D:/Docs');

    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [keepTab],
        [duplicateTab],
        [splitLeftTab, splitRightTab],
        [thirdDuplicateTab],
        [uniqueTab],
      ]),
    ];

    await workspacesStore.closeAllDuplicatePathTabs();

    expect(workspacesStore.currentWorkspace?.tabGroups).toEqual([
      [keepTab],
      [splitLeftTab, splitRightTab],
      [uniqueTab],
    ]);
  });

  it('closes duplicate paths across the workspace and keeps the leftmost tab for each path', async () => {
    const firstFooTab = createTab('first-foo-tab', 'C:/Projects/Foo');
    const secondFooTab = createTab('second-foo-tab', 'c:/projects/foo');
    const firstBarTab = createTab('first-bar-tab', 'D:/Archive/Bar');
    const secondBarTab = createTab('second-bar-tab', 'd:/archive/bar');
    const uniqueTab = createTab('unique-tab', 'E:/Docs');

    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [firstFooTab],
        [uniqueTab],
        [secondFooTab],
        [firstBarTab],
        [secondBarTab],
      ]),
    ];

    await workspacesStore.closeAllDuplicatePathTabs();

    expect(workspacesStore.currentWorkspace?.tabGroups).toEqual([
      [firstFooTab],
      [uniqueTab],
      [firstBarTab],
    ]);
  });

  it('does not close tabs that only differ by case on case-sensitive paths', async () => {
    const lowerCaseTab = createTab('lower-case-tab', '/projects/docs');
    const upperCaseTab = createTab('upper-case-tab', '/Projects/docs');
    const workspacesStore = useWorkspacesStore();

    workspacesStore.workspaces = [
      createWorkspace([
        [lowerCaseTab],
        [upperCaseTab],
      ]),
    ];

    await workspacesStore.closeAllDuplicatePathTabs();

    expect(workspacesStore.currentWorkspace?.tabGroups).toEqual([
      [lowerCaseTab],
      [upperCaseTab],
    ]);
  });

  it('opens a path in the current tab without creating a new tab group', async () => {
    mockDirectoryReadResponses();

    const currentTab = createTab('current-tab', 'C:/Users/aleks/Projects');
    const otherTab = createTab('other-tab', 'C:/Users/aleks/Documents');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [currentTab],
        [otherTab],
      ]),
    ];
    currentTab.filterQuery = 'notes';

    await workspacesStore.openPathInCurrentTab('D:/');

    expect(workspacesStore.currentWorkspace?.tabGroups).toHaveLength(2);
    expect(workspacesStore.currentTab?.id).toBe('current-tab');
    expect(workspacesStore.currentTab?.path).toBe('D:/');
    expect(workspacesStore.currentTab?.filterQuery).toBe('');
    expect(workspacesStore.consumeCurrentTabPathNavigationRequest('current-tab', 'D:/')).toBe(true);
    expect(workspacesStore.consumeCurrentTabPathNavigationRequest('current-tab', 'D:/')).toBe(false);
    expect(invokeMock).toHaveBeenCalledWith('read_dir_with_timeout', {
      path: 'D:/',
      timeoutMs: expect.any(Number),
      options: {
        includeShortcutTargets: false,
        includeHardLinkCounts: false,
        includeItemCounts: false,
      },
    });
  });

  it('does not overwrite a changed tab path with stale preloaded entries', async () => {
    const projectsRead = createDeferred<DirContents>();
    const documentsRead = createDeferred<DirContents>();

    invokeMock.mockImplementation((command: string, payload?: { path?: string }) => {
      if (command === 'read_dir_with_timeout') {
        return payload?.path === 'C:/Users/aleks/Projects'
          ? projectsRead.promise
          : documentsRead.promise;
      }

      if (command === 'get_dir_entry_with_timeout') {
        return Promise.resolve({ path: payload?.path ?? '' });
      }

      return Promise.resolve(null);
    });

    const currentTab = createTab('current-tab', 'C:/Users/aleks/Projects');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [currentTab],
      ]),
    ];

    const projectsOpen = workspacesStore.openTabGroup([currentTab]);
    const documentsOpen = workspacesStore.openPathInCurrentTab('D:/Documents');

    documentsRead.resolve(createDirContents('D:/Documents', 'D:/Documents/current.txt'));
    await documentsOpen;

    projectsRead.resolve(createDirContents('C:/Users/aleks/Projects', 'C:/Users/aleks/Projects/stale.txt'));
    await projectsOpen;

    expect(currentTab.path).toBe('D:/Documents');
    expect(currentTab.dirEntries.map(entry => entry.path)).toEqual(['D:/Documents/current.txt']);
  });

  it('keeps a current tab when a split tab is left while its right pane is active', async () => {
    mockDirectoryReadResponses();

    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [createTab('left', 'D:/Left'), createTab('right', 'D:/Right')],
        [createTab('single', 'D:/Single')],
      ]),
    ];
    workspacesStore.setCurrentTabIndex(1);

    await workspacesStore.openTabGroup(workspacesStore.currentWorkspace!.tabGroups[1]);

    expect(workspacesStore.currentTab?.id).toBe('single');
  });

  it('does not request history when reopening the current tab path', async () => {
    mockDirectoryReadResponses();

    const currentTab = createTab('current-tab', 'D:/');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [currentTab],
      ]),
    ];

    await workspacesStore.openPathInCurrentTab('D:/');

    expect(workspacesStore.consumeCurrentTabPathNavigationRequest('current-tab', 'D:/')).toBe(false);
  });

  it('opens a path in the focused split pane tab', async () => {
    mockDirectoryReadResponses();

    const leftTab = createTab('left-tab', 'C:/Users/aleks/Projects');
    const rightTab = createTab('right-tab', 'C:/Users/aleks/Documents');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [leftTab, rightTab],
      ]),
    ];
    workspacesStore.setCurrentTabIndex(1);

    await workspacesStore.openPathInCurrentTab('D:/');

    expect(leftTab.path).toBe('C:/Users/aleks/Projects');
    expect(rightTab.path).toBe('D:/');
    expect(workspacesStore.currentTab?.id).toBe('right-tab');
  });

  it.each([
    {
      name: 'keeps the left pane open when it was active',
      currentTabGroupIndex: 1,
      currentTabIndex: 0,
      expectedTabId: 'left-tab',
    },
    {
      name: 'keeps the right pane open when it was active',
      currentTabGroupIndex: 1,
      currentTabIndex: 1,
      expectedTabId: 'right-tab',
    },
    {
      name: 'keeps a tab before the split tab open',
      currentTabGroupIndex: 0,
      currentTabIndex: 0,
      expectedTabId: 'first-tab',
    },
    {
      name: 'keeps a tab after the split tab open',
      currentTabGroupIndex: 2,
      currentTabIndex: 0,
      expectedTabId: 'last-tab',
    },
  ])('separates a split tab into two tabs: $name', ({ currentTabGroupIndex, currentTabIndex, expectedTabId }) => {
    const splitTabGroup = [createTab('left-tab', 'C:/Left'), createTab('right-tab', 'C:/Right')];
    splitTabGroup.forEach((tab) => {
      tab.paneWidth = 50;
    });
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [{
      ...createWorkspace([
        [createTab('first-tab', 'C:/First')],
        splitTabGroup,
        [createTab('last-tab', 'C:/Last')],
      ]),
      currentTabGroupIndex,
      currentTabIndex,
    }];

    workspacesStore.separateTabGroup(splitTabGroup);

    expect(workspacesStore.currentWorkspace?.tabGroups.map(tabGroup => tabGroup.map(tab => tab.id))).toEqual([
      ['first-tab'],
      ['left-tab'],
      ['right-tab'],
      ['last-tab'],
    ]);
    expect(workspacesStore.currentTab?.id).toBe(expectedTabId);
    expect(workspacesStore.tabs.every(tab => tab.paneWidth === 100)).toBe(true);
  });

  it('restores the most recently closed tab group at its previous position', async () => {
    mockDirectoryReadResponses();

    const firstTab = createTab('first-tab', 'C:/Users/aleks/First');
    const secondTab = createTab('second-tab', 'C:/Users/aleks/Second');
    const thirdTab = createTab('third-tab', 'C:/Users/aleks/Third');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [firstTab],
        [secondTab],
        [thirdTab],
      ]),
    ];

    await workspacesStore.closeTabGroup([secondTab]);
    const restored = await workspacesStore.restoreLastClosedTabGroup();

    expect(restored).toBe(true);
    expect(workspacesStore.currentWorkspace?.tabGroups.map(tabGroup => tabGroup[0]?.path)).toEqual([
      'C:/Users/aleks/First',
      'C:/Users/aleks/Second',
      'C:/Users/aleks/Third',
    ]);
    expect(workspacesStore.currentWorkspace?.currentTabGroupIndex).toBe(1);
    expect(workspacesStore.currentTabGroup?.[0]?.path).toBe('C:/Users/aleks/Second');
    expect(workspacesStore.currentTabGroup?.[0]?.id).not.toBe(secondTab.id);
  });

  it('switches to the next and previous opened tab groups and wraps around', async () => {
    mockDirectoryReadResponses();

    const firstTab = createTab('first-tab', 'C:/Users/aleks/First');
    const secondTab = createTab('second-tab', 'C:/Users/aleks/Second');
    const thirdTab = createTab('third-tab', 'C:/Users/aleks/Third');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [firstTab],
        [secondTab],
        [thirdTab],
      ]),
    ];

    await expect(workspacesStore.switchToAdjacentTabGroup('next')).resolves.toBe(true);
    expect(workspacesStore.currentWorkspace?.currentTabGroupIndex).toBe(1);
    expect(workspacesStore.currentTabGroup?.[0]?.id).toBe('second-tab');

    await expect(workspacesStore.switchToAdjacentTabGroup('next')).resolves.toBe(true);
    await expect(workspacesStore.switchToAdjacentTabGroup('next')).resolves.toBe(true);
    expect(workspacesStore.currentWorkspace?.currentTabGroupIndex).toBe(0);
    expect(workspacesStore.currentTabGroup?.[0]?.id).toBe('first-tab');

    await expect(workspacesStore.switchToAdjacentTabGroup('previous')).resolves.toBe(true);
    expect(workspacesStore.currentWorkspace?.currentTabGroupIndex).toBe(2);
    expect(workspacesStore.currentTabGroup?.[0]?.id).toBe('third-tab');
  });

  it('keeps the current tab when only one tab group is open', async () => {
    mockDirectoryReadResponses();

    const onlyTab = createTab('only-tab', 'C:/Users/aleks/Only');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [onlyTab],
      ]),
    ];

    await expect(workspacesStore.switchToAdjacentTabGroup('next')).resolves.toBe(true);
    await expect(workspacesStore.switchToAdjacentTabGroup('previous')).resolves.toBe(true);
    expect(workspacesStore.currentWorkspace?.currentTabGroupIndex).toBe(0);
    expect(workspacesStore.currentTabGroup?.[0]?.id).toBe('only-tab');
  });

  it('shows the restored path when restoring a closed tab group', async () => {
    mockDirectoryReadResponses();

    const firstTab = createTab('first-tab', 'C:/Users/aleks/First');
    const secondTab = createTab('second-tab', 'C:/Users/aleks/Second');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [firstTab],
        [secondTab],
      ]),
    ];

    await workspacesStore.closeTabGroup([secondTab]);
    await workspacesStore.restoreLastClosedTabGroup();

    expect(toastCustomMock).toHaveBeenLastCalledWith(expect.anything(), expect.objectContaining({
      componentProps: {
        data: {
          icon: expect.anything(),
          title: 'tabs.closedTabRestored',
          description: 'C:/Users/aleks/Second',
        },
      },
    }));
  });

  it('shows a toast when there is no closed tab group to restore', async () => {
    const workspacesStore = useWorkspacesStore();

    const restored = await workspacesStore.restoreLastClosedTabGroup();

    expect(restored).toBe(false);
    expect(toastCustomMock).toHaveBeenLastCalledWith(expect.anything(), expect.objectContaining({
      componentProps: {
        data: {
          title: 'tabs.noClosedTabsToRestore',
        },
      },
    }));
  });

  it('restores a closed tab group with renamed paths', async () => {
    mockDirectoryReadResponses();

    const firstTab = createTab('first-tab', 'C:/Users/aleks/First');
    const renamedTab = createTab('renamed-tab', 'C:/Users/aleks/Old/Child');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [firstTab],
        [renamedTab],
      ]),
    ];

    await workspacesStore.closeTabGroup([renamedTab]);
    workspacesStore.handlePathsRenamed([{
      from: 'C:/Users/aleks/Old',
      to: 'C:/Users/aleks/New',
    }]);
    const restored = await workspacesStore.restoreLastClosedTabGroup();

    expect(restored).toBe(true);
    expect(workspacesStore.currentTabGroup?.[0]?.path).toBe('C:/Users/aleks/New/Child');
  });

  it('restores a closed tab group with deleted paths redirected to home', async () => {
    mockDirectoryReadResponses();

    const firstTab = createTab('first-tab', 'C:/Users/aleks/First');
    const deletedTab = createTab('deleted-tab', 'C:/Users/aleks/Deleted/Child');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [firstTab],
        [deletedTab],
      ]),
    ];

    await workspacesStore.closeTabGroup([deletedTab]);
    workspacesStore.handlePathsDeleted(['C:/Users/aleks/Deleted']);
    const restored = await workspacesStore.restoreLastClosedTabGroup();

    expect(restored).toBe(true);
    expect(workspacesStore.currentTabGroup?.[0]?.path).toBe('C:/Users/aleks');
  });

  it('keeps only the 20 most recent closed tab groups', async () => {
    mockDirectoryReadResponses();

    const tabGroups = Array.from({ length: 25 }, (_unused, tabNumber) => ([
      createTab(`tab-${tabNumber}`, `C:/Users/aleks/Tab-${tabNumber}`),
    ]));
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace(tabGroups),
    ];

    workspacesStore.closeOtherTabGroups(tabGroups[0]);

    expect(workspacesStore.closedTabGroupHistory).toHaveLength(20);
    expect(workspacesStore.closedTabGroupHistory[0]?.tabGroup[0]?.path).toBe('C:/Users/aleks/Tab-5');

    const restored = await workspacesStore.restoreLastClosedTabGroup();

    expect(restored).toBe(true);
    expect(workspacesStore.currentTabGroup?.[0]?.path).toBe('C:/Users/aleks/Tab-24');
    expect(workspacesStore.closedTabGroupHistory).toHaveLength(19);
  });

  it('hydrates from startup bootstrap without reading workspaces from LazyStore', async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === 'read_dir_with_timeout') {
        return Promise.resolve({
          path: 'C:/Users/aleks/Projects',
          entries: [],
          total_count: 0,
          dir_count: 0,
          file_count: 0,
          opened_directory_times: {
            modified_time: 0,
            accessed_time: 0,
            created_time: 0,
          },
        });
      }

      if (command === 'get_dir_entry_with_timeout') {
        return Promise.resolve({
          path: 'C:/Users/aleks/Projects',
        });
      }

      return Promise.resolve(null);
    });

    const workspacesStore = useWorkspacesStore();

    await workspacesStore.init({
      path: 'mock/user-workspaces.json',
      status: 'ready',
      data: {
        __schemaVersion: 1,
        currentTabGroupIndex: 0,
        workspaces: [
          createWorkspace([
            [createTab('bootstrapped-tab', 'C:/Users/aleks/Projects')],
          ]),
        ],
      },
      schemaVersion: 1,
      error: null,
      recovery: null,
    });

    expect(lazyStoreGetMock).not.toHaveBeenCalled();
    expect(workspacesStore.workspaces[0]?.tabGroups[0]?.[0]?.path).toBe('C:/Users/aleks/Projects');
    expect(invokeMock).toHaveBeenCalledWith('read_dir_with_timeout', {
      path: 'C:/Users/aleks/Projects',
      timeoutMs: 5000,
      options: {
        includeShortcutTargets: false,
        includeHardLinkCounts: false,
        includeItemCounts: false,
      },
    });
  });

  it('does not write the loaded workspaces back until they change', async () => {
    invokeMock.mockResolvedValue(null);
    vi.useFakeTimers();
    const workspacesStore = useWorkspacesStore();

    const initialization = workspacesStore.init({
      path: 'mock/user-workspaces.json',
      status: 'ready',
      data: {
        __schemaVersion: 1,
        currentTabGroupIndex: 0,
        workspaces: [
          createWorkspace([
            [createTab('loaded-tab', 'C:/Users/aleks/Projects')],
          ]),
        ],
      },
      schemaVersion: 1,
      error: null,
      recovery: null,
    }, { loadInitialTabGroup: false });

    try {
      await vi.advanceTimersByTimeAsync(100);
      await initialization;
      await vi.advanceTimersByTimeAsync(1000);
      expect(lazyStoreSaveMock).not.toHaveBeenCalled();

      workspacesStore.workspaces[0]!.tabGroups[0]![0]!.name = 'Renamed';
      await vi.advanceTimersByTimeAsync(1000);
      expect(lazyStoreSaveMock).toHaveBeenCalledTimes(1);
    }
    finally {
      vi.useRealTimers();
    }
  });

  it('uses an extended read timeout for likely-slow paths such as WSL mounts', async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === 'read_dir_with_timeout') {
        return Promise.resolve({
          path: '//wsl.localhost/Ubuntu-24.04',
          entries: [],
          total_count: 0,
          dir_count: 0,
          file_count: 0,
          opened_directory_times: {
            modified_time: 0,
            accessed_time: 0,
            created_time: 0,
          },
        });
      }

      if (command === 'get_dir_entry_with_timeout') {
        return Promise.resolve({
          path: '//wsl.localhost/Ubuntu-24.04',
        });
      }

      return Promise.resolve(null);
    });

    const workspacesStore = useWorkspacesStore();

    await workspacesStore.init({
      path: 'mock/user-workspaces.json',
      status: 'ready',
      data: {
        __schemaVersion: 1,
        currentTabGroupIndex: 0,
        workspaces: [
          createWorkspace([
            [createTab('wsl-tab', '//wsl.localhost/Ubuntu-24.04')],
          ]),
        ],
      },
      schemaVersion: 1,
      error: null,
      recovery: null,
    });

    expect(invokeMock).toHaveBeenCalledWith('read_dir_with_timeout', {
      path: '//wsl.localhost/Ubuntu-24.04',
      timeoutMs: 60000,
      options: {
        includeShortcutTargets: false,
        includeHardLinkCounts: false,
        includeItemCounts: false,
      },
    });
  });

  it('warns when preloading directory entries times out', async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === 'read_dir_with_timeout') {
        return Promise.reject(new Error('Reading directory timed out after 5000 ms'));
      }

      if (command === 'get_dir_entry_with_timeout') {
        return Promise.resolve({
          path: 'C:/Users/aleks/Projects',
        });
      }

      return Promise.resolve(null);
    });

    const consoleWarnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});
    const workspacesStore = useWorkspacesStore();

    await workspacesStore.init({
      path: 'mock/user-workspaces.json',
      status: 'ready',
      data: {
        __schemaVersion: 1,
        currentTabGroupIndex: 0,
        workspaces: [
          createWorkspace([
            [createTab('timed-out-tab', 'C:/Users/aleks/Projects')],
          ]),
        ],
      },
      schemaVersion: 1,
      error: null,
      recovery: null,
    });

    expect(consoleWarnSpy).toHaveBeenCalledWith(
      'Failed to preload directory entries for C:/Users/aleks/Projects: Reading directory timed out after 5000 ms',
    );

    consoleWarnSpy.mockRestore();
  });

  it('uses the timeout-bounded backend command for getDirEntry when a timeout is provided', async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === 'get_dir_entry_with_timeout') {
        return Promise.resolve({ path: 'C:/Users/aleks/Projects' });
      }

      return Promise.resolve(null);
    });

    const workspacesStore = useWorkspacesStore();

    const dirEntry = await workspacesStore.getDirEntry({
      path: 'C:/Users/aleks/Projects',
      timeoutMs: 1500,
    });

    expect(dirEntry).toEqual({ path: 'C:/Users/aleks/Projects' });
    expect(invokeMock).toHaveBeenCalledWith('get_dir_entry_with_timeout', {
      path: 'C:/Users/aleks/Projects',
      timeoutMs: 1500,
    });
    expect(invokeMock).not.toHaveBeenCalledWith('get_dir_entry', expect.anything());
  });

  it('returns null when the timeout-bounded getDirEntry rejects', async () => {
    invokeMock.mockImplementation((command: string) => {
      if (command === 'get_dir_entry_with_timeout') {
        return Promise.reject(new Error('Reading path timed out after 2000 ms'));
      }

      return Promise.resolve(null);
    });

    const workspacesStore = useWorkspacesStore();

    const dirEntry = await workspacesStore.getDirEntry({
      path: 'C:/Users/aleks/Projects',
      timeoutMs: 2000,
    });

    expect(dirEntry).toBeNull();
  });

  it('opens a pathless new tab at the configured default directory', async () => {
    mockDirectoryReadResponses();
    userSettingsMock.navigator.defaultDirectory = {
      kind: 'locations',
      customPath: '',
    };

    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [createTab('existing-tab', 'C:/Users/aleks/Projects')],
      ]),
    ];

    await workspacesStore.addNewTabGroup();

    const newTab = workspacesStore.currentWorkspace?.tabGroups.at(-1)?.[0];
    expect(newTab?.path).toBe('sfm://locations');
  });

  it('opens a pathless new tab at a custom default directory that exists', async () => {
    mockDirectoryReadResponses({ existingPaths: ['D:/Work'] });
    userSettingsMock.navigator.defaultDirectory = {
      kind: 'custom',
      customPath: 'D:/Work',
    };

    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [createTab('existing-tab', 'C:/Users/aleks/Projects')],
      ]),
    ];

    await workspacesStore.addNewTabGroup();

    const newTab = workspacesStore.currentWorkspace?.tabGroups.at(-1)?.[0];
    expect(newTab?.path).toBe('D:/Work');
  });

  it('falls back to user home when the custom default directory is missing', async () => {
    mockDirectoryReadResponses({ existingPaths: [] });
    userSettingsMock.navigator.defaultDirectory = {
      kind: 'custom',
      customPath: 'D:/Missing',
    };

    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [createTab('existing-tab', 'C:/Users/aleks/Projects')],
      ]),
    ];

    await workspacesStore.addNewTabGroup();

    const newTab = workspacesStore.currentWorkspace?.tabGroups.at(-1)?.[0];
    expect(newTab?.path).toBe('C:/Users/aleks');
  });

  it('redirects deleted tab paths to the configured default directory', async () => {
    mockDirectoryReadResponses();
    userSettingsMock.navigator.defaultDirectory = {
      kind: 'locations',
      customPath: '',
    };

    const firstTab = createTab('first-tab', 'C:/Users/aleks/First');
    const deletedTab = createTab('deleted-tab', 'C:/Users/aleks/Deleted/Child');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [firstTab],
        [deletedTab],
      ]),
    ];

    await workspacesStore.closeTabGroup([deletedTab]);
    workspacesStore.handlePathsDeleted(['C:/Users/aleks/Deleted']);

    expect(workspacesStore.closedTabGroupHistory[0]?.tabGroup[0]?.path).toBe('sfm://locations');
  });

  it('creates the last-tab fallback at the configured default directory', async () => {
    mockDirectoryReadResponses({ existingPaths: ['D:/Work'] });
    userSettingsMock.navigator.defaultDirectory = {
      kind: 'custom',
      customPath: 'D:/Work',
    };

    const onlyTab = createTab('only-tab', 'C:/Users/aleks/Projects');
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [
      createWorkspace([
        [onlyTab],
      ]),
    ];

    await workspacesStore.closeAllTabGroups();

    expect(workspacesStore.currentWorkspace?.tabGroups).toHaveLength(1);
    expect(workspacesStore.currentTabGroup?.[0]?.path).toBe('D:/Work');
  });
});

describe('workspaces starting with a default tab', () => {
  const homePath = 'C:/Users/aleks';

  beforeEach(() => {
    setActivePinia(createPinia());
    invokeMock.mockReset();
    mockDirectoryReadResponses();
    userSettingsMock.navigator.defaultDirectory = {
      kind: 'userHome',
      customPath: '',
    };
  });

  function getTabPaths() {
    return useWorkspacesStore().currentWorkspace?.tabGroups.map(tabGroup => tabGroup.map(tab => tab.path));
  }

  it('replaces the saved tabs and lets the user reopen them', async () => {
    const workspacesStore = await loadTabGroups([
      [createTab('first-tab', 'C:/First')],
      [createTab('left-tab', 'C:/Left'), createTab('right-tab', 'C:/Right')],
      [createTab('home-tab', homePath)],
    ], { startWithDefaultTab: true });

    expect(getTabPaths()).toEqual([[homePath]]);

    await workspacesStore.restoreLastClosedTabGroup();
    await workspacesStore.restoreLastClosedTabGroup();

    expect(getTabPaths()?.flat().sort()).toEqual(['C:/First', 'C:/Left', 'C:/Right', homePath].sort());
    expect(await workspacesStore.restoreLastClosedTabGroup()).toBe(false);
  });

  it('treats the default tab as unused until the user navigates it or opens another one', async () => {
    const workspacesStore = await loadTabGroups([[createTab('first-tab', 'C:/First')]]);
    expect(workspacesStore.getUnusedStartupTab()).toBeNull();

    await workspacesStore.startWithDefaultTab();
    expect(workspacesStore.getUnusedStartupTab()?.path).toBe(homePath);

    await workspacesStore.openNewTabGroup('C:/Second');
    expect(workspacesStore.getUnusedStartupTab()).toBeNull();

    await workspacesStore.startWithDefaultTab();
    await workspacesStore.openPathInCurrentTab('C:/Third');
    expect(workspacesStore.getUnusedStartupTab()).toBeNull();
  });

  it('keeps the current tab selected when an earlier tab is discarded', async () => {
    const workspacesStore = await loadTabGroups([], { startWithDefaultTab: true });
    const startupTab = workspacesStore.getUnusedStartupTab()!;
    await workspacesStore.openNewTabGroup('C:/First');
    await workspacesStore.openNewTabGroup('C:/Second');

    workspacesStore.discardTab(startupTab);

    expect(getTabPaths()).toEqual([['C:/First'], ['C:/Second']]);
    expect(workspacesStore.currentTab?.path).toBe('C:/Second');
  });
});

describe('workspaces split view mode', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    invokeMock.mockReset();
    invokeMock.mockResolvedValue(null);
    userSettingsMock.navigator.splitViewMode = 'split';
  });

  it('links only the current tab and uses that mode for the next split', async () => {
    const workspacesStore = await loadTabGroups([
      [createTab('first-left', 'C:/First'), createTab('first-right', 'C:/First')],
      [createTab('second-left', 'C:/Second'), createTab('second-right', 'C:/Second')],
      [createTab('single', 'C:/Single')],
    ]);

    await workspacesStore.setCurrentSplitViewMode('linked');
    expect(workspacesStore.currentSplitViewMode).toBe('linked');

    workspacesStore.currentWorkspace!.currentTabGroupIndex = 1;
    expect(workspacesStore.currentSplitViewMode).toBe('split');

    workspacesStore.currentWorkspace!.currentTabGroupIndex = 2;
    workspacesStore.toggleSplitView();
    expect(workspacesStore.currentSplitViewMode).toBe('linked');
  });

  it('gives split tabs saved without a valid mode the global one and keeps saved modes', async () => {
    userSettingsMock.navigator.splitViewMode = 'linked';
    const workspacesStore = await loadTabGroups([
      [createTab('old-left', 'C:/Old'), createTab('old-right', 'C:/Old')],
      [
        {
          ...createTab('saved-left', 'C:/Saved'),
          splitViewMode: 'split',
        },
        createTab('saved-right', 'C:/Saved'),
      ],
      [
        {
          ...createTab('broken-left', 'C:/Broken'),
          splitViewMode: 'sideways',
        },
        createTab('broken-right', 'C:/Broken'),
      ],
    ]);

    userSettingsMock.navigator.splitViewMode = 'split';

    const modes = workspacesStore.currentWorkspace!.tabGroups.map(tabGroup => tabGroup[0].splitViewMode);
    expect(modes).toEqual(['linked', 'split', 'linked']);
  });

  it('restores the given mode instead of the last used one when a split is reopened', async () => {
    const workspacesStore = await loadTabGroups([[createTab('single', 'C:/Single')]]);

    workspacesStore.toggleSplitView('linked');

    expect(workspacesStore.currentSplitViewMode).toBe('linked');
    expect(userSettingsMock.navigator.splitViewMode).toBe('split');
  });
});

describe('workspaces in the file dialog window', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    lazyStoreSaveMock.mockClear();
    lazyStoreGetMock.mockReset();
    mockDirectoryReadResponses();
  });

  afterEach(() => {
    currentWindowMock.label = 'main';
  });

  it('never writes its outdated tabs over those of the main window', async () => {
    const workspacesStore = useWorkspacesStore();
    await workspacesStore.init({
      path: 'mock/user-workspaces.json',
      status: 'missing',
      data: null,
      schemaVersion: null,
      error: null,
      recovery: null,
    });
    await workspacesStore.openNewTabGroup('C:/Work');
    await workspacesStore.saveWorkspaces();
    expect(lazyStoreSaveMock).toHaveBeenCalled();

    lazyStoreSaveMock.mockClear();
    currentWindowMock.label = 'file-dialog';
    await workspacesStore.openNewTabGroup('C:/Photos');
    await workspacesStore.saveWorkspaces();
    expect(lazyStoreSaveMock).not.toHaveBeenCalled();
  });

  it('takes only real folders from the tabs of the main window', async () => {
    const workspacesStore = useWorkspacesStore();
    await workspacesStore.init({
      path: 'mock/user-workspaces.json',
      status: 'missing',
      data: null,
      schemaVersion: null,
      error: null,
      recovery: null,
    });
    lazyStoreGetMock.mockResolvedValue([createWorkspace([
      [createTab('work-tab', 'C:/Work')],
      [createTab('recycle-bin-tab', 'sfm://recycle-bin'), createTab('photos-tab', 'D:/Photos')],
    ])]);

    expect(await workspacesStore.readStoredTabFolders()).toEqual(['C:/Work', 'D:/Photos']);
  });
});

describe('workspaces moved paths', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
  });

  it('follows a moved folder and leaves the listing of the source folder alone', () => {
    const movedTab = createTab('moved', '/source/folder');
    movedTab.dirEntries = [createDirEntry('inside.txt', '/source/folder/inside.txt')];
    const sourceTab = createTab('source', '/source');
    sourceTab.dirEntries = [createDirEntry('folder', '/source/folder')];
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [createWorkspace([[movedTab], [sourceTab]])];

    workspacesStore.handlePathsMoved([{
      from: '/source/folder',
      to: '/target/folder',
    }]);

    expect(movedTab.path).toBe('/target/folder');
    expect(movedTab.dirEntries[0]?.path).toBe('/target/folder/inside.txt');
    expect(sourceTab.path).toBe('/source');
    expect(sourceTab.dirEntries[0]?.path).toBe('/source/folder');
  });
});

describe('workspaces path rename', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.spyOn(pathComparisonCache, 'shouldFoldPathCaseForComparison').mockReturnValue(true);
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('updates listed and selected entries when a file is renamed only by case', () => {
    const entry = createDirEntry('file.txt', 'C:/Notes/file.txt');
    const tab = createTab('notes', 'C:/Notes');
    tab.dirEntries = [entry];
    tab.selectedDirEntries = [entry];
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [createWorkspace([[tab]])];

    workspacesStore.handlePathsRenamed([{
      from: 'C:/Notes/file.txt',
      to: 'C:/Notes/File.txt',
    }]);

    expect(tab.dirEntries[0]).toMatchObject({
      name: 'File.txt',
      path: 'C:/Notes/File.txt',
    });
    expect(tab.selectedDirEntries[0]).toMatchObject({
      name: 'File.txt',
      path: 'C:/Notes/File.txt',
    });
  });

  it('updates the tab path and child paths when a directory is renamed only by case', () => {
    const child = createDirEntry('inside.txt', 'C:/Notes/inside.txt');
    const tab = createTab('notes-tab', 'C:/Notes');
    tab.name = 'Notes';
    tab.dirEntries = [child];
    const workspacesStore = useWorkspacesStore();
    workspacesStore.workspaces = [createWorkspace([[tab]])];

    workspacesStore.handlePathsRenamed([{
      from: 'C:/Notes',
      to: 'C:/notes',
    }]);

    expect(tab.path).toBe('C:/notes');
    expect(tab.name).toBe('notes');
    expect(tab.dirEntries[0]?.path).toBe('C:/notes/inside.txt');
    expect(tab.dirEntries[0]?.name).toBe('inside.txt');
  });
});

function createWorkspace(tabGroups: TabGroup[]): Workspace {
  return {
    id: 0,
    isPrimary: true,
    isCurrent: true,
    name: 'primary',
    actions: [],
    tabGroups,
    currentTabGroupIndex: 0,
    currentTabIndex: 0,
  };
}

function createDirEntry(name: string, path: string): DirEntry {
  return {
    name,
    ext: null,
    path,
    size: 0,
    item_count: null,
    modified_time: 0,
    accessed_time: 0,
    created_time: 0,
    mime: null,
    is_file: true,
    is_dir: false,
    is_symlink: false,
    is_hidden: false,
  };
}

async function loadTabGroups(tabGroups: unknown[], options?: { startWithDefaultTab?: boolean }) {
  const workspacesStore = useWorkspacesStore();

  await workspacesStore.init({
    path: 'mock/user-workspaces.json',
    status: 'ready',
    data: {
      __schemaVersion: 1,
      currentTabGroupIndex: 0,
      workspaces: [createWorkspace(tabGroups as TabGroup[])],
    },
    schemaVersion: 1,
    error: null,
    recovery: null,
  }, {
    loadInitialTabGroup: false,
    ...options,
  });

  return workspacesStore;
}

function createTab(id: string, path: string): Tab {
  return {
    id,
    name: path,
    path,
    type: 'directory',
    paneWidth: 100,
    filterQuery: '',
    dirEntries: [],
    selectedDirEntries: [],
  };
}

function createDeferred<T>() {
  let resolvePromise: (value: T) => void = () => {};

  const promise = new Promise<T>((resolve) => {
    resolvePromise = resolve;
  });

  return {
    promise,
    resolve: resolvePromise,
  };
}

function createDirContents(path: string, entryPath: string): DirContents {
  return {
    path,
    entries: [{
      name: entryPath.slice(entryPath.lastIndexOf('/') + 1),
      ext: 'txt',
      path: entryPath,
      size: 0,
      item_count: null,
      modified_time: 0,
      accessed_time: 0,
      created_time: 0,
      mime: 'text/plain',
      is_file: true,
      is_dir: false,
      is_symlink: false,
      is_hidden: false,
    }],
    total_count: 1,
    dir_count: 0,
    file_count: 1,
    opened_directory_times: {
      modified_time: 0,
      accessed_time: 0,
      created_time: 0,
    },
  };
}

function mockDirectoryReadResponses(options?: { existingPaths?: string[] }) {
  invokeMock.mockImplementation((command: string, payload?: { path?: string }) => {
    if (command === 'path_exists') {
      if (!options?.existingPaths) {
        return Promise.resolve(true);
      }

      return Promise.resolve(options.existingPaths.includes(payload?.path ?? ''));
    }

    if (command === 'read_dir_with_timeout') {
      return Promise.resolve({
        path: payload?.path ?? '',
        entries: [],
        total_count: 0,
        dir_count: 0,
        file_count: 0,
        opened_directory_times: {
          modified_time: 0,
          accessed_time: 0,
          created_time: 0,
        },
      });
    }

    if (command === 'get_dir_entry_with_timeout') {
      return Promise.resolve({
        path: payload?.path ?? '',
      });
    }

    return Promise.resolve(null);
  });
}
