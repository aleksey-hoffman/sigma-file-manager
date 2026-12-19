// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const cwd = fileURLToPath(new URL('../', import.meta.url));

function gitPaths(...args) {
  return execFileSync('git', args, { cwd, encoding: 'utf8' }).split('\0').filter(Boolean);
}

const changed = new Set([
  ...gitPaths('diff', '--name-only', '-z', 'HEAD', '--'),
  ...gitPaths('ls-files', '--others', '--exclude-standard', '-z'),
]);
const files = [...changed].filter(file => !file.startsWith('.'));
const frontend = files.filter(file => /^(src|packages|scripts)\/.+\.(m?js|ts|vue)$/.test(file) && existsSync(join(cwd, file)));
const bridge = files.some(file => /^(src\/modules\/extensions\/|packages\/api\/)/.test(file));
const native = files.some(file => file.startsWith('src-tauri/'));
const full = files.some(file => /^(package(-lock)?\.json|(vitest|vite)\.config\.ts|tsconfig.*\.json)$/.test(file) || (file.startsWith('src/') && !frontend.includes(file)));

function run(label, enabled, command, ...args) {
  if (!enabled) {
    console.log('Skipped ' + label);
    return;
  }

  console.log('Running ' + label);
  const result = spawnSync(command, args, { cwd, stdio: 'inherit' });

  if (result.error) throw result.error;
  if (result.status !== 0) process.exitCode = 1;
}

run('ESLint for changed sources', frontend.length > 0, process.execPath, 'node_modules/eslint/bin/eslint.js', '--max-warnings', '0', ...frontend);
run('TypeScript', full || frontend.length > 0, process.execPath, 'node_modules/vue-tsc/bin/vue-tsc.js', '--build');
const tests = frontend.filter(file => /\.test\.[mt]?[jt]s$/.test(file));
const sources = frontend.filter(file => !tests.includes(file));
const testArgs = full ? ['run'] : ['related', '--run', '--passWithNoTests', ...sources];
run(full ? 'all unit tests' : 'related unit tests', full || sources.length > 0, process.execPath, 'scripts/vitest-run.mjs', ...testArgs);
run('changed test files', !full && tests.length > 0, process.execPath, 'scripts/vitest-run.mjs', 'run', ...tests);
run('extension bridge tests', bridge && !full, process.execPath, 'scripts/vitest-run.mjs', 'run', 'src/modules/extensions/runtime/__tests__');
run('Rust library tests', native, 'cargo', 'test', '--locked', '--manifest-path', 'src-tauri/Cargo.toml', '--lib');
