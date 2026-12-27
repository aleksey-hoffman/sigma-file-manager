// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { inject } from 'vue';
import { PackageOpenIcon } from '@lucide/vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import type { ConflictItem } from '@/stores/runtime/clipboard';
import { useArchiveJobsStore, type StartArchiveJobRequest } from '@/stores/runtime/archive-jobs';
import { useArchivePasswordStore } from '@/stores/runtime/archive-password';
import { getArchiveNameStem } from '@/utils/archive-name';
import { showArchiveErrorToast } from '@/utils/archive-temp-copies';
import { showOperationToast } from '@/utils/operation-toast';
import normalizePath, { getParentPath, getPathLeafName } from '@/utils/normalize-path';
import { FILE_BROWSER_CONTEXT_KEY, type FileBrowserContext } from './use-file-browser-context';

export interface ArchiveFile {
  path: string;
  name: string;
}

interface ExtractOptions {
  encoding?: string;
}

export function useArchiveExtraction(
  fileBrowserContext: FileBrowserContext | undefined = inject(FILE_BROWSER_CONTEXT_KEY, undefined),
) {
  const { t } = useI18n();
  const archiveJobsStore = useArchiveJobsStore();
  const archivePasswordStore = useArchivePasswordStore();

  function getNamedFolderLabel(archive: ArchiveFile): string {
    return t('archive.extractToNamedFolder', { folderName: `${getArchiveNameStem(archive.name)}/` });
  }

  function afterComplete(detail?: { resultPath?: string | null }) {
    if (fileBrowserContext && detail?.resultPath) {
      const entryPath = normalizePath(detail.resultPath);
      const parentPath = getParentPath(entryPath);

      if (parentPath !== null && normalizePath(fileBrowserContext.currentPath.value) === parentPath) {
        fileBrowserContext.requestFocusEntryAfterRefresh(parentPath, entryPath);
      }
      else if (normalizePath(fileBrowserContext.currentPath.value) !== entryPath) {
        showOperationToast({
          icon: PackageOpenIcon,
          title: t('archive.browse.extracted', { name: getPathLeafName(entryPath) || entryPath }),
          duration: 5000,
          action: {
            text: t('common.open'),
            run: () => void fileBrowserContext.navigateToPath(entryPath),
          },
        });
      }
    }

    fileBrowserContext?.refresh();
  }

  async function startArchiveJob(request: StartArchiveJobRequest, label: string, displayPath: string) {
    try {
      await archiveJobsStore.startJob(request, {
        label,
        displayPath,
        onComplete: afterComplete,
      });
    }
    catch (error) {
      showArchiveErrorToast(error);
    }
  }

  function checkArchive(archivePath: string) {
    return invoke<{
      encrypted: boolean;
      encodingUndetermined: boolean;
      detectedEncoding?: string | null;
    }>('check_archive', { archivePath });
  }

  /** Asks for whatever the archive needs before it can be extracted. Null means the user gave up. */
  async function prepareArchive(archivePath: string): Promise<ExtractOptions | null> {
    let info = await checkArchive(archivePath);

    if (info.encrypted) {
      if (!await archivePasswordStore.unlock(archivePath)) {
        return null;
      }

      info = await checkArchive(archivePath);
    }

    if (!info.encodingUndetermined || !fileBrowserContext) {
      return {};
    }

    return fileBrowserContext.requestArchiveEncoding(info.detectedEncoding ?? undefined);
  }

  async function extractArchive(
    archive: ArchiveFile,
    destinationDir: string | null,
    label: string,
    options: ExtractOptions,
  ) {
    const resolution = await fileBrowserContext?.requestConflictResolution(() =>
      invoke<ConflictItem[]>('check_extract_conflicts', {
        archivePath: archive.path,
        destinationDir,
        encoding: options.encoding,
      }),
    );

    if (resolution === null) {
      return;
    }

    const request = {
      archivePath: archive.path,
      ...options,
      perPathResolutions: resolution?.perPathResolutions,
    };

    await startArchiveJob(
      destinationDir === null
        ? {
            kind: 'extractToNamedFolder',
            ...request,
          }
        : {
            kind: 'extractHere',
            destinationDir,
            ...request,
          },
      label,
      archive.name,
    );
  }

  async function extractTo(archive: ArchiveFile, destinationDir: string | null, label: string) {
    try {
      const options = await prepareArchive(archive.path);

      if (options) {
        await extractArchive(archive, destinationDir, label, options);
      }
    }
    catch (error) {
      showArchiveErrorToast(error);
    }
  }

  function extractHere(archive: ArchiveFile, destinationDir: string) {
    return extractTo(archive, destinationDir, t('archive.extractHere'));
  }

  function extractToNamedFolder(archive: ArchiveFile) {
    return extractTo(archive, null, getNamedFolderLabel(archive));
  }

  async function extractToPicker(archive: ArchiveFile) {
    try {
      const options = await prepareArchive(archive.path);

      if (!options) {
        return;
      }

      const destinationDir = await openDialog({
        directory: true,
        multiple: false,
        title: t('archive.pickExtractFolderTitle'),
      });

      if (destinationDir) {
        await extractArchive(archive, destinationDir, t('archive.extractToPicker'), options);
      }
    }
    catch (error) {
      showArchiveErrorToast(error);
    }
  }

  return {
    getNamedFolderLabel,
    startArchiveJob,
    extractHere,
    extractToNamedFolder,
    extractToPicker,
  };
}
