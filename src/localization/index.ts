// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { createI18n } from 'vue-i18n';
import { englishMessages, loadLocaleMessages } from './data';
import { pluralRules } from './plural-rules';

export const i18n = createI18n({
  locale: 'en',
  legacy: false,
  messages: { en: englishMessages },
  pluralRules,
});

const localesWithAppMessages = new Set<string>(['en']);
let latestRequestedLocale = '';

export async function activateLocale(locale: string): Promise<boolean> {
  latestRequestedLocale = locale;

  if (!localesWithAppMessages.has(locale)) {
    const localeMessages = await loadLocaleMessages(locale);

    if (localeMessages && !localesWithAppMessages.has(locale)) {
      i18n.global.mergeLocaleMessage(locale, localeMessages);
      localesWithAppMessages.add(locale);
    }
  }

  if (locale !== latestRequestedLocale) {
    return false;
  }

  i18n.global.locale.value = locale as typeof i18n.global.locale.value;
  return true;
}
