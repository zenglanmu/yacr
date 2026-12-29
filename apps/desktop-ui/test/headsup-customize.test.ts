// Mechanical heads-up view toolbar customization: hide individual real rows.
//
// One versioned localStorage key (`yacr.mechanical.headsupHidden`,
// `{version:1, hidden:[...]}`) persists the hidden subset of the 13 real
// toolbar rows. The store defaults to all visible, refuses to hide the last
// visible row, ignores unknown/duplicate ids, repairs malformed payloads and
// (re)hydrates on a restart. The dialog lists the rows in the real toolbar
// order with a checkbox each (label and glyph reused from the row), and the
// toolbar filters its ordered rows through that store and re-derives group
// separators. Right-clicking the toolbar/button opens the shared ContextMenu
// with one Customize row; the menu and dialog are mutually exclusive. No new
// CAD command, IPC or storage key beyond the one above is added.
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
  hydrateHeadsUpHidden,
  parseHeadsUpHiddenStorage,
  resetHeadsUpHidden,
  setHeadsUpItemVisible,
  subscribeHeadsUpHidden,
} from '../src/domains/mechanical/headsup-hidden-store.ts';
import {
  headsupVisibleSnapshot,
  resetHeadsUpVisibleState,
  toggleHeadsUpVisible,
} from '../src/domains/mechanical/headsup-visible-store.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { CSS, DIALOG, FIT, HIDDEN_STORE, HIDE_SHOW, IDS, ORIENTATION, PREVIOUS, SCOPE, SECTION, TOOLBAR, VIEW_SETTINGS, ZOOMOUT, hiddenArray, memoryStorage, physicalLines, replaceLocalStorage, rules, visibleIds, withLocalStorage } from "./hidden-store.ts";

test('the toolbar filters by order + hidden, recomputes separators and wires the shared single-row menu', async () => {
  resetHeadsUpOrder();
  resetHeadsUpHidden();
  resetHeadsUpVisibleState();
  setHeadsUpItemVisible(FIT, false);
  setHeadsUpItemVisible(SECTION, false);
  const ordered = headsupOrderedItems(headsupOrderSnapshot().order);
  const hidden = headsupHiddenSnapshot().hiddenIds;
  const visible = ordered.filter(item => !hidden.has(item.id));
  const entries = headsupEntries(visible);
  assert.deepEqual(
    entries.map(entry => (entry.kind === 'separator' ? '|' : entry.item.id.replace('mechanical.headsup.', ''))),
    [
      'previous', '|', 'isometric', 'style', '|', 'hide_show', '|',
      'appearance', '|', 'scene', '|', 'view_settings', '|',
      'orbit', 'pan', 'zoomin', 'zoomout',
    ],
    'hiding rows removes the buttons and regenerates the group separators',
  );
  assert.deepEqual(visible.map(item => item.id), IDS.filter(id => id !== FIT && id !== SECTION));
  const separators = entries.filter(entry => entry.kind === 'separator').length;
  assert.equal(
    separators,
    visible.slice(1).filter((item, index) => visible[index].group !== item.group).length,
    'one separator per group change of the filtered rows',
  );

  // Hiding a row keeps its position in the persisted order; showing it again
  // restores the same slot.
  resetHeadsUpOrder();
  resetHeadsUpHidden();
  moveHeadsUpItem(FIT, null);
  assert.equal(headsupOrderSnapshot().order[headsupOrderSnapshot().order.length - 1], FIT);
  const orderAfterMove = [...headsupOrderSnapshot().order];
  setHeadsUpItemVisible(FIT, false);
  assert.deepEqual(visibleIds(), IDS.filter(id => id !== FIT));
  setHeadsUpItemVisible(FIT, true);
  assert.equal(visibleIds()[visibleIds().length - 1], FIT, 'the re-shown row returns to its order slot');
  assert.deepEqual(headsupOrderSnapshot().order, orderAfterMove, 'hiding and showing never rewrites the order');
  resetHeadsUpOrder();

  // The three menu rows disappear with their buttons, and their portals are
  // guarded by the same hidden set.
  setHeadsUpItemVisible(ORIENTATION, false);
  setHeadsUpItemVisible(HIDE_SHOW, false);
  setHeadsUpItemVisible(VIEW_SETTINGS, false);
  assert.equal(visibleIds().includes(ORIENTATION), false);
  assert.equal(visibleIds().includes(HIDE_SHOW), false);
  assert.equal(visibleIds().includes(VIEW_SETTINGS), false);
  assert.equal(visibleIds().length, 10);
  resetHeadsUpHidden();

  const source = await readModule(TOOLBAR);
  assert.match(
    source,
    /import \{[\s\S]*?\bheadsupHiddenSnapshot\b[\s\S]*?\bsubscribeHeadsUpHidden\b[\s\S]*?\} from '\.\/headsup-hidden-store\.ts';/,
  );
  assert.ok(source.includes("import { HeadsUpCustomizeDialog } from './HeadsUpCustomizeDialog.tsx';"));
  assert.ok(source.includes('const hiddenSnapshot = useSyncExternalStore('), 'the toolbar subscribes to hidden rows');
  assert.ok(source.includes('subscribeHeadsUpHidden,'));
  assert.ok(source.includes('headsupHiddenSnapshot,'));
  assert.ok(source.includes('const orderedItems = headsupOrderedItems(orderSnapshot.order);'));
  assert.ok(source.includes('const hiddenIds = hiddenSnapshot.hiddenIds;'));
  assert.ok(source.includes('const visibleItems = orderedItems.filter(item => !hiddenIds.has(item.id));'));
  assert.ok(source.includes('{headsupEntries(renderedItems).map(entry => {'));
  assert.ok(source.includes('onContextMenu={openCustomizeMenu}'), 'toolbar and real buttons handle right-click');
  assert.ok(source.includes('event.preventDefault();'), 'the native context menu is replaced');
  assert.ok(source.includes('const openCustomizeMenu = (event: React.MouseEvent<Element>) => {'));
  assert.ok(source.includes('setOrientationAnchor(null);'));
  assert.ok(source.includes('setHideShowAnchor(null);'));
  assert.ok(source.includes('setViewSettingsAnchor(null);'));
  assert.ok(source.includes('setCustomizeAnchor({ x: event.clientX, y: event.clientY });'));

  assert.ok(source.includes('const HEADSUP_CUSTOMIZE_MENU: ContextMenuModel = {'));
  assert.ok(source.includes("id: 'headsup-customize',"));
  assert.ok(source.includes("key: 'mechanical.headsup.customize',"));
  assert.ok(source.includes('command: null,'));
  assert.ok(source.includes('enabled: true,'));
  assert.ok(source.includes("icon: 'settings',"));
  assert.ok(source.includes('menu={HEADSUP_CUSTOMIZE_MENU}'));
  assert.ok(source.includes('anchor={customizeAnchor}'));
  assert.ok(source.includes('setCustomizeOpen(true);'));
  assert.ok(source.includes('setCustomizeOpen(false);'));
  assert.ok(source.includes('{!toolbarVisible || customizeAnchor === null || typeof document === \'undefined\''));
  assert.ok(source.includes('{toolbarVisible && customizeOpen ? ('));
  assert.ok(source.includes('<HeadsUpCustomizeDialog onClose={() => setCustomizeOpen(false)} />'));
  assert.ok(source.includes('!toolbarVisible || orientationAnchor === null'));
  assert.ok(source.includes('hiddenIds.has(MECHANICAL_HEADSUP_ORIENTATION_ID)'));
  assert.ok(source.includes('hiddenIds.has(MECHANICAL_HEADSUP_HIDE_SHOW_ID)'));
  assert.ok(source.includes('hiddenIds.has(MECHANICAL_HEADSUP_VIEW_SETTINGS_ID)'));

  // Existing invariants stay: the overall switch still gates the whole toolbar
  // and the Confirmation Corner stays mounted outside it.
  assert.ok(source.includes('const toolbarVisible = headsUpVisible && shellVisible;'));
  const gateStart = source.indexOf('{toolbarVisible ? (');
  const gateEnd = source.indexOf(') : null}', gateStart);
  const render = source.indexOf('headsupEntries(renderedItems)');
  const corner = source.indexOf('<MechanicalConfirmationCorner />');
  assert.ok(gateStart > 0 && render > gateStart && gateEnd > render, 'rows stay inside the toolbar-only gate');
  assert.ok(corner > gateEnd, 'the Confirmation Corner stays outside the toolbar gate');

  assert.equal(source.includes('shell.canCommand(button.command)'), true, 'command admission stays');
  assert.equal(source.includes('shell.runStandardView(button.standardView)'), true);
  assert.equal(source.includes('shell.runCommand(button.command)'), true);
  assert.equal(source.includes('shell.runAction(button.action)'), true);
  for (const banned of ['invoke(', '@tauri-apps', 'localStorage', 'sessionStorage', 'indexedDB', "'cad_command'", '"cad_command"', 'queueCadCommand', 'fetch(']) {
    assert.equal(source.includes(banned), false, `the toolbar must not add ${banned}`);
  }
  assert.equal(/[\u3400-\u9fff\uf900-\ufaff]/.test(source), false, 'the toolbar: no hardcoded CJK');
  assert.ok(physicalLines(source) <= 1000, 'the toolbar stays under the code-file ceiling');

  const catalogs = COMMAND_CATALOG.map(command => command.id);
  for (const name of ['HEADSUPCUSTOMIZE', 'HEADSUpCUSTOMIZE', 'headsupCustomize', 'HEADSUPHIDDEN', 'headsupHidden']) {
    assert.equal(catalogs.includes(name), false, `${name} is not a CAD command`);
  }
});

test('the overall visibility switch and the hidden-row store stay independent', () => {
  setHeadsUpItemVisible(FIT, false);
  assert.equal(visibleIds().includes(FIT), false);
  assert.equal(headsupVisibleSnapshot().visible, true, 'hiding one row leaves the toolbar switch on');
  toggleHeadsUpVisible();
  assert.equal(headsupVisibleSnapshot().visible, false);
  assert.deepEqual(hiddenArray(), [FIT], 'hiding the toolbar leaves the row preference intact');
  toggleHeadsUpVisible();
  assert.equal(headsupVisibleSnapshot().visible, true);
  assert.deepEqual(hiddenArray(), [FIT], 'showing the toolbar restores the same hidden-row choice');
  setHeadsUpItemVisible(FIT, true);
  assert.deepEqual(visibleIds(), [...HEADSUP_DEFAULT_ORDER]);
});

test('the two new i18n keys exist in both catalogs and no other heads-up key is added', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['mechanical.headsup.customize'], '自定义…');
  assert.equal(en['mechanical.headsup.customize'], 'Customize…');
  assert.equal(zh['mechanical.headsup.customize_title'], '自定义视图工具栏');
  assert.equal(en['mechanical.headsup.customize_title'], 'Customize Heads-Up View Toolbar');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');
  for (const catalog of [zh, en]) {
    assert.deepEqual(
      Object.keys(catalog).filter(key => key.startsWith('mechanical.headsup.')).sort(),
      [
        'mechanical.headsup.customize',
        'mechanical.headsup.customize_title',
        'mechanical.headsup.label',
        'mechanical.headsup.view_settings',
      ],
    );
  }
});

test('the customize dialog stylesheet is mechanical-scoped and adds no external resource', async () => {
  const css = await readModule(CSS);
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, '');
  for (const { selector } of rules(css)) {
    for (const part of selector.split(',')) {
      assert.ok(part.trim().startsWith(SCOPE), `unscoped selector: ${part.trim()}`);
    }
  }
  for (const token of [
    '.sw-headsup-customize__backdrop',
    '.sw-headsup-customize',
    '.sw-headsup-customize__head',
    '.sw-headsup-customize__list',
    '.sw-headsup-customize__row',
    '.sw-headsup-customize__check',
    '.sw-headsup-customize__check input:focus-visible',
    '.sw-headsup-customize__check:has(input:disabled)',
    'position: fixed;',
    'overflow-y: auto;',
  ]) {
    assert.ok(clean.includes(token), `the stylesheet provides ${token}`);
  }
  assert.equal(/display:\s*none/.test(clean), false, 'nothing hides a real row via CSS');
  assert.equal(/https?:|@import|url\(/.test(clean), false, 'no external resource');
});

test('the customize files stay within the code-file size gate', async () => {
  const files = [
    [HIDDEN_STORE, await readModule(HIDDEN_STORE)],
    [DIALOG, await readModule(DIALOG)],
    [TOOLBAR, await readModule(TOOLBAR)],
    [CSS, await readModule(CSS)],
    ['test/headsup-customize.test.ts', await readFile(new URL(import.meta.url), 'utf8')],
  ];
  for (const [label, text] of files) {
    const lines = physicalLines(text);
    assert.ok(lines > 0 && lines <= 1000, `${label} has ${lines} lines`);
  }
});
