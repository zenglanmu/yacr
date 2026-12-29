// Split out of `commandmanager-float.test.ts` (piece 2) to keep both files within the 500-line gate.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  resetRibbonFloat,
  ribbonFloatSnapshot,
  setRibbonFloat,
  setRibbonFloatLock,
  setRibbonFloatPosition,
  subscribeRibbonFloat,
  toggleRibbonFloat,
} from '../src/domains/ui/ribbon-float-store.ts';
import {
  clampRibbonFloatPosition,
  dragRibbonFloatPosition,
} from '../src/domains/ui/ribbon-float-drag.ts';
import {
  RIBBON_COMMANDMANAGER_SECTION_ID,
  RIBBON_DOCK_COMMANDMANAGER_KEY,
  RIBBON_FLOAT_COMMANDMANAGER_KEY,
  RIBBON_FLOAT_ITEM_ID,
  ribbonFloatItem,
  withRibbonFloatItem,
} from '../src/domains/ui/ribbon-tab-float.ts';


const BAND = 'domains/ui/DomainRibbonBand.tsx';
const STORE = 'domains/ui/ribbon-float-store.ts';
const DRAG = 'domains/ui/ribbon-float-drag.ts';
const ROW = 'domains/ui/ribbon-tab-float.ts';
const CSS = 'domains/ui/commandmanager-float.css';

beforeEach(() => resetRibbonFloat());
afterEach(() => resetRibbonFloat());

function between(source, start, end) {
  const from = source.indexOf(start);
  assert.ok(from >= 0, `missing ${start}`);
  const to = source.indexOf(end, from);
  assert.ok(to > from, `missing ${end} after ${start}`);
  return source.slice(from, to);
}

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

function stripComments(css) {
  return css.replace(/\/\*[\s\S]*?\*\//g, '');
}

test('the float store defaults to docked and publishes immutable session snapshots', () => {
  const initial = ribbonFloatSnapshot();
  assert.equal(initial.floating, false, 'the CommandManager starts docked');
  assert.equal(initial.locked, false, 'the CommandManager starts unlocked');
  assert.deepEqual(initial.position, { x: 24, y: 120 }, 'the floating position starts at 24/120');
  assert.equal(Object.isFrozen(initial), true, 'the published default is frozen');
  assert.equal(Object.isFrozen(initial.position), true, 'the nested position is frozen');

  let calls = 0;
  const unsubscribe = subscribeRibbonFloat(() => { calls += 1; });

  toggleRibbonFloat();
  assert.equal(calls, 1, 'toggling publishes once');
  assert.equal(ribbonFloatSnapshot().floating, true, 'a docked band floats');
  assert.equal(initial.floating, false, 'the previous snapshot is unchanged');
  assert.equal(Object.isFrozen(ribbonFloatSnapshot()), true);

  setRibbonFloat(true);
  assert.equal(calls, 1, 'setting the same state publishes nothing');

  toggleRibbonFloat();
  assert.equal(calls, 2, 'docking publishes once');
  assert.equal(ribbonFloatSnapshot().floating, false, 'a floating band docks again');

  setRibbonFloat(true);
  assert.equal(calls, 3, 'an explicit change publishes once');
  const floating = ribbonFloatSnapshot();
  resetRibbonFloat();
  assert.equal(calls, 4, 'reset publishes once');
  assert.equal(ribbonFloatSnapshot().floating, false, 'reset restores the docked default');
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 24, y: 120 }, 'reset restores the default position');
  assert.equal(Object.isFrozen(ribbonFloatSnapshot()), true);
  assert.equal(floating.floating, true, 'the earlier floating snapshot is not mutated');

  resetRibbonFloat();
  assert.equal(calls, 4, 'resetting the default publishes nothing');
  unsubscribe();
  toggleRibbonFloat();
  assert.equal(calls, 4, 'an unsubscribed listener is not called');
});

test('the float position is finite, repeatable, persisted on change and frozen with the snapshot', () => {
  let calls = 0;
  const unsubscribe = subscribeRibbonFloat(() => { calls += 1; });
  const initial = ribbonFloatSnapshot();

  setRibbonFloatPosition(120, 80);
  assert.equal(calls, 1, 'moving the floating rectangle publishes once');
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 120, y: 80 });
  assert.equal(Object.isFrozen(ribbonFloatSnapshot().position), true, 'the published position is frozen');
  assert.deepEqual(initial.position, { x: 24, y: 120 }, 'the previous snapshot keeps its position');
  const moved = ribbonFloatSnapshot();

  setRibbonFloatPosition(120, 80);
  assert.equal(calls, 1, 'repeating the same position publishes nothing');
  for (const [x, y] of [
    [Number.NaN, 10],
    [10, Number.NaN],
    [Number.POSITIVE_INFINITY, 10],
    [10, Number.NEGATIVE_INFINITY],
  ]) {
    setRibbonFloatPosition(x, y);
  }
  assert.equal(calls, 1, 'non-finite coordinates are ignored');
  assert.equal(ribbonFloatSnapshot(), moved, 'an ignored position keeps the same snapshot');

  toggleRibbonFloat();
  assert.equal(calls, 2);
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 120, y: 80 }, 'toggling float keeps the position');
  setRibbonFloat(false);
  assert.equal(calls, 3);
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 120, y: 80 }, 'explicit float/dock keeps the position');

  setRibbonFloatPosition(-5, 9999);
  assert.equal(calls, 4, 'the store keeps finite raw coordinates; the component clamps');
  assert.deepEqual(ribbonFloatSnapshot().position, { x: -5, y: 9999 });

  setRibbonFloatLock(true);
  assert.equal(calls, 5);
  assert.equal(ribbonFloatSnapshot().locked, true);
  assert.deepEqual(ribbonFloatSnapshot().position, { x: -5, y: 9999 }, 'locking keeps the current position');
  setRibbonFloatPosition(10, 10);
  assert.equal(calls, 5, 'a locked band ignores position writes');
  assert.deepEqual(ribbonFloatSnapshot().position, { x: -5, y: 9999 });

  setRibbonFloatLock(false);
  assert.equal(calls, 6);
  assert.deepEqual(ribbonFloatSnapshot().position, { x: -5, y: 9999 }, 'unlocking keeps the position');
  assert.equal(ribbonFloatSnapshot().locked, false);

  resetRibbonFloat();
  assert.equal(calls, 7);
  assert.deepEqual(ribbonFloatSnapshot().position, { x: 24, y: 120 }, 'reset restores the default position');
  assert.equal(ribbonFloatSnapshot().floating, false);
  assert.equal(ribbonFloatSnapshot().locked, false);
  assert.equal(Object.isFrozen(ribbonFloatSnapshot().position), true);
  resetRibbonFloat();
  assert.equal(calls, 7, 'resetting the default publishes nothing');
  setRibbonFloatPosition(24, 120);
  assert.equal(calls, 7, 'repeating the default position publishes nothing');
  unsubscribe();
});

test('clampRibbonFloatPosition keeps the band inside the viewport and returns a frozen point', () => {
  const viewport = { width: 1024, height: 768 };
  const band = { width: 720, height: 400 };
  assert.deepEqual(clampRibbonFloatPosition({ x: 24, y: 120 }, viewport, band), { x: 24, y: 120 });
  assert.deepEqual(clampRibbonFloatPosition({ x: -100, y: -100 }, viewport, band), { x: 0, y: 0 });
  assert.deepEqual(clampRibbonFloatPosition({ x: 9999, y: 9999 }, viewport, band), { x: 304, y: 368 });
  assert.deepEqual(
    clampRibbonFloatPosition({ x: 50, y: 60 }, { width: 300, height: 400 }, band),
    { x: 0, y: 0 },
    'a band larger than the viewport pins to the origin',
  );
  assert.deepEqual(
    clampRibbonFloatPosition({ x: Number.NaN, y: Number.POSITIVE_INFINITY }, viewport, band),
    { x: 0, y: 0 },
    'non-finite positions fall back to the origin',
  );
  assert.deepEqual(
    clampRibbonFloatPosition({ x: 50, y: 60 }, { width: Number.NaN, height: 0 }, { width: Number.NaN, height: 0 }),
    { x: 0, y: 0 },
    'non-finite measurements fall back safely',
  );
  assert.equal(Object.isFrozen(clampRibbonFloatPosition({ x: 1, y: 2 }, viewport, band)), true);
});

test('dragRibbonFloatPosition applies the pointer delta and clamps the result', () => {
  const viewport = { width: 1024, height: 768 };
  const band = { width: 720, height: 400 };
  const origin = { x: 24, y: 120 };
  const start = { x: 200, y: 150 };
  assert.deepEqual(
    dragRibbonFloatPosition(origin, start, { x: 240, y: 190 }, viewport, band),
    { x: 64, y: 160 },
    'the rectangle moves by the pointer delta, not the absolute pointer',
  );
  assert.deepEqual(
    dragRibbonFloatPosition(origin, start, { x: 900, y: 900 }, viewport, band),
    { x: 304, y: 368 },
    'a drag past the viewport edge clamps',
  );
  assert.deepEqual(
    dragRibbonFloatPosition(origin, start, { x: Number.NaN, y: 190 }, viewport, band),
    { x: 24, y: 120 },
    'a bad pointer sample keeps the drag origin',
  );
  assert.equal(
    Object.isFrozen(dragRibbonFloatPosition(origin, start, { x: 240, y: 190 }, viewport, band)),
    true,
  );
});

test('the lock freezes float/dock changes until it is released and reset clears it', () => {
  let calls = 0;
  const unsubscribe = subscribeRibbonFloat(() => { calls += 1; });

  toggleRibbonFloat();
  assert.equal(ribbonFloatSnapshot().floating, true, 'the band floats while unlocked');
  assert.equal(calls, 1);

  setRibbonFloatLock(true);
  assert.equal(calls, 2, 'locking publishes once');
  const locked = ribbonFloatSnapshot();
  assert.equal(locked.locked, true);
  assert.equal(locked.floating, true, 'locking keeps the current floating state');
  assert.equal(Object.isFrozen(locked), true, 'the locked snapshot is frozen');

  setRibbonFloatLock(true);
  assert.equal(calls, 2, 'setting the same lock state publishes nothing');
  toggleRibbonFloat();
  setRibbonFloat(false);
  assert.equal(calls, 2, 'locked toggle/set are no-ops');
  assert.equal(ribbonFloatSnapshot(), locked, 'the snapshot is unchanged while locked');
  assert.equal(ribbonFloatSnapshot().floating, true, 'a locked floating band cannot dock');

  setRibbonFloatLock(false);
  assert.equal(calls, 3, 'unlocking publishes once');
  assert.equal(ribbonFloatSnapshot().locked, false);
  assert.equal(ribbonFloatSnapshot().floating, true, 'unlocking keeps the current floating state');

  setRibbonFloat(false);
  assert.equal(calls, 4, 'docking works again after unlocking');
  assert.equal(ribbonFloatSnapshot().floating, false, 'the band docks again');

  setRibbonFloatLock(true);
  assert.equal(calls, 5);
  toggleRibbonFloat();
  setRibbonFloat(true);
  assert.equal(calls, 5, 'a locked docked band cannot float');
  assert.equal(ribbonFloatSnapshot().floating, false, 'the docked state stays put while locked');

  resetRibbonFloat();
  assert.equal(calls, 6, 'reset publishes once from a non-default state');
  assert.equal(ribbonFloatSnapshot().floating, false, 'reset restores the docked default');
  assert.equal(ribbonFloatSnapshot().locked, false, 'reset releases the lock');
  assert.equal(Object.isFrozen(ribbonFloatSnapshot()), true);
  resetRibbonFloat();
  assert.equal(calls, 6, 'resetting the default publishes nothing');
  setRibbonFloatLock(false);
  assert.equal(calls, 6, 'repeating the default lock state publishes nothing');
  assert.equal(locked.floating, true, 'the earlier locked snapshot is not mutated');
  unsubscribe();
});

test('the deployable modules add no command, IPC, framework or DOM access', async () => {
  for (const [label, source] of [
    ['store', await readModule(STORE)],
    ['row', await readModule(ROW)],
    ['drag', await readModule(DRAG)],
  ]) {
    for (const token of ['invoke(', 'queueCadCommand', 'sessionStorage', 'indexedDB', 'cad_', 'cad_command', 'fetch(', '@tauri-apps', "from 'react'", 'window.', 'document.', 'getBoundingClientRect', 'addEventListener']) {
      assert.equal(source.includes(token), false, `${label} must not use ${token}`);
    }
    assert.ok(source.includes('command: null') || label === 'store' || label === 'drag', 'the row carries no CAD command');
  }
  const store = await readModule(STORE);
  assert.deepEqual(
    store.match(/['"]yacr\.[^'"]*['"]/g) ?? [],
    ["'yacr.mechanical.ribbonFloat'"],
    'the store references exactly its one storage key',
  );
  for (const label of ['row', 'drag']) {
    const source = label === 'row' ? await readModule(ROW) : await readModule(DRAG);
    assert.equal(source.includes('localStorage'), false, `the ${label} must not use localStorage`);
  }
});

test('the float/dock row is a state-driven, command-free action with stable ids', () => {
  const docked = ribbonFloatItem(false);
  assert.equal(docked.id, RIBBON_FLOAT_ITEM_ID);
  assert.equal(docked.id, 'ribbon-float-commandmanager');
  assert.equal(docked.key, RIBBON_FLOAT_COMMANDMANAGER_KEY);
  assert.equal(docked.key, 'ribbon.float_commandmanager');
  assert.equal(docked.command, null, 'the row is not a CAD command');
  assert.equal(docked.enabled, true, 'the row is always available');
  assert.equal(docked.checked, false, 'the row is an action, not a checkable state');
  assert.equal(docked.icon, 'move', 'a docked band offers the move/float glyph');

  const floating = ribbonFloatItem(true);
  assert.equal(floating.id, docked.id, 'the row id is stable across states');
  assert.equal(floating.key, RIBBON_DOCK_COMMANDMANAGER_KEY);
  assert.equal(floating.key, 'ribbon.dock_commandmanager');
  assert.equal(floating.command, null);
  assert.equal(floating.enabled, true);
  assert.equal(floating.checked, false);
  assert.equal(floating.icon, 'dock', 'a floating band offers the dock glyph');
  assert.notEqual(floating, docked, 'each menu build gets a fresh row');

  const lockedDocked = ribbonFloatItem(false, true);
  assert.equal(lockedDocked.id, docked.id, 'the locked row keeps its stable id');
  assert.equal(lockedDocked.key, RIBBON_FLOAT_COMMANDMANAGER_KEY, 'the locked row keeps its label');
  assert.equal(lockedDocked.command, null, 'the locked row is still not a CAD command');
  assert.equal(lockedDocked.enabled, false, 'the locked row is disabled');
  assert.equal(lockedDocked.checked, false);
  assert.equal(lockedDocked.icon, 'move', 'the locked row keeps its glyph');

  const lockedFloating = ribbonFloatItem(true, true);
  assert.equal(lockedFloating.id, docked.id);
  assert.equal(lockedFloating.key, RIBBON_DOCK_COMMANDMANAGER_KEY);
  assert.equal(lockedFloating.command, null);
  assert.equal(lockedFloating.enabled, false, 'a locked floating row is disabled too');
  assert.equal(lockedFloating.icon, 'dock');
});

test('the merge keeps the six existing sections and appends only the CommandManager row', () => {
  const row = { id: 'existing', key: 'existing.key', command: null, enabled: true, checked: false };
  const base = [
    { id: 'ribbon-tab-visibility', items: [row] },
    { id: RIBBON_COMMANDMANAGER_SECTION_ID, items: [row] },
    { id: 'ribbon-tab-reset', items: [row] },
  ];
  const merged = withRibbonFloatItem(base, true);
  assert.deepEqual(merged.map(section => section.id), base.map(section => section.id), 'no section is added, removed or reordered');
  assert.equal(merged.length, 3);
  assert.equal(merged[0].items.length, 1, 'other sections are untouched');
  assert.equal(merged[1].items.length, 2, 'the CommandManager section gains one row');
  assert.deepEqual(merged[1].items[1], ribbonFloatItem(true), 'the trailing row mirrors the current state');
  assert.equal(base[1].items.length, 1, 'the input sections are not mutated');
  assert.notEqual(merged[1].items, base[1].items, 'the merged row list is fresh');

  const docked = withRibbonFloatItem(base, false);
  assert.equal(docked[1].items[1].key, 'ribbon.float_commandmanager');
  assert.equal(docked[1].items[1].icon, 'move');

  const locked = withRibbonFloatItem(base, true, true);
  assert.deepEqual(merged.map(section => section.id), locked.map(section => section.id), 'locking adds no section or order change');
  assert.deepEqual(locked[1].items[1], ribbonFloatItem(true, true), 'the trailing row mirrors the live locked state');
  assert.equal(locked[1].items[1].enabled, false, 'the merged row is disabled while locked');
  assert.equal(base[1].items.length, 1, 'the locked merge still does not mutate the input');
});

test('the band reads the float store, adds the root class and toggles from the menu row', async () => {
  const source = await readModule(BAND);
  assert.ok(source.includes("from './ribbon-float-store.ts';"), 'the band reads the shared float store');
  assert.ok(source.includes("from './ribbon-tab-float.ts';"), 'the band uses the shared menu-row helper');
  assert.ok(source.includes("import './commandmanager-float.css';"), 'the floating stylesheet is loaded with the band');
  assert.ok(
    source.includes('const ribbonFloat = useSyncExternalStore(subscribeRibbonFloat, ribbonFloatSnapshot, ribbonFloatSnapshot);'),
    'the band subscribes to the float store like the other session stores',
  );
  assert.ok(source.includes('const floating = below && ribbonFloat.floating;'), 'only the below-placed mechanical band can float');
  assert.ok(source.includes("floating ? 'domain-ribbon--floating' : ''"), 'the root carries the stable floating class');
  assert.ok(source.includes("'region', 'region--ribbon', 'ribbon', 'domain-ribbon', 'app-region'"), 'the original root classes are kept');
  assert.ok(source.includes("below ? 'domain-ribbon--tabs-below' : ''"), 'the below-placement root class is kept');
  assert.ok(source.includes("below && !largeButtonsWithText ? 'domain-ribbon--compact-buttons' : ''"), 'the compact button class is kept');
  assert.ok(source.includes('withRibbonFloatItem(['), 'the menu keeps its six sections and merges the row');
  assert.ok(source.includes('], floating, ribbonFloat.locked),'), 'the merge follows the live float and lock state');

  const menu = between(source, 'menu={{', 'anchor={tabMenu}');
  assert.equal((menu.match(/\{ id: '/g) ?? []).length, 6, 'the menu still has exactly six literal sections');
  assert.equal((menu.match(/\bitems: /g) ?? []).length, 6, 'each literal section still carries one item list');
  for (const id of ['ribbon-tab-visibility', 'ribbon-tab-order', 'ribbon-button-display', 'ribbon-commandmanager', 'ribbon-customize', 'ribbon-tab-reset']) {
    assert.ok(menu.includes(`id: '${id}'`), `the ${id} section is preserved`);
  }
  assert.ok(menu.includes("{ id: 'ribbon-commandmanager', items: [ribbonEnableCommandManagerItem(ribbonDisplay.enabled)] }"), 'the enable row is preserved');
  assert.ok(menu.includes("{ id: 'ribbon-customize', items: [ribbonCustomizeItem()] },"), 'the customize row is preserved');
  assert.ok(menu.includes('items: [ribbonResetItem(ribbonDisplay, customTabs.tabs.length > 0 || builtInAdditionsTotal(customTabs) > 0)]'), 'the reset row is preserved');

  const run = between(source, 'onRun={item => {', 'onDismiss=');
  const branch = between(run, 'if (item.id === RIBBON_FLOAT_ITEM_ID) {', 'return;');
  assert.ok(branch.includes('toggleRibbonFloat();'), 'running the row toggles the float store');
  assert.ok(
    branch.includes('if (item.enabled && !ribbonFloat.locked) toggleRibbonFloat();'),
    'the float action runs only while the row is enabled and the CommandManager is unlocked',
  );
  assert.ok(branch.includes('setTabMenu(null);'), 'running the row closes the shortcut menu');
  assert.equal(branch.includes('setActiveId'), false, 'running the row keeps the active tab');
  assert.equal(branch.includes('queueCadCommand'), false, 'running the row queues no CAD command');
  assert.ok(
    run.indexOf('RIBBON_FLOAT_ITEM_ID') < run.indexOf('const id = ribbonTabIdFromVisibilityItemId(item.id);'),
    'the float row is handled before the visibility-id parse',
  );
  assert.ok(run.includes('if (item.id === RIBBON_TAB_RESET_ITEM_ID) {'), 'the existing reset branch is intact');
  assert.ok(run.includes('resetRibbonDisplayState();'));
  assert.ok(source.includes('aria-selected={entry.id === active.id}'), 'tab ARIA is preserved');
  assert.ok(source.includes('role="tabpanel" aria-label={tabLabel(t, active)}'), 'panel ARIA is preserved');
  assert.ok(source.includes('onContextMenu={event => {'), 'right-click menu wiring is preserved');
  assert.ok(source.includes('if (tabMenu !== null) return;'), 'the open menu still owns the shortcut');

  for (const token of ['invoke(', 'queueCadCommand', 'localStorage', 'sessionStorage', 'indexedDB', 'cad_command', 'fetch(', '@tauri-apps']) {
    assert.equal(source.includes(token), false, `the band must not add ${token}`);
  }
});
export { BAND, CSS, DRAG, ROW, STORE, between, physicalLines, stripComments };
