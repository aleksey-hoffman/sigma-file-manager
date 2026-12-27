// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { findNameProblem } from '../find-name-problem';

const linux = {
  hasWindowsNames: false,
  maxNameBytes: 255,
};
const windows = {
  hasWindowsNames: true,
  maxNameBytes: null,
};

describe('findNameProblem', () => {
  it('accepts ordinary names', () => {
    expect(findNameProblem('Ünïcode name (1).txt', 'a', windows)).toBeNull();
    expect(findNameProblem('console.log', 'a', windows)).toBeNull();
    expect(findNameProblem('.hidden', 'a', linux)).toBeNull();
  });

  it('finds empty names', () => {
    expect(findNameProblem('', 'a', linux)?.kind).toBe('empty');
    expect(findNameProblem('  ', 'a', linux)?.kind).toBe('empty');
  });

  it('names the character that is not allowed', () => {
    expect(findNameProblem('a/b', 'a', linux)).toEqual({
      kind: 'invalidCharacter',
      character: '/',
    });
    expect(findNameProblem('a?b', 'a?', windows)?.character).toBe('?');
  });

  it('keeps characters that an item already has where the system allows them', () => {
    expect(findNameProblem('new 10:30', 'old 10:30', linux)).toBeNull();
    expect(findNameProblem('new 10:30?', 'old 10:30', linux)?.character).toBe('?');
  });

  it('applies the rules of Windows only where they matter', () => {
    for (const name of ['CON', 'nul.txt', 'com1.tar.gz', 'LPT9 .txt']) {
      expect(findNameProblem(name, 'a', windows)?.kind, name).toBe('reserved');
      expect(findNameProblem(name, 'a', linux), name).toBeNull();
    }

    expect(findNameProblem('a.', 'a', windows)?.kind).toBe('trailing');
    expect(findNameProblem('a ', 'a', windows)?.kind).toBe('trailing');
    expect(findNameProblem('a.', 'a', linux)).toBeNull();
    expect(findNameProblem('..', 'a', linux)?.kind).toBe('reserved');
  });

  it('measures the length the way the drive does', () => {
    expect(findNameProblem('я'.repeat(127), 'a', linux)).toBeNull();
    expect(findNameProblem('я'.repeat(128), 'a', linux)?.kind).toBe('tooLong');
    expect(findNameProblem('я'.repeat(255), 'a', windows)).toBeNull();
    expect(findNameProblem('a'.repeat(256), 'a', windows)?.kind).toBe('tooLong');
  });
});
