// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { isAccessDeniedError, isFileInUseError } from '@/modules/file-unlock/utils/file-in-use-error';

describe('isFileInUseError', () => {
  it('recognizes Windows sharing and lock violations in any language', () => {
    expect(isFileInUseError(
      'Failed to rename: The process cannot access the file because it is being used by another process. (os error 32)',
    )).toBe(true);
    expect(isFileInUseError('Процесс не может получить доступ к файлу. (os error 33)')).toBe(true);
    expect(isFileInUseError('2 paths failed. Last error: mapped section open (os error 1224)')).toBe(true);
  });

  it('recognizes Recycle Bin failures reported by the shell', () => {
    expect(isFileInUseError(
      'windows error: C:\\data\\report.docx: the source is in use by another process (0x80270027)',
    )).toBe(true);
    expect(isFileInUseError('windows error: (0x80070020)')).toBe(true);
  });

  it('recognizes busy files and mounts on Unix', () => {
    expect(isFileInUseError('Device or resource busy (os error 16)')).toBe(true);
    expect(isFileInUseError('Text file busy (os error 26)')).toBe(true);
  });

  it('ignores other failures', () => {
    expect(isFileInUseError('Access is denied. (os error 5)')).toBe(false);
    expect(isFileInUseError('windows error: access denied to the source (0x80270021)')).toBe(false);
    expect(isFileInUseError('Path does not exist: C:/a (os error 320)')).toBe(false);
    expect(isFileInUseError('')).toBe(false);
    expect(isFileInUseError(null)).toBe(false);
  });
});

describe('isAccessDeniedError', () => {
  it('recognizes access denied in any language', () => {
    expect(isAccessDeniedError('Access is denied. (os error 5)')).toBe(true);
    expect(isAccessDeniedError('Отказано в доступе. (os error 5)')).toBe(true);
    expect(isAccessDeniedError('windows error: (0x80070005)')).toBe(true);
  });

  it('ignores other codes that start with the same digit', () => {
    expect(isAccessDeniedError('The network path was not found. (os error 53)')).toBe(false);
    expect(isAccessDeniedError('windows error: (0x80070050)')).toBe(false);
    expect(isAccessDeniedError('windows error: access denied to the source (0x80270021)')).toBe(false);
    expect(isAccessDeniedError(undefined)).toBe(false);
  });
});
