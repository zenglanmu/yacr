// Drafting Settings dialog (bare DSETTINGS): selector
// route, chrome surface, live host wiring, the seven official pages, honest
// unmodelled pages and the bilingual catalog.
import test from 'node:test';
import assert from 'node:assert/strict';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { isDSettingsCommand } from '../src/commands/chrome-commands.ts';
import {
  chromeSurfaceSnapshot,
  closeDraftingSettings,
  openDraftingSettings,
  openPointStyleDialog,
  resetChromeSurfaces,
} from '../src/chrome/surfaces.ts';
import { readCatalog, readModule } from './helpers.ts';
import { DRAFTING_SETTINGS_MODULES, en, readDraftingSettingsSource, zh } from "./opens-surface.ts";

test('the seven page tabs stay on one row so the underline is continuous', async () => {
  const css = await readModule('components/drafting-settings.css');
  const stripStart = css.indexOf('.drafting-settings__tabs {');
  const tabStart = css.indexOf('.drafting-settings__tab {');
  assert.ok(stripStart >= 0 && tabStart > stripStart, 'both rules exist in order');
  const strip = css.slice(stripStart, tabStart);
  // A wrapped strip leaves the first row sitting above the border and breaks
  // the page underline, so the strip is explicitly a one-row scroller.
  assert.ok(strip.includes('flex-wrap: nowrap'), 'the tab strip never wraps');
  assert.equal(/flex-wrap:\s*wrap;/.test(strip), false, 'no wrapping rule remains');
  assert.ok(strip.includes('overflow-x: auto'), 'narrow widths scroll instead of stacking pages');
  const tab = css.slice(tabStart, css.indexOf('.drafting-settings__tab:hover'));
  assert.ok(tab.includes('white-space: nowrap'), 'a page label never breaks inside its tab');
  assert.ok(tab.includes('flex: 0 0 auto'), 'a tab keeps its intrinsic width');
});

test('the dialog width follows the active page and stays responsive', async () => {
  const css = await readModule('components/drafting-settings.css');
  const dialog = await readModule('components/DraftingSettingsDialog.tsx');
  assert.ok(dialog.includes('data-tab={activeTab}'));
  assert.ok(css.includes('width: min(476px, calc(100vw - 32px));'));
  assert.ok(css.includes('.drafting-settings[data-tab="objectSnap"]'));
  assert.ok(css.includes('width: min(589px, calc(100vw - 32px));'));
  assert.ok(css.includes('.drafting-settings[data-tab="dynamicInput"]'));
  assert.ok(css.includes('width: min(678px, calc(100vw - 32px));'));
  // The panel keeps a minimum height near the reference dialog, the body
  // scrolls on short viewports and the two-column pages stack on narrow ones.
  assert.ok(css.includes('min-height: 330px;'));
  assert.ok(css.includes('max-height: calc(100dvh - 32px);'));
  assert.ok(css.includes('overflow-y: auto;'));
  assert.ok(css.includes('@media (max-width: 640px)'));
  assert.ok(css.includes('.drafting-settings__two-columns { flex-wrap: wrap; }'));
  assert.ok(css.includes('.drafting-settings__snap-grid { grid-template-columns: minmax(0, 1fr); }'));
});
