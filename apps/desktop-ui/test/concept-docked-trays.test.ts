// Docked named trays: store transitions, persisted dock sides and the
// workspace/rail source wiring (plain Node, no DOM).
import test, { afterEach, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  conceptTrayForPanel,
  conceptTrayLayoutSnapshot,
  createConceptTray,
  deleteConceptTray,
  dockedConceptTrays,
  floatConceptTrayPanel,
  listConceptTrays,
  makeConceptTrayFromPanel,
  reloadConceptTrayLayoutFromStorage,
  resetConceptTrayPanels,
  setConceptTrayDock,
  setConceptTrayPanel,
  setConceptTrayPanelVisible,
  setConceptTrayPosition,
  setConceptTrayVisible,
  subscribeConceptTrayLayout,
  visibleConceptTrayPanels,
} from '../src/domains/concept/tray-layout.ts';
import {
  CONCEPT_TRAY_LAYOUT_STORAGE_KEY,
  parseConceptTrayStorage,
  resetConceptTrayStorageForTests,
  serializeConceptTrayStorage,
  setConceptTrayStorageForTests,
} from '../src/domains/concept/tray-storage.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;
const IDS = CONCEPT_TRAY.map(panel => panel.id);

function restoreDefaults() {
  resetConceptTrayStorageForTests();
  resetConceptTrayPanels();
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

beforeEach(restoreDefaults);
afterEach(restoreDefaults);

test('setConceptTrayDock moves a named tray left/right/float and keeps its position', () => {
  const id = createConceptTray('Pro');
  assert.ok(id);
  assert.equal(setConceptTrayPanel(id, 'concept.materials', true), true);
  assert.equal(setConceptTrayPosition(id, { x: 12, y: 34 }), true);
  let calls = 0;
  const off = subscribeConceptTrayLayout(() => { calls += 1; });

  assert.equal(setConceptTrayDock(id, 'left'), true);
  assert.equal(calls, 1);
  let tray = listConceptTrays().find(entry => entry.id === id);
  assert.equal(tray?.dock, 'left');
  assert.deepEqual(tray?.position, { x: 12, y: 34 });
  assert.deepEqual(dockedConceptTrays('left').map(entry => entry.id), [id]);
  assert.deepEqual(dockedConceptTrays('right').map(entry => entry.id), []);
  assert.ok(Object.isFrozen(dockedConceptTrays('left')));

  const settled = conceptTrayLayoutSnapshot();
  assert.equal(setConceptTrayDock(id, 'left'), false, 'the same side publishes nothing');
  assert.equal(conceptTrayLayoutSnapshot(), settled, 'the snapshot identity is kept');
  assert.equal(calls, 1);

  assert.equal(setConceptTrayDock(id, 'right'), true);
  assert.equal(calls, 2);
  assert.deepEqual(dockedConceptTrays('left').map(entry => entry.id), []);
  assert.deepEqual(dockedConceptTrays('right').map(entry => entry.id), [id]);
  assert.deepEqual(listConceptTrays()[0].position, { x: 12, y: 34 });

  assert.equal(setConceptTrayDock(id, null), true);
  assert.equal(calls, 3);
  tray = listConceptTrays().find(entry => entry.id === id);
  assert.equal(tray?.dock, null);
  assert.deepEqual(tray?.position, { x: 12, y: 34 }, 'undocking reuses the floating position');
  assert.deepEqual(dockedConceptTrays('right'), []);
  off();
});

test('setConceptTrayDock ignores Default Tray, unknown ids and invalid sides', () => {
  const id = createConceptTray('Pro');
  assert.ok(id);
  const before = conceptTrayLayoutSnapshot();
  let calls = 0;
  const off = subscribeConceptTrayLayout(() => { calls += 1; });
  for (const side of ['up', '', undefined, 1, {}, 'LEFT']) {
    assert.equal(setConceptTrayDock(id, side), false, String(side));
  }
  assert.equal(setConceptTrayDock(CONCEPT_DEFAULT_TRAY_ID, 'left'), false);
  assert.equal(setConceptTrayDock('tray-unknown', 'left'), false);
  assert.equal(setConceptTrayDock('', 'left'), false);
  assert.equal(conceptTrayLayoutSnapshot(), before);
  assert.equal(calls, 0);
  assert.deepEqual(dockedConceptTrays('left'), []);
  off();
});

test('visibility, deletion and reset clear docked trays without changing panel ownership', () => {
  const id = createConceptTray('Pro');
  assert.ok(id);
  assert.equal(setConceptTrayPanel(id, 'concept.materials', true), true);
  assert.equal(setConceptTrayDock(id, 'left'), true);

  assert.equal(setConceptTrayVisible(id, false), true);
  assert.deepEqual(dockedConceptTrays('left'), [], 'a hidden docked tray renders no column');
  assert.equal(conceptTrayForPanel('concept.materials'), id, 'hiding the window keeps ownership');
  assert.equal(setConceptTrayVisible(id, true), true);
  assert.deepEqual(dockedConceptTrays('left').map(entry => entry.id), [id]);

  setConceptTrayPanelVisible('concept.materials', false);
  assert.deepEqual([...listConceptTrays()[0].panelIds], [], 'hiding a panel removes it from the tray');
  setConceptTrayPanelVisible('concept.materials', true);
  assert.equal(conceptTrayForPanel('concept.materials'), CONCEPT_DEFAULT_TRAY_ID);
  assert.deepEqual(dockedConceptTrays('left').map(entry => entry.id), [id]);

  assert.equal(deleteConceptTray(id), true);
  assert.deepEqual(dockedConceptTrays('left'), []);
  assert.equal(conceptTrayForPanel('concept.materials'), CONCEPT_DEFAULT_TRAY_ID);

  const other = createConceptTray('Right Side');
  assert.ok(other);
  assert.equal(setConceptTrayPanel(other, 'concept.scenes', true), true);
  assert.equal(setConceptTrayDock(other, 'right'), true);
  assert.deepEqual(dockedConceptTrays('right').map(entry => entry.id), [other]);
  resetConceptTrayPanels();
  assert.deepEqual(dockedConceptTrays('right'), []);
  assert.deepEqual([...conceptTrayLayoutSnapshot().trays], []);
});

test('docked trays keep their panels out of Default Tray and Make Tray stays floating', () => {
  const id = createConceptTray('Pro');
  assert.ok(id);
  assert.equal(setConceptTrayPanel(id, 'concept.materials', true), true);
  assert.equal(setConceptTrayDock(id, 'left'), true);
  const visible = visibleConceptTrayPanels(CONCEPT_TRAY).map(panel => panel.id);
  assert.equal(visible.includes('concept.materials'), false);
  assert.equal(visible.includes('concept.tags'), true);

  floatConceptTrayPanel('concept.scenes', { x: 40, y: 50 });
  const made = makeConceptTrayFromPanel('concept.scenes', 'Scene Tray');
  assert.ok(made);
  const tray = listConceptTrays().find(entry => entry.id === made);
  assert.equal(tray?.dock, null);
  assert.deepEqual(tray?.position, { x: 40, y: 50 });
});

test('serialize/parse roundtrips dock sides and tolerates old or invalid values', () => {
  const storage = createStorage();
  setConceptTrayStorageForTests(storage);
  const id = createConceptTray('Pro');
  assert.ok(id);
  assert.equal(setConceptTrayPanel(id, 'concept.materials', true), true);
  assert.equal(setConceptTrayPosition(id, { x: 5, y: 6 }), true);
  const writesBefore = storage.calls.set.length;
  assert.equal(setConceptTrayDock(id, 'right'), true);
  assert.equal(storage.calls.set.length, writesBefore + 1, 'docking persists immediately');
  const raw = storage.data.get(CONCEPT_TRAY_LAYOUT_STORAGE_KEY);
  assert.equal(JSON.parse(raw).trays[0].dock, 'right');
  assert.equal(raw, serializeConceptTrayStorage(conceptTrayLayoutSnapshot()));

  const restored = parseConceptTrayStorage(raw, IDS, defaultLayout());
  assert.equal(restored.trays[0].dock, 'right');
  assert.deepEqual(restored.trays[0].position, { x: 5, y: 6 });
  assert.ok(Object.isFrozen(restored.trays[0]));

  reloadConceptTrayLayoutFromStorage();
  assert.deepEqual(dockedConceptTrays('right').map(entry => entry.id), [id]);
  assert.deepEqual(listConceptTrays()[0].position, { x: 5, y: 6 });

  const legacy = JSON.stringify({
    version: 1,
    order: IDS,
    hidden: [],
    floating: [],
    positions: {},
    trays: [{
      id: 'tray-1',
      name: 'Old',
      panelIds: [],
      position: { x: 1, y: 2 },
      visible: true,
    }],
    trayStack: ['tray-1'],
  });
  const oldRestored = parseConceptTrayStorage(legacy, IDS, defaultLayout());
  assert.equal(oldRestored.trays[0].dock, null, 'old data without a dock side stays floating');

  for (const dock of ['top', '', 1, {}, true]) {
    const bad = JSON.parse(legacy);
    bad.trays[0].dock = dock;
    const parsed = parseConceptTrayStorage(JSON.stringify(bad), IDS, defaultLayout());
    assert.equal(parsed.trays[0].dock, null, String(dock));
  }
  const hiddenDocked = JSON.parse(legacy);
  hiddenDocked.trays[0].dock = 'left';
  hiddenDocked.trays[0].visible = false;
  const parsedHidden = parseConceptTrayStorage(JSON.stringify(hiddenDocked), IDS, defaultLayout());
  assert.equal(parsedHidden.trays[0].dock, 'left');
  assert.equal(parsedHidden.trays[0].visible, false);
  assert.equal(parsedHidden.trays[0].position.x, 1);
});

test('floating tray host renders only floating trays and the docked rail only docked visible ones', async () => {
  const floatingHost = await readModule('domains/concept/ConceptCustomTrays.tsx');
  const floatingHook = await readModule('domains/concept/useCustomTrayMenu.ts');
  const floatingMenu = await readModule('domains/concept/CustomTrayMenu.tsx');
  assert.match(floatingHost, /export function CustomTrayPanel\(/);
  assert.match(floatingHost, /tray\.visible && tray\.dock === null/);
  assert.match(floatingHost, /tray\.dock === null && !layout\.trayStack\.includes\(tray\.id\)/);
  assert.match(floatingHook, /setConceptTrayDock\(tray\.id, dock\)/);
  assert.match(floatingMenu, /onSelectDock\(entry\.dock\)/);
  assert.match(floatingMenu, /data-dock=\{entry\.dock \?\? 'float'\}/);
  assert.match(floatingMenu, /aria-current=\{tray\.dock === entry\.dock \? 'true' : undefined\}/);
  assert.match(floatingMenu, /concept\.tray\.dock_float/);
  assert.doesNotMatch(floatingHost, /createPortal/);
  assert.doesNotMatch(floatingMenu, /createPortal/);

  const rail = await readModule('domains/concept/ConceptDockedTrays.tsx');
  const railMenu = await readModule('domains/concept/useDockedTrayMenu.ts');
  assert.match(rail, /import \{ CustomTrayPanel \} from '\.\/ConceptCustomTrays\.tsx';/);
  assert.match(rail, /import \{ panelMenuTrigger, useDockedTrayMenu \} from '\.\/useDockedTrayMenu\.ts';/);
  assert.match(rail, /export function ConceptDockedTrays\(\{ side \}: ConceptDockedTraysProps\)/);
  assert.match(rail, /dockedConceptTrays\(side\)/);
  assert.match(rail, /if \(trays\.length === 0\) return null;/);
  assert.match(rail, /data-dock-side=\{side\}/);
  assert.match(rail, /side === 'left' \? 'concept\.trays\.dock_rail_left' : 'concept\.trays\.dock_rail_right'/);
  assert.match(rail, /setConceptTrayDock\(tray\.id, null\)/);
  assert.match(rail, /setConceptTrayVisible\(tray\.id, false\)/);
  assert.match(rail, /useDockedTrayMenu\(\{ tray \}\)/);
  assert.match(rail, /onClick=\{\(\) => toggleMenuRow\(row\.id\)\}/);
  assert.match(railMenu, /conceptCustomTrayMenuRows\(tray\.id\)/);
  assert.match(railMenu, /toggleConceptCustomTrayPanel\(tray\.id, rowId\)/);
  assert.match(railMenu, /export function useDockedTrayMenu\(/);
  assert.match(rail, /reorderConceptCustomTrayPanel\(tray\.id, active, targetId, position\)/);
  assert.match(rail, /moveConceptCustomTrayPanel\(tray\.id, id, event\.key === 'ArrowUp' \? -1 : 1\)/);
  assert.match(rail, /beginConceptTrayPanelDrag\(id, tray\.id\)/);
  assert.match(rail, /moveConceptPanelBetweenTrays\(draggedId, tray\.id\)/);
  assert.match(rail, /markConceptTrayPanelDropHandled\(\)/);
  assert.match(rail, /role="region"/);
  assert.match(rail, /role="menu"/);
  assert.match(rail, /role="menuitemcheckbox"/);
  assert.match(rail, /data-tray=\{tray\.id\}/);
  assert.doesNotMatch(rail, /createPortal|@tauri-apps|\binvoke\(|cad_command/);

  const defaultTray = await readModule('domains/concept/ConceptTray.tsx');
  const defaultHook = await readModule('domains/concept/useDefaultTrayMenu.ts');
  const defaultMenu = await readModule('domains/concept/ConceptTrayMenu.tsx');
  assert.doesNotMatch(`${defaultTray}\n${defaultHook}\n${defaultMenu}`, /setConceptTrayDock\(/);
  assert.match(defaultHook, /setConceptDefaultTrayDock\(dock\)/);
  assert.match(defaultMenu, /onSelectDock\(entry\.dock\)/);
});

test('Workspace puts the concept rails beside the canvas and other domains are unchanged', async () => {
  const workspace = await readModule('components/Workspace.tsx');
  assert.match(workspace, /import \{ ConceptDockedTrays \} from '\.\.\/domains\/concept\/ConceptDockedTrays\.tsx';/);
  const toolbar = workspace.indexOf('<DomainToolbar />');
  const leftRail = workspace.indexOf('<ConceptDockedTrays side="left" />');
  const canvas = workspace.indexOf('className="workspace__canvas"');
  const rightRail = workspace.indexOf('<ConceptDockedTrays side="right" />');
  const rightTray = workspace.indexOf('<DomainTray side="right" />');
  assert.ok(toolbar > 0 && toolbar < leftRail, 'the left rail follows the tool column');
  assert.ok(leftRail < canvas, 'the left rail is a flex column before the canvas');
  assert.ok(canvas < rightRail, 'the right rail follows the canvas');
  assert.ok(rightRail < rightTray, 'the right rail sits before Default Tray');
  const conditions = workspace.match(/slotsDesktop && !viewer && !showStart && renderedDomainId === 'concept'/g) ?? [];
  assert.ok(conditions.length >= 2, 'both rails are desktop-only, non-start and concept-only');
  assert.ok(workspace.includes("!showStart && traySide === 'left'"));
  assert.ok(workspace.includes("!showStart && traySide === 'right'"));
});

test('Manage Trays offers a real dock side choice for the selected named tray', async () => {
  const source = await readModule('domains/concept/ManageTraysDialog.tsx');
  const dock = await readModule('domains/concept/ManageTraysDock.tsx');
  assert.match(source, /setConceptTrayDock/);
  assert.match(dock, /role="radiogroup"/);
  assert.match(dock, /role="radio"/);
  assert.match(dock, /aria-checked=\{selectedCustom\.dock === entry\.dock\}/);
  assert.match(source, /setConceptTrayDock\(selectedCustom\.id, dock\)/);
  assert.match(dock, /onClick=\{\(\) => onSetDock\(entry\.dock\)\}/);
  assert.match(source, /onSetDock=\{setSelectedTrayDock\}/);
  assert.match(dock, /concept\.trays\.dock_label/);
  assert.match(dock, /concept\.trays\.dock_left/);
  assert.match(dock, /concept\.trays\.dock_right/);
  assert.match(dock, /concept\.trays\.dock_float/);
  assert.match(source, /setConceptTrayVisible\(selectedCustom\.id, visible\)/);
  assert.match(dock, /onChange=\{event => onSetVisible\(event\.target\.checked\)\}/);
  assert.match(source, /onSetVisible=\{setSelectedTrayVisible\}/);
  assert.doesNotMatch(source, /createPortal/);
  assert.doesNotMatch(dock, /createPortal/);

  const css = await readModule('domains/concept/concept-docked-trays.css');
  assert.match(css, /\.workspace > \.concept-docked-trays \{/);
  assert.match(css, /flex:\s*0 0 250px;/);
  assert.match(css, /width:\s*250px;/);
  assert.match(css, /flex-direction:\s*column;/);
  assert.match(css, /overflow-y:\s*auto;/);
  assert.match(css, /\.concept-docked-trays--left \{\s*border-right:\s*1px solid/);
  assert.match(css, /\.concept-docked-trays--right \{\s*border-left:\s*1px solid/);
  assert.match(css, /\.concept-tray--default\.concept-docked-tray \{/);
  assert.match(css, /\.concept-docked-tray__titlebar \{/);
  assert.match(css, /\.concept-manage-trays__dock \{/);
  assert.match(css, /var\(--sw-tray-bg/);
  assert.match(css, /var\(--focus\)/);
});

test('dock copy is bilingual, key-consistent and free of branding and development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const prefix = key =>
    key.startsWith('concept.trays.') || key.startsWith('concept.tray.') || key.startsWith('concept.traywindow.');
  assert.deepEqual(
    Object.keys(zh).filter(prefix).sort(),
    Object.keys(en).filter(prefix).sort(),
    'both catalogs carry the same tray keys',
  );
  for (const key of [
    'concept.tray.dock_left',
    'concept.tray.dock_right',
    'concept.tray.dock_float',
    'concept.trays.dock_label',
    'concept.trays.dock_left',
    'concept.trays.dock_right',
    'concept.trays.dock_float',
    'concept.trays.dock_rail_left',
    'concept.trays.dock_rail_right',
  ]) {
    assert.ok(zh[key]?.length > 0, `zh-CN missing ${key}`);
    assert.ok(en[key]?.length > 0, `en missing ${key}`);
    assert.doesNotMatch(zh[key], BANNED, key);
    assert.doesNotMatch(en[key], BANNED, key);
    const zhPlaceholders = [...zh[key].matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  assert.equal(zh['concept.tray.dock_left'], '停靠到左侧');
  assert.equal(en['concept.tray.dock_left'], 'Dock Left');
  assert.equal(zh['concept.tray.dock_right'], '停靠到右侧');
  assert.equal(en['concept.tray.dock_right'], 'Dock Right');
  assert.equal(zh['concept.tray.dock_float'], '取消停靠（浮动）');
  assert.equal(en['concept.tray.dock_float'], 'Undock (Float)');
  assert.equal(zh['concept.trays.dock_label'], '停靠位置');
  assert.equal(en['concept.trays.dock_label'], 'Dock position');

  for (const file of [
    'domains/concept/tray-layout.ts',
    'domains/concept/tray-storage.ts',
    'domains/concept/ConceptCustomTrays.tsx',
    'domains/concept/useCustomTrayMenu.ts',
    'domains/concept/CustomTrayPanel.tsx',
    'domains/concept/CustomTrayMenu.tsx',
    'domains/concept/ConceptDockedTrays.tsx',
    'domains/concept/useDockedTrayMenu.ts',
    'domains/concept/concept-docked-trays.css',
    'domains/concept/ManageTraysDialog.tsx',
    'domains/concept/useManageTraysState.ts',
    'domains/concept/ManageTraysChrome.tsx',
    'domains/concept/ManageTraysList.tsx',
    'domains/concept/ManageTraysDock.tsx',
    'domains/concept/ManageTraysPanels.tsx',
  ]) {
    assert.doesNotMatch(await readModule(file), BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
