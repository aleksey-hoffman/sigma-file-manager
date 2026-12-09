// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';

type MessageTree = { [key: string]: string | MessageTree };

const messagesDirectory = path.join(
  path.dirname(fileURLToPath(import.meta.url)),
  '../messages',
);

const localeFiles = fs.readdirSync(messagesDirectory).filter(fileName => fileName.endsWith('.json'));
const pluralFormCountOverrides: Record<string, number> = {
  sl: 5,
};

function readLocale(localeFile: string): MessageTree {
  return JSON.parse(fs.readFileSync(path.join(messagesDirectory, localeFile), 'utf8'));
}

function flattenMessages(tree: MessageTree, prefix = '', result: Record<string, string> = {}) {
  for (const [key, value] of Object.entries(tree)) {
    const fullKey = prefix ? `${prefix}.${key}` : key;

    if (typeof value === 'string') {
      result[fullKey] = value;
    }
    else {
      flattenMessages(value, fullKey, result);
    }
  }

  return result;
}

function removeLiterals(message: string) {
  return message.replace(/\{'[^']*'\}/g, '');
}

function getPluralFormCount(message: string) {
  return removeLiterals(message).split('|').length;
}

function getPlaceholders(message: string) {
  const placeholderNames = [...removeLiterals(message).matchAll(/\{(\w+)\}/g)].map(match => match[1]);
  return [...new Set(placeholderNames)].sort();
}

const englishMessages = flattenMessages(readLocale('en.json'));
const englishPluralKeys = Object.keys(englishMessages).filter(key => getPluralFormCount(englishMessages[key]) > 1);

describe('localization messages json', () => {
  it('parses every locale file as valid json', () => {
    expect(localeFiles.length).toBeGreaterThan(0);

    for (const localeFile of localeFiles) {
      const fileContents = fs.readFileSync(path.join(messagesDirectory, localeFile), 'utf8');

      expect(() => JSON.parse(fileContents)).not.toThrow();
    }
  });

  it.each(localeFiles)('%s has the same keys as en.json', (localeFile) => {
    const localeKeys = Object.keys(flattenMessages(readLocale(localeFile))).sort();

    expect(localeKeys).toEqual(Object.keys(englishMessages).sort());
  });

  it.each(localeFiles)('%s uses the same placeholders as en.json', (localeFile) => {
    const localeMessages = flattenMessages(readLocale(localeFile));
    const mismatchedKeys = Object.keys(englishMessages).filter(key => (
      key in localeMessages
      && getPlaceholders(localeMessages[key]).join() !== getPlaceholders(englishMessages[key]).join()
    ));

    expect(mismatchedKeys).toEqual([]);
  });

  it.each(localeFiles)('%s has the expected number of plural forms', (localeFile) => {
    const locale = localeFile.replace('.json', '');
    const expectedFormCount = pluralFormCountOverrides[locale] ?? 4;
    const localeMessages = flattenMessages(readLocale(localeFile));
    const mismatchedKeys = englishPluralKeys.filter(key => getPluralFormCount(localeMessages[key] ?? '') !== expectedFormCount);

    expect(mismatchedKeys).toEqual([]);
  });

  it.each(localeFiles)('%s only links to existing keys', (localeFile) => {
    const localeMessages = flattenMessages(readLocale(localeFile));
    const brokenLinks = Object.values(localeMessages)
      .flatMap(message => [...message.matchAll(/@:([\w.]+)/g)].map(match => match[1]))
      .filter(linkedKey => !(linkedKey in localeMessages));

    expect(brokenLinks).toEqual([]);
  });

  it('has every key that source files pass to t() as a literal', () => {
    const sourceDirectory = path.join(messagesDirectory, '../..');
    const sourceFiles = (fs.readdirSync(sourceDirectory, { recursive: true }) as string[])
      .filter(filePath => /\.(vue|ts)$/.test(filePath) && !/__tests__|\.test\.ts$/.test(filePath));
    const missingKeys = sourceFiles.flatMap((filePath) => {
      const source = fs.readFileSync(path.join(sourceDirectory, filePath), 'utf8');

      return [...source.matchAll(/(?<![\w$.])(?:\$t|t|te|global\.t)\(\s*'([a-zA-Z]\w*(?:\.\w+)*)'/g)]
        .map(match => match[1])
        .filter(key => !(key in englishMessages))
        .map(key => `${filePath}: ${key}`);
    });

    expect(missingKeys).toEqual([]);
  });
});
