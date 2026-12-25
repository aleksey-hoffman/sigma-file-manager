// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export interface ReleaseFeature {
  title: string;
  description: string;
}

export interface Release {
  version: string;
  date: string;
  summary: string;
  contents: string;
  features: ReleaseFeature[];
}

export function parseChangelog(markdown: string): Release[] {
  const releases: Release[] = [];
  const releasePattern = /^## \[([^\]]+)\] - (.+)$/gm;
  const releaseMatches = [...markdown.matchAll(releasePattern)];

  for (let releaseIndex = 0; releaseIndex < releaseMatches.length; releaseIndex++) {
    const match = releaseMatches[releaseIndex];
    const version = match[1];
    const date = match[2];
    const startIndex = match.index! + match[0].length;
    const endIndex = releaseMatches[releaseIndex + 1]?.index ?? markdown.length;
    const releaseContent = markdown.slice(startIndex, endIndex).trim();

    const lines = releaseContent.split('\n');
    let summary = '';
    const contents: string[] = [];
    const features: ReleaseFeature[] = [];

    let currentFeatureTitle = '';
    let currentFeatureContent: string[] = [];

    for (const line of lines) {
      const trimmedLine = line.trim();

      if (trimmedLine === '---') {
        continue;
      }

      const featureMatch = trimmedLine.match(/^### (.+)$/);

      if (featureMatch) {
        if (currentFeatureTitle) {
          features.push(parseFeature(currentFeatureTitle, currentFeatureContent.join('\n')));
        }

        currentFeatureTitle = featureMatch[1];
        currentFeatureContent = [];
        continue;
      }

      if (currentFeatureTitle) {
        if (trimmedLine) {
          currentFeatureContent.push(/^\s*-\s/.test(line) ? line : trimmedLine);
        }
      }
      else if (trimmedLine && !summary) {
        summary = trimmedLine;
      }
      else if (trimmedLine) {
        contents.push(/^\s*-\s/.test(line) ? line : trimmedLine);
      }
    }

    if (currentFeatureTitle) {
      features.push(parseFeature(currentFeatureTitle, currentFeatureContent.join('\n')));
    }

    releases.push({
      version,
      date,
      summary,
      contents: contents.join('\n'),
      features,
    });
  }

  return releases;
}

function parseFeature(title: string, content: string): ReleaseFeature {
  return {
    title,
    description: content,
  };
}
