// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, ref } from 'vue';
import type { Tab } from '@/types/workspaces';
import { arePathsEquivalent } from '@/utils/file-operation-paths';
import normalizePath from '@/utils/normalize-path';
import uniqueId from '@/utils/unique-id';

function createTab(path: string): Tab {
  return {
    id: uniqueId(),
    name: '',
    path: path ? normalizePath(path) : '',
    type: 'directory',
    paneWidth: 100,
    filterQuery: '',
    dirEntries: [],
    selectedDirEntries: [],
  };
}

/** The dialog's own tabs. They start as a copy of the app's tabs, and changes here never reach those. */
export function useFileDialogTabs() {
  const tabs = ref<Tab[]>([]);
  const activeTabId = ref('');
  const activeTab = computed(() => tabs.value.find(tab => tab.id === activeTabId.value));

  function startTabs(startFolder: string | null) {
    const startTab = createTab(startFolder ?? '');
    tabs.value = [startTab];
    activeTabId.value = startTab.id;
  }

  /** Keeps the order of the app's tabs; the tab the dialog started with takes the place of its twin. */
  function addAppTabs(folderPaths: string[]) {
    const ownTabs = [...tabs.value];
    const appTabs: Tab[] = [];

    for (const folderPath of folderPaths) {
      if (appTabs.some(tab => arePathsEquivalent(tab.path, folderPath))) {
        continue;
      }

      const ownTabIndex = ownTabs.findIndex(tab => tab.path && arePathsEquivalent(tab.path, folderPath));
      appTabs.push(ownTabIndex >= 0 ? ownTabs.splice(ownTabIndex, 1)[0] : createTab(folderPath));
    }

    tabs.value = [...ownTabs, ...appTabs];
  }

  function openTab(path = '') {
    const tab = createTab(path);
    tabs.value.push(tab);
    activeTabId.value = tab.id;
  }

  function closeTab(tabId: string) {
    const closedIndex = tabs.value.findIndex(tab => tab.id === tabId);

    if (closedIndex < 0 || tabs.value.length === 1) {
      return;
    }

    tabs.value.splice(closedIndex, 1);

    if (activeTabId.value === tabId) {
      activeTabId.value = tabs.value[Math.min(closedIndex, tabs.value.length - 1)].id;
    }
  }

  function switchTab(step: 1 | -1) {
    const activeIndex = tabs.value.findIndex(tab => tab.id === activeTabId.value);
    const nextIndex = (activeIndex + step + tabs.value.length) % tabs.value.length;
    activeTabId.value = tabs.value[nextIndex]?.id ?? '';
  }

  return {
    tabs,
    activeTabId,
    activeTab,
    startTabs,
    addAppTabs,
    openTab,
    closeTab,
    switchTab,
  };
}
