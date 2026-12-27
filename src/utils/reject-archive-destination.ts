// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { FileArchiveIcon } from '@lucide/vue';
import { i18n } from '@/localization';
import { isArchiveLocation } from '@/utils/archive-paths';
import { showOperationToast } from '@/utils/operation-toast';

/** Tells the user why nothing happened when something is pasted, dropped or created inside of an archive. */
export function rejectArchiveDestination(folderPath: string): boolean {
  if (!isArchiveLocation(folderPath)) {
    return false;
  }

  showOperationToast({
    icon: FileArchiveIcon,
    title: i18n.global.t('archive.browse.readOnly'),
    duration: 5000,
  });
  return true;
}
