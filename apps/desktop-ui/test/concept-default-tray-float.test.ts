// The floating/docked Default Tray (round 138).
//
// Plain Node, no DOM: the store transitions, persistence roundtrip and viewport
// geometry are exercised directly, while the workspace/tray/window wiring is
// pinned with source assertions against the real files.
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import {
  conceptDefaultTrayDock,
  conceptDefaultTrayPosition,
  conceptTrayLayoutSnapshot,
  dockConceptDefaultTray,
  floatConceptDefaultTray,
  flushConceptTrayLayoutPersistence,
  reloadConceptTrayLayoutFromStorage,
  resetConceptTrayPanels,
  setConceptDefaultTrayDock,
  setConceptDefaultTrayPosition,
  setConceptTrayPanelVisible,
  subscribeConceptTrayLayout,
} from '../src/domains/concept/tray-layout.ts';
import {
  CONCEPT_TRAY_LAYOUT_STORAGE_KEY,
  parseConceptTrayStorage,
  resetConceptTrayStorageForTests,
  serializeConceptTrayStorage,
  setConceptTrayStorageForTests,
} from '../src/domains/concept/tray-storage.ts';
import {
  clampConceptFloatingTrayPosition,
  defaultConceptDefaultTrayPosition,
} from '../src/domains/concept/floating-panels.ts';
import {
  resetDomainStore,
  setTrayHidden,
  trayHidden,
} from '../src/domains/store.ts';

const KEY = CONCEPT_TRAY_LAYOUT_STORAGE_KEY;
const IDS = CONCEPT_TRAY.map(panel => panel.id);
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function defaultLayout() {
  return {
    hidden: [],
    order: [...IDS],
    floating: [],
    positions: {},
    trays: [],
    trayStack: [],
    defaultDock: 'right',
    defaultPosition: null,
  };
}

function createStorage(initial = {}) {
  const data = new Map(Object.entries(initial));
  const calls = { get: [], set: [], remove: [] };
  return {
    data,
    calls,
    getItem(key) {
      calls.get.push(key);
      return data.has(key) ? data.get(key) : null;
    },
    setItem(key, value) {
      calls.set.push([key, value]);
      data.set(key, String(value));
    },
    removeItem(key) {
      calls.remove.push(key);
      data.delete(key);
    },
  };
}

function restoreDefaults() {
  resetDomainStore();
  resetConceptTrayStorageForTests();
  resetConceptTrayPanels();
}

beforeEach(restoreDefaults);
afterEach(restoreDefaults);

test('the Default Tray starts docked right and dock transitions keep identity on no-ops', () => {
  restoreDefaults();
  assert.equal(conceptDefaultTrayDock(), 'right');
  assert.equal(conceptDefaultTrayPosition(), null);
  const initial = conceptTrayLayoutSnapshot();
  assert.equal(initial.defaultDock, 'right');
  assert.equal(initial.defaultPosition, null);
  assert.ok(Object.isFrozen(initial));

  let calls = 0;
  const off = subscribeConceptTrayLayout(() => { calls += 1; });
  for (const invalid of ['top', '', null, 1, {}, true]) {
    assert.equal(setConceptDefaultTrayDock(invalid), false, String(invalid));
  }
  assert.equal(setConceptDefaultTrayDock('right'), false);
  assert.equal(setConceptDefaultTrayPosition({ x: 1, y: 2 }), false, 'position only applies while floating');
  assert.equal(conceptTrayLayoutSnapshot(), initial);
  assert.equal(calls, 0);

  assert.equal(setConceptDefaultTrayDock('left'), true);
  assert.equal(conceptDefaultTrayDock(), 'left');
  assert.equal(calls, 1);
  const left = conceptTrayLayoutSnapshot();
  assert.equal(setConceptDefaultTrayDock('left'), false);
  assert.equal(conceptTrayLayoutSnapshot(), left);
  assert.equal(calls, 1);

  assert.equal(setConceptDefaultTrayDock('floating'), true);
  assert.equal(conceptDefaultTrayDock(), 'floating');
  assert.equal(conceptDefaultTrayPosition(), null);
  assert.equal(calls, 2);

  assert.equal(floatConceptDefaultTray({ x: 40, y: 60 }), true);
  assert.deepEqual(conceptDefaultTrayPosition(), { x: 40, y: 60 });
  assert.equal(calls, 3);
  const positioned = conceptTrayLayoutSnapshot();
  assert.equal(floatConceptDefaultTray({ x: 40, y: 60 }), false);
  assert.equal(conceptTrayLayoutSnapshot(), positioned);
  assert.equal(calls, 3);

  assert.equal(setConceptDefaultTrayPosition({ x: -5, y: -7 }), true);
  assert.deepEqual(conceptDefaultTrayPosition(), { x: 0, y: 0 });
  assert.equal(calls, 4);
  const zeroPosition = conceptTrayLayoutSnapshot();
  assert.equal(floatConceptDefaultTray(), false, 'an already floating tray without a position is a no-op');
  assert.equal(conceptTrayLayoutSnapshot(), zeroPosition);

  assert.equal(dockConceptDefaultTray(), true);
  assert.equal(conceptDefaultTrayDock(), 'right');
  assert.deepEqual(conceptDefaultTrayPosition(), { x: 0, y: 0 }, 'docking remembers the floating position');
  assert.equal(calls, 5);
  const docked = conceptTrayLayoutSnapshot();
  assert.equal(dockConceptDefaultTray('right'), false);
  assert.equal(dockConceptDefaultTray('top'), false);
  assert.equal(conceptTrayLayoutSnapshot(), docked);
  assert.equal(calls, 5);

  assert.equal(dockConceptDefaultTray('left'), true);
  assert.equal(conceptDefaultTrayDock(), 'left');
  assert.equal(floatConceptDefaultTray({ x: 12, y: 18 }), true);
  assert.equal(conceptDefaultTrayDock(), 'floating');
  assert.deepEqual(conceptDefaultTrayPosition(), { x: 12, y: 18 });

  resetConceptTrayPanels();
  assert.equal(conceptDefaultTrayDock(), 'right');
  assert.equal(conceptDefaultTrayPosition(), null);
  const settled = conceptTrayLayoutSnapshot();
  resetConceptTrayPanels();
  assert.equal(conceptTrayLayoutSnapshot(), settled, 'a second reset is stable');
  off();
});

test('stored v1 data without Default Tray fields docks right and validates new fields', () => {
  const base = {
    version: 1,
    hidden: [],
    order: IDS,
    floating: [],
    positions: {},
    trays: [],
    trayStack: [],
  };
  const missing = parseConceptTrayStorage(JSON.stringify(base), IDS, defaultLayout());
  assert.equal(missing.defaultDock, 'right');
  assert.equal(missing.defaultPosition, null);

  for (const invalid of ['top', '', 1, {}, true, null]) {
    const raw = JSON.stringify({ ...base, defaultDock: invalid });
    assert.equal(
      parseConceptTrayStorage(raw, IDS, defaultLayout()).defaultDock,
      'right',
      `defaultDock=${String(invalid)}`,
    );
  }
  for (const dock of ['left', 'right', 'floating']) {
    const raw = JSON.stringify({ ...base, defaultDock: dock });
    assert.equal(parseConceptTrayStorage(raw, IDS, defaultLayout()).defaultDock, dock);
  }

  const negative = parseConceptTrayStorage(
    JSON.stringify({ ...base, defaultDock: 'floating', defaultPosition: { x: -4, y: 8 } }),
    IDS,
    defaultLayout(),
  );
  assert.deepEqual(negative.defaultPosition, { x: 0, y: 8 });
  assert.ok(Object.isFrozen(negative.defaultPosition));
  for (const badPosition of [
    null,
    'nope',
    [],
    { x: '1', y: 2 },
    { x: Number.NaN, y: 2 },
    { x: Number.POSITIVE_INFINITY, y: 2 },
  ]) {
    const raw = JSON.stringify({ ...base, defaultDock: 'floating', defaultPosition: badPosition });
    assert.equal(parseConceptTrayStorage(raw, IDS, defaultLayout()).defaultPosition, null);
  }

  const payloadSnapshot = {
    ...defaultLayout(),
    defaultDock: 'floating',
    defaultPosition: { x: 25, y: 35 },
  };
  const raw = serializeConceptTrayStorage(payloadSnapshot);
  const payload = JSON.parse(raw);
  assert.equal(payload.defaultDock, 'floating');
  assert.deepEqual(payload.defaultPosition, { x: 25, y: 35 });
  const restored = parseConceptTrayStorage(raw, IDS, defaultLayout());
  assert.equal(restored.defaultDock, 'floating');
  assert.deepEqual(restored.defaultPosition, { x: 25, y: 35 });
  assert.ok(Object.isFrozen(restored.defaultPosition));
});

test('Default Tray dock and position changes persist and position drags coalesce', () => {
  const storage = createStorage();
  setConceptTrayStorageForTests(storage);
  resetConceptTrayPanels();

  let writes = storage.calls.set.length;
  assert.equal(floatConceptDefaultTray({ x: 1, y: 2 }), true);
  assert.equal(storage.calls.set.length, writes + 1, 'floating writes immediately');
  let stored = JSON.parse(storage.data.get(KEY));
  assert.equal(stored.defaultDock, 'floating');
  assert.deepEqual(stored.defaultPosition, { x: 1, y: 2 });

  writes = storage.calls.set.length;
  assert.equal(setConceptDefaultTrayPosition({ x: 5, y: 6 }), true);
  assert.equal(storage.calls.set.length, writes, 'drag positions wait for the coalesced save');
  assert.deepEqual(JSON.parse(storage.data.get(KEY)).defaultPosition, { x: 1, y: 2 });
  flushConceptTrayLayoutPersistence();
  assert.equal(storage.calls.set.length, writes + 1);
  stored = JSON.parse(storage.data.get(KEY));
  assert.deepEqual(stored.defaultPosition, { x: 5, y: 6 });

  assert.equal(setConceptDefaultTrayPosition({ x: 5, y: 6 }), false);
  assert.equal(storage.calls.set.length, writes + 1, 'an unchanged position writes nothing');

  assert.equal(dockConceptDefaultTray('left'), true);
  assert.equal(storage.calls.set.length, writes + 2);
  assert.equal(JSON.parse(storage.data.get(KEY)).defaultDock, 'left');
  assert.deepEqual(JSON.parse(storage.data.get(KEY)).defaultPosition, { x: 5, y: 6 });

  assert.equal(setConceptDefaultTrayDock('right'), true);
  assert.equal(storage.calls.set.length, writes + 3);
  assert.equal(storage.data.get(KEY), serializeConceptTrayStorage(conceptTrayLayoutSnapshot()));

  storage.data.set(KEY, serializeConceptTrayStorage({
    ...defaultLayout(),
    defaultDock: 'left',
    defaultPosition: { x: 9, y: 11 },
  }));
  reloadConceptTrayLayoutFromStorage();
  assert.equal(conceptDefaultTrayDock(), 'left');
  assert.deepEqual(conceptDefaultTrayPosition(), { x: 9, y: 11 });

  resetConceptTrayPanels();
  assert.equal(storage.data.has(KEY), false);
  assert.equal(conceptDefaultTrayDock(), 'right');
  assert.equal(conceptDefaultTrayPosition(), null);
});

test('the floating Default Tray starts left of centre and clamps into the viewport', () => {
  const start = defaultConceptDefaultTrayPosition({ width: 1280, height: 800 });
  assert.deepEqual(start, { x: 235, y: 160 });
  assert.ok(Object.isFrozen(start));
  const tiny = defaultConceptDefaultTrayPosition({ width: 200, height: 120 });
  assert.equal(tiny.x, 8);
  assert.ok(tiny.y >= 8);
  const clamped = clampConceptFloatingTrayPosition({ x: 5000, y: 5000 }, { width: 1280, height: 800 }, 340, 600);
  assert.deepEqual(clamped, { x: 1280 - 340 - 8, y: 800 - 600 - 8 });
});

test('floating the Default Tray stays independent of trayHidden and panel visibility', () => {
  restoreDefaults();
  assert.equal(floatConceptDefaultTray({ x: 20, y: 30 }), true);
  setTrayHidden(true);
  assert.equal(trayHidden(), true);
  assert.equal(conceptDefaultTrayDock(), 'floating');
  assert.deepEqual(conceptDefaultTrayPosition(), { x: 20, y: 30 });
  setTrayHidden(false);
  assert.equal(trayHidden(), false);
  assert.equal(conceptDefaultTrayDock(), 'floating');

  setConceptTrayPanelVisible('concept.materials', false);
  assert.ok(conceptTrayLayoutSnapshot().hidden.includes('concept.materials'));
  assert.equal(conceptDefaultTrayDock(), 'floating');
  resetConceptTrayPanels();
});

test('Workspace follows defaultDock and reserves no column while the Default Tray floats', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  assert.ok(workspace.includes("import React, { useSyncExternalStore } from 'react';"));
  assert.ok(workspace.includes("import {\n  conceptTrayLayoutSnapshot,\n  subscribeConceptTrayLayout,\n} from '../domains/concept/tray-layout.ts';"));
  assert.match(workspace, /conceptTrayLayout\.defaultDock === 'left'/);
  assert.match(workspace, /conceptTrayLayout\.defaultDock === 'floating'/);
  assert.match(workspace, /traySide === 'left' && !conceptTrayFloating/);
  assert.match(workspace, /traySide === 'right' && !conceptTrayFloating/);
  assert.ok(workspace.includes("!showStart && traySide === 'left'"));
  assert.ok(workspace.includes("!showStart && traySide === 'right'"));
  assert.doesNotMatch(workspace, /@tauri-apps|\binvoke\(|cad_command/);

  const domainTray = await readModule('domains/ui/DomainTray.tsx');
  assert.match(domainTray, /if \(domain === 'concept'\) \{/);
  assert.match(domainTray, /<ConceptTray panels=\{layout\.tray\} focusedPanel=\{focusedPanel\} side=\{side\} \/>/);
  assert.doesNotMatch(domainTray, /@tauri-apps|\binvoke\(|cad_command/);
});

test('the floating Default Tray is a fixed dialog that drags, clamps, docks, closes and handles Escape', async () => {
  const source = await readModule('domains/concept/ConceptTray.tsx');
  const hook = await readModule('domains/concept/useDefaultTrayMenu.ts');
  const shell = await readModule('domains/concept/DefaultTrayShell.tsx');
  const menu = await readModule('domains/concept/ConceptTrayMenu.tsx');
  const panel = await readModule('domains/concept/ConceptTrayPanel.tsx');
  assert.match(source, /readonly floating\?: boolean;/);
  assert.match(shell, /concept-tray--default concept-floating-tray concept-floating-tray--default/);
  assert.match(shell, /role="dialog"/);
  assert.match(shell, /aria-modal="false"/);
  assert.match(shell, /aria-labelledby=\{titleId\}/);
  assert.match(shell, /tabIndex=\{-1\}/);
  assert.match(shell, /style=\{\{ left: `\$\{floatingPosition\?\.x \?\? 0\}px`, top: `\$\{floatingPosition\?\.y \?\? 0\}px` \}\}/);
  assert.match(source, /clampConceptFloatingTrayPosition\(/);
  assert.match(source, /defaultConceptDefaultTrayPosition\(/);
  assert.match(source, /setConceptDefaultTrayPosition\(next\)/);
  assert.match(source, /setPointerCapture\(event\.pointerId\)/);
  assert.match(shell, /onPointerDown=\{onTitlePointerDown\}/);
  assert.match(shell, /onPointerMove=\{onTitlePointerMove\}/);
  assert.match(shell, /onPointerUp=\{onTitlePointerEnd\}/);
  assert.match(shell, /onPointerCancel=\{onTitlePointerEnd\}/);
  assert.match(shell, /onDoubleClick=\{onTitleDoubleClick\}/);
  assert.match(shell, /onKeyDown=\{onFloatingKeyDown\}/);
  assert.match(source, /event\.key !== 'Escape'/);
  assert.match(source, /tag === 'INPUT' \|\| tag === 'TEXTAREA' \|\| tag === 'SELECT' \|\| target\.isContentEditable/);
  assert.match(source, /setTrayHidden\(true\)/);
  assert.match(source, /dockConceptDefaultTray\('right'\)/);
  assert.match(shell, /t\('concept\.tray\.dock_default'\)/);
  assert.match(shell, /t\('concept\.tray\.hide_default'\)/);
  assert.match(shell, /<Icon name="pin" size=\{12\} \/>/);
  assert.match(shell, /<Icon name="close" size=\{11\} \/>/);

  assert.match(hook, /setConceptDefaultTrayDock\(dock\)/);
  assert.match(menu, /data-dock=\{entry\.dock\}/);
  assert.match(menu, /aria-current=\{defaultDock === entry\.dock \? 'true' : undefined\}/);
  assert.match(shell, /concept\.tray\.dock_left/);
  assert.match(shell, /concept\.tray\.dock_right/);
  assert.match(shell, /concept\.tray\.float_default/);
  assert.match(menu, /concept-default-tray__dock-item/);

  assert.match(source, /visibleConceptTrayPanels\(panels, layout\.hidden\)/);
  assert.match(hook, /conceptTrayMenuRows\(panels, layout\.hidden\)/);
  assert.match(source, /reorderConceptTrayPanel\(dragId, id, position\)/);
  assert.match(source, /floatConceptTrayPanel\(id, \{ x, y \}\)/);
  assert.match(source, /moveConceptTrayPanel\(id, event\.key === 'ArrowUp' \? -1 : 1\)/);
  assert.match(source, /hideConceptTrayPanel\(id\)/);
  assert.match(source, /onClosePanel=\{hidePanel\}/);
  assert.match(source, /beginConceptTrayPanelDrag\(id\)/);
  assert.match(hook, /openManageTraysDialog\(\)/);
  assert.match(panel, /<Body panel=\{panel\} \/>/);
  assert.doesNotMatch(source, /@tauri-apps|\binvoke\(|cad_command/);
  assert.doesNotMatch(hook, /@tauri-apps|\binvoke\(|cad_command/);
  assert.doesNotMatch(shell, /@tauri-apps|\binvoke\(|cad_command/);
});

test('the floating host mounts the Default Tray only while it floats and is shown on desktop', async () => {
  const host = await readModule('domains/concept/ConceptFloatingTrays.tsx');
  assert.match(host, /import \{ ConceptTray \} from '\.\/ConceptTray\.tsx';/);
  assert.match(host, /layout\.defaultDock === 'floating' && !defaultHidden && !mobile/);
  assert.match(host, /domainStoreSnapshot\(\)\.trayHidden/);
  assert.match(host, /domainStoreSnapshot\(\)\.focusedPanel/);
  assert.match(host, /<ConceptTray panels=\{CONCEPT_TRAY\} focusedPanel=\{focusedPanel\} floating \/>/);
  assert.match(host, /if \(panels\.length === 0 && !floatingDefault\) return null;/);
  assert.match(host, /if \(domain !== 'concept'\) return null;/);
  assert.doesNotMatch(host, /@tauri-apps|\binvoke\(|cad_command/);
});

test('the Default Tray floating styles are scoped and make the panel list scroll', async () => {
  const tray = await readModule('domains/concept/ConceptTray.tsx');
  assert.ok(tray.includes("import './concept-default-tray.css';"));
  const css = await readModule('domains/concept/concept-default-tray.css');
  assert.match(css, /\.concept-tray--default\.concept-tray--left \{/);
  assert.match(css, /flex: 0 0 var\(--sw-tray-w\);/);
  assert.match(css, /border-right: 1px solid var\(--sw-tray-border\);/);
  assert.match(css, /\.concept-tray--default\.concept-floating-tray--default \.concept-tray__panels \{/);
  assert.match(css, /overflow-y: auto;/);
  assert.match(css, /overscroll-behavior: contain;/);
  assert.match(css, /\.concept-tray--default \.concept-default-tray__dock-item\.is-current \{/);
  assert.match(css, /background: var\(--sw-tray-menu-hover\);/);
  assert.doesNotMatch(css, BANNED);
});

test('new Default Tray copy is bilingual and free of branding or development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.tray.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.tray.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same Default Tray keys');
  for (const key of ['concept.tray.dock_default', 'concept.tray.float_default', 'concept.tray.dock_left', 'concept.tray.dock_right']) {
    assert.ok(zh[key]?.length > 0, `zh-CN missing ${key}`);
    assert.ok(en[key]?.length > 0, `en missing ${key}`);
    assert.doesNotMatch(zh[key], BANNED, key);
    assert.doesNotMatch(en[key], BANNED, key);
  }
  assert.equal(zh['concept.tray.dock_default'], '停靠默认面板');
  assert.equal(en['concept.tray.dock_default'], 'Dock Default Tray');
  assert.equal(zh['concept.tray.float_default'], '浮动默认面板');
  assert.equal(en['concept.tray.float_default'], 'Float Default Tray');
  for (const file of [
    'domains/concept/tray-layout.ts',
    'domains/concept/tray-storage.ts',
    'domains/concept/floating-panels.ts',
    'domains/concept/ConceptTray.tsx',
    'domains/concept/useDefaultTrayMenu.ts',
    'domains/concept/ConceptTrayMenu.tsx',
    'domains/concept/ConceptTrayPanel.tsx',
    'domains/concept/DefaultTrayShell.tsx',
    'domains/concept/DefaultTrayPanelList.tsx',
    'domains/concept/ConceptFloatingTrays.tsx',
    'domains/concept/useFloatingTrayMenu.ts',
    'domains/concept/concept-default-tray.css',
  ]) {
    assert.doesNotMatch(await readModule(file), BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
