// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import type { RenameItem, RenameRule, RenameRuleType } from '../../types';
import { applyRules, changeLetterCase, createRule, splitName } from '../rename-rules';

function item(name: string, overrides: Partial<RenameItem> = {}): RenameItem {
  return {
    path: `/photos/trip/${name}`,
    name,
    folderPath: '/photos/trip',
    isFolder: false,
    modifiedTime: new Date(2024, 4, 9, 13, 5, 7).getTime(),
    ...overrides,
  };
}

function rule<T extends RenameRuleType>(
  type: T,
  overrides: Partial<Extract<RenameRule, { type: T }>> = {},
): RenameRule {
  return {
    ...createRule(type, 1),
    ...overrides,
  } as RenameRule;
}

function rename(names: string[], ...rules: RenameRule[]): string[] {
  return applyRules(names.map(name => item(name)), rules).names;
}

describe('splitName', () => {
  it('keeps names that only look like an extension whole', () => {
    expect(splitName('.gitignore', false).extension).toBe('');
    expect(splitName('name.', false).extension).toBe('');
    expect(splitName('v1.2', true)).toEqual({
      base: 'v1.2',
      extension: '',
    });
    expect(splitName('archive.tar.gz', false)).toEqual({
      base: 'archive.tar',
      extension: 'gz',
    });
  });
});

describe('replace', () => {
  it('takes the text literally and ignores the case by default', () => {
    expect(rename(['IMG (1).jpg', 'img (1).png'], rule('replace', {
      find: 'img (1)',
      replacement: '$1&',
    }))).toEqual(['$1&.jpg', '$1&.png']);
  });

  it('can match the case', () => {
    expect(rename(['aA.txt'], rule('replace', {
      find: 'a',
      replacement: 'b',
      matchCase: true,
    }))).toEqual(['bA.txt']);
  });

  it('supports numbered and named groups', () => {
    expect(rename(['2024-05 trip.jpg'], rule('replace', {
      find: '(\\d+)-(?<month>\\d+)',
      replacement: '$<month>.$1',
      isRegex: true,
    }))).toEqual(['05.2024 trip.jpg']);
  });

  it('changes only the part that it applies to', () => {
    const change = {
      find: 'jpg',
      replacement: 'png',
    };

    expect(rename(['jpg.jpg'], rule('replace', change))).toEqual(['png.jpg']);
    expect(rename(['jpg.jpg'], rule('replace', {
      ...change,
      target: 'extension',
    }))).toEqual(['jpg.png']);
    expect(rename(['jpg.jpg'], rule('replace', {
      ...change,
      target: 'both',
    }))).toEqual(['png.png']);
  });

  it('explains an invalid expression and leaves the names alone', () => {
    const { names, errors } = applyRules([item('a.txt')], [rule('replace', {
      find: '(',
      isRegex: true,
    })]);

    expect(names).toEqual(['a.txt']);
    expect(errors.get(1)?.kind).toBe('invalidRegex');
    expect(errors.get(1)?.detail).toBeTruthy();
    expect(errors.get(1)?.detail).not.toContain('Invalid regular expression');
  });
});

describe('pattern', () => {
  it('fills in all tokens', () => {
    expect(rename(['a.jpg', 'b.jpg'], rule('pattern', {
      pattern: '{folder}_{date}_{counter}_{name}_{ext}',
      counterStart: 8,
      counterStep: 2,
      counterDigits: 2,
    }))).toEqual(['trip_2024-05-09_08_a_jpg.jpg', 'trip_2024-05-09_10_b_jpg.jpg']);
  });

  it('keeps unknown tokens and survives cleared number fields', () => {
    expect(rename(['a.jpg'], rule('pattern', {
      pattern: '{what}{counter}',
      counterStart: '' as unknown as number,
      counterDigits: '' as unknown as number,
    }))).toEqual(['{what}0.jpg']);
  });
});

describe('insert and remove', () => {
  it('counts from both ends', () => {
    expect(rename(['abcd.txt'], rule('insert', {
      text: '-',
      offset: 1,
    }))).toEqual(['a-bcd.txt']);
    expect(rename(['abcd.txt'], rule('insert', {
      text: '-',
      offset: 1,
      side: 'end',
    }))).toEqual(['abc-d.txt']);
    expect(rename(['abcd.txt'], rule('remove', {
      count: 2,
      offset: 1,
    }))).toEqual(['ad.txt']);
    expect(rename(['abcd.txt'], rule('remove', {
      count: 9,
      offset: 1,
      side: 'end',
    }))).toEqual(['d.txt']);
  });

  it('does not cut an emoji in half', () => {
    expect(rename(['👨‍👩‍👧x.txt'], rule('remove', { count: 1 }))).toEqual(['x.txt']);
  });
});

describe('changeLetterCase', () => {
  it('knows words with apostrophes and accents', () => {
    expect(changeLetterCase('don\'t STOP élan', 'title')).toBe('Don\'t Stop Élan');
    expect(changeLetterCase('01 HELLO World', 'sentence')).toBe('01 Hello world');
  });
});

describe('applyRules', () => {
  it('runs each rule on the result of the one before', () => {
    expect(rename(
      ['IMG_1.JPG'],
      rule('replace', {
        find: 'img_',
        replacement: 'Trip ',
      }),
      rule('case', {
        letterCase: 'lower',
        target: 'both',
      }),
    )).toEqual(['trip 1.jpg']);
  });

  it('does not touch the extension of a folder', () => {
    const folder = item('v1.JPG', { isFolder: true });
    expect(applyRules([folder], [rule('case', { target: 'extension' })]).names).toEqual(['v1.JPG']);
    expect(applyRules([folder], [rule('case')]).names).toEqual(['v1.jpg']);
  });
});
