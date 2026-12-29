// Named trays, Make Tray, New Tray and Manage Trays (round 127).
//
// Store transitions are exercised directly (creation, names, unique panel
// ownership, hide/show/floating interactions, deletion fallback, reset,
// stacking, positions and Make Tray). The React windows and wiring are
// source-checked because these suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  conceptTrayForPanel,
  conceptTrayLayoutSnapshot,
  conceptTrayNameTaken,
  conceptTrayStack,
  createConceptTray,
  deleteConceptTray,
  floatConceptTrayPanel,
  floatingConceptTrayPanelIds,
  isConceptTrayPanelVisible,
  listConceptTrays,
  makeConceptTrayFromPanel,
  moveConceptCustomTrayPanel,
  moveConceptPanelBetweenTrays,
  raiseConceptTray,
  renameConceptTray,
  reorderConceptCustomTrayPanel,
  resetConceptTrayPanels,
  setConceptTrayPanel,
  setConceptTrayPanelVisible,
  setConceptTrayPosition,
  setConceptTrayVisible,
  subscribeConceptTrayLayout,
  visibleConceptTrayPanels,
} from '../src/domains/concept/tray-layout.ts';
import {
  closeManageTraysDialog,
  manageTraysDialogOpen,
  manageTraysNewInputOpen,
  manageTraysPanelRows,
  manageTraysSelectedTrayId,
  openManageTraysDialogForNewTray,
  selectManageTraysTray,
} from '../src/domains/concept/manage-trays-dialog.ts';
import { suggestConceptTrayName } from '../src/domains/concept/tray-names.ts';
import {
  conceptTrayMenuItemId,
  conceptTrayMenuChecked,
  conceptTrayPanelAction,
} from '../src/domains/concept/tray-menu.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { BANNED, restoreDefaults, rowFor, trayById } from "./named-start.ts";

test('panels inside one named tray reorder before/after and by keyboard offset', () => {
  restoreDefaults();
  const a = createConceptTray('A');
  const b = createConceptTray('B');
  assert.ok(a);
  assert.ok(b);
  for (const id of ['concept.materials', 'concept.tags', 'concept.styles']) {
    assert.equal(setConceptTrayPanel(a, id, true), true);
  }
  assert.equal(setConceptTrayPanel(b, 'concept.fog', true), true);
  assert.deepEqual([...trayById(a).panelIds], ['concept.materials', 'concept.tags', 'concept.styles']);

  let calls = 0;
  const off = subscribeConceptTrayLayout(() => { calls += 1; });
  const ids = () => [...trayById(a).panelIds];

  assert.equal(reorderConceptCustomTrayPanel(a, 'concept.styles', 'concept.materials', 'before'), true);
  assert.deepEqual(ids(), ['concept.styles', 'concept.materials', 'concept.tags']);
  assert.equal(calls, 1);

  assert.equal(reorderConceptCustomTrayPanel(a, 'concept.styles', 'concept.tags', 'after'), true);
  assert.deepEqual(ids(), ['concept.materials', 'concept.tags', 'concept.styles']);
  assert.equal(calls, 2);

  const settled = conceptTrayLayoutSnapshot();
  assert.equal(reorderConceptCustomTrayPanel(a, 'concept.styles', 'concept.tags', 'after'), false);
  assert.equal(moveConceptCustomTrayPanel(a, 'concept.materials', -1), false, 'top boundary');
  assert.equal(moveConceptCustomTrayPanel(a, 'concept.styles', 1), false, 'bottom boundary');
  assert.equal(conceptTrayLayoutSnapshot(), settled);
  assert.equal(calls, 2);

  assert.equal(moveConceptCustomTrayPanel(a, 'concept.tags', -1), true);
  assert.deepEqual(ids(), ['concept.tags', 'concept.materials', 'concept.styles']);
  assert.equal(calls, 3);
  assert.equal(moveConceptCustomTrayPanel(a, 'concept.tags', 1), true);
  assert.deepEqual(ids(), ['concept.materials', 'concept.tags', 'concept.styles']);
  assert.equal(calls, 4);

  const rejected = conceptTrayLayoutSnapshot();
  assert.equal(reorderConceptCustomTrayPanel(a, 'concept.fog', 'concept.materials', 'before'), false);
  assert.equal(reorderConceptCustomTrayPanel(a, 'concept.materials', 'concept.fog', 'before'), false);
  assert.equal(reorderConceptCustomTrayPanel(a, 'concept.materials', 'concept.materials', 'before'), false);
  assert.equal(reorderConceptCustomTrayPanel('tray-unknown', 'concept.materials', 'concept.tags', 'before'), false);
  assert.equal(reorderConceptCustomTrayPanel(CONCEPT_DEFAULT_TRAY_ID, 'concept.materials', 'concept.tags', 'before'), false);
  assert.equal(reorderConceptCustomTrayPanel(b, 'concept.materials', 'concept.fog', 'before'), false);
  assert.equal(reorderConceptCustomTrayPanel(b, 'concept.fog', 'concept.materials', 'before'), false);
  assert.equal(moveConceptCustomTrayPanel(a, 'concept.fog', 1), false);
  assert.equal(moveConceptCustomTrayPanel(b, 'concept.materials', 1), false);
  assert.equal(moveConceptCustomTrayPanel(a, 'concept.materials', 0), false);
  assert.equal(moveConceptCustomTrayPanel(a, 'concept.materials', Number.NaN), false);
  assert.equal(moveConceptCustomTrayPanel(a, '', 1), false);
  assert.equal(moveConceptCustomTrayPanel('tray-unknown', 'concept.materials', 1), false);
  assert.equal(moveConceptCustomTrayPanel(CONCEPT_DEFAULT_TRAY_ID, 'concept.materials', 1), false);
  assert.equal(conceptTrayLayoutSnapshot(), rejected);
  assert.equal(calls, 4);

  // The default-tray order and the other named tray are untouched.
  assert.deepEqual([...conceptTrayLayoutSnapshot().order], CONCEPT_TRAY.map(panel => panel.id));
  assert.deepEqual([...trayById(b).panelIds], ['concept.fog']);
  // Cross-tray moves still append; new members still join at the end.
  assert.equal(setConceptTrayPanel(a, 'concept.shadows', true), true);
  assert.deepEqual(ids(), ['concept.materials', 'concept.tags', 'concept.styles', 'concept.shadows']);
  assert.equal(moveConceptPanelBetweenTrays('concept.styles', b), true);
  assert.deepEqual([...trayById(b).panelIds], ['concept.fog', 'concept.styles']);
  assert.deepEqual(ids(), ['concept.materials', 'concept.tags', 'concept.shadows']);

  off();
  restoreDefaults();
});

test('custom tray reorder helpers are safe for empty, single-panel and hidden panels', () => {
  restoreDefaults();
  const empty = createConceptTray('Empty');
  const single = createConceptTray('Single');
  assert.ok(empty);
  assert.ok(single);
  assert.equal(reorderConceptCustomTrayPanel(empty, 'concept.materials', 'concept.tags', 'before'), false);
  assert.equal(moveConceptCustomTrayPanel(empty, 'concept.materials', 1), false);
  assert.equal(setConceptTrayPanel(single, 'concept.materials', true), true);
  assert.equal(reorderConceptCustomTrayPanel(single, 'concept.materials', 'concept.materials', 'before'), false);
  assert.equal(moveConceptCustomTrayPanel(single, 'concept.materials', -1), false);
  assert.equal(moveConceptCustomTrayPanel(single, 'concept.materials', 1), false);

  const pair = createConceptTray('Pair');
  assert.ok(pair);
  assert.equal(setConceptTrayPanel(pair, 'concept.materials', true), true);
  assert.equal(setConceptTrayPanel(pair, 'concept.tags', true), true);
  assert.equal(reorderConceptCustomTrayPanel(pair, 'concept.tags', 'concept.materials', 'before'), true);
  assert.deepEqual([...trayById(pair).panelIds], ['concept.tags', 'concept.materials']);
  setConceptTrayPanelVisible('concept.tags', false);
  assert.deepEqual([...trayById(pair).panelIds], ['concept.materials']);
  assert.equal(reorderConceptCustomTrayPanel(pair, 'concept.tags', 'concept.materials', 'before'), false);
  assert.equal(deleteConceptTray(pair), true);
  assert.equal(conceptTrayForPanel('concept.materials'), CONCEPT_DEFAULT_TRAY_ID);
  resetConceptTrayPanels();
  assert.deepEqual([...listConceptTrays()], []);
  restoreDefaults();
});

test('custom tray windows wire in-tray drag reorder and Alt+Arrow movement', async () => {
  const source = await readModule('domains/concept/ConceptCustomTrays.tsx');
  const panelView = await readModule('domains/concept/CustomTrayPanel.tsx');
  assert.match(source, /reorderConceptCustomTrayPanel\(tray\.id, active, targetId, position\)/);
  assert.match(source, /moveConceptCustomTrayPanel\(tray\.id, id, event\.key === 'ArrowUp' \? -1 : 1\)/);
  assert.match(source, /beginConceptTrayPanelDrag\(id, tray\.id\)/);
  assert.match(source, /activeConceptTrayPanelDragSource\(\) !== tray\.id/);
  assert.match(panelView, /aria-keyshortcuts="Alt\+ArrowUp Alt\+ArrowDown"/);
  assert.match(source, /event\.altKey/);
  assert.match(panelView, /onKeyDown=\{event => onMoveKey\(event, panel\.id\)\}/);
  assert.match(panelView, /data-dragging=\{dragging \? 'true' : undefined\}/);
  assert.match(panelView, /data-drop=\{dropPosition \?\? undefined\}/);
  assert.match(panelView, /concept-traymanager__drag-source/);
  assert.match(panelView, /concept-traymanager__drop-before/);
  assert.match(panelView, /concept-traymanager__drop-after/);
  assert.match(source, /event\.stopPropagation\(\)/);
  assert.match(source, /onPointerDown=\{onPointerDown\}/);
  assert.match(source, /onClick=\{\(\) => setConceptTrayVisible\(tray\.id, false\)\}/);
  assert.match(source, /moveConceptPanelBetweenTrays\(dragId, tray\.id\)/);

  const css = await readModule('domains/concept/concept-custom-trays.css');
  assert.match(css, /\.concept-custom-trays \.concept-custom-tray \.concept-traymanager__drag-source \{\s*opacity:\s*0\.55;/);
  assert.match(css, /\.concept-custom-trays \.concept-custom-tray \.concept-traymanager__drop-before \{\s*box-shadow:\s*inset 0 2px 0 0 #007ec0;/);
  assert.match(css, /\.concept-custom-trays \.concept-custom-tray \.concept-traymanager__drop-after \{\s*box-shadow:\s*inset 0 -2px 0 0 #007ec0;/);

  const drag = await readModule('domains/concept/tray-drag.ts');
  assert.match(drag, /activeSourceTrayId/);
  assert.match(drag, /export function beginConceptTrayPanelDrag\(panelId: string, sourceTrayId\?: string\)/);
  assert.match(drag, /export function activeConceptTrayPanelDragSource\(\): string \| null/);
  assert.match(drag, /activeSourceTrayId = null/);
});

test('floating windows offer the Make Tray context-menu row and old tray drag stays wired', async () => {
  const floating = await readModule('domains/concept/ConceptFloatingTrays.tsx');
  const floatingMenu = await readModule('domains/concept/useFloatingTrayMenu.ts');
  assert.match(floatingMenu, /makeConceptTrayFromPanel/);
  assert.match(floatingMenu, /suggestConceptTrayName\(t\)/);
  assert.match(floatingMenu, /conceptFloatingTrayMenuModel\(panelId\)/);
  assert.match(floating, /onContextMenu=\{openMenu\}/);
  assert.match(floating, /role="menuitem"/);

  const tray = await readModule('domains/concept/ConceptTray.tsx');
  assert.match(tray, /beginConceptTrayPanelDrag\(id\)/);
  assert.match(tray, /consumeConceptTrayPanelDropHandled\(\)/);
  assert.match(tray, /endConceptTrayPanelDrag\(\)/);
  assert.match(tray, /activeConceptTrayPanelDrag\(\)/);
  assert.match(tray, /conceptTrayDraggedPanel\(event\)/);
  assert.match(tray, /moveConceptPanelBetweenTrays\(crossId, CONCEPT_DEFAULT_TRAY_ID\)/);
  assert.match(tray, /markConceptTrayPanelDropHandled\(\)/);
  assert.match(tray, /reorderConceptTrayPanel\(dragId, id, position\)/);
  assert.match(tray, /floatConceptTrayPanel\(id, \{ x, y \}\)/);
  assert.match(tray, /moveConceptTrayPanel\(id, event\.key === 'ArrowUp' \? -1 : 1\)/);

  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  assert.match(host, /import \{ ConceptCustomTrays \} from '\.\/ConceptCustomTrays\.tsx';/);
  assert.match(host, /<ConceptCustomTrays \/>/);
});

test('New Tray is no longer pending and the tray copy is bilingual and user-facing', async () => {
  const fixture = JSON.parse(await readFile(
    new URL('./fixtures/sketchup-2024-concept.json', import.meta.url),
    'utf8',
  ));
  assert.equal(fixture.pendingTools.includes('NEWTRAY'), false);

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const prefix = key =>
    key.startsWith('concept.trays.') || key.startsWith('concept.tray.') || key.startsWith('concept.traywindow.');
  const zhKeys = Object.keys(zh).filter(prefix).sort();
  const enKeys = Object.keys(en).filter(prefix).sort();
  assert.deepEqual(zhKeys, enKeys, 'both catalogs carry the same tray keys');
  for (const key of [
    'concept.tray.make_tray',
    'concept.traywindow.menu',
    'concept.traywindow.drag_hint',
    'concept.traywindow.panel_drag_hint',
    'concept.traywindow.close',
    'concept.trays.default_name',
    'concept.trays.name_label',
    'concept.trays.create',
    'concept.trays.apply_name',
    'concept.trays.cancel',
    'concept.trays.name_required',
    'concept.trays.name_taken',
    'concept.trays.default_fixed',
    'concept.trays.show_tray',
    'concept.trays.empty',
  ]) {
    assert.ok(zhKeys.includes(key), `zh-CN missing ${key}`);
    assert.ok(enKeys.includes(key), `en missing ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key}`);
    assert.doesNotMatch(en[key], BANNED, `en ${key}`);
    const zhPlaceholders = [...zh[key].matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();
    const enPlaceholders = [...en[key].matchAll(/\{(\w+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhPlaceholders, enPlaceholders, key);
  }
  assert.equal(zh['concept.trays.default_name'], '托盘 {n}');
  assert.equal(en['concept.trays.default_name'], 'Tray {n}');
  assert.equal(zh['concept.tray.make_tray'], '设为托盘');
  assert.equal(en['concept.tray.make_tray'], 'Make Tray');
  assert.match(zh['concept.traywindow.close'], /\{name\}/);
  assert.match(en['concept.traywindow.close'], /\{name\}/);
  assert.match(zh['concept.traywindow.panel_drag_hint'], /Alt\+/);
  assert.match(en['concept.traywindow.panel_drag_hint'], /Alt\+/);
  assert.match(zh['concept.traywindow.panel_drag_hint'], /重排/);
  assert.match(en['concept.traywindow.panel_drag_hint'], /reorder/);

  for (const file of [
    'domains/concept/tray-layout.ts',
    'domains/concept/tray-drag.ts',
    'domains/concept/tray-names.ts',
    'domains/concept/ConceptCustomTrays.tsx',
    'domains/concept/useCustomTrayMenu.ts',
    'domains/concept/CustomTrayPanel.tsx',
    'domains/concept/CustomTrayMenu.tsx',
    'domains/concept/concept-custom-trays.css',
    'domains/concept/ManageTraysDialog.tsx',
    'domains/concept/useManageTraysState.ts',
    'domains/concept/ManageTraysChrome.tsx',
    'domains/concept/ManageTraysList.tsx',
    'domains/concept/ManageTraysDock.tsx',
    'domains/concept/ManageTraysPanels.tsx',
    'domains/concept/ConceptFloatingTrays.tsx',
    'domains/concept/useFloatingTrayMenu.ts',
    'domains/concept/concept-manage-trays.css',
  ]) {
    assert.doesNotMatch(await readModule(file), BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
