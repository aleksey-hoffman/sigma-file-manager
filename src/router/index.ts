// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { createRouter, createWebHistory } from 'vue-router';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { markNavigatorLayoutResetPending } from '@/modules/navigator/components/info-panel/composables/use-info-panel-layout';
import { isFileDialogWindowLabel } from '@/modules/file-dialog/api';
import {
  routes, quickViewRoute, printViewRoute, extensionPageRoute, fileDialogRoute,
} from './routes';

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [...routes, extensionPageRoute, quickViewRoute, printViewRoute, fileDialogRoute],
});

router.beforeEach((to, from) => {
  if (to.name === 'file-dialog' && !isFileDialogWindowLabel(getCurrentWebviewWindow().label)) {
    return { name: 'home' };
  }

  // A picker window shows only the file dialog. Quick Access, page shortcuts and "Open in new tab"
  // would otherwise replace it with the navigator or another page.
  if (from.name === 'file-dialog' && to.name !== 'file-dialog') {
    if (isFileDialogWindowLabel(getCurrentWebviewWindow().label)) {
      return false;
    }
  }

  if (to.name === 'navigator' && from.name === 'extension-page') {
    markNavigatorLayoutResetPending();
  }
});

export default router;
