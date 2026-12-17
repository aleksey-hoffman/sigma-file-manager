// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

function ru(choice: number, choicesLength: number) {
  if (choice === 0) {
    return 0;
  }

  const lastDigit = choice % 10;
  const lastTwoDigits = choice % 100;
  const isTeen = lastTwoDigits >= 11 && lastTwoDigits <= 14;

  if (!isTeen && lastDigit === 1) {
    return 1;
  }

  if (!isTeen && lastDigit >= 2 && lastDigit <= 4) {
    return 2;
  }

  return choicesLength < 4 ? 2 : 3;
}

function sl(choice: number, choicesLength: number) {
  if (choicesLength < 5) {
    return ru(choice, choicesLength);
  }

  if (choice === 0) {
    return 0;
  }

  const lastTwoDigits = choice % 100;

  if (lastTwoDigits === 1) {
    return 1;
  }

  if (lastTwoDigits === 2) {
    return 2;
  }

  if (lastTwoDigits === 3 || lastTwoDigits === 4) {
    return 3;
  }

  return 4;
}

export const pluralRules = {
  ru,
  sl,
};
