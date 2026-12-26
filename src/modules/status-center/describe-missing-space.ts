// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { i18n } from '@/localization';
import { formatBytes } from '@/modules/navigator/components/file-browser/utils';
import type { MissingSpace } from '@/stores/runtime/missing-space';

export function describeMissingSpace(missingSpace: MissingSpace): string {
  return i18n.global.t('missingSpace.description', {
    required: formatBytes(missingSpace.requiredBytes),
    available: formatBytes(missingSpace.availableBytes),
  });
}
