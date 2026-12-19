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

const args = process.argv.slice(2);

if (args.length && (args.length !== 2 || args[0] !== '--base' || !args[1] || args[1].startsWith('-'))) {
  throw new Error('Usage: npm run check:changed -- [--base origin/main]');
}

const base = args.length
  ? execFileSync('git', ['merge-base', 'HEAD', args[1]], { cwd, encoding: 'utf8' }).trim()
  : 'HEAD';

const changed = new Set([
  ...gitPaths('diff', '--name-only', '-z', base, '--'),
  ...gitPaths('ls-files', '--others', '--exclude-standard', '-z'),
]);
const files = [...changed];
const frontend = files.filter(file => /^(src|packages|scripts)\/.+\.(m?js|ts|vue)$/.test(file) && existsSync(join(cwd, file)));
const bridge = files.some(file => /^(src\/modules\/extensions\/|packages\/api\/)/.test(file));
const native = files.some(file => file.startsWith('src-tauri/'));
const fullLint = files.some(file => /^(?:eslint|stylelint)\.config\.|^\.(?:eslint|stylelint)|^package(?:-lock)?\.json$/.test(file));
const styles = files.filter(file => /^src\/.+\.(css|vue)$/.test(file) && existsSync(join(cwd, file)));
const full = files.some(file => /^(package(-lock)?\.json|(vitest|vite)\.config\.ts|tsconfig.*\.json)$/.test(file) || (file.startsWith('src/') && !frontend.includes(file)));

if (!files.length) {
  console.log('No changes against ' + (args[1] ?? 'HEAD') + '. Use --base origin/main to include committed work.');
  process.exit(0);
}

if (!full && !fullLint && !native && !frontend.length && !styles.length) {
  console.warn('No checks match the changed files', files);
  process.exit(1);
}

console.log('Checking ' + files.length + ' changed files against ' + (args[1] ?? 'HEAD'));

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

run('full ESLint', fullLint, process.execPath, 'node_modules/eslint/bin/eslint.js', '--max-warnings', '0', '.');
run('Stylelint', fullLint || styles.length > 0, process.execPath, 'node_modules/stylelint/bin/stylelint.mjs',
  '--max-warnings', '0', ...(fullLint ? ['src/**/*.{css,vue}'] : styles));
run('ESLint for changed sources', !fullLint && frontend.length > 0, process.execPath, 'node_modules/eslint/bin/eslint.js', '--max-warnings', '0', ...frontend);
run('TypeScript', full || frontend.length > 0, process.execPath, 'node_modules/vue-tsc/bin/vue-tsc.js', '--build');
const tests = frontend.filter(file => /\.test\.[mt]?[jt]s$/.test(file));
const sources = frontend.filter(file => !tests.includes(file));
const testArgs = full ? ['run'] : ['related', '--run', '--passWithNoTests', ...sources];
run(full ? 'all unit tests' : 'related unit tests', full || sources.length > 0, process.execPath, 'scripts/vitest-run.mjs', ...testArgs);
run('changed test files', !full && tests.length > 0, process.execPath, 'scripts/vitest-run.mjs', 'run', ...tests);
run('extension bridge tests', bridge && !full, process.execPath, 'scripts/vitest-run.mjs', 'run', 'src/modules/extensions/runtime/__tests__');
run('Rust library tests', native, 'cargo', 'test', '--locked', '--manifest-path', 'src-tauri/Cargo.toml', '--lib');
