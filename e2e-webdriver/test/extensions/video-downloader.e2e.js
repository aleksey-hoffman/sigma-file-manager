import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { $, browser } from '@wdio/globals';
import {
  clickFormPrimaryButton,
  createWorkDirectory,
  findManagedBinary,
  getToastTexts,
  installExtension,
  openDirectory,
  probeMedia,
  runPaletteCommand,
  selectFormOption,
} from '../helpers/extensions.js';

const EXTENSION_ID = 'sigma.video-downloader';
const COMMAND_ID = 'sigma.video-downloader.download-video';
const FAILURE_TEXT = /Download failed/;
const IDLE_LIMIT_MS = 10000;

const ARCHIVE_VIDEO = 'https://archive.org/details/electricsheep-flock-244-32500-3/00244=32593=23650=23640.avi';
const SHORT_YOUTUBE_VIDEO = 'https://www.youtube.com/watch?v=jNQXAC9IVRw';
// YouTube can serve a short clip in full and still answer a normal-length
// download with 403, so the long video is the one that shows a stale yt-dlp.
const LONG_YOUTUBE_VIDEO = 'https://www.youtube.com/watch?v=aqz-KE-bpKQ';

const NETWORK_ERROR = /failed to resolve|eof occurred|getaddrinfo|timed out|connection (refused|reset)|unreachable|proxy/i;
const BOT_CHECK_ERROR = /confirm you.re not a bot|too many requests|http error 429/i;

function getYtDlpOutput(url) {
  const proxy = process.env.SFM_E2E_PROXY;
  const result = spawnSync(findManagedBinary('yt-dlp.exe'), [
    '--ignore-config', '--simulate', '--no-playlist', ...(proxy ? ['--proxy', proxy] : []), url,
  ], { encoding: 'utf8', timeout: 60000 });
  return `${result.stdout ?? ''}\n${result.stderr ?? ''}`.trim();
}

function getInconclusiveReason(output) {
  if (NETWORK_ERROR.test(output)) {
    return 'this machine cannot reach the site';
  }
  if (BOT_CHECK_ERROR.test(output)) {
    return 'YouTube asks this IP address to confirm it is not a bot';
  }
  return null;
}

function skipOrFail(testContext, failure, output) {
  const inconclusiveReason = getInconclusiveReason(output);
  if (inconclusiveReason) {
    console.log(`::warning title=Video Downloader not verified::${testContext.test.title}: ${inconclusiveReason}`);
    testContext.skip();
  }
  assert.fail(`${failure}\n${output}`);
}

async function enterUrl(url) {
  await runPaletteCommand(COMMAND_ID);
  const urlInput = $('.ext-form-view input[id="url"]');
  await urlInput.waitForDisplayed({ timeout: 15000 });
  await urlInput.setValue(url);
}

async function openPreview(testContext, url) {
  await enterUrl(url);

  await browser.waitUntil(async () => {
    return await $('.ext-form-view__preview-card-title').isExisting()
      || await $('.ext-form-view__alert').isExisting();
  }, { timeout: 90000, interval: 500, timeoutMsg: `No preview or error for ${url}` });

  if (!await $('.ext-form-view__preview-card-title').isExisting()) {
    skipOrFail(testContext, `No preview for ${url}`, getYtDlpOutput(url));
  }
}

function listFinishedFiles(directory) {
  const names = fs.readdirSync(directory);
  const isDownloading = names.some(name => /\.(part|ytdl|temp\.\w+)$|\.f\d+\.\w+$/.test(name));
  // A second file is the source of a conversion that is still running.
  return isDownloading || names.length > 1 ? [] : names;
}

async function downloadInto(testContext, url, directory, expectedExtension) {
  await clickFormPrimaryButton();

  const seenNotifications = [];
  let finishedFile = null;
  let failureToast = null;
  let lastActivityAt = Date.now();

  await browser.waitUntil(async () => {
    const toastTexts = await getToastTexts();
    for (const text of toastTexts) {
      if (seenNotifications.at(-1) !== text) {
        seenNotifications.push(text);
      }
    }
    if (toastTexts.length > 0) {
      lastActivityAt = Date.now();
    }

    failureToast = toastTexts.find(text => FAILURE_TEXT.test(text)) ?? null;
    finishedFile = listFinishedFiles(directory).find(name => expectedExtension.test(name)) ?? null;
    const hasEnded = Date.now() - lastActivityAt > IDLE_LIMIT_MS;
    return finishedFile !== null || failureToast !== null || hasEnded;
  }, { timeout: 150000, interval: 250, timeoutMsg: 'The download neither finished nor failed' })
    .catch((waitError) => {
      throw new Error(`${waitError.message}. Last notifications:\n${seenNotifications.slice(-8).join('\n')}`);
    });

  if (!finishedFile) {
    skipOrFail(
      testContext,
      failureToast ? 'The extension reported a failed download' : 'The download ended without a file or an error message',
      [...seenNotifications.slice(-8), getYtDlpOutput(url)].join('\n'),
    );
  }

  return path.join(directory, finishedFile);
}

async function closeDialogs() {
  for (let press = 0; press < 2; press += 1) {
    await browser.keys('Escape');
    await browser.pause(300);
  }
}

describe('Video Downloader', function () {
  this.timeout(360000);
  this.retries(1);

  before(async () => {
    await installExtension({ id: EXTENSION_ID, name: 'Video Downloader', hasBinaries: true });
  });

  afterEach(closeDialogs);

  it('downloads a video from a site other than YouTube', async function () {
    const directory = createWorkDirectory('archive');
    await openDirectory(directory);
    await openPreview(this, ARCHIVE_VIDEO);
    await selectFormOption('videoQuality', '360p');

    const media = probeMedia(await downloadInto(this, ARCHIVE_VIDEO, directory, /\.(mp4|ogv)$/));
    assert.ok(media.streamTypes.includes('video'), 'Expected a video stream');
    assert.ok(media.duration > 4 && media.duration < 7, `Unexpected duration ${media.duration}`);
  });

  it('does not offer YouTube cookies when another site fails', async () => {
    await openDirectory(createWorkDirectory('unavailable'));
    await enterUrl('https://example.com/no-video-here');

    const alert = $('.ext-form-view__alert');
    await alert.waitForDisplayed({ timeout: 90000 });
    assert.equal(await $('.ext-form-view__inline-button').isExisting(), false, 'Cookies only help with YouTube');
  });

  it('downloads audio from YouTube as mp3 without cookies', async function () {
    const directory = createWorkDirectory('youtube-audio');
    await openDirectory(directory);
    await openPreview(this, SHORT_YOUTUBE_VIDEO);
    assert.equal(await $('.ext-form-view__preview-card-title').getText(), 'Me at the zoo');
    await selectFormOption('mode', 'Audio only');

    const media = probeMedia(await downloadInto(this, SHORT_YOUTUBE_VIDEO, directory, /\.mp3$/));
    assert.deepEqual(media.streamTypes, ['audio']);
    assert.ok(media.duration > 17 && media.duration < 21, `Unexpected duration ${media.duration}`);
  });

  it('downloads a normal-length YouTube video with sound', async function () {
    const directory = createWorkDirectory('youtube-video');
    await openDirectory(directory);
    await openPreview(this, LONG_YOUTUBE_VIDEO);
    await selectFormOption('videoQuality', '360p');

    const media = probeMedia(await downloadInto(this, LONG_YOUTUBE_VIDEO, directory, /\.(mp4|webm|mkv)$/));
    assert.deepEqual(media.streamTypes, ['audio', 'video']);
    assert.ok(media.height <= 360, `Expected at most 360p, got ${media.height}p`);
    assert.ok(media.duration > 630 && media.duration < 640, `Unexpected duration ${media.duration}`);
  });
});
