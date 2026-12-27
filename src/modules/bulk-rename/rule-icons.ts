// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  BracesIcon,
  CaseUpperIcon,
  DeleteIcon,
  ReplaceIcon,
  TextCursorInputIcon,
} from '@lucide/vue';
import type { Component } from 'vue';
import type { RenameRuleType } from './types';

export const RULE_ICONS: Record<RenameRuleType, Component> = {
  replace: ReplaceIcon,
  pattern: BracesIcon,
  insert: TextCursorInputIcon,
  remove: DeleteIcon,
  case: CaseUpperIcon,
};
