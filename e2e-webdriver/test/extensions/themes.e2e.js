import assert from 'node:assert/strict';
import { browser } from '@wdio/globals';
import { callStore, installExtension } from '../helpers/extensions.js';

const THEME_EXTENSIONS = [
  { id: 'cos-overclock.catppuccin-themes', name: 'Catppuccin Themes' },
  { id: 'hetima.light-themes', name: 'Hetima Light Themes' },
];

async function getContributedThemes(extensionId) {
  return browser.execute((id) => {
    const pinia = document.querySelector('#app').__vue_app__.config.globalProperties.$pinia;
    const extension = pinia._s.get('extensions').installedExtensions.find(installed => installed.id === id);
    return extension.manifest.contributes.themes.map(theme => ({
      id: theme.id,
      baseTheme: theme.baseTheme,
      background: theme.variables['--background'],
    }));
  }, extensionId);
}

async function getAppliedTheme() {
  return browser.execute(() => ({
    baseTheme: document.documentElement.classList.contains('dark') ? 'dark' : 'light',
    background: document.documentElement.style.getPropertyValue('--background').trim(),
  }));
}

describe('Theme extensions', function () {
  this.timeout(180000);

  for (const { id, name } of THEME_EXTENSIONS) {
    it(`installs ${name} and applies each of its themes`, async () => {
      await installExtension({ id, name });
      const themes = await getContributedThemes(id);
      assert.ok(themes.length > 0, `${name} contributes no themes`);

      for (const { id: themeId, baseTheme, background } of themes) {
        await callStore('userSettings', 'set', 'theme', `extension:${id}:${themeId}`);
        await browser.waitUntil(async () => {
          const applied = await getAppliedTheme();
          return applied.baseTheme === baseTheme && applied.background === background;
        }, { timeout: 10000, timeoutMsg: `${name}: "${themeId}" was not applied` });
      }
    });
  }
});
