// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import HomePage from '@/modules/home/pages/home.vue';
import {
  BlocksIcon, FolderClosedIcon, HomeIcon, BookmarkIcon, SettingsIcon, XIcon,
} from '@lucide/vue';
import type { RouteRecordRaw } from 'vue-router';

export function loadNavigatorRoute() {
  return import('@/modules/navigator/pages/navigator.vue');
}

export const quickViewRoute: RouteRecordRaw = {
  path: '/quick-view',
  name: 'quick-view',
  component: () => import('@/modules/quick-view/pages/quick-view.vue'),
  meta: { layout: 'quick-view' },
};

export const printViewRoute: RouteRecordRaw = {
  path: '/print-view',
  name: 'print-view',
  component: () => import('@/modules/print-view/pages/print-view.vue'),
  meta: { layout: 'quick-view' },
};

export const fileDialogRoute: RouteRecordRaw = {
  path: '/file-dialog',
  name: 'file-dialog',
  component: () => import('@/modules/file-dialog/pages/file-dialog.vue'),
  meta: { layout: 'file-dialog' },
};

export const extensionPageRoute: RouteRecordRaw = {
  path: '/extension/:fullPageId',
  name: 'extension-page',
  component: () => import('@/modules/extensions/pages/extension-page.vue'),
  meta: { keepAlive: true },
};

export const routes: Array<RouteRecordRaw & { icon: typeof XIcon }> = [
  {
    path: '/',
    name: 'home',
    icon: HomeIcon,
    component: HomePage,
  },
  {
    path: '/navigator',
    name: 'navigator',
    icon: FolderClosedIcon,
    component: loadNavigatorRoute,
  },
  {
    path: '/dashboard',
    name: 'dashboard',
    icon: BookmarkIcon,
    component: () => import('@/modules/dashboard/pages/dashboard.vue'),
  },
  {
    path: '/settings',
    name: 'settings',
    icon: SettingsIcon,
    component: () => import('@/modules/settings/pages/settings.vue'),
  },
  {
    path: '/extensions',
    name: 'extensions',
    icon: BlocksIcon,
    component: () => import('@/modules/extensions/pages/extensions.vue'),
  },
];
