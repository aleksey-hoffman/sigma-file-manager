// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export const INVALID_FILE_NAME_CHARACTERS = /[<>:"/\\|?*\x00-\x1f]/;

export function isValidFileName(name: string): boolean {
  const trimmedName = name.trim();
  return !!trimmedName
    && !INVALID_FILE_NAME_CHARACTERS.test(trimmedName)
    && trimmedName !== '.'
    && trimmedName !== '..';
}
