import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { $, $$, browser } from '@wdio/globals';
import {
  clickFormPrimaryButton,
  createWorkDirectory,
  findDirectoryEntry,
  findManagedBinary,
  getToastTexts,
  installExtension,
  openDirectory,
  probeMedia,
  runPaletteCommand,
} from '../helpers/extensions.js';

function generateMedia(outputPath, ...ffmpegArguments) {
  const result = spawnSync(findManagedBinary('ffmpeg.exe'), ['-v', 'error', ...ffmpegArguments, outputPath], { encoding: 'utf8' });
  assert.equal(result.status, 0, `Could not create ${outputPath}: ${result.stderr}`);
}

async function waitForReadableOutput(directory, sourceNames) {
  let outputPath = null;
  await browser.waitUntil(async () => {
    const outputName = fs.readdirSync(directory).find(name => !sourceNames.includes(name));
    outputPath = outputName ? path.join(directory, outputName) : null;
    return outputPath !== null && spawnSync(findManagedBinary('ffprobe.exe'), ['-v', 'error', outputPath]).status === 0;
  }, {
    timeout: 60000,
    interval: 500,
    timeoutMsg: 'No readable output file was created',
  }).catch(async (waitError) => {
    throw new Error(`${waitError.message}. Notifications: ${JSON.stringify(await getToastTexts())}`);
  });
  return outputPath;
}

describe('Media Converter', function () {
  this.timeout(360000);

  before(async () => {
    await installExtension({ id: 'sigma.media-converter', name: 'Media Converter', hasBinaries: true });
  });

  it('converts a selected video from the command palette', async () => {
    const directory = createWorkDirectory('convert');
    generateMedia(
      path.join(directory, 'clip.mkv'),
      '-f', 'lavfi', '-i', 'testsrc=duration=2:size=320x240:rate=15',
      '-f', 'lavfi', '-i', 'sine=duration=2',
    );
    await openDirectory(directory);
    await (await findDirectoryEntry('clip.mkv')).click();
    await runPaletteCommand('sigma.media-converter.convert');
    await clickFormPrimaryButton();

    const outputPath = await waitForReadableOutput(directory, ['clip.mkv']);
    assert.equal(path.extname(outputPath), '.mp4');
    const media = probeMedia(outputPath);
    assert.deepEqual(media.streamTypes, ['audio', 'video']);
    assert.ok(media.duration > 1.8 && media.duration < 2.3, `Unexpected duration ${media.duration}`);
  });

  it('reduces an image from the context menu', async () => {
    const directory = createWorkDirectory('reduce');
    generateMedia(path.join(directory, 'photo.png'), '-f', 'lavfi', '-i', 'testsrc=size=640x480', '-frames:v', '1');
    await openDirectory(directory);
    await (await findDirectoryEntry('photo.png')).click({ button: 'right' });

    let reduceItem = null;
    await browser.waitUntil(async () => {
      for (const item of await $$('.file-browser-extension-menu-items__item')) {
        if ((await item.getText()).trim() === 'Reduce size') {
          reduceItem = item;
          return true;
        }
      }
      return false;
    }, { timeout: 15000, timeoutMsg: 'Expected "Reduce size" in the context menu' });
    await reduceItem.scrollIntoView({ block: 'center' });
    await reduceItem.click();
    await $('.file-browser-extension-menu-items__item').waitForExist({ reverse: true, timeout: 10000 });

    assert.equal(probeMedia(await waitForReadableOutput(directory, ['photo.png'])).height, 480);
  });
});
