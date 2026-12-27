// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import dayjs from 'dayjs';
import dayjsCustomParseFormat from 'dayjs/plugin/customParseFormat';
import dayjsDuration from 'dayjs/plugin/duration';

import 'dayjs/locale/en';
import 'dayjs/locale/ru';
import 'dayjs/locale/es';
import 'dayjs/locale/de';
import 'dayjs/locale/fr';
import 'dayjs/locale/he';
import 'dayjs/locale/hu';
import 'dayjs/locale/hy-am';
import 'dayjs/locale/it';
import 'dayjs/locale/pt';
import 'dayjs/locale/tr';
import 'dayjs/locale/ja';
import 'dayjs/locale/fa';
import 'dayjs/locale/hi';
import 'dayjs/locale/ur';
import 'dayjs/locale/zh-cn';
import 'dayjs/locale/vi';
import 'dayjs/locale/sl';

import { dayjsLocaleMapping, intlLocaleMapping, type AppLocale } from '@/localization/data';
import type { DateTime } from '@/types/user-settings';

dayjs.extend(dayjsCustomParseFormat);
dayjs.extend(dayjsDuration);

const dateTimeFormatters = new Map<string, Intl.DateTimeFormat>();
const localeValidity = new Map<string, boolean>();

export function formatDateTime(date: Date, format: string, locale: AppLocale = 'en'): string {
  if (!date) {
    return '';
  }

  try {
    const dayjsLocale = dayjsLocaleMapping[locale] || 'en';
    return dayjs(date).locale(dayjsLocale).format(format);
  }
  catch {
    return '';
  }
}

function toIntlLocale(appLocale: string): string {
  return intlLocaleMapping[appLocale as AppLocale] ?? appLocale;
}

// WebKitGTK reports "C" as the language under LANG=C and C.UTF-8, and Intl throws on it.
function isValidLocale(locale: string): boolean {
  const knownValidity = localeValidity.get(locale);

  if (knownValidity !== undefined) {
    return knownValidity;
  }

  let isValid = true;

  try {
    Intl.getCanonicalLocales(locale);
  }
  catch {
    isValid = false;
  }

  localeValidity.set(locale, isValid);
  return isValid;
}

export function getNumberFormatLocale(appLocale: string): string {
  const intlLocale = toIntlLocale(appLocale);
  return isValidLocale(intlLocale) ? intlLocale : 'en';
}

export function formatDuration(durationMs: number, appLocale: string): string {
  const locale = getNumberFormatLocale(appLocale);

  function formatUnit(value: number, unit: 'hour' | 'minute' | 'second') {
    return new Intl.NumberFormat(locale, {
      style: 'unit',
      unit,
      unitDisplay: 'short',
      numberingSystem: 'latn',
    }).format(value);
  }

  const totalSeconds = Math.max(1, Math.round(durationMs / 1000));
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor(totalSeconds % 3600 / 60);
  const seconds = totalSeconds % 60;

  return [
    hours > 0 ? formatUnit(hours, 'hour') : '',
    minutes > 0 ? formatUnit(minutes, 'minute') : '',
    seconds > 0 && hours === 0 ? formatUnit(seconds, 'second') : '',
  ].filter(Boolean).join(' ');
}

/** Rounds the time so that the shown estimate does not change with every update. */
export function formatRemainingTime(remainingSeconds: number, appLocale: string): string {
  let step = 5;

  if (remainingSeconds > 10 * 3600) step = 3600;
  else if (remainingSeconds > 3600) step = 5 * 60;
  else if (remainingSeconds > 55) step = 60;

  return formatDuration(Math.max(step, Math.ceil(remainingSeconds / step) * step) * 1000, appLocale);
}

function resolveFormattingLocale(options: DateTime, appLocale: string): string | undefined {
  if (options.autoDetectRegionalFormat) {
    if (typeof navigator === 'undefined' || !navigator.language) {
      return undefined;
    }

    return isValidLocale(navigator.language) ? navigator.language : toIntlLocale(appLocale);
  }

  const code = options.regionalFormat?.code;

  if (code && code.length > 0) {
    return toIntlLocale(code);
  }

  return toIntlLocale(appLocale);
}

function monthToIntlOption(month: DateTime['month']): Intl.DateTimeFormatOptions['month'] {
  if (month === 'numeric') {
    return '2-digit';
  }

  if (month === 'long') {
    return 'long';
  }

  return 'short';
}

function getDateTimeFormatOptionsKey(options: DateTime): string {
  return [
    options.month,
    options.hour12,
    options.properties.showSeconds,
    options.properties.showMilliseconds,
  ].join('|');
}

function getDateTimeFormatter(
  locale: string | undefined,
  options: Intl.DateTimeFormatOptions,
  key: string,
): Intl.DateTimeFormat {
  const cacheKey = `${locale ?? 'auto'}|${key}`;
  const existingFormatter = dateTimeFormatters.get(cacheKey);

  if (existingFormatter) {
    return existingFormatter;
  }

  const formatter = new Intl.DateTimeFormat(locale, options);
  dateTimeFormatters.set(cacheKey, formatter);
  return formatter;
}

export function isSameLocalCalendarDay(left: Date, right: Date): boolean {
  return (
    left.getFullYear() === right.getFullYear()
    && left.getMonth() === right.getMonth()
    && left.getDate() === right.getDate()
  );
}

export function isPreviousLocalCalendarDay(candidate: Date, reference: Date): boolean {
  const yesterday = new Date(reference);
  yesterday.setDate(yesterday.getDate() - 1);
  return isSameLocalCalendarDay(candidate, yesterday);
}

export function formatTimeOnly(
  date: Date,
  options: DateTime,
  appLocale: string,
): string {
  try {
    const localeTag = resolveFormattingLocale(options, appLocale);

    const formatOptions: Intl.DateTimeFormatOptions & { fractionalSecondDigits?: number } = {
      hour: 'numeric',
      minute: 'numeric',
      hour12: options.hour12,
    };

    if (options.properties.showSeconds || options.properties.showMilliseconds) {
      formatOptions.second = 'numeric';
    }

    if (options.properties.showMilliseconds) {
      formatOptions.fractionalSecondDigits = 3;
    }

    return getDateTimeFormatter(
      localeTag,
      formatOptions,
      `time|${getDateTimeFormatOptionsKey(options)}`,
    ).format(date);
  }
  catch {
    return '';
  }
}

export function formatDateTimeDisplay(
  date: Date,
  options: DateTime,
  appLocale: string,
  includeTimePart = true,
): string {
  try {
    const localeTag = resolveFormattingLocale(options, appLocale);

    if (!includeTimePart) {
      const formatOptions: Intl.DateTimeFormatOptions = {
        year: 'numeric',
        month: monthToIntlOption(options.month),
        day: 'numeric',
      };

      return getDateTimeFormatter(
        localeTag,
        formatOptions,
        `date|${getDateTimeFormatOptionsKey(options)}`,
      ).format(date);
    }

    const formatOptions: Intl.DateTimeFormatOptions & { fractionalSecondDigits?: 1 | 2 | 3 } = {
      year: 'numeric',
      month: monthToIntlOption(options.month),
      day: 'numeric',
      hour: 'numeric',
      minute: 'numeric',
      hour12: options.hour12,
    };

    if (options.properties.showSeconds || options.properties.showMilliseconds) {
      formatOptions.second = 'numeric';
    }

    if (options.properties.showMilliseconds) {
      formatOptions.fractionalSecondDigits = 3;
    }

    return getDateTimeFormatter(
      localeTag,
      formatOptions,
      `date-time|${getDateTimeFormatOptionsKey(options)}`,
    ).format(date);
  }
  catch {
    return '';
  }
}

export function toLocalTime(date: Date, options: DateTime, appLocale: string): string {
  return formatDateTimeDisplay(date, options, appLocale);
}
