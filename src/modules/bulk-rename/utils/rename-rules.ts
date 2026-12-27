// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import dayjs from 'dayjs';
import { getPathLeafName } from '@/utils/normalize-path';
import type {
  InsertRule,
  LetterCase,
  PatternRule,
  RemoveRule,
  RenameItem,
  RenameRule,
  RenameRuleType,
  ReplaceRule,
  RuleSide,
} from '../types';

export const PATTERN_TOKENS = ['name', 'counter', 'date', 'ext', 'folder'] as const;
export type PatternToken = typeof PATTERN_TOKENS[number];

export const DATE_FORMATS = [
  'YYYY-MM-DD',
  'YYYYMMDD',
  'DD.MM.YYYY',
  'MM-DD-YYYY',
  'YYYY-MM-DD HH-mm-ss',
  'YYYYMMDD_HHmmss',
  'YYYY-MM',
  'YYYY',
] as const;

const PATTERN_TOKEN_REGEX = new RegExp(`\\{(${PATTERN_TOKENS.join('|')})\\}`, 'g');
const ASCII_TEXT = /^[\x00-\x7f]*$/;
const MAX_COUNTER_DIGITS = 20;
/** Some expressions need longer than a lifetime for certain names. */
const MAX_REGEX_TIME_MS = 1500;

interface NameParts {
  base: string;
  /** Without the dot. */
  extension: string;
}

type RuleStep = (parts: NameParts, item: RenameItem, position: number) => NameParts;

export interface RuleError {
  kind: 'invalidRegex' | 'slowRegex';
  detail?: string;
}

export interface ApplyRulesResult {
  names: string[];
  errors: Map<number, RuleError>;
}

export function createRule(type: RenameRuleType, id: number): RenameRule {
  switch (type) {
    case 'replace':
      return {
        id,
        type,
        target: 'name',
        find: '',
        replacement: '',
        isRegex: false,
        matchCase: false,
      };
    case 'pattern':
      return {
        id,
        type,
        target: 'name',
        pattern: '{name} ({counter})',
        counterStart: 1,
        counterStep: 1,
        counterDigits: 1,
        dateFormat: DATE_FORMATS[0],
      };
    case 'insert':
      return {
        id,
        type,
        target: 'name',
        text: '',
        offset: 0,
        side: 'start',
      };
    case 'remove':
      return {
        id,
        type,
        target: 'name',
        count: 0,
        offset: 0,
        side: 'start',
      };
    case 'case':
      return {
        id,
        type,
        target: 'name',
        letterCase: 'lower',
      };
  }
}

export function hasToken(pattern: string, token: PatternToken): boolean {
  return pattern.includes(`{${token}}`);
}

export function splitName(name: string, isFolder: boolean): NameParts {
  const dotIndex = isFolder ? -1 : name.lastIndexOf('.');

  return dotIndex > 0 && dotIndex < name.length - 1
    ? {
        base: name.slice(0, dotIndex),
        extension: name.slice(dotIndex + 1),
      }
    : {
        base: name,
        extension: '',
      };
}

function joinName({ base, extension }: NameParts): string {
  return extension ? `${base}.${extension}` : base;
}

function toCount(value: unknown): number {
  const count = Math.trunc(Number(value));
  return Number.isFinite(count) ? count : 0;
}

function toDistance(value: unknown): number {
  return Math.max(0, toCount(value));
}

function formatCounter(value: number, digits: number): string {
  const width = Math.min(toDistance(digits), MAX_COUNTER_DIGITS);
  return `${value < 0 ? '-' : ''}${String(Math.abs(value)).padStart(width, '0')}`;
}

let segmenter: Intl.Segmenter | undefined;

/** Splits into what a person sees as characters, so an emoji is never cut in half. */
function toCharacters(text: string): string[] {
  if (ASCII_TEXT.test(text)) {
    return text.split('');
  }

  if (typeof Intl.Segmenter !== 'function') {
    return Array.from(text);
  }

  segmenter ??= new Intl.Segmenter();
  return Array.from(segmenter.segment(text), ({ segment }) => segment);
}

function getStartIndex(length: number, offset: number, side: RuleSide): number {
  const distance = Math.min(toDistance(offset), length);
  return side === 'start' ? distance : length - distance;
}

function insertText(text: string, rule: InsertRule): string {
  const characters = toCharacters(text);
  characters.splice(getStartIndex(characters.length, rule.offset, rule.side), 0, rule.text);
  return characters.join('');
}

function removeText(text: string, rule: RemoveRule): string {
  const characters = toCharacters(text);
  const edge = getStartIndex(characters.length, rule.offset, rule.side);
  const count = toDistance(rule.count);

  if (rule.side === 'start') {
    characters.splice(edge, count);
  }
  else {
    const start = Math.max(0, edge - count);
    characters.splice(start, edge - start);
  }

  return characters.join('');
}

export function changeLetterCase(text: string, letterCase: LetterCase): string {
  switch (letterCase) {
    case 'lower':
      return text.toLowerCase();
    case 'upper':
      return text.toUpperCase();
    case 'title':
      return text.toLowerCase().replace(/(?<![\p{L}\p{M}\p{N}'’])\p{L}/gu, letter => letter.toUpperCase());
    case 'sentence':
      return text.toLowerCase().replace(/\p{L}/u, letter => letter.toUpperCase());
  }
}

function createRegex(rule: ReplaceRule): RegExp {
  const flags = rule.matchCase ? 'g' : 'gi';

  if (!rule.isRegex) {
    return new RegExp(rule.find.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), `${flags}u`);
  }

  try {
    return new RegExp(rule.find, `${flags}u`);
  }
  catch {
    // Without the Unicode mode there are fewer things that count as a mistake, such as "\-".
    return new RegExp(rule.find, flags);
  }
}

function createReplacer(rule: ReplaceRule): (text: string) => string {
  if (!rule.find) {
    return text => text;
  }

  const regex = createRegex(rule);
  return rule.isRegex
    ? text => text.replace(regex, rule.replacement)
    : text => text.replace(regex, () => rule.replacement);
}

function createPatternText(rule: PatternRule) {
  return (parts: NameParts, item: RenameItem, position: number) =>
    rule.pattern.replace(PATTERN_TOKEN_REGEX, (_match, token: PatternToken) => {
      switch (token) {
        case 'name':
          return parts.base;
        case 'ext':
          return parts.extension;
        case 'counter':
          return formatCounter(
            toCount(rule.counterStart) + position * toCount(rule.counterStep),
            rule.counterDigits,
          );
        case 'date':
          return item.modifiedTime > 0 ? dayjs(item.modifiedTime).format(rule.dateFormat) : '';
        case 'folder':
          return getPathLeafName(item.folderPath);
      }
    });
}

function createTextChange(
  rule: RenameRule,
): (text: string, parts: NameParts, item: RenameItem, position: number) => string {
  switch (rule.type) {
    case 'replace':
      return createReplacer(rule);
    case 'insert':
      return text => insertText(text, rule);
    case 'remove':
      return text => removeText(text, rule);
    case 'case':
      return text => changeLetterCase(text, rule.letterCase);

    case 'pattern': {
      const createText = createPatternText(rule);
      return (_text, parts, item, position) => createText(parts, item, position);
    }
  }
}

function createStep(rule: RenameRule): RuleStep {
  const change = createTextChange(rule);

  return (parts, item, position) => {
    switch (rule.target) {
      case 'name':
        return {
          ...parts,
          base: change(parts.base, parts, item, position),
        };
      case 'extension':
        return item.isFolder
          ? parts
          : {
              ...parts,
              extension: change(parts.extension, parts, item, position),
            };
      case 'both':
        return splitName(change(joinName(parts), parts, item, position), item.isFolder);
    }
  };
}

function describeRegexError(error: unknown): string {
  const message = error instanceof Error ? error.message : String(error);
  // Engines repeat the expression in front of the reason.
  return message.replace(/^.*\/[a-z]*:\s*/s, '').replace(/^Invalid regular expression:\s*/, '');
}

/** The rules run from top to bottom, each one on the result of the one before. */
export function applyRules(items: readonly RenameItem[], rules: readonly RenameRule[]): ApplyRulesResult {
  const errors = new Map<number, RuleError>();
  let results = items.map(item => splitName(item.name, item.isFolder));

  for (const rule of rules) {
    let step: RuleStep;

    try {
      step = createStep(rule);
    }
    catch (error) {
      errors.set(rule.id, {
        kind: 'invalidRegex',
        detail: describeRegexError(error),
      });
      continue;
    }

    const isRegex = rule.type === 'replace' && rule.isRegex;
    const startedAt = performance.now();
    const nextResults: NameParts[] = [];

    for (const [position, item] of items.entries()) {
      if (isRegex && performance.now() - startedAt > MAX_REGEX_TIME_MS) {
        errors.set(rule.id, { kind: 'slowRegex' });
        break;
      }

      nextResults.push(step(results[position], item, position));
    }

    if (nextResults.length === items.length) {
      results = nextResults;
    }
  }

  return {
    names: results.map(joinName),
    errors,
  };
}
