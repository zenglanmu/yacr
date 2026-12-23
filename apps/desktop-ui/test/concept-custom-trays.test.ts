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

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function restoreDefaults() {
  closeManageTraysDialog();
  selectManageTraysTray(CONCEPT_DEFAULT_TRAY_ID);
  resetConceptTrayPanels();
  selectManageTraysTray(CONCEPT_DEFAULT_TRAY_ID);
}

function trayById(id) {
  return listConceptTrays().find(tray => tray.id === id);
}

function rowFor(trayId, panelId) {
  return manageTraysPanelRows(trayId).find(row => row.id === panelId);
}

test('named trays start empty and every panel belongs to Default Tray', () => {
  restoreDefaults();
  const snapshot = conceptTrayLayoutSnapshot();
  assert.deepEqual([...snapshot.trays], []);
  assert.deepEqual([...snapshot.trayStack], []);
  assert.deepEqual([...listConceptTrays()], []);
  assert.deepEqual([...conceptTrayStack()], []);
  assert.equal(conceptTrayForPanel('concept.materials'), CONCEPT_DEFAULT_TRAY_ID);
  assert.equal(conceptTrayForPanel('concept.unknown'), null);
  assert.equal(conceptTrayForPanel(''), null);
  assert.deepEqual(
    visibleConceptTrayPanels(CONCEPT_TRAY).map(panel => panel.id),
    CONCEPT_TRAY.map(panel => panel.id),
  );
  assert.ok(Object.isFrozen(snapshot.trays));
});

test('createTray assigns unique ids and fallback names, and rejects duplicates', () => {
  restoreDefaults();
  const first = createConceptTray('Work');
  assert.ok(first);
  assert.equal(trayById(first)?.name, 'Work');
  assert.deepEqual([...trayById(first)?.panelIds], []);
  assert.equal(trayById(first)?.position, null);
  assert.equal(trayById(first)?.visible, true);
  assert.equal(trayById(first)?.dock, null, 'a new named tray starts floating');
  assert.deepEqual([...conceptTrayStack()], [first]);

  const fallbackOne = createConceptTray();
  assert.ok(fallbackOne);
  assert.equal(trayById(fallbackOne)?.name, 'Tray 1');
  assert.equal(createConceptTray('Tray 1'), null, 'duplicate explicit name is refused');
  const fallbackTwo = createConceptTray('   ');
  assert.ok(fallbackTwo);
  assert.equal(trayById(fallbackTwo)?.name, 'Tray 2');
  assert.equal(new Set([first, fallbackOne, fallbackTwo]).size, 3);
  assert.equal(conceptTrayNameTaken('work'), true, 'names are compared case-insensitively');
  assert.equal(conceptTrayNameTaken(''), false);
  assert.equal(createConceptTray('work'), null);
  restoreDefaults();
});

test('suggested names follow the catalog template and skip used names', () => {
  restoreDefaults();
  const fakeT = (key, params) =>
    key === 'concept.trays.default_name' ? `托盘 ${params.n}` : key;
  assert.equal(suggestConceptTrayName(fakeT), '托盘 1');
  const first = createConceptTray('托盘 1');
  assert.ok(first);
  assert.equal(suggestConceptTrayName(fakeT), '托盘 2');
  restoreDefaults();
});

test('renameTray trims, rejects blanks/duplicates/Default Tray and keeps no-ops stable', () => {
  restoreDefaults();
  const first = createConceptTray('Work');
  const second = createConceptTray('Other');
  assert.ok(first);
  assert.ok(second);
  assert.equal(renameConceptTray(first, '  Work 2  '), true);
  assert.equal(trayById(first)?.name, 'Work 2');
  const settled = conceptTrayLayoutSnapshot();
  assert.equal(renameConceptTray(first, 'Work 2'), false);
  assert.equal(renameConceptTray(first, '   '), false);
  assert.equal(renameConceptTray(first, 'other'), false);
  assert.equal(renameConceptTray(second, 'Work 2'), false);
  assert.equal(renameConceptTray(CONCEPT_DEFAULT_TRAY_ID, 'Default 2'), false);
  assert.equal(renameConceptTray('tray-unknown', 'Nope'), false);
  assert.equal(conceptTrayLayoutSnapshot(), settled);
  restoreDefaults();
});

test('setTrayPanel moves a panel between trays, hidden and Default Tray with one owner', () => {
  restoreDefaults();
  const a = createConceptTray('A');
  const b = createConceptTray('B');
  assert.ok(a);
  assert.ok(b);

  assert.equal(setConceptTrayPanel(a, 'concept.materials', true), true);
  assert.equal(conceptTrayForPanel('concept.materials'), a);
  assert.equal(isConceptTrayPanelVisible('concept.materials'), true);
  assert.deepEqual([...trayById(a)?.panelIds], ['concept.materials']);
  assert.equal(visibleConceptTrayPanels(CONCEPT_TRAY).some(panel => panel.id === 'concept.materials'), false);
  assert.equal(rowFor(CONCEPT_DEFAULT_TRAY_ID, 'concept.materials')?.visible, false);
  assert.equal(rowFor(a, 'concept.materials')?.visible, true);
  assert.equal(rowFor(b, 'concept.materials')?.visible, false);

  const settled = conceptTrayLayoutSnapshot();
  assert.equal(setConceptTrayPanel(a, 'concept.materials', true), false);
  assert.equal(conceptTrayLayoutSnapshot(), settled);

  // Checking another tray moves the panel out of the first one.
  assert.equal(setConceptTrayPanel(b, 'concept.materials', true), true);
  assert.deepEqual([...trayById(a)?.panelIds], []);
  assert.deepEqual([...trayById(b)?.panelIds], ['concept.materials']);
  assert.equal(rowFor(a, 'concept.materials')?.visible, false);
  assert.equal(rowFor(b, 'concept.materials')?.visible, true);

  // Unchecking a named tray returns the panel to Default Tray visible.
  assert.equal(setConceptTrayPanel(b, 'concept.materials', false), true);
  assert.equal(conceptTrayForPanel('concept.materials'), CONCEPT_DEFAULT_TRAY_ID);
  assert.deepEqual([...trayById(b)?.panelIds], []);
  assert.equal(rowFor(CONCEPT_DEFAULT_TRAY_ID, 'concept.materials')?.visible, true);
  assert.equal(setConceptTrayPanel(b, 'concept.materials', false), false);

  // Unchecking Default Tray hides the panel.
  assert.equal(setConceptTrayPanel(CONCEPT_DEFAULT_TRAY_ID, 'concept.materials', false), true);
  assert.equal(isConceptTrayPanelVisible('concept.materials'), false);
  assert.equal(conceptTrayForPanel('concept.materials'), null);
  assert.equal(rowFor(a, 'concept.materials')?.visible, false);
  assert.equal(rowFor(CONCEPT_DEFAULT_TRAY_ID, 'concept.materials')?.visible, false);

  // Checking a named tray from hidden shows it in that tray.
  assert.equal(setConceptTrayPanel(a, 'concept.materials', true), true);
  assert.equal(isConceptTrayPanelVisible('concept.materials'), true);
  assert.equal(conceptTrayForPanel('concept.materials'), a);
  assert.equal(rowFor(a, 'concept.materials')?.visible, true);

  // Checking Default Tray moves it back.
  assert.equal(setConceptTrayPanel(CONCEPT_DEFAULT_TRAY_ID, 'concept.materials', true), true);
  assert.equal(conceptTrayForPanel('concept.materials'), CONCEPT_DEFAULT_TRAY_ID);
  assert.deepEqual([...trayById(a)?.panelIds], []);

  // Unknown ids and Default Tray's hidden restore are safe no-ops.
  const beforeUnknown = conceptTrayLayoutSnapshot();
  assert.equal(setConceptTrayPanel('tray-unknown', 'concept.materials', true), false);
  assert.equal(setConceptTrayPanel(a, 'concept.unknown', true), false);
  assert.equal(setConceptTrayPanel(CONCEPT_DEFAULT_TRAY_ID, 'concept.materials', true), false);
  assert.equal(conceptTrayLayoutSnapshot(), beforeUnknown);
  restoreDefaults();
});

test('movePanelBetweenTrays is the cross-tray drop shortcut', () => {
  restoreDefaults();
  const a = createConceptTray('A');
  const b = createConceptTray('B');
  assert.ok(a);
  assert.ok(b);
  assert.equal(moveConceptPanelBetweenTrays('concept.tags', a), true);
  assert.equal(conceptTrayForPanel('concept.tags'), a);
  assert.equal(moveConceptPanelBetweenTrays('concept.tags', b), true);
  assert.equal(conceptTrayForPanel('concept.tags'), b);
  assert.equal(moveConceptPanelBetweenTrays('concept.tags', CONCEPT_DEFAULT_TRAY_ID), true);
  assert.equal(conceptTrayForPanel('concept.tags'), CONCEPT_DEFAULT_TRAY_ID);
  assert.equal(moveConceptPanelBetweenTrays('concept.tags', 'tray-unknown'), false);
  restoreDefaults();
});

test('hiding or floating a panel removes its named-tray ownership', () => {
  restoreDefaults();
  const a = createConceptTray('A');
  assert.ok(a);
  assert.equal(setConceptTrayPanel(a, 'concept.tags', true), true);

  assert.equal(floatConceptTrayPanel('concept.tags', { x: 20, y: 30 }), undefined);
  assert.deepEqual([...floatingConceptTrayPanelIds()], ['concept.tags']);
  assert.deepEqual([...trayById(a)?.panelIds], []);
  assert.equal(conceptTrayForPanel('concept.tags'), CONCEPT_DEFAULT_TRAY_ID);
  assert.equal(isConceptTrayPanelVisible('concept.tags'), true);

  assert.equal(setConceptTrayPanel(a, 'concept.tags', true), true);
  setConceptTrayPanelVisible('concept.tags', false);
  assert.deepEqual([...trayById(a)?.panelIds], []);
  assert.equal(conceptTrayForPanel('concept.tags'), null);
  assert.equal(isConceptTrayPanelVisible('concept.tags'), false);
  setConceptTrayPanelVisible('concept.tags', true);
  assert.equal(conceptTrayForPanel('concept.tags'), CONCEPT_DEFAULT_TRAY_ID);

  // The Default Tray submenu check follows global visibility.
  assert.equal(setConceptTrayPanel(a, 'concept.tags', true), true);
  const row = CONCEPT_MENUS.find(tab => tab.id === 'window')
    ?.panels.find(panel => panel.id === 'concept.window.default_tray')
    ?.items.find(item => item.id === conceptTrayMenuItemId('concept.tags'));
  assert.ok(row);
  assert.equal(row.action, conceptTrayPanelAction('concept.tags'));
  assert.equal(conceptTrayMenuChecked(row), true, 'a named-tray member is still shown');
  setConceptTrayPanelVisible('concept.tags', false);
  assert.equal(conceptTrayMenuChecked(row), false);
  setConceptTrayPanelVisible('concept.tags', true);
  assert.equal(conceptTrayMenuChecked(row), true);
  restoreDefaults();
});

test('deleteTray returns its panels to Default Tray and refuses Default Tray', () => {
  restoreDefaults();
  const a = createConceptTray('A');
  const b = createConceptTray('B');
  assert.ok(a);
  assert.ok(b);
  assert.equal(setConceptTrayPanel(a, 'concept.fog', true), true);
  assert.equal(setConceptTrayPanel(a, 'concept.scenes', true), true);
  assert.equal(deleteConceptTray(a), true);
  assert.equal(trayById(a), undefined);
  assert.equal(conceptTrayForPanel('concept.fog'), CONCEPT_DEFAULT_TRAY_ID);
  assert.equal(conceptTrayForPanel('concept.scenes'), CONCEPT_DEFAULT_TRAY_ID);
  assert.equal(isConceptTrayPanelVisible('concept.fog'), true);
  assert.equal(deleteConceptTray(a), false);
  assert.equal(deleteConceptTray(CONCEPT_DEFAULT_TRAY_ID), false);
  assert.equal(deleteConceptTray('tray-unknown'), false);
  assert.deepEqual([...conceptTrayStack()], [b]);
  restoreDefaults();
});

test('Make Tray turns a floating panel into a named tray at its position', () => {
  restoreDefaults();
  floatConceptTrayPanel('concept.scenes', { x: 40, y: 50 });
  const id = makeConceptTrayFromPanel('concept.scenes', 'Scene Tray');
  assert.ok(id);
  assert.deepEqual([...floatingConceptTrayPanelIds()], []);
  assert.deepEqual([...trayById(id)?.panelIds], ['concept.scenes']);
  assert.deepEqual(trayById(id)?.position, { x: 40, y: 50 });
  assert.equal(trayById(id)?.visible, true);
  assert.equal(trayById(id)?.dock, null, 'Make Tray keeps the new tray floating');
  assert.equal(conceptTrayForPanel('concept.scenes'), id);
  assert.equal(makeConceptTrayFromPanel('concept.scenes', 'Again'), null);

  floatConceptTrayPanel('concept.styles', { x: 1, y: 2 });
  assert.equal(makeConceptTrayFromPanel('concept.styles', 'Scene Tray'), null);
  assert.equal(conceptTrayForPanel('concept.styles'), CONCEPT_DEFAULT_TRAY_ID);
  const fallback = makeConceptTrayFromPanel('concept.styles');
  assert.ok(fallback);
  assert.equal(trayById(fallback)?.name, 'Tray 1');
  assert.equal(makeConceptTrayFromPanel('concept.fog'), null, 'only floating panels qualify');
  restoreDefaults();
});

test('named tray windows can hide, move, raise and reset with the whole store', () => {
  restoreDefaults();
  const a = createConceptTray('A');
  const b = createConceptTray('B');
  assert.ok(a);
  assert.ok(b);
  assert.deepEqual([...conceptTrayStack()], [a, b]);
  assert.equal(setConceptTrayVisible(a, false), true);
  assert.equal(trayById(a)?.visible, false);
  const hidden = conceptTrayLayoutSnapshot();
  assert.equal(setConceptTrayVisible(a, false), false);
  assert.equal(conceptTrayLayoutSnapshot(), hidden);
  assert.equal(setConceptTrayVisible(a, true), true);
  assert.equal(setConceptTrayVisible(CONCEPT_DEFAULT_TRAY_ID, false), false);
  assert.equal(setConceptTrayVisible('tray-unknown', false), false);

  assert.equal(setConceptTrayPosition(a, { x: 12, y: 34 }), true);
  assert.deepEqual(trayById(a)?.position, { x: 12, y: 34 });
  const positioned = conceptTrayLayoutSnapshot();
  assert.equal(setConceptTrayPosition(a, { x: 12, y: 34 }), false);
  assert.equal(setConceptTrayPosition(a, { x: Number.NaN, y: 34 }), false);
  assert.equal(setConceptTrayPosition('tray-unknown', { x: 1, y: 1 }), false);
  assert.equal(conceptTrayLayoutSnapshot(), positioned);

  assert.equal(raiseConceptTray(a), true);
  assert.deepEqual([...conceptTrayStack()], [b, a]);
  const raised = conceptTrayLayoutSnapshot();
  assert.equal(raiseConceptTray(a), false);
  assert.equal(raiseConceptTray('tray-unknown'), false);
  assert.equal(conceptTrayLayoutSnapshot(), raised);

  assert.equal(setConceptTrayPanel(a, 'concept.outliner', true), true);
  floatConceptTrayPanel('concept.entity_info', { x: 3, y: 4 });
  setConceptTrayPanelVisible('concept.fog', false);
  resetConceptTrayPanels();
  const snapshot = conceptTrayLayoutSnapshot();
  assert.deepEqual([...snapshot.trays], []);
  assert.deepEqual([...snapshot.trayStack], []);
  assert.deepEqual([...snapshot.floating], []);
  assert.deepEqual([...snapshot.hidden], []);
  assert.deepEqual(snapshot.positions, {});
  assert.deepEqual([...snapshot.order], CONCEPT_TRAY.map(panel => panel.id));
  const settled = conceptTrayLayoutSnapshot();
  resetConceptTrayPanels();
  assert.equal(conceptTrayLayoutSnapshot(), settled, 'a second reset is stable');
  restoreDefaults();
});

test('Manage Trays selection, panel checklist and New Tray menu action follow the live store', () => {
  restoreDefaults();
  const a = createConceptTray('A');
  assert.ok(a);
  assert.equal(manageTraysSelectedTrayId(), CONCEPT_DEFAULT_TRAY_ID);
  assert.equal(selectManageTraysTray(a), true);
  assert.equal(manageTraysSelectedTrayId(), a);
  assert.equal(selectManageTraysTray('tray-unknown'), false);
  assert.equal(selectManageTraysTray(CONCEPT_DEFAULT_TRAY_ID), true);
  assert.equal(manageTraysSelectedTrayId(), CONCEPT_DEFAULT_TRAY_ID);

  assert.equal(setConceptTrayPanel(a, 'concept.shadows', true), true);
  assert.equal(rowFor(a, 'concept.shadows')?.visible, true);
  assert.equal(rowFor(CONCEPT_DEFAULT_TRAY_ID, 'concept.shadows')?.visible, false);
  assert.deepEqual(
    manageTraysPanelRows(a).map(row => row.id),
    CONCEPT_TRAY.map(panel => panel.id),
  );

  openManageTraysDialogForNewTray();
  assert.equal(manageTraysDialogOpen(), true);
  assert.equal(manageTraysNewInputOpen(), true);
  closeManageTraysDialog();
  assert.equal(manageTraysDialogOpen(), false);
  assert.equal(manageTraysNewInputOpen(), false);

  PANEL_ACTIONS.conceptNewTray();
  assert.equal(manageTraysDialogOpen(), true);
  assert.equal(manageTraysNewInputOpen(), true);
  closeManageTraysDialog();

  const windowTab = CONCEPT_MENUS.find(tab => tab.id === 'window');
  const trays = windowTab?.panels.find(panel => panel.id === 'concept.window.trays');
  const newTray = trays?.items.find(item => item.id === 'NEWTRAY');
  assert.equal(SHELL_ACTIONS.conceptNewTray, 'conceptNewTray');
  assert.equal(newTray?.action, SHELL_ACTIONS.conceptNewTray);
  assert.equal(newTray?.labelKey, 'concept.tool.new_tray');
  assert.equal(newTray?.command, undefined);
  assert.equal(newTray?.pendingKey, undefined);
  assert.equal(typeof PANEL_ACTIONS.conceptNewTray, 'function');
  restoreDefaults();
});

test('Manage Trays lists every tray and wires real New/Rename/Delete/visibility controls', async () => {
  const source = await readModule('domains/concept/ManageTraysDialog.tsx');
  const state = await readModule('domains/concept/useManageTraysState.ts');
  const chrome = await readModule('domains/concept/ManageTraysChrome.tsx');
  const list = await readModule('domains/concept/ManageTraysList.tsx');
  const dock = await readModule('domains/concept/ManageTraysDock.tsx');
  const panels = await readModule('domains/concept/ManageTraysPanels.tsx');
  assert.match(list, /trays\.map\(tray =>/);
  assert.match(list, /t\('concept\.trays\.default_tray'\)/);
  assert.match(source, /selectManageTraysTray\(/);
  assert.match(dock, /t\('concept\.trays\.show_tray'\)/);
  assert.match(source, /setConceptTrayVisible\(selectedCustom\.id, visible\)/);
  assert.match(dock, /onChange=\{event => onSetVisible\(event\.target\.checked\)\}/);
  assert.match(source, /setConceptTrayPanel\(effectiveSelectedId, panelId, visible\)/);
  assert.match(panels, /onChange=\{event => onTogglePanel\(row\.id, event\.target\.checked\)\}/);
  assert.match(source, /openManageTraysNewInput\(\)/);
  assert.match(state, /createConceptTray\(name\)/);
  assert.match(state, /renameConceptTray\(renameTray\.id, name\)/);
  assert.match(source, /requestManageTraysDelete\(selectedCustom\.id\)/);
  assert.match(source, /confirmManageTraysDelete\(\)/);
  assert.doesNotMatch(source, /deleteConceptTray\(/, 'Delete asks inside the window before removing the tray');
  assert.match(state, /suggestConceptTrayName\(t\)/);
  assert.match(list, /data-concept-tray-edit="true"/);
  assert.match(list, /role="alert"/);
  assert.match(state, /concept\.trays\.name_required/);
  assert.match(state, /concept\.trays\.name_taken/);
  assert.match(chrome, /concept\.trays\.default_fixed/);

  const css = await readModule('domains/concept/concept-manage-trays.css');
  assert.match(css, /\.concept-manage-trays__edit \{/);
  assert.match(css, /\.concept-manage-trays__input \{/);
  assert.match(css, /\.concept-manage-trays__error \{/);
});

test('custom tray windows render panels, drag, clamp, raise, hide and drop panels', async () => {
  const source = await readModule('domains/concept/ConceptCustomTrays.tsx');
  const panelView = await readModule('domains/concept/CustomTrayPanel.tsx');
  const menu = await readModule('domains/concept/CustomTrayMenu.tsx');
  assert.match(source, /export function ConceptCustomTrays\(\)/);
  assert.match(source, /import '\.\/concept-custom-trays\.css';/);
  assert.match(source, /subscribeConceptTrayLayout/);
  assert.match(source, /layout\.trayStack/);
  assert.match(source, /tray\.visible/);
  assert.match(source, /data-tray=\{tray\.id\}/);
  assert.match(source, /role="dialog"/);
  assert.match(source, /aria-modal="false"/);
  assert.match(source, /clampConceptFloatingTrayPosition\(/);
  assert.match(source, /defaultConceptFloatingTrayPosition\(/);
  assert.match(source, /setConceptTrayPosition\(tray\.id, next\)/);
  assert.match(source, /raiseConceptTray\(tray\.id\)/);
  assert.match(source, /setConceptTrayVisible\(tray\.id, false\)/);
  assert.match(source, /setConceptTrayPanelVisible\(panel\.id, false\)/);
  assert.match(source, /concept\.trays\.empty/);
  assert.match(source, /onDragStart=/);
  assert.match(source, /onDragOver=/);
  assert.match(source, /onDrop=/);
  assert.match(source, /moveConceptPanelBetweenTrays\(dragId, tray\.id\)/);
  assert.match(source, /markConceptTrayPanelDropHandled\(\)/);
  assert.match(panelView, /<Body panel=\{panel\} \/>/);
  assert.match(source, /concept\.traywindow\.close/);
  assert.match(source, /concept\.traywindow\.drag_hint/);
  assert.match(panelView, /concept\.traywindow\.panel_drag_hint/);
  assert.match(panelView, /className="concept-tray__panel-head"/);
  assert.match(panelView, /onDragStart=\{event => \{/);
  assert.match(panelView, /onDragOver=\{event => onDragOver\(event, panel\.id\)\}/);
  assert.match(panelView, /onDrop=\{event => onDrop\(event, panel\.id\)\}/);
  assert.doesNotMatch(source, /createPortal/);
  assert.doesNotMatch(panelView, /createPortal/);
  assert.doesNotMatch(menu, /createPortal/);

  const css = await readModule('domains/concept/concept-custom-trays.css');
  assert.match(css, /\.concept-floating-trays\.concept-custom-trays \{\s*z-index:\s*61;/);
  assert.match(css, /\.concept-custom-tray \.concept-tray__panels \{/);
  assert.match(css, /\.concept-custom-tray__empty \{/);
});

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
