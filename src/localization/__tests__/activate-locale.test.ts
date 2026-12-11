// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it, vi } from 'vitest';
import en from '../messages/en.json';

const pendingLoads = new Map<string, (messages: typeof en) => void>();

vi.mock('../data', () => ({
  englishMessages: en,
  loadLocaleMessages: (locale: string) => new Promise((resolve) => {
    pendingLoads.set(locale, resolve);
  }),
}));

describe('activateLocale', () => {
  it('keeps the last requested locale when an earlier load finishes later', async () => {
    const { activateLocale, i18n } = await import('../index');

    const germanActivation = activateLocale('de');
    const frenchActivation = activateLocale('fr');

    pendingLoads.get('fr')?.(en);
    expect(await frenchActivation).toBe(true);

    pendingLoads.get('de')?.(en);
    expect(await germanActivation).toBe(false);

    expect(i18n.global.locale.value).toBe('fr');
  });
});
