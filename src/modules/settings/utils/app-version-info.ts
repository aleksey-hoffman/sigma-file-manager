// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { PlatformOS } from '@/types/extension';

interface AppVersionInfo {
  appVersion: string;
  os: PlatformOS;
  osVersion: string;
  arch: string;
  updatesManagedExternally: boolean;
  isPortable: boolean;
}

const osNames: Record<PlatformOS, string> = {
  windows: 'Windows',
  macos: 'macOS',
  linux: 'Linux',
};

function getInstallationType(info: AppVersionInfo): string | null {
  if (info.updatesManagedExternally) {
    return info.os === 'windows' ? 'Microsoft Store' : 'Snap or Flatpak';
  }

  return info.isPortable ? 'portable' : null;
}

function getOsLabel(info: AppVersionInfo): string {
  // On Linux the version belongs to the distribution, or to the Snap/Flatpak runtime, and means nothing without its name.
  const label = info.os === 'linux' ? osNames.linux : `${osNames[info.os]} ${info.osVersion}`;
  return `${label} (${info.arch})`;
}

export function formatAppVersionInfo(info: AppVersionInfo): string {
  return [
    `Sigma File Manager v${info.appVersion}`,
    getOsLabel(info),
    getInstallationType(info),
  ].filter(Boolean).join(', ');
}
