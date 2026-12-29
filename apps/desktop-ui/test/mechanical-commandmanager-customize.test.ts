// Customize CommandManager dialog (mechanical CommandManager tab shortcut menu).
//
// The dialog edits the same session display store the band and its shortcut
// menu use, and reads/writes the shared context-toolbar preference store and
// the shared QAT-location store; the dialog itself adds no document, command,
// storage or IPC path (only those stores own their versioned keys). Pure helpers
// and the store are imported directly; the TSX wiring is a source-level
// contract because the Node test runner has no JSX loader.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import {
  ribbonDisplaySnapshot,
  resetRibbonDisplayState,
  setCommandManagerEnabled,
  setHiddenIds,
  setTabOrder,
  subscribeRibbonDisplay,
  toggleCommandManager,
  toggleLargeButtons,
} from '../src/domains/ui/ribbon-display-store.ts';
import { moveRibbonTabOrder, orderedRibbonTabs } from '../src/domains/ui/ribbon-tab-order.ts';
import {
  RIBBON_CUSTOMIZE_ITEM_ID,
  RIBBON_CUSTOMIZE_KEY,
  ribbonCustomizeItem,
} from '../src/domains/ui/ribbon-tab-customize.ts';
import {
  RIBBON_TAB_VISIBILITY_PREFIX,
  ribbonTabIdFromVisibilityItemId,
  ribbonTabVisibilityItems,
  toggleRibbonTabVisibility,
} from '../src/domains/ui/ribbon-tab-visibility.ts';
import { BAND, CSS, CUSTOMIZE, DIALOG, STORE, between, ids, physicalLines, stripComments } from "./row-free.ts";

test('the customize stylesheet is mechanical-scoped with disabled, focus and scroll states', async () => {
  const css = await readModule(CSS);
  const clean = stripComments(css);
  const selectors = [];
  for (const match of clean.matchAll(/([^{}]+)\{/g)) selectors.push(match[1].trim());
  const customizeSelectors = selectors.filter(selector => selector.includes('.cm-customize'));
  assert.ok(customizeSelectors.length > 0, 'the stylesheet has customize rules');
  for (const selector of customizeSelectors) {
    assert.ok(
      selector.startsWith(':root[data-domain="mechanical"]'),
      `every customize selector is mechanical-scoped: ${selector}`,
    );
  }
  assert.ok(clean.includes(':root[data-domain="mechanical"] .cm-customize__backdrop'));
  assert.ok(clean.includes('position: fixed;'), 'the backdrop covers the viewport');
  assert.ok(clean.includes('overflow-y: auto;'), 'the tab list scrolls');
  assert.ok(clean.includes('max-height:'), 'tall lists stay within the viewport');
  assert.ok(clean.includes(':focus-visible'), 'keyboard focus is visible');
  assert.ok(clean.includes(':disabled'), 'disabled controls are styled');
  assert.ok(clean.includes('opacity:'), 'disabled controls look disabled');
  assert.ok(clean.includes('@media (max-width: 1024px)'), 'compact layout keeps the list usable');
  assert.equal(/--ribbon-[a-z0-9-]+\s*:/.test(clean), false, 'no shared ribbon token is redefined');
});

test('the customize module, dialog, stylesheet and this suite stay within the file-size gate', async () => {
  const files = [
    ['DomainRibbonBand.tsx', await readModule(BAND)],
    ['CommandManagerCustomizeDialog.tsx', await readModule(DIALOG)],
    ['ribbon-tab-customize.ts', await readModule(CUSTOMIZE)],
    ['ribbon-display-store.ts', await readModule(STORE)],
    ['commandmanager-customize.css', await readModule(CSS)],
    ['this suite', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
