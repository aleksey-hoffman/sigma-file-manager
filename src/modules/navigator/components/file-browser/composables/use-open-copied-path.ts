// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { useI18n } from 'vue-i18n';
import { toast } from '@/components/ui/toaster';
import { useUserPathsStore } from '@/stores/storage/user-paths';
import { expandCopiedPath } from '@/utils/expand-leading-tilde';
import { resolveDirEntry } from '@/utils/virtual-locations';

const PATH_LOOKUP_TIMEOUT_MS = 750;

type OpenCopiedPathOptions = {
  openDirectory: (path: string) => void | Promise<void>;
  openFile: (path: string) => void | Promise<void>;
};

export function useOpenCopiedPath(options: OpenCopiedPathOptions) {
  const { t } = useI18n();
  const userPathsStore = useUserPathsStore();

  function showInvalidClipboardPathToast() {
    toast.error(t('addressBar.clipboardDoesntHaveValidPath'));
  }

  async function openCopiedPath(): Promise<boolean> {
    try {
      const clipboardValue: unknown = await navigator.clipboard.readText();

      if (typeof clipboardValue !== 'string') {
        showInvalidClipboardPathToast();
        return false;
      }

      const clipboardPath = expandCopiedPath(
        clipboardValue,
        userPathsStore.userPaths.homeDir,
      );

      if (!clipboardPath) {
        showInvalidClipboardPathToast();
        return false;
      }

      const entry = await resolveDirEntry(clipboardPath, PATH_LOOKUP_TIMEOUT_MS);

      if (!entry) {
        showInvalidClipboardPathToast();
        return false;
      }

      if (entry.is_dir) {
        await options.openDirectory(entry.path);
        return true;
      }

      await options.openFile(entry.path);
      return true;
    }
    catch (error) {
      console.error('Failed to read clipboard:', error);
      showInvalidClipboardPathToast();
      return false;
    }
  }

  return {
    openCopiedPath,
  };
}
