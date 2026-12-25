// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

// @vitest-environment node

import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {
  afterEach, beforeEach, describe, expect, it,
} from 'vitest';
import { removeOldChangelogMedia } from '../bundle-newest-changelog-media';

const OLD_RELEASES = `
## [2.0.0-beta.3] - April 2026

**Summary:** Images.

- [Extensions](#extensions)

### Extensions

![extensions](./public/changelog/assets/beta-3/extensions.jpg)

---

## [2.0.0-beta.1] - February 2026

**Summary:** Video.

### Drag and drop

<video width="100%" mute autoplay loop controls src="./public/changelog/assets/beta-1/drag-and-drop.mp4"></video>
`;

const PATCH_RELEASE = `
## [2.0.1] - May 2026

**Summary:** Fixes.

### Bug Fixes

- Fixed a crash;
`;

const UNRELEASED = `
## [2.1.0] - Unreleased

**Summary:** Printing.

### Printing

![printing](./public/changelog/assets/2.1.0/printing.webp)
`;

let outputDirectory: string;

function addMedia(...mediaPaths: string[]) {
  for (const mediaPath of mediaPaths) {
    const filePath = path.join(outputDirectory, 'changelog/assets', mediaPath);
    fs.mkdirSync(path.dirname(filePath), { recursive: true });
    fs.writeFileSync(filePath, '');
  }
}

function getOutputDirectories() {
  return fs.readdirSync(path.join(outputDirectory, 'changelog/assets'));
}

describe('bundled changelog media', () => {
  beforeEach(() => {
    outputDirectory = fs.mkdtempSync(path.join(os.tmpdir(), 'changelog-media-'));
    addMedia('beta-1/drag-and-drop.mp4', 'beta-3/extensions.jpg', '2.1.0/printing.webp');
    fs.mkdirSync(path.join(outputDirectory, 'changelog/de'));
  });

  afterEach(() => {
    fs.rmSync(outputDirectory, {
      recursive: true,
      force: true,
    });
  });

  it('keeps the media of an unreleased entry that is already in the changelog', () => {
    removeOldChangelogMedia(outputDirectory, UNRELEASED + PATCH_RELEASE + OLD_RELEASES);

    expect(getOutputDirectories()).toEqual(['2.1.0']);
    expect(fs.existsSync(path.join(outputDirectory, 'changelog/de'))).toBe(true);
  });

  it('keeps the media of the previous release when the newest one has none', () => {
    removeOldChangelogMedia(outputDirectory, PATCH_RELEASE + OLD_RELEASES);

    expect(getOutputDirectories()).toEqual(['beta-3']);
  });

  it('rejects a newest release that refers to a missing file', () => {
    const changelog = UNRELEASED.replace('printing.webp', 'Printing.webp') + OLD_RELEASES;

    expect(() => removeOldChangelogMedia(outputDirectory, changelog))
      .toThrow('changelog/assets/2.1.0/Printing.webp');
  });
});
