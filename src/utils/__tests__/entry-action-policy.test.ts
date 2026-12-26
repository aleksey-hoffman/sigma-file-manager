// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import type { DirEntry } from '@/types/dir-entry';
import {
  getEntryActionPolicy,
  isActionBlockedByEntryPolicy,
  hasVirtualOrTrashedEntry,
} from '@/utils/entry-action-policy';
import { isContextMenuActionVisible } from '@/modules/navigator/components/file-browser/utils/context-menu-action-visibility';
import { LOCATIONS_VIRTUAL_PATH, RECYCLE_BIN_VIRTUAL_PATH } from '@/utils/virtual-path-constants';

function createEntry(path: string): DirEntry {
  return {
    name: path,
    path,
    is_file: false,
    is_dir: true,
    is_hidden: false,
    is_symlink: false,
    size: 0,
    item_count: null,
    created_time: 0,
    modified_time: 0,
    accessed_time: 0,
    ext: null,
    mime: null,
  };
}

function createTrashedEntry(): DirEntry {
  return {
    ...createEntry('C:/$Recycle.Bin/S-1-5-21/$RABCDEF'),
    trash_metadata: {
      id: 'C:/$Recycle.Bin/S-1-5-21/$RABCDEF|1',
      original_path: 'C:/Users/report',
      original_folder: 'C:/Users',
      deleted_at: 1,
      size: 10,
    },
  };
}

describe('entry-action-policy', () => {
  describe('getEntryActionPolicy', () => {
    it('classifies virtual, mount-root, and normal paths', () => {
      expect(getEntryActionPolicy(LOCATIONS_VIRTUAL_PATH, 'windows')).toBe('virtual-location');
      expect(getEntryActionPolicy('//wsl.localhost', 'windows')).toBe('virtual-location');
      expect(getEntryActionPolicy('C:/', 'windows')).toBe('system-mount-root');
      expect(getEntryActionPolicy('C:/Users', 'windows')).toBe('normal');
      expect(getEntryActionPolicy('//wsl.localhost/Ubuntu-24.04', 'windows')).toBe('system-mount-root');
    });
  });

  describe('hasVirtualOrTrashedEntry', () => {
    it('detects when any selected entry is the virtual locations path', () => {
      expect(hasVirtualOrTrashedEntry([createEntry(LOCATIONS_VIRTUAL_PATH)])).toBe(true);
      expect(hasVirtualOrTrashedEntry([createEntry('C:/Users')])).toBe(false);
    });
  });

  describe('isActionBlockedByEntryPolicy', () => {
    it('blocks destructive actions on mount roots but keeps copy available', () => {
      const entries = [createEntry('D:/')];

      expect(isActionBlockedByEntryPolicy('delete', entries, 'windows')).toBe(true);
      expect(isActionBlockedByEntryPolicy('link', entries, 'windows')).toBe(true);
      expect(isActionBlockedByEntryPolicy('copy', entries, 'windows')).toBe(false);
      expect(isActionBlockedByEntryPolicy('open-in-new-tab', entries, 'windows')).toBe(false);
    });

    it('protects the share root without blocking edits inside the share', () => {
      expect(isActionBlockedByEntryPolicy('delete', [createEntry('//server/docs')], 'windows')).toBe(true);
      expect(isActionBlockedByEntryPolicy('delete', [createEntry('//server/docs/folder')], 'windows')).toBe(false);
    });

    it('blocks most actions for the virtual locations path itself', () => {
      const entries = [createEntry(LOCATIONS_VIRTUAL_PATH)];

      expect(isActionBlockedByEntryPolicy('delete', entries, 'windows')).toBe(true);
      expect(isActionBlockedByEntryPolicy('copy', entries, 'windows')).toBe(true);
      expect(isActionBlockedByEntryPolicy('toggle-favorite', entries, 'windows')).toBe(false);
      expect(isActionBlockedByEntryPolicy('toggle-shelf', entries, 'windows')).toBe(true);
    });

    it('keeps actions that would change or reveal the stored file away from items in the recycle bin', () => {
      const entries = [createTrashedEntry()];

      function isBlocked(action: Parameters<typeof isActionBlockedByEntryPolicy>[0]): boolean {
        return isActionBlockedByEntryPolicy(action, entries, 'windows');
      }

      expect((['rename', 'link', 'open-with', 'properties', 'share', 'open-in-new-tab', 'copy-path', 'toggle-favorite', 'toggle-shelf'] as const).every(isBlocked)).toBe(true);
      expect((['copy', 'cut', 'delete', 'delete-permanently', 'quick-view'] as const).some(isBlocked)).toBe(false);
    });

    it('offers restoring only for items in the bin and emptying only for the bin itself', () => {
      const trashed = createTrashedEntry();
      const regular = createEntry('C:/Users/report');

      expect(isContextMenuActionVisible('restore', [trashed])).toBe(true);
      expect(isContextMenuActionVisible('restore', [trashed, regular])).toBe(false);
      expect(isContextMenuActionVisible('empty-recycle-bin', [createEntry(RECYCLE_BIN_VIRTUAL_PATH)])).toBe(true);
      expect(isContextMenuActionVisible('empty-recycle-bin', [trashed])).toBe(false);
    });

    it('honors disableDestructiveActions for mount-root entries', () => {
      const entries = [createEntry('D:/')];

      expect(isActionBlockedByEntryPolicy('delete', entries, 'windows', {
        disableDestructiveActions: true,
      })).toBe(true);
    });
  });
});
