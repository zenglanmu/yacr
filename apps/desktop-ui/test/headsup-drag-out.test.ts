// Mechanical heads-up view toolbar drag out: dragging a real row off the
// floating toolbar hides that row through the existing hidden-row store.
//
// The pure decision module answers whether a finished drag may hide; the
// toolbar records the source id on drag start, marks a drop on another button
// handled (reorder only), cancels on Escape, and applies the decision on drag
// end. Hiding keeps the order slot, leaves at least one visible row, persists
// the existing one hidden-store key and is reversible from the existing
// Customize dialog. No new command, IPC, i18n key or storage key is added.
// Pure data/source checks plus the real stores with injected localStorage: no
// DOM and no browser.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  MECHANICAL_HEADSUP_HIDE_SHOW_ID,
  MECHANICAL_HEADSUP_ITEMS,
  MECHANICAL_HEADSUP_ORIENTATION_ID,
  MECHANICAL_HEADSUP_VIEW_SETTINGS_ID,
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
import {
  headsupDragMoved,
  headsupDragOutId,
  headsupDragPoint,
  headsupPointInRect,
  isHeadsUpDragId,
} from '../src/domains/mechanical/headsup-drag-out.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { DATA, DIALOG, DRAG_OUT, FIT, HIDDEN_STORE, INSIDE, ORDER_STORE, OUTSIDE, RECT, SCENE, SECTION, TOOLBAR, ZOOMOUT, dragSession, memoryStorage, physicalLines, replaceLocalStorage, visibleEntries, visibleIds, withLocalStorage } from "./toolbar-rect.ts";

test('drag out adds no command, IPC, storage key or i18n key', async () => {
  const catalogs = COMMAND_CATALOG.map(command => command.id);
  for (const name of [
    'HEADSUPHIDEOUT',
    'HEADSUPDRAGOUT',
    'HEADSUpDRAGOUT',
    'headsupDragOut',
    'HEADSUPHIDDEN',
    'headsupHidden',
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
});

test('the 13 rows, order, hidden and Corner invariants stay intact', async () => {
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
  assert.ok(toolbar.includes('onContextMenu={openCustomizeMenu}'));
});

test('the drag-out files stay within the code-file size gate', async () => {
  const files = [
    [DRAG_OUT, await readModule(DRAG_OUT)],
    [TOOLBAR, await readModule(TOOLBAR)],
    [HIDDEN_STORE, await readModule(HIDDEN_STORE)],
    [ORDER_STORE, await readModule(ORDER_STORE)],
    [DIALOG, await readModule(DIALOG)],
    [DATA, await readModule(DATA)],
    ['test/headsup-drag-out.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
