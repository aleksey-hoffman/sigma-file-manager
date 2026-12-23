// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { formatAppVersionInfo } from '@/modules/settings/utils/app-version-info';

const windowsInstall = {
  appVersion: '2.3.0',
  os: 'windows',
  osVersion: '10.0.26100',
  arch: 'x64',
  updatesManagedExternally: false,
  isPortable: false,
} as const;

describe('formatAppVersionInfo', () => {
  it('omits the installation type for a regular installation', () => {
    expect(formatAppVersionInfo(windowsInstall))
      .toBe('Sigma File Manager v2.3.0, Windows 10.0.26100 (x64)');
  });

  it('names the package source when updates are managed externally', () => {
    expect(formatAppVersionInfo({
      ...windowsInstall,
      updatesManagedExternally: true,
    })).toBe('Sigma File Manager v2.3.0, Windows 10.0.26100 (x64), Microsoft Store');

    expect(formatAppVersionInfo({
      ...windowsInstall,
      os: 'linux',
      osVersion: '24.4',
      updatesManagedExternally: true,
    })).toBe('Sigma File Manager v2.3.0, Linux (x64), Snap or Flatpak');
  });

  it('marks portable installations', () => {
    expect(formatAppVersionInfo({
      ...windowsInstall,
      isPortable: true,
    })).toBe('Sigma File Manager v2.3.0, Windows 10.0.26100 (x64), portable');
  });
});
