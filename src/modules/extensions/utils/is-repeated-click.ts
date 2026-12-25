// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

/** Starting an install puts Cancel under the pointer, so a double click would start and cancel it. */
export function isRepeatedClick(event: MouseEvent): boolean {
  return event.detail > 1;
}
