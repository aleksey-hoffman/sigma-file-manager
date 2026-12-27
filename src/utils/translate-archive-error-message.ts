// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { i18n } from '@/localization';

const ARCHIVE_ERROR_MESSAGE_KEYS: Record<string, string> = {
  __ARCHIVE_DESTINATION_INSIDE_SELECTED_FOLDER__: 'destinationInsideSelectedFolder',
  __ARCHIVE_OUTPUT_ALREADY_EXISTS__: 'pathAlreadyExists',
  __ARCHIVE_WRONG_PASSWORD__: 'wrongPassword',
  __ARCHIVE_PASSWORD_REQUIRED__: 'passwordRequired',
  __ARCHIVE_CORRUPTED__: 'corrupted',
  __ARCHIVE_UNSAFE_PATH__: 'unsafePath',
  __ARCHIVE_UNSUPPORTED__: 'unsupported',
  __ARCHIVE_RAR_NEEDS_PROGRAM__: 'rarNeedsProgram',
  __ARCHIVE_MISSING_VOLUME__: 'missingVolume',
  __ARCHIVE_NOT_ENOUGH_SPACE__: 'notEnoughSpace',
  __ARCHIVE_ENTRY_NOT_FOUND__: 'entryNotFound',
};

const LEGACY_EN_DESTINATION_INSIDE_SELECTED_FOLDER
  = 'Destination archive is inside a selected folder';

export function getErrorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export function isArchivePasswordError(error: unknown): boolean {
  return ['__ARCHIVE_PASSWORD_REQUIRED__', '__ARCHIVE_WRONG_PASSWORD__'].includes(getErrorText(error).trim());
}

export function isArchiveCancelledError(error: unknown): boolean {
  return getErrorText(error).trim() === '__ARCHIVE_JOB_CANCELLED__';
}

export function isArchiveError(error: unknown): boolean {
  return getErrorText(error).trim() in ARCHIVE_ERROR_MESSAGE_KEYS;
}

export function translateArchiveErrorMessage(raw: string): string {
  const trimmed = raw.trim();
  const messageKey = trimmed === LEGACY_EN_DESTINATION_INSIDE_SELECTED_FOLDER
    ? 'destinationInsideSelectedFolder'
    : ARCHIVE_ERROR_MESSAGE_KEYS[trimmed];

  if (messageKey) {
    return i18n.global.t(`archive.errors.${messageKey}`);
  }

  if (/encoding/i.test(trimmed)) {
    return i18n.global.t('archive.errors.encodingError');
  }

  return raw;
}
