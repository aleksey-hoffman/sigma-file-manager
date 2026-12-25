// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { useFileDialogTabs } from './use-file-dialog-tabs';

function openTabs(startFolder: string | null, appFolders: string[]) {
  const fileDialogTabs = useFileDialogTabs();
  fileDialogTabs.startTabs(startFolder);
  fileDialogTabs.addAppTabs(appFolders);
  return fileDialogTabs;
}

describe('useFileDialogTabs', () => {
  it('reuses the start tab for the same folder of the app and keeps it active', () => {
    const { tabs, activeTab } = openTabs('D:/Photos', ['C:/Work', 'D:/Photos/', 'C:/Work']);

    expect(tabs.value.map(tab => tab.path)).toEqual(['C:/Work', 'D:/Photos']);
    expect(activeTab.value?.path).toBe('D:/Photos');
  });

  it('puts a start folder that the app does not have open first', () => {
    const { tabs, activeTab } = openTabs('E:/Exports', ['C:/Work']);

    expect(tabs.value.map(tab => tab.path)).toEqual(['E:/Exports', 'C:/Work']);
    expect(activeTab.value?.path).toBe('E:/Exports');
  });

  it('activates a neighbor when the last active tab in the row is closed', () => {
    const { tabs, activeTab, activeTabId, closeTab } = openTabs('D:/Photos', ['C:/Work', 'D:/Photos']);

    closeTab(activeTabId.value);
    expect(activeTab.value?.path).toBe('C:/Work');

    closeTab(activeTabId.value);
    expect(tabs.value).toHaveLength(1);
  });

  it('wraps around when switching past the first tab', () => {
    const { activeTab, switchTab } = openTabs('C:/Work', ['C:/Work', 'D:/Photos']);

    switchTab(-1);
    expect(activeTab.value?.path).toBe('D:/Photos');
  });
});
