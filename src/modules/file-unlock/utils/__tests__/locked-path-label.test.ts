// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import { lockedPathLabel } from '@/modules/file-unlock/utils/locked-path-label';

describe('lockedPathLabel', () => {
  it('shows the selected item by its name', () => {
    expect(lockedPathLabel('C:/Users/Ann/report.docx', ['C:/Users/Ann/report.docx'], true)).toBe('report.docx');
    expect(lockedPathLabel('/home/ann/projects/', ['/home/ann/projects'], false)).toBe('projects');
  });

  it('shows paths inside a selected folder relative to it', () => {
    expect(lockedPathLabel('C:/Projects\\app\\target\\app.exe', ['C:/Projects'], true))
      .toBe('Projects/app/target/app.exe');
    expect(lockedPathLabel('c:/projects/app/Cargo.lock', ['C:/Projects/'], true))
      .toBe('Projects/app/Cargo.lock');
  });

  it('keeps case-sensitive paths apart on case-sensitive systems', () => {
    expect(lockedPathLabel('/home/ann/Projects/a.txt', ['/home/ann/projects'], false))
      .toBe('/home/ann/Projects/a.txt');
  });

  it('does not treat a sibling with a longer name as inside the folder', () => {
    expect(lockedPathLabel('D:/Photos-old/a.jpg', ['D:/Photos'], true)).toBe('D:/Photos-old/a.jpg');
  });

  it('shows paths inside a drive root relative to the drive', () => {
    expect(lockedPathLabel('E:/DCIM/a.jpg', ['E:/'], true)).toBe('E:/DCIM/a.jpg');
  });
});
