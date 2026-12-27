// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export type RuleTarget = 'name' | 'extension' | 'both';
export type RuleSide = 'start' | 'end';
export type LetterCase = 'lower' | 'upper' | 'title' | 'sentence';

interface RuleBase {
  id: number;
  target: RuleTarget;
}

export interface ReplaceRule extends RuleBase {
  type: 'replace';
  find: string;
  replacement: string;
  isRegex: boolean;
  matchCase: boolean;
}

export interface PatternRule extends RuleBase {
  type: 'pattern';
  pattern: string;
  counterStart: number;
  counterStep: number;
  counterDigits: number;
  dateFormat: string;
}

export interface InsertRule extends RuleBase {
  type: 'insert';
  text: string;
  /** How many characters are between the text and the start or the end. */
  offset: number;
  side: RuleSide;
}

export interface RemoveRule extends RuleBase {
  type: 'remove';
  count: number;
  offset: number;
  side: RuleSide;
}

export interface CaseRule extends RuleBase {
  type: 'case';
  letterCase: LetterCase;
}

export type RenameRule = ReplaceRule | PatternRule | InsertRule | RemoveRule | CaseRule;
export type RenameRuleType = RenameRule['type'];

export interface RenameItem {
  path: string;
  name: string;
  folderPath: string;
  isFolder: boolean;
  modifiedTime: number;
}

export type RenameProblemKind
  = | 'empty'
    | 'invalidCharacter'
    | 'reserved'
    | 'trailing'
    | 'tooLong'
    | 'duplicate'
    | 'taken'
    | 'missing';

export interface RenameProblem {
  kind: RenameProblemKind;
  character?: string;
}

export interface RenameRow {
  item: RenameItem;
  newName: string;
  isExcluded: boolean;
  isChanged: boolean;
  problem: RenameProblem | null;
}

export interface RenameFolder {
  path: string;
  names: string[] | null;
  ignoresCase: boolean;
  hasWindowsNames: boolean;
  maxNameBytes: number | null;
}

export interface RenameTargets {
  folders: RenameFolder[];
  items: {
    exists: boolean;
    version: string | null;
  }[];
}
