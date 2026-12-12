// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

const IN_USE_OS_ERROR_CODES = new Set([
  16,
  26,
  32,
  33,
  1224,
]);

const IN_USE_HRESULTS = new Set([
  0x80070020,
  0x80070021,
  0x800704C8,
  0x80270027,
  0x80270028,
]);

const ACCESS_DENIED_OS_ERROR_CODE = 5;
const ACCESS_DENIED_HRESULT = 0x80070005;

function osErrorCodes(error: string): number[] {
  return [...error.matchAll(/\(os error (\d+)\)/g)].map(match => Number(match[1]));
}

function hresults(error: string): number[] {
  return [...error.matchAll(/0x([0-9a-f]{8})\b/gi)].map(match => Number.parseInt(match[1], 16));
}

// Error text is localized by the system, so only the codes are checked
export function isFileInUseError(error: string | null | undefined): boolean {
  if (!error) {
    return false;
  }

  return osErrorCodes(error).some(code => IN_USE_OS_ERROR_CODES.has(code))
    || hresults(error).some(code => IN_USE_HRESULTS.has(code));
}

export function isAccessDeniedError(error: string | null | undefined): boolean {
  if (!error) {
    return false;
  }

  return osErrorCodes(error).includes(ACCESS_DENIED_OS_ERROR_CODE)
    || hresults(error).includes(ACCESS_DENIED_HRESULT);
}
