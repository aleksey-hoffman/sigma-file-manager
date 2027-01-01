#!/usr/bin/env node
// Downloads the Chromium (CEF) build that the Linux Chromium AppImage ships.
//
// `cef-dll-sys` would download the exact build it was generated from, and it falls behind Chromium's
// security fixes. Builds of one major version share their API, so a newer build of that version is
// used instead. To update, take the newest `minimal` archives of the same major version from
// https://cef-builds.spotifycdn.com/index.html and change the build and the checksums below.
//
// Run directly, it runs one command with that build: node scripts/cef-download.mjs cargo check ...
import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { Readable } from 'node:stream';
import { pipeline } from 'node:stream/promises';
import { fileURLToPath } from 'node:url';

const CEF_CDN_URL = 'https://cef-builds.spotifycdn.com';
const CEF_BUILD = '156.0.35+gee5e2fa+chromium-156.0.8078.149';
const CEF_ARCHIVES = {
  x64: {
    platform: 'linux64',
    directory: 'cef_linux_x86_64',
    sha256: '97cfc0203daef493db706a177155d45ff086f6f34c6cf7dda9869c11f8cae663',
  },
  arm64: {
    platform: 'linuxarm64',
    directory: 'cef_linux_aarch64',
    sha256: '0b846011517d8e712add0ecb2b5642c8bc23e10c0885c45eca78819a58e2a575',
  },
};

// CEF links these into libcef.so since version 156, and the bundler fails without the files.
// quick-sharun.sh removes the empty ones before it packs the AppImage.
const MERGED_LIBRARIES = ['libEGL.so', 'libGLESv2.so'];

const scriptPath = fileURLToPath(import.meta.url);
const cefLockPath = path.resolve(path.dirname(scriptPath), '..', 'src-tauri', 'Cargo.cef.lock');

/** The CEF build of `cef-dll-sys` in Cargo.cef.lock, such as 156.0.31 from 156.7.0+156.0.31. */
function lockedCefVersion() {
  const lock = fs.readFileSync(cefLockPath, 'utf8');
  const match = /\nname = "cef-dll-sys"\r?\nversion = "[^"+]+\+([^"]+)"/.exec(lock);
  if (!match) {
    throw new Error(`${cefLockPath} has no cef-dll-sys version with a CEF build, such as 156.7.0+156.0.31`);
  }
  return match[1];
}

async function downloadArchive(url, archivePath, expectedSha256) {
  const response = await fetch(url);
  if (!response.ok || !response.body) {
    throw new Error(`${url} answered ${response.status}`);
  }

  const hash = createHash('sha256');
  await pipeline(
    Readable.fromWeb(response.body),
    async function* (chunks) {
      for await (const chunk of chunks) {
        hash.update(chunk);
        yield chunk;
      }
    },
    fs.createWriteStream(archivePath),
  );

  const sha256 = hash.digest('hex');
  if (sha256 !== expectedSha256) {
    throw new Error(`${url} has the SHA-256 ${sha256} instead of ${expectedSha256}`);
  }
}

/** Downloads the CEF build unless it's there already, and returns the `CEF_PATH` for cargo. */
export async function prepareCef() {
  const lockedVersion = lockedCefVersion();
  const archive = CEF_ARCHIVES[process.arch];
  if (!archive) {
    throw new Error(`There is no CEF build for ${process.arch}`);
  }
  if (lockedVersion.split('.')[0] !== CEF_BUILD.split('.')[0]) {
    throw new Error(`Cargo.cef.lock needs CEF ${lockedVersion}, and scripts/cef-download.mjs has ${CEF_BUILD}`);
  }

  const cacheRoot = process.env.XDG_CACHE_HOME || path.join(os.homedir(), '.cache');
  const cefPath = path.join(cacheRoot, 'sigma-file-manager-cef', CEF_BUILD);
  // The build script and the bundler look for the build under the version of the crate.
  const versionPath = path.join(cefPath, lockedVersion);
  const distributionPath = path.join(versionPath, archive.directory);
  if (fs.existsSync(distributionPath)) {
    return cefPath;
  }

  fs.mkdirSync(versionPath, { recursive: true });
  const workPath = fs.mkdtempSync(path.join(cefPath, 'download-'));
  try {
    const archiveName = `cef_binary_${CEF_BUILD}_${archive.platform}_minimal`;
    const archivePath = path.join(workPath, `${archiveName}.tar.xz`);
    console.log(`Downloading CEF ${CEF_BUILD}`);
    await downloadArchive(
      `${CEF_CDN_URL}/${encodeURIComponent(`${archiveName}.tar.xz`)}`,
      archivePath,
      archive.sha256,
    );
    execFileSync('tar', ['-xJf', archivePath, '-C', workPath], { stdio: 'inherit' });

    // The same layout as the one `cef-dll-sys` makes from an archive.
    const extractedPath = path.join(workPath, archiveName);
    const preparedPath = path.join(extractedPath, 'Release');
    for (const name of fs.readdirSync(path.join(extractedPath, 'Resources'))) {
      fs.renameSync(path.join(extractedPath, 'Resources', name), path.join(preparedPath, name));
    }
    for (const name of ['CMakeLists.txt', 'cmake', 'include', 'libcef_dll', 'CREDITS.html']) {
      fs.renameSync(path.join(extractedPath, name), path.join(preparedPath, name));
    }
    for (const name of MERGED_LIBRARIES) {
      fs.closeSync(fs.openSync(path.join(preparedPath, name), 'a'));
    }
    // The build script refuses a build newer than its own, so name the version it expects.
    fs.writeFileSync(path.join(preparedPath, 'archive.json'), `${JSON.stringify({
      type: 'minimal',
      name: `cef_binary_${lockedVersion}`,
      sha1: '',
    }, null, 2)}\n`);
    fs.renameSync(preparedPath, distributionPath);
  }
  finally {
    fs.rmSync(workPath, { recursive: true, force: true });
  }
  return cefPath;
}

if (process.argv[1] && path.resolve(process.argv[1]) === scriptPath) {
  const [command, ...commandArgs] = process.argv.slice(2);
  if (!command) {
    console.error('Usage: node scripts/cef-download.mjs <command> [args]');
    process.exit(1);
  }

  const cefPath = process.env.CEF_PATH ?? await prepareCef();
  const child = spawn(command, commandArgs, {
    stdio: 'inherit',
    env: {
      ...process.env,
      CEF_PATH: cefPath,
    },
  });
  child.on('exit', (code, signal) => process.exit(signal ? 1 : code ?? 1));
  child.on('error', (error) => {
    console.error(error);
    process.exit(1);
  });
}
