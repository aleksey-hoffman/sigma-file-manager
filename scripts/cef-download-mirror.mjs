#!/usr/bin/env node
// `cef-dll-sys` downloads CEF on a cold build. Its downloader reads the CDN's index.json with a
// 10 MiB body limit, and that index grew past it. This mirror serves the index cut down to the
// CEF version in Cargo.cef.lock and sends archive requests on to the CDN, which the downloader
// still checks against the SHA-1 in the index.
//
// Run directly, it serves the mirror for one command: node scripts/cef-download-mirror.mjs cargo check ...
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const CEF_CDN_URL = 'https://cef-builds.spotifycdn.com';
export const CEF_MIRROR_URL_PREFIX = '/cef';
const ARCHIVE_NAME_PATTERN = /^cef_binary_[\w.+-]+\.tar\.bz2$/;

const scriptPath = fileURLToPath(import.meta.url);
const cefLockPath = path.resolve(path.dirname(scriptPath), '..', 'src-tauri', 'Cargo.cef.lock');

let trimmedIndexRequest = null;

/** The CEF build of `cef-dll-sys` in Cargo.cef.lock, such as 151.3.24 from 151.8.1+151.3.24. */
function lockedCefVersion() {
  const lock = fs.readFileSync(cefLockPath, 'utf8');
  const match = /\nname = "cef-dll-sys"\r?\nversion = "[^"+]+\+([^"]+)"/.exec(lock);
  if (!match) {
    throw new Error(`${cefLockPath} has no cef-dll-sys version with a CEF build, such as 151.8.1+151.3.24`);
  }
  return match[1];
}

async function fetchTrimmedIndex() {
  const cefVersion = lockedCefVersion();
  const response = await fetch(`${CEF_CDN_URL}/index.json`);
  if (!response.ok) {
    throw new Error(`${CEF_CDN_URL}/index.json answered ${response.status}`);
  }

  const index = await response.json();
  const versionPrefix = `${cefVersion}+`;
  let matchingVersionCount = 0;
  for (const platform of Object.values(index)) {
    platform.versions = (platform.versions ?? []).filter(version => version.cef_version?.startsWith(versionPrefix));
    matchingVersionCount += platform.versions.length;
  }
  if (matchingVersionCount === 0) {
    throw new Error(`${CEF_CDN_URL}/index.json has no CEF ${cefVersion}`);
  }
  return JSON.stringify(index);
}

function trimmedIndex() {
  trimmedIndexRequest ??= fetchTrimmedIndex().catch((error) => {
    trimmedIndexRequest = null;
    throw error;
  });
  return trimmedIndexRequest;
}

/** Answers a request under CEF_MIRROR_URL_PREFIX and returns true, or returns false for any other path. */
export function handleCefMirrorRequest(pathname, response) {
  if (!pathname.startsWith(`${CEF_MIRROR_URL_PREFIX}/`)) {
    return false;
  }

  const fileName = pathname.slice(CEF_MIRROR_URL_PREFIX.length + 1);
  if (fileName === 'index.json') {
    trimmedIndex().then(
      body => response.writeHead(200, { 'Content-Type': 'application/json' }).end(body),
      (error) => {
        console.error(`CEF mirror: ${error.message}`);
        response.writeHead(502).end(error.message);
      },
    );
  }
  else if (ARCHIVE_NAME_PATTERN.test(fileName)) {
    response.writeHead(302, { Location: `${CEF_CDN_URL}/${fileName}` }).end();
  }
  else {
    response.writeHead(404).end();
  }
  return true;
}

export function cefMirrorUrl(port) {
  return `http://127.0.0.1:${port}${CEF_MIRROR_URL_PREFIX}`;
}

async function runWithCefMirror(command, commandArgs) {
  const server = http.createServer((request, response) => {
    let pathname = '/';
    try {
      pathname = new URL(request.url ?? '/', 'http://127.0.0.1').pathname;
    }
    catch {
      response.writeHead(400).end();
      return;
    }
    if (!handleCefMirrorRequest(pathname, response)) {
      response.writeHead(404).end();
    }
  });
  await new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', resolve);
  });

  const child = spawn(command, commandArgs, {
    stdio: 'inherit',
    env: {
      ...process.env,
      CEF_DOWNLOAD_URL: process.env.CEF_DOWNLOAD_URL ?? cefMirrorUrl(server.address().port),
    },
  });
  child.on('exit', (code, signal) => {
    server.close();
    process.exit(signal ? 1 : code ?? 1);
  });
  child.on('error', (error) => {
    console.error(error);
    server.close();
    process.exit(1);
  });
}

if (process.argv[1] && path.resolve(process.argv[1]) === scriptPath) {
  const [command, ...commandArgs] = process.argv.slice(2);
  if (!command) {
    console.error('Usage: node scripts/cef-download-mirror.mjs <command> [args]');
    process.exit(1);
  }
  await runWithCefMirror(command, commandArgs);
}
