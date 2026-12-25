import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { spawnSync } from 'node:child_process';
import { $, $$, browser } from '@wdio/globals';
import {
  focusWindowThatContainsMainSidebar,
  openNavigatorFromSidebar,
  waitForNavigatorDirectoryListing,
  waitForPathname,
} from './main-window.js';

const INSTALL_TIMEOUT_MS = 300000;

export async function callStore(storeName, methodName, ...methodArguments) {
  return browser.execute(async (name, method, args) => {
    const pinia = document.querySelector('#app').__vue_app__.config.globalProperties.$pinia;
    await pinia._s.get(name)[method](...args);
  }, storeName, methodName, methodArguments);
}

export async function getExtensionState(extensionId) {
  return browser.execute((id) => {
    const pinia = document.querySelector('#app').__vue_app__.config.globalProperties.$pinia;
    const extensionsStore = pinia._s.get('extensions');
    const installed = extensionsStore?.installedExtensions?.find(extension => extension.id === id);
    const loadedExtension = extensionsStore?.loadedExtensions?.get(id);
    return {
      version: installed?.version ?? null,
      isEnabled: Boolean(installed?.enabled),
      isLoaded: loadedExtension?.state === 'loaded',
      loadError: loadedExtension?.state === 'error' ? loadedExtension.error : null,
    };
  }, extensionId);
}

export async function getToastTexts() {
  return browser.execute(() => [...document.querySelectorAll('[data-sonner-toast]')]
    .map(toastElement => toastElement.innerText.replace(/\s+/g, ' ').trim()));
}

async function openMarketplace() {
  await focusWindowThatContainsMainSidebar();
  const extensionsButton = $('button.nav-sidebar-item[value="extensions"]');
  await extensionsButton.waitForClickable({ timeout: 30000 });
  await extensionsButton.click();
  await waitForPathname('/extensions');

  const marketplaceTab = $('.extensions-page__tab-trigger[id$="-trigger-marketplace"]');
  await marketplaceTab.waitForClickable({ timeout: 30000 });
  await marketplaceTab.click();
}

async function findMarketplaceCard(extensionName) {
  for (const card of await $$('.extension-card')) {
    const nameElement = await card.$('.extension-card__name');
    if (await nameElement.isExisting() && (await nameElement.getText()).trim() === extensionName) {
      return card;
    }
  }
  return null;
}

async function waitForExtensionsStartup() {
  await browser.waitUntil(() => browser.execute(() => {
    const pinia = document.querySelector('#app').__vue_app__.config.globalProperties.$pinia;
    return Boolean(pinia._s.get('extensions')?.isInitialized);
  }), { timeout: 60000, timeoutMsg: 'The extensions startup did not finish in time' });
}

async function installFromMarketplace(name) {
  let card = null;
  await browser.waitUntil(async () => {
    card = await findMarketplaceCard(name);
    return card !== null;
  }, {
    timeout: 60000,
    interval: 500,
    timeoutMsg: `"${name}" did not appear in the marketplace`,
  });

  const installButton = await card.$('.extension-card__actions button');
  await installButton.scrollIntoView({ block: 'center' });
  await browser.waitUntil(async () => installButton.isEnabled(), {
    timeout: 60000,
    timeoutMsg: `The install button of "${name}" stayed disabled`,
  });
  await installButton.click();
}

// Set SFM_E2E_LOCAL_EXTENSIONS_DIR to a folder with sfm-extension-* checkouts
// to test them before they are released.
function findLocalExtension(extensionId) {
  const localExtensionsDirectory = process.env.SFM_E2E_LOCAL_EXTENSIONS_DIR;
  if (!localExtensionsDirectory) {
    return null;
  }
  const directory = path.resolve(localExtensionsDirectory, `sfm-extension-${extensionId.split('.').pop()}`);
  return fs.existsSync(directory) ? directory : null;
}

// The folder is picked in a native dialog, which WebDriver cannot drive. The
// install outlives the WebDriver script timeout, so it is not awaited here.
async function startLocalInstall(directory) {
  await browser.execute((sourcePath) => {
    const pinia = document.querySelector('#app').__vue_app__.config.globalProperties.$pinia;
    void pinia._s.get('extensions').installLocalExtension(sourcePath);
  }, directory);
}

export async function installExtension({ id, name, hasBinaries = false }) {
  await openMarketplace();
  await waitForExtensionsStartup();

  const localDirectory = findLocalExtension(id);
  if (localDirectory) {
    await startLocalInstall(localDirectory);
  }
  else {
    await installFromMarketplace(name);
  }

  if (hasBinaries) {
    const continueButton = $('.extension-binary-setup-modal__footer button:last-of-type');
    await continueButton.waitForClickable({ timeout: 60000 });
    await continueButton.click();
  }

  let loadError = null;
  await browser.waitUntil(async () => {
    const state = await getExtensionState(id);
    loadError = state.loadError;
    return loadError !== null || (state.isEnabled && state.isLoaded);
  }, {
    timeout: INSTALL_TIMEOUT_MS,
    interval: 500,
    timeoutMsg: `"${name}" was not installed and loaded in time`,
  });

  if (loadError !== null) {
    throw new Error(`"${name}" failed to load: ${loadError}`);
  }

  const { version } = await getExtensionState(id);
  console.log(`${name} ${version} installed from ${localDirectory ?? 'the marketplace'}`);
}

// GitHub reads "::warning" only at the start of a line, and WebdriverIO prefixes
// everything a test prints, so wdio.conf.js prints these when the run ends.
export function reportNotVerified(name, reason) {
  fs.appendFileSync(
    path.join(process.env.SFM_E2E_DATA_DIR, 'not-verified.txt'),
    `::warning title=${name} not verified::${reason}\n`,
  );
}

export function createWorkDirectory(directoryName) {
  const directory = path.join(process.env.SFM_E2E_DATA_DIR, 'work', directoryName);
  fs.mkdirSync(directory, { recursive: true });
  return directory;
}

export async function openDirectory(directory) {
  await openNavigatorFromSidebar();
  await callStore('workspaces', 'openNewTabGroup', directory.replaceAll('\\', '/'));
  await waitForNavigatorDirectoryListing();
}

export async function findDirectoryEntry(fileName) {
  let foundEntry = null;
  await browser.waitUntil(async () => {
    for (const entry of await $$('[data-entry-path]')) {
      if ((await entry.getAttribute('data-entry-path')).split('/').pop() === fileName && await entry.isDisplayed()) {
        foundEntry = entry;
        return true;
      }
    }
    return false;
  }, {
    timeout: 30000,
    interval: 300,
    timeoutMsg: `Expected ${fileName} in the file list`,
  });
  return foundEntry;
}

async function getCommandTitle(commandId) {
  return browser.execute((id) => {
    const pinia = document.querySelector('#app').__vue_app__.config.globalProperties.$pinia;
    return pinia._s.get('extensions').commands
      .find(({ extensionId, command }) => command.id === id || `${extensionId}.${command.id}` === id)
      ?.command.title ?? null;
  }, commandId);
}

export async function runPaletteCommand(commandId) {
  let commandTitle = null;
  await browser.waitUntil(async () => {
    commandTitle = await getCommandTitle(commandId);
    return commandTitle !== null;
  }, { timeout: 15000, timeoutMsg: `${commandId} is not registered` });

  const paletteButton = $('.command-palette-toolbar-button__button');
  await paletteButton.waitForClickable({ timeout: 30000 });
  await paletteButton.click();

  const searchInput = $('.sigma-ui-command-dialog input');
  await searchInput.waitForDisplayed({ timeout: 15000 });
  await searchInput.setValue(commandTitle);

  let commandItem = null;
  await browser.waitUntil(async () => {
    for (const item of await $$('.sigma-ui-command-dialog [role="option"]')) {
      if (await item.isDisplayed() && (await item.getText()).includes(commandTitle)) {
        commandItem = item;
        return true;
      }
    }
    return false;
  }, {
    timeout: 15000,
    timeoutMsg: `"${commandTitle}" is not in the command palette`,
  });
  await commandItem.click();
}

export async function selectFormOption(fieldId, optionLabel) {
  const trigger = $(`.ext-form-view [id="${fieldId}"]`);
  await trigger.waitForClickable({ timeout: 15000 });
  await trigger.click();

  let option = null;
  await browser.waitUntil(async () => {
    for (const item of await $$('.sigma-ui-select-item')) {
      if (await item.isDisplayed() && (await item.getText()).trim() === optionLabel) {
        option = item;
        return true;
      }
    }
    return false;
  }, {
    timeout: 15000,
    timeoutMsg: `"${optionLabel}" is not an option of ${fieldId}`,
  });
  await option.click();
  await browser.waitUntil(async () => (await trigger.getText()).trim() === optionLabel, {
    timeout: 5000,
    timeoutMsg: `${fieldId} did not change to "${optionLabel}"`,
  });
}

export async function clickFormPrimaryButton() {
  const primaryButton = $('.ext-modal-action-footer__bar button');
  await primaryButton.waitForClickable({ timeout: 15000 });
  await primaryButton.click();
}

export function findManagedBinary(executableName) {
  const binariesDirectory = path.join(process.env.SFM_E2E_DATA_DIR, 'data', 'binaries');
  const relativePath = fs.readdirSync(binariesDirectory, { recursive: true })
    .find(entry => path.basename(entry) === executableName);
  assert.ok(relativePath, `${executableName} is not among the installed binaries`);
  return path.join(binariesDirectory, relativePath);
}

export function probeMedia(filePath) {
  const probeResult = spawnSync(findManagedBinary('ffprobe.exe'), [
    '-v', 'error', '-show_entries', 'format=duration:stream=codec_type,height', '-of', 'json', filePath,
  ], { encoding: 'utf8' });
  assert.equal(probeResult.status, 0, `ffprobe could not read ${filePath}: ${probeResult.stderr}`);
  const { format, streams } = JSON.parse(probeResult.stdout);
  return {
    duration: Number(format.duration),
    streamTypes: streams.map(stream => stream.codec_type).sort(),
    height: streams.find(stream => stream.codec_type === 'video')?.height ?? null,
  };
}
