import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { $, browser } from '@wdio/globals';
import { installExtension, reportNotVerified, runPaletteCommand } from '../helpers/extensions.js';
import { openNavigatorFromSidebar } from '../helpers/main-window.js';

const FIRST_TEXT = 'sfm e2e first clipboard entry';
const SECOND_TEXT = 'sfm e2e second clipboard entry';

function runPowerShell(script, input = '') {
  const result = spawnSync('powershell.exe', ['-NoProfile', '-STA', '-Command', script], { encoding: 'utf8', input });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout;
}

function getClipboardKind() {
  return runPowerShell([
    'Add-Type -AssemblyName System.Windows.Forms',
    '$data = [Windows.Forms.Clipboard]::GetDataObject()',
    'if ($null -eq $data -or $data.GetFormats().Count -eq 0) { "empty" }',
    'elseif ([Windows.Forms.Clipboard]::ContainsFileDropList() -or [Windows.Forms.Clipboard]::ContainsImage()) { "other" }',
    'elseif ([Windows.Forms.Clipboard]::ContainsText()) { "text" } else { "other" }',
  ].join('\n')).trim();
}

function readClipboardAsBase64() {
  return runPowerShell('[Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes((Get-Clipboard -Raw)))').trim();
}

function writeClipboard(base64Text) {
  runPowerShell('Set-Clipboard -Value ([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String([Console]::In.ReadToEnd().Trim())))', base64Text);
}

function writeClipboardText(text) {
  writeClipboard(Buffer.from(text).toString('base64'));
}

async function getHistoryTitles() {
  return browser.execute(() => [...document.querySelectorAll('.ext-list-detail-view__item-title')]
    .map(titleElement => titleElement.textContent.trim()));
}

describe('Clipboard History', function () {
  this.timeout(180000);

  let savedClipboard = null;

  // The app and the test share the real system clipboard. Text is put back
  // afterwards; an image or files cannot be, so then the test does not run.
  before(async function () {
    const clipboardKind = getClipboardKind();
    if (clipboardKind === 'other') {
      reportNotVerified('Clipboard History', 'the clipboard holds something other than text');
      this.skip();
    }
    savedClipboard = clipboardKind === 'text' ? readClipboardAsBase64() : '';

    writeClipboardText('sfm e2e placeholder');
    await installExtension({ id: 'sigma.clipboard', name: 'Clipboard History' });
  });

  after(() => {
    if (savedClipboard) {
      writeClipboard(savedClipboard);
    }
    else if (savedClipboard === '') {
      runPowerShell('Add-Type -AssemblyName System.Windows.Forms; [Windows.Forms.Clipboard]::Clear()');
    }
  });

  it('records copied text and shows the newest entry first', async () => {
    writeClipboardText(FIRST_TEXT);
    await browser.pause(2000);
    writeClipboardText(SECOND_TEXT);
    await browser.pause(2000);

    await openNavigatorFromSidebar();
    await runPaletteCommand('sigma.clipboard.openHistory');
    await $('.ext-list-detail-view').waitForDisplayed({ timeout: 15000 });
    await browser.waitUntil(async () => (await getHistoryTitles()).includes(SECOND_TEXT), {
      timeout: 15000,
      timeoutMsg: 'The copied text is missing from the history',
    });
    assert.deepEqual((await getHistoryTitles()).slice(0, 2), [SECOND_TEXT, FIRST_TEXT]);
  });

  it('filters the history by the search text', async () => {
    await $('.ext-list-detail-view input').setValue('first');
    await browser.waitUntil(async () => {
      const titles = await getHistoryTitles();
      return titles.length === 1 && titles[0] === FIRST_TEXT;
    }, { timeout: 15000, timeoutMsg: 'Searching did not narrow the list to the matching entry' });
  });
});
