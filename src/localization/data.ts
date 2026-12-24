// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { shallowRef } from 'vue';
import en from './messages/en.json';
import type { LocalizationLanguage } from '@/types/user-settings';

export type LocaleMessages = typeof en;

const localeMessageLoaders = import.meta.glob<LocaleMessages>(
  ['./messages/*.json', '!./messages/en.json'],
  { import: 'default' },
);
const pendingLocaleMessageLoads = new Map<string, Promise<LocaleMessages | undefined>>();

export const englishMessages = en;

export const loadedLocaleMessages = shallowRef<Record<string, LocaleMessages>>({ en });

export function loadLocaleMessages(locale: string): Promise<LocaleMessages | undefined> {
  const loadedMessages = loadedLocaleMessages.value[locale];

  if (loadedMessages) {
    return Promise.resolve(loadedMessages);
  }

  const pendingLoad = pendingLocaleMessageLoads.get(locale);

  if (pendingLoad) {
    return pendingLoad;
  }

  const loader = localeMessageLoaders[`./messages/${locale}.json`];

  if (!loader) {
    return Promise.resolve(undefined);
  }

  const localeMessageLoad = loader()
    .then((localeMessages) => {
      loadedLocaleMessages.value = {
        ...loadedLocaleMessages.value,
        [locale]: localeMessages,
      };
      return localeMessages;
    })
    .catch((loadError: unknown) => {
      console.error(`Failed to load the "${locale}" translation:`, loadError);
      return undefined;
    })
    .finally(() => {
      pendingLocaleMessageLoads.delete(locale);
    });

  pendingLocaleMessageLoads.set(locale, localeMessageLoad);
  return localeMessageLoad;
}

export async function loadAllLocaleMessages(): Promise<void> {
  await Promise.all(languages.map(language => loadLocaleMessages(language.locale)));
}

export const languages: LocalizationLanguage[] = [
  {
    name: 'English',
    locale: 'en',
    isHumanReviewed: true,
    isRtl: false,
  },
  {
    name: 'Русский',
    locale: 'ru',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'Español',
    locale: 'es',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'Deutsch',
    locale: 'de',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'Français',
    locale: 'fr',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'Italiano',
    locale: 'it',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'Português',
    locale: 'pt',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'Slovenščina',
    locale: 'sl',
    isHumanReviewed: true,
    isRtl: false,
  },
  {
    name: 'Magyar',
    locale: 'hu',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'Türkçe',
    locale: 'tr',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: '日本語 (nihongo)',
    locale: 'ja',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'فارسى (fārsī)',
    locale: 'fa',
    isHumanReviewed: false,
    isRtl: true,
  },
  {
    name: '中文 (zhōngwén)',
    locale: 'ch',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'Tiếng Việt (Vietnamese)',
    locale: 'vi',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'हिन्दी',
    locale: 'hi',
    isHumanReviewed: false,
    isRtl: false,
  },
  {
    name: 'اردو',
    locale: 'ur',
    isHumanReviewed: false,
    isRtl: true,
  },
  {
    name: 'עברית',
    locale: 'he',
    isHumanReviewed: true,
    isRtl: true,
  },
  {
    name: 'Հայերեն',
    locale: 'hy',
    isHumanReviewed: true,
    isRtl: false,
  },
] as const;

export function getLanguage(locale: string) {
  return languages.find(item => item.locale === locale);
}

export type AppLocale = (typeof languages)[number]['locale'];

export const dayjsLocaleMapping: Record<AppLocale, string> = {
  en: 'en',
  ru: 'ru',
  es: 'es',
  de: 'de',
  fr: 'fr',
  tr: 'tr',
  ja: 'ja',
  fa: 'fa',
  ch: 'zh-cn',
  vi: 'vi',
  it: 'it',
  pt: 'pt',
  sl: 'sl',
  hi: 'hi',
  ur: 'ur',
  he: 'he',
  hy: 'hy-am',
  hu: 'hu',
};

export const intlLocaleMapping: Record<AppLocale, string> = {
  en: 'en',
  ru: 'ru',
  es: 'es',
  de: 'de',
  fr: 'fr',
  tr: 'tr',
  ja: 'ja',
  fa: 'fa',
  ch: 'zh-CN',
  vi: 'vi',
  it: 'it',
  pt: 'pt',
  sl: 'sl',
  hi: 'hi-IN',
  ur: 'ur-PK',
  he: 'he-IL',
  hy: 'hy-AM',
  hu: 'hu',
};
