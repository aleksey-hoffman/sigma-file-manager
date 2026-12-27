// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { INVALID_FILE_NAME_CHARACTERS } from '@/utils/is-valid-file-name';
import type { RenameFolder, RenameProblem } from '../types';

const MAX_NAME_LENGTH = 255;
const ALWAYS_INVALID_CHARACTERS = /[/\\\x00]/;
const RESERVED_WINDOWS_NAME = /^(?:con|prn|aux|nul|conin\$|conout\$|(?:com|lpt)[1-9¹²³]) *(?:\.|$)/i;

const textEncoder = new TextEncoder();

type NameRules = Pick<RenameFolder, 'hasWindowsNames' | 'maxNameBytes'>;

function findInvalidCharacter(name: string, oldName: string, hasWindowsNames: boolean): string | undefined {
  const [character] = INVALID_FILE_NAME_CHARACTERS.exec(name) ?? [];

  if (character === undefined || hasWindowsNames || ALWAYS_INVALID_CHARACTERS.test(name)) {
    return ALWAYS_INVALID_CHARACTERS.exec(name)?.[0] ?? character;
  }

  // Other systems allow these characters, so the ones that the item already has can stay.
  return Array.from(name).find(
    candidate => INVALID_FILE_NAME_CHARACTERS.test(candidate) && !oldName.includes(candidate),
  );
}

function isTooLong(name: string, { hasWindowsNames, maxNameBytes }: NameRules): boolean {
  if ((hasWindowsNames || maxNameBytes === null) && name.length > MAX_NAME_LENGTH) {
    return true;
  }

  return maxNameBytes !== null
    && name.length * 3 > maxNameBytes
    && textEncoder.encode(name).length > maxNameBytes;
}

export function findNameProblem(name: string, oldName: string, rules: NameRules): RenameProblem | null {
  if (!name.trim()) {
    return { kind: 'empty' };
  }

  const character = findInvalidCharacter(name, oldName, rules.hasWindowsNames);

  if (character !== undefined) {
    return {
      kind: 'invalidCharacter',
      character,
    };
  }

  if (name === '.' || name === '..' || (rules.hasWindowsNames && RESERVED_WINDOWS_NAME.test(name))) {
    return { kind: 'reserved' };
  }

  if (rules.hasWindowsNames && /[. ]$/.test(name)) {
    return { kind: 'trailing' };
  }

  return isTooLong(name, rules) ? { kind: 'tooLong' } : null;
}
