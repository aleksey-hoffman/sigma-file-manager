// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import fs from 'node:fs';
import path from 'node:path';
import type { Plugin, ResolvedConfig } from 'vite';
import {
  getBundledMediaDirectories,
  getMediaDirectory,
  getNewestMediaPaths,
} from '../modules/changelog/utils/changelog-media';
import { parseChangelog } from '../modules/changelog/utils/parse-changelog';

const CHANGELOG_ASSETS_DIRECTORY = 'changelog/assets';

export function removeOldChangelogMedia(outputDirectory: string, changelogMarkdown: string) {
  const releases = parseChangelog(changelogMarkdown);
  const bundledDirectories = getBundledMediaDirectories(releases);
  const outputMediaPaths = fs
    .readdirSync(path.join(outputDirectory, CHANGELOG_ASSETS_DIRECTORY), {
      recursive: true,
      withFileTypes: true,
    })
    .filter(entry => entry.isFile())
    .map(entry => path.relative(outputDirectory, path.join(entry.parentPath, entry.name)).replaceAll(path.sep, '/'));
  const missingMediaPaths = getNewestMediaPaths(releases).filter(mediaPath => !outputMediaPaths.includes(mediaPath));

  if (missingMediaPaths.length > 0) {
    throw new Error(`CHANGELOG.md refers to missing media files: ${missingMediaPaths.join(', ')}`);
  }

  for (const directory of new Set(outputMediaPaths.map(getMediaDirectory))) {
    if (!bundledDirectories.has(directory)) {
      fs.rmSync(path.join(outputDirectory, directory), {
        recursive: true,
        force: true,
      });
    }
  }
}

export function bundleNewestChangelogMedia(): Plugin {
  let resolvedConfig: ResolvedConfig;

  return {
    name: 'bundle-newest-changelog-media',
    apply: 'build',
    configResolved(config) {
      resolvedConfig = config;
    },
    writeBundle() {
      removeOldChangelogMedia(
        path.resolve(resolvedConfig.root, resolvedConfig.build.outDir),
        fs.readFileSync(path.join(resolvedConfig.root, 'CHANGELOG.md'), 'utf8'),
      );
    },
  };
}
