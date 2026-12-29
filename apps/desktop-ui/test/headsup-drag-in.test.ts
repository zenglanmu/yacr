// Mechanical heads-up view toolbar drag in: dragging a hidden real row from
// the Customize dialog onto the floating `.sw-headsup` toolbar shows that row
// again through the existing hidden-row store.
//
// The pure decision module answers whether a dialog drop may show; the dialog
// records the hidden real row id on drag start, lets the backdrop accept the
// drag, measures the real `.sw-headsup` rect on drop and applies the decision
// through the existing store. Showing keeps the order slot, persists the
// existing one hidden-store key, leaves the dialog open so the checkbox
// updates, and suppresses a click trailing the drag so the checkbox is not
// toggled accidentally. No new command, IPC, i18n key, storage key or external
// drag source is added. Pure data/source checks plus the real stores with
// injected localStorage: no DOM and no browser.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_HEADSUP_ITEMS,
  headsupEntries,
  headsupOrderedItems,
} from '../src/domains/mechanical/headsup.ts';
import {
  HEADSUP_DEFAULT_ORDER,
  headsupOrderSnapshot,
  moveHeadsUpItem,
  resetHeadsUpOrder,
} from '../src/domains/mechanical/headsup-order-store.ts';
import {
  HEADSUP_HIDDEN_STORAGE_KEY,
  HEADSUP_HIDDEN_STORAGE_VERSION,
  headsupHiddenSnapshot,
  resetHeadsUpHidden,
  setHeadsUpItemVisible,
  subscribeHeadsUpHidden,
} from '../src/domains/mechanical/headsup-hidden-store.ts';
import { headsupDragInId } from '../src/domains/mechanical/headsup-drag-in.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { CSS, DATA, DIALOG, DRAG_IN, DRAG_OUT, FIT, HIDDEN_STORE, INSIDE, ORDER_STORE, OUTSIDE, RECT, SCOPE, SECTION, TOOLBAR, dragInSession, memoryStorage, physicalLines, replaceLocalStorage, visibleIds, withLocalStorage } from "./id-shows.ts";

test('drag in adds no command, IPC, storage key, i18n key or stylesheet bleed', async () => {
  const catalogs = COMMAND_CATALOG.map(command => command.id);
  for (const name of [
    'HEADSUPDRAGIN',
    'HEADSUpDRAGIN',
    'headsupDragIn',
    'HEADSUPDROPIN',
    'headsupDropIn',
  ]) {
    assert.equal(catalogs.includes(name), false, `${name} is not a CAD command`);
  }
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('mechanical.headsup.')).sort(),
      [
        'mechanical.headsup.customize',
        'mechanical.headsup.customize_title',
        'mechanical.headsup.label',
        'mechanical.headsup.view_settings',
      ],
      'no new heads-up i18n key is added',
    );
  }

  const hiddenSource = await readModule(HIDDEN_STORE);
  assert.deepEqual(
    [...new Set(hiddenSource.match(/yacr\.[A-Za-z0-9._-]+/g) ?? [])],
    [HEADSUP_HIDDEN_STORAGE_KEY],
    'the hidden store keeps its one key',
  );

  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const chunk of clean.split('}')) {
    const open = chunk.indexOf('{');
    if (open === -1) continue;
    const selector = chunk.slice(0, open).trim();
    if (selector === '') continue;
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }
  for (const token of [
    ".sw-headsup-customize__row[draggable='true']",
    'cursor: grab;',
    'cursor: grabbing;',
  ]) {
    assert.ok(clean.includes(token), `the stylesheet provides ${token}`);
  }
  assert.equal(/display:\s*none/.test(clean), false, 'nothing hides a real row via CSS');
  assert.equal(/https?:|@import|url\(/.test(clean), false, 'no external resource');
});

test('the 13 rows, order, hidden, toolbar drag out and Corner invariants stay intact', async () => {
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13);
  assert.equal(HEADSUP_DEFAULT_ORDER.length, 13);
  assert.equal(new Set(HEADSUP_DEFAULT_ORDER).size, 13);
  assert.equal(headsupOrderSnapshot().order.length, 13);
  const toolbar = await readModule(TOOLBAR);
  assert.ok(toolbar.includes('const orderedItems = headsupOrderedItems(orderSnapshot.order);'));
  assert.ok(toolbar.includes('const hiddenIds = hiddenSnapshot.hiddenIds;'));
  assert.ok(toolbar.includes('const visibleItems = orderedItems.filter(item => !hiddenIds.has(item.id));'));
  assert.ok(toolbar.includes('{headsupEntries(renderedItems).map(entry => {'));
  assert.ok(toolbar.includes('const toolbarVisible = headsUpVisible && shellVisible;'));
  const gateStart = toolbar.indexOf('{toolbarVisible ? (');
  const gateEnd = toolbar.indexOf(') : null}', gateStart);
  const render = toolbar.indexOf('headsupEntries(renderedItems)');
  const corner = toolbar.indexOf('<MechanicalConfirmationCorner />');
  assert.ok(gateStart > 0 && render > gateStart && gateEnd > render, 'rows stay inside the toolbar-only gate');
  assert.ok(corner > gateEnd, 'the Confirmation Corner stays outside the toolbar gate');
  assert.ok(toolbar.includes('<HeadsUpCustomizeDialog onClose={() => setCustomizeOpen(false)} />'));
  assert.ok(toolbar.includes('headsupDragOutId,'));
  assert.ok(toolbar.includes('if (sourceId !== null) setHeadsUpItemVisible(sourceId, false);'));
  const dragOut = await readModule(DRAG_OUT);
  assert.ok(dragOut.includes('export function headsupDragOutId'));
  assert.ok(dragOut.includes('export function headsupPointInRect'));
});

test('the drag-in files stay within the code-file size gate', async () => {
  const files = [
    [DRAG_IN, await readModule(DRAG_IN)],
    [DIALOG, await readModule(DIALOG)],
    [TOOLBAR, await readModule(TOOLBAR)],
    [HIDDEN_STORE, await readModule(HIDDEN_STORE)],
    [ORDER_STORE, await readModule(ORDER_STORE)],
    [CSS, await readModule(CSS)],
    [DATA, await readModule(DATA)],
    ['test/headsup-drag-in.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
