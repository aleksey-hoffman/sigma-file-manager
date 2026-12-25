import { $, browser } from '@wdio/globals';
import { installExtension, runPaletteCommand } from '../helpers/extensions.js';
import { openNavigatorFromSidebar } from '../helpers/main-window.js';

const FRAME_SELECTOR = 'iframe.extension-embed__content';

async function openExcalidraw() {
  await runPaletteCommand('sigma.excalidraw.openPage');
  const frame = $(FRAME_SELECTOR);
  await frame.waitForDisplayed({ timeout: 30000 });
  await $('.extension-embed__loader').waitForExist({ reverse: true, timeout: 60000 });
  await browser.switchFrame(frame);
  await $('.excalidraw canvas.interactive').waitForDisplayed({ timeout: 60000 });
}

async function waitForUndoState(isUndoAvailable, timeoutMsg) {
  await browser.waitUntil(
    async () => (await $('[data-testid="button-undo"]').isEnabled()) === isUndoAvailable,
    { timeout: 15000, timeoutMsg },
  );
}

async function dragOnCanvas(fromX, fromY, toX, toY) {
  const canvas = $('.excalidraw canvas.interactive');
  await browser.action('pointer')
    .move({ origin: canvas, x: fromX, y: fromY })
    .down()
    .move({ origin: canvas, x: toX, y: toY, duration: 300 })
    .up()
    .perform();
}

describe('Excalidraw', function () {
  this.timeout(180000);

  before(async () => {
    await installExtension({ id: 'sigma.excalidraw', name: 'Excalidraw' });
  });

  afterEach(async () => {
    await browser.switchFrame(null);
  });

  it('opens its page and draws a shape', async () => {
    await openExcalidraw();
    await $('label:has([data-testid="toolbar-rectangle"])').click();
    await dragOnCanvas(-120, -60, 120, 60);
    await waitForUndoState(true, 'Drawing a rectangle did not change the scene');
    // Excalidraw saves half a second after the last change.
    await browser.pause(1500);
  });

  it('restores the drawing after leaving the page', async () => {
    await openNavigatorFromSidebar();
    await openExcalidraw();

    await browser.keys(['Control', 'a']);
    await $('.excalidraw .selected-shape-actions').waitForDisplayed({
      timeout: 15000,
      timeoutMsg: 'Expected the saved rectangle to be selectable',
    });
  });
});
