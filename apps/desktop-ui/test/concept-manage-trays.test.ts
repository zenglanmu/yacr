// The concept Manage Trays window and its chrome-local store.
//
// The store side is exercised directly: open/close transitions, subscriber
// stability, the single real tray row and the panel rows derived from
// `CONCEPT_TRAY` + `tray-layout.ts`. The React window, the menu wiring and the
// CSS metrics are source-checked because these suites run plain Node without a
// DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  cancelManageTraysDelete,
  closeManageTraysDialog,
  confirmManageTraysDelete,
  manageTraysDeleteConfirmTrayId,
  manageTraysDialogOpen,
  manageTraysPanelRows,
  manageTraysSelectedTrayId,
  openManageTraysDialog,
  openManageTraysNewInput,
  requestManageTraysDelete,
  selectManageTraysTray,
  subscribeManageTraysDeleteConfirm,
  subscribeManageTraysDialog,
} from '../src/domains/concept/manage-trays-dialog.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import {
  CONCEPT_DEFAULT_TRAY_ID,
  conceptDefaultTrayDock,
  conceptTrayForPanel,
  conceptTrayLayoutSnapshot,
  conceptTrayPanelIds,
  createConceptTray,
  deleteConceptTray,
  isConceptTrayPanelVisible,
  listConceptTrays,
  reloadConceptTrayLayoutFromStorage,
  resetConceptTrayPanels,
  setConceptDefaultTrayDock,
  setConceptTrayPanel,
  setConceptTrayPanelVisible,
  setConceptTrayDock,
  subscribeConceptTrayLayout,
} from '../src/domains/concept/tray-layout.ts';
import {
  CONCEPT_TRAY_LAYOUT_STORAGE_KEY,
  resetConceptTrayStorageForTests,
  setConceptTrayStorageForTests,
} from '../src/domains/concept/tray-storage.ts';
import { resetDomainStore, setTrayHidden, trayHidden } from '../src/domains/store.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';

const FIXTURE = new URL('./fixtures/sketchup-2026-manage-trays-dialog.json', import.meta.url);
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

function restoreDefaults() {
  cancelManageTraysDelete();
  closeManageTraysDialog();
  selectManageTraysTray(CONCEPT_DEFAULT_TRAY_ID);
  resetConceptTrayStorageForTests();
  resetDomainStore();
  resetConceptTrayPanels();
  selectManageTraysTray(CONCEPT_DEFAULT_TRAY_ID);
}

test('the Manage Trays open flag notifies only on transitions', () => {
  restoreDefaults();
  assert.equal(manageTraysDialogOpen(), false);
  let calls = 0;
  const off = subscribeManageTraysDialog(() => { calls += 1; });
  openManageTraysDialog();
  assert.equal(manageTraysDialogOpen(), true);
  assert.equal(calls, 1);
  openManageTraysDialog();
  assert.equal(calls, 1, 'opening an open window is a no-op');
  closeManageTraysDialog();
  assert.equal(manageTraysDialogOpen(), false);
  assert.equal(calls, 2);
  closeManageTraysDialog();
  assert.equal(calls, 2, 'closing a closed window is a no-op');
  off();
  openManageTraysDialog();
  assert.equal(calls, 2, 'unsubscribed listeners stop receiving notifications');
  restoreDefaults();
});

test('the Dialogs rows follow CONCEPT_TRAY order and the live visibility store', () => {
  restoreDefaults();
  assert.equal(CONCEPT_TRAY.length, 14);
  const rows = manageTraysPanelRows();
  assert.deepEqual(rows.map(row => row.id), CONCEPT_TRAY.map(panel => panel.id));
  assert.deepEqual(rows.map(row => row.id), [...conceptTrayPanelIds()]);
  assert.deepEqual(rows.map(row => row.titleKey), CONCEPT_TRAY.map(panel => panel.titleKey));
  for (const row of rows) assert.equal(row.visible, true, row.id);

  // The same store the tray uses: hiding makes the row unchecked, showing
  // checks it again, and the row list keeps the tray order throughout.
  setConceptTrayPanelVisible('concept.materials', false);
  assert.equal(isConceptTrayPanelVisible('concept.materials'), false);
  assert.deepEqual([...conceptTrayLayoutSnapshot().hidden], ['concept.materials']);
  const hiddenRows = manageTraysPanelRows();
  assert.deepEqual(hiddenRows.map(row => row.id), CONCEPT_TRAY.map(panel => panel.id));
  assert.equal(hiddenRows.find(row => row.id === 'concept.materials')?.visible, false);
  assert.equal(hiddenRows.find(row => row.id === 'concept.scenes')?.visible, true);

  setConceptTrayPanelVisible('concept.materials', true);
  assert.equal(manageTraysPanelRows().find(row => row.id === 'concept.materials')?.visible, true);
  restoreDefaults();
});

test('Delete opens a confirmation step and only Confirm removes the tray', () => {
  restoreDefaults();
  openManageTraysDialog();
  const id = createConceptTray('Work');
  assert.ok(id);
  assert.equal(setConceptTrayPanel(id, 'concept.materials', true), true);
  assert.equal(setConceptTrayPanel(id, 'concept.scenes', true), true);
  assert.equal(selectManageTraysTray(id), true);
  assert.equal(manageTraysDeleteConfirmTrayId(), null);

  assert.equal(requestManageTraysDelete(id), true);
  assert.equal(manageTraysDeleteConfirmTrayId(), id);
  assert.equal(listConceptTrays().some(tray => tray.id === id), true, 'Delete asks first');
  assert.equal(conceptTrayForPanel('concept.materials'), id, 'panels stay in the tray');
  assert.equal(manageTraysSelectedTrayId(), id, 'selection is unchanged');

  assert.equal(confirmManageTraysDelete(), true);
  assert.equal(manageTraysDeleteConfirmTrayId(), null);
  assert.equal(listConceptTrays().some(tray => tray.id === id), false);
  assert.equal(conceptTrayForPanel('concept.materials'), CONCEPT_DEFAULT_TRAY_ID);
  assert.equal(conceptTrayForPanel('concept.scenes'), CONCEPT_DEFAULT_TRAY_ID);
  assert.equal(isConceptTrayPanelVisible('concept.materials'), true);
  assert.equal(isConceptTrayPanelVisible('concept.scenes'), true);
  assert.equal(manageTraysSelectedTrayId(), CONCEPT_DEFAULT_TRAY_ID);
  assert.equal(confirmManageTraysDelete(), false, 'a finished confirmation cannot delete again');
  restoreDefaults();
});

test('Cancel and every way out clear the confirmation without deleting or moving the selection', () => {
  restoreDefaults();
  openManageTraysDialog();
  const id = createConceptTray('Work');
  assert.ok(id);
  assert.equal(selectManageTraysTray(id), true);

  let calls = 0;
  const off = subscribeManageTraysDeleteConfirm(() => { calls += 1; });
  assert.equal(requestManageTraysDelete(id), true);
  assert.equal(calls, 1);
  assert.equal(requestManageTraysDelete(id), false, 'asking twice for the same tray is a no-op');
  assert.equal(calls, 1);
  cancelManageTraysDelete();
  assert.equal(calls, 2);
  assert.equal(manageTraysDeleteConfirmTrayId(), null);
  assert.equal(listConceptTrays().some(tray => tray.id === id), true);
  assert.equal(manageTraysSelectedTrayId(), id);
  cancelManageTraysDelete();
  assert.equal(calls, 2, 'cancelling with nothing pending is a no-op');

  // Switching selection clears the confirmation.
  assert.equal(requestManageTraysDelete(id), true);
  assert.equal(selectManageTraysTray(CONCEPT_DEFAULT_TRAY_ID), true);
  assert.equal(manageTraysDeleteConfirmTrayId(), null);
  assert.equal(listConceptTrays().some(tray => tray.id === id), true);

  // New clears it too.
  assert.equal(selectManageTraysTray(id), true);
  assert.equal(requestManageTraysDelete(id), true);
  openManageTraysNewInput();
  assert.equal(manageTraysDeleteConfirmTrayId(), null);
  closeManageTraysDialog();
  openManageTraysDialog();

  // Closing the window clears it.
  assert.equal(requestManageTraysDelete(id), true);
  closeManageTraysDialog();
  assert.equal(manageTraysDeleteConfirmTrayId(), null);
  assert.equal(listConceptTrays().some(tray => tray.id === id), true);
  assert.equal(manageTraysSelectedTrayId(), id, 'closing keeps the selected tray');

  // A tray deleted elsewhere cannot be confirmed; the refusal is honest.
  openManageTraysDialog();
  assert.equal(requestManageTraysDelete(id), true);
  const beforeExternal = calls;
  assert.equal(deleteConceptTray(id), true);
  assert.equal(calls, beforeExternal + 1, 'another window deleting the tray drops the confirmation');
  assert.equal(manageTraysDeleteConfirmTrayId(), null);
  assert.equal(confirmManageTraysDelete(), false);
  assert.equal(manageTraysSelectedTrayId(), CONCEPT_DEFAULT_TRAY_ID);

  // Reset clears the confirmation because its tray no longer exists.
  const other = createConceptTray('Other');
  assert.ok(other);
  assert.equal(selectManageTraysTray(other), true);
  assert.equal(requestManageTraysDelete(other), true);
  resetConceptTrayPanels();
  assert.equal(manageTraysDeleteConfirmTrayId(), null);
  assert.equal(confirmManageTraysDelete(), false);
  off();
  restoreDefaults();
});

test('Default Tray, unknown ids and non-selected trays cannot enter delete confirmation', () => {
  restoreDefaults();
  openManageTraysDialog();
  const a = createConceptTray('A');
  const b = createConceptTray('B');
  assert.ok(a);
  assert.ok(b);
  assert.equal(selectManageTraysTray(a), true);
  assert.equal(requestManageTraysDelete(CONCEPT_DEFAULT_TRAY_ID), false);
  assert.equal(requestManageTraysDelete('tray-unknown'), false);
  assert.equal(requestManageTraysDelete(b), false, 'only the selected custom tray can be deleted');
  assert.equal(manageTraysDeleteConfirmTrayId(), null);
  assert.equal(listConceptTrays().length, 2);
  assert.equal(manageTraysSelectedTrayId(), a);
  assert.equal(confirmManageTraysDelete(), false, 'nothing was armed, nothing is deleted');
  assert.equal(listConceptTrays().length, 2);
  restoreDefaults();
});

test('the Manage Trays source is a self-gated fixed overlay without its own portal', async () => {
  const source = await readModule('domains/concept/ManageTraysDialog.tsx');
  const state = await readModule('domains/concept/useManageTraysState.ts');
  const chrome = await readModule('domains/concept/ManageTraysChrome.tsx');
  const list = await readModule('domains/concept/ManageTraysList.tsx');
  const dock = await readModule('domains/concept/ManageTraysDock.tsx');
  const panels = await readModule('domains/concept/ManageTraysPanels.tsx');
  assert.match(source, /export function ManageTraysDialog\(\)/);
  assert.match(source, /if \(!open\) return null;/);
  for (const view of [source, chrome, list, dock, panels]) {
    assert.doesNotMatch(view, /createPortal/, 'the window host owns the portal');
  }
  assert.match(source, /subscribeManageTraysDialog/);
  assert.match(source, /manageTraysDialogOpen/);
  assert.match(source, /className="concept-manage-trays-layer"/);
  assert.match(source, /role="dialog"/);
  assert.match(source, /aria-modal="true"/);
  assert.match(source, /aria-labelledby="concept-manage-trays-title"/);
  assert.match(state, /event\.key !== 'Escape'/);
  assert.match(source, /event\.stopPropagation\(\)/);
  assert.match(source, /closeManageTraysDialog\(\)/);
  assert.match(source, /event\.target === event\.currentTarget/);
  assert.match(state, /firstCheckRef\.current\?\.focus\(\)/);
  assert.match(state, /previous\.isConnected\) previous\.focus\(\)/);
  assert.match(chrome, /t\('concept\.trays\.title'\)/);
  assert.match(list, /t\('concept\.trays\.trays'\)/);
  assert.match(source, /t\('concept\.trays\.dialogs'\)/);
  assert.match(list, /t\('concept\.trays\.default_tray'\)/);

  // The checkboxes are wired to the real tray visibility store, not a local copy.
  assert.match(source, /from '\.\/tray-layout\.ts';/);
  for (const symbol of [
    'conceptTrayLayoutSnapshot',
    'subscribeConceptTrayLayout',
    'createConceptTray',
    'renameConceptTray',
    'manageTraysDeleteConfirmTrayId',
    'subscribeManageTraysDeleteConfirm',
  ]) {
    assert.ok(state.includes(symbol), `Manage Trays state must import ${symbol}`);
  }
  for (const symbol of [
    'setConceptTrayPanel',
    'setConceptTrayVisible',
    'requestManageTraysDelete',
    'confirmManageTraysDelete',
    'cancelManageTraysDelete',
  ]) {
    assert.ok(source.includes(symbol), `Manage Trays window must import ${symbol}`);
  }
  assert.match(state, /manageTraysPanelRows\(effectiveSelectedId\)/);
  assert.match(panels, /checked=\{row\.visible\}/);
  assert.match(source, /setConceptTrayPanel\(effectiveSelectedId, panelId, visible\)/);
  assert.match(panels, /onChange=\{event => onTogglePanel\(row\.id, event\.target\.checked\)\}/);
  assert.match(source, /onTogglePanel=\{toggleTrayPanel\}/);

  // Default Tray is the initial selected row; named trays join the same list.
  assert.match(list, /concept-manage-trays__tray\$\{effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID \? ' is-selected' : ''\}/);
  assert.match(list, /role="listitem"/);
  assert.match(list, /aria-current=\{effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID \? 'true' : undefined\}/);
  assert.match(list, /trays\.map\(tray =>/);
  for (const view of [source, state, chrome, list, dock, panels]) {
    assert.doesNotMatch(view, /concept\.trays\.pro/);
  }

  const css = await readModule('domains/concept/concept-manage-trays.css');
  assert.match(css, /\.concept-manage-trays-layer \{\s*position: fixed;\s*inset: 0;/);
});

test('Manage Trays shows the Default Tray dock choice from the real store', async () => {
  const source = await readModule('domains/concept/ManageTraysDialog.tsx');
  const dock = await readModule('domains/concept/ManageTraysDock.tsx');
  assert.match(source, /conceptDefaultTrayDock,/);
  assert.match(source, /setConceptDefaultTrayDock,/);

  // The Default selection renders the same radiogroup as a named tray, using
  // its own dock scope and the real Default Tray getter/setter.
  assert.match(dock, /className="concept-manage-trays__dock concept-manage-trays__dock--default"/);
  assert.match(dock, /data-manage-trays-dock="default"/);
  assert.match(dock, /role="radiogroup"/);
  assert.match(dock, /aria-label=\{t\('concept\.trays\.dock_label'\)\}/);
  assert.match(source, /defaultDock=\{conceptDefaultTrayDock\(\)\}/);
  assert.match(dock, /aria-checked=\{defaultDock === entry\.dock\}/);
  assert.match(source, /function setDefaultTrayDock\(dock: ConceptDefaultTrayDock\): void \{[\s\S]*?setConceptDefaultTrayDock\(dock\);/);
  assert.match(dock, /onClick=\{\(\) => onSetDefaultDock\(entry\.dock\)\}/);
  assert.match(source, /onSetDefaultDock=\{setDefaultTrayDock\}/);
  assert.match(dock, /labelKey: 'concept\.trays\.dock_left'/);
  assert.match(dock, /labelKey: 'concept\.trays\.dock_right'/);
  assert.match(dock, /labelKey: 'concept\.trays\.dock_float'/);

  // The selected named tray keeps its own radiogroup wired to its own dock value.
  assert.match(dock, /aria-checked=\{selectedCustom\.dock === entry\.dock\}/);
  assert.match(source, /function setSelectedTrayDock\(dock: ConceptTrayDock\): void \{[\s\S]*?setConceptTrayDock\(selectedCustom\.id, dock\);/);
  assert.match(dock, /onClick=\{\(\) => onSetDock\(entry\.dock\)\}/);
  assert.match(source, /onSetDock=\{setSelectedTrayDock\}/);
  assert.doesNotMatch(source, /useState[^\n]*[Dd]ock/, 'no local dock copy');
  assert.doesNotMatch(dock, /useState/);
  assert.doesNotMatch(source, /@tauri-apps|\binvoke\(|cad_command/);
  assert.doesNotMatch(dock, /@tauri-apps|\binvoke\(|cad_command/);

  const css = await readModule('domains/concept/concept-manage-trays.css');
  assert.match(css, /\.concept-manage-trays__dock--default \{\s*margin-top: 0;/);
  const shared = await readModule('domains/concept/concept-docked-trays.css');
  assert.match(shared, /\.concept-manage-trays__dock-option\[aria-checked='true'\]/);

  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of [
      'concept.trays.dock_label',
      'concept.trays.dock_left',
      'concept.trays.dock_right',
      'concept.trays.dock_float',
    ]) {
      assert.ok(catalog[key]?.length > 0, `${locale} ${key}`);
      assert.doesNotMatch(catalog[key], BANNED, `${locale} ${key}`);
    }
  }
});

test('the Default Tray dock preference reads and writes the live store while hidden', () => {
  restoreDefaults();
  const customId = createConceptTray('Work');
  assert.ok(customId);
  assert.equal(setConceptTrayDock(customId, 'left'), true);
  assert.equal(conceptDefaultTrayDock(), 'right');

  const before = conceptTrayLayoutSnapshot();
  assert.equal(setConceptDefaultTrayDock('right'), false, 'the current side is a no-op');
  assert.equal(conceptTrayLayoutSnapshot(), before);

  let calls = 0;
  const stop = subscribeConceptTrayLayout(() => { calls += 1; });
  assert.equal(setConceptDefaultTrayDock('left'), true);
  assert.equal(conceptDefaultTrayDock(), 'left');
  assert.equal(calls, 1);
  assert.equal(setConceptDefaultTrayDock('left'), false);
  assert.equal(calls, 1, 'an unchanged choice writes nothing');
  assert.equal(setConceptDefaultTrayDock('floating'), true);
  assert.equal(conceptDefaultTrayDock(), 'floating');
  assert.equal(calls, 2);

  // Named trays keep their own dock value; changing one never crosses over.
  assert.equal(listConceptTrays().find(tray => tray.id === customId)?.dock, 'left');
  assert.equal(setConceptTrayDock(customId, 'right'), true);
  assert.equal(conceptDefaultTrayDock(), 'floating');

  // A hidden Default Tray still accepts the preference; hiding stays separate.
  setTrayHidden(true);
  assert.equal(trayHidden(), true);
  const beforeHidden = calls;
  assert.equal(setConceptDefaultTrayDock('right'), true);
  assert.equal(conceptDefaultTrayDock(), 'right');
  assert.equal(calls, beforeHidden + 1);
  assert.equal(trayHidden(), true);
  assert.equal(setConceptDefaultTrayDock('right'), false, 'unchanged while hidden is a no-op');
  setTrayHidden(false);
  stop();
  restoreDefaults();
});

test('the Default Tray dock chosen in Manage Trays is persisted', () => {
  restoreDefaults();
  const data = new Map<string, string>();
  const writes: string[] = [];
  const storage = {
    getItem(key: string) {
      return data.has(key) ? data.get(key) ?? null : null;
    },
    setItem(key: string, value: string) {
      writes.push(key);
      data.set(key, String(value));
    },
    removeItem(key: string) {
      data.delete(key);
    },
  };
  setConceptTrayStorageForTests(storage);
  const before = writes.length;
  assert.equal(setConceptDefaultTrayDock('left'), true);
  assert.equal(writes.length, before + 1, 'a real change persists immediately');
  assert.equal(JSON.parse(data.get(CONCEPT_TRAY_LAYOUT_STORAGE_KEY) ?? '{}').defaultDock, 'left');
  assert.equal(setConceptDefaultTrayDock('left'), false);
  assert.equal(writes.length, before + 1, 'an unchanged choice writes nothing');
  reloadConceptTrayLayoutFromStorage();
  assert.equal(conceptDefaultTrayDock(), 'left');
  restoreDefaults();
});

test('New is live, Rename/Delete are disabled for Default Tray with a neutral hint', async () => {
  const source = await readModule('domains/concept/ManageTraysDialog.tsx');
  const state = await readModule('domains/concept/useManageTraysState.ts');
  const chrome = await readModule('domains/concept/ManageTraysChrome.tsx');
  const list = await readModule('domains/concept/ManageTraysList.tsx');
  const dock = await readModule('domains/concept/ManageTraysDock.tsx');
  assert.match(chrome, /const defaultFixed = t\('concept\.trays\.default_fixed'\);/);

  const newButton = chrome.match(/className="concept-manage-trays__button"[\s\S]*?>\s*\{t\('concept\.trays\.new'\)\}/);
  assert.ok(newButton, 'New keeps the action-button shape');
  assert.doesNotMatch(newButton[0], /\bdisabled\b/, 'New is live');
  assert.match(newButton[0], /onClick=\{onNew\}/);
  assert.match(source, /onNew=\{beginNew\}/);
  const beginNew = source.slice(source.indexOf('function beginNew'), source.indexOf('function beginRename'));
  assert.match(beginNew, /cancelManageTraysDelete\(\);/);
  assert.match(beginNew, /setRenameId\(null\);/);
  assert.match(beginNew, /setError\(null\);/);
  assert.match(beginNew, /openManageTraysNewInput\(\);/);
  assert.ok(
    beginNew.indexOf('cancelManageTraysDelete()') < beginNew.indexOf('openManageTraysNewInput()'),
    'New clears the armed delete before opening the form',
  );

  for (const key of ['rename', 'delete']) {
    const button = chrome.match(
      new RegExp(`title=\\{canManageCustom \\? undefined : defaultFixed\\}[\\s\\S]*?\\{\\s*t\\('concept\\.trays\\.${key}'\\)\\}`),
    );
    assert.ok(button, `${key} keeps the disabled shape`);
    assert.match(button[0], /disabled=\{!canManageCustom\}/, `${key} is disabled for Default Tray`);
  }
  assert.match(chrome, /onClick=\{onRename\}/);
  assert.match(chrome, /onClick=\{onDelete\}/);
  assert.match(source, /onRename=\{beginRename\}/);
  assert.match(source, /onDelete=\{beginDelete\}/);
  assert.match(state, /createConceptTray\(name\)/);
  assert.match(state, /renameConceptTray\(renameTray\.id, name\)/);
  assert.match(source, /requestManageTraysDelete\(selectedCustom\.id\)/);
  assert.match(source, /function setSelectedTrayVisible\(visible: boolean\): void \{[\s\S]*?setConceptTrayVisible\(selectedCustom\.id, visible\);/);
  assert.match(source, /onSetVisible=\{setSelectedTrayVisible\}/);
  assert.match(dock, /onChange=\{event => onSetVisible\(event\.target\.checked\)\}/);
  assert.match(list, /data-concept-tray-edit="true"/);
  assert.match(list, /role="alert"/);
  assert.match(state, /concept\.trays\.name_required/);
  assert.match(state, /concept\.trays\.name_taken/);

  // The Close control is live and closes the window.
  const close = chrome.match(/concept-manage-trays__button--close[\s\S]*?onClick=\{onClose\}/);
  assert.ok(close, 'Close is a live button');
  assert.doesNotMatch(close[0], /\bdisabled\b/);
  assert.match(source, /onClose=\{closeManageTraysDialog\}/);

  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    assert.equal(
      catalog['concept.trays.default_fixed'],
      locale === 'zh-CN' ? '默认托盘不能重命名或删除。' : "The Default Tray can't be renamed or deleted.",
    );
  }
});

test('the delete confirmation is a nested modal step with real Cancel/Confirm wiring', async () => {
  const source = await readModule('domains/concept/ManageTraysDialog.tsx');
  const state = await readModule('domains/concept/useManageTraysState.ts');
  const store = await readModule('domains/concept/manage-trays-dialog.ts');

  assert.match(source, /className="concept-manage-trays__confirm-layer"/);
  assert.match(source, /role="alertdialog"/);
  assert.match(source, /aria-modal="true"/);
  assert.match(source, /aria-labelledby="concept-manage-trays-delete-title"/);
  assert.match(source, /aria-describedby="concept-manage-trays-delete-message"/);
  assert.match(source, /t\('concept\.trays\.delete_confirm_title'\)/);
  assert.match(source, /t\('concept\.trays\.delete_confirm_message', \{ name: pendingDeleteTray\.name \}\)/);
  assert.match(source, /t\('concept\.trays\.delete_confirm'\)/);
  assert.match(source, /t\('concept\.trays\.delete_cancel'\)/);
  assert.match(source, /onClick=\{confirmDelete\}/);
  assert.match(source, /onClick=\{cancelManageTraysDelete\}/);
  assert.match(source, /ref=\{confirmCancelRef\}/);
  assert.match(state, /confirmCancelRef\.current\?\.focus\(\)/);
  assert.match(source, /confirmManageTraysDelete\(\)/);
  assert.match(source, /t\('concept\.trays\.delete_failed'\)/);
  assert.match(source, /pendingDeleteTray === undefined/);
  assert.match(state, /event\.key === 'Tab' && deleteConfirmOpen/);
  assert.match(state, /dialog\.querySelectorAll<HTMLButtonElement>\('button:not\(\[disabled\]\)'\)/);
  assert.doesNotMatch(source, /createPortal/, 'the confirmation nests inside the window');
  assert.doesNotMatch(state, /createPortal/, 'the state hook renders no portal');

  // Escape prefers the confirmation over closing the whole window.
  assert.ok(
    state.match(/if \(deleteConfirmOpen\) \{\s*cancelManageTraysDelete\(\);\s*return;\s*\}\s*closeManageTraysDialog\(\);/),
    'Escape cancels the confirmation before closing Manage Trays',
  );
  // The space around the confirmation itself cancels it without closing the window.
  assert.match(
    source,
    /onPointerDown=\{event => \{\s*if \(event\.target !== event\.currentTarget\) return;\s*event\.stopPropagation\(\);\s*cancelManageTraysDelete\(\);/,
  );
  // If the tray goes away while the step is open, the pending step is dropped.
  assert.match(
    state,
    /if \(pendingDeleteId !== null && pendingDeleteTray === undefined\) \{\s*cancelManageTraysDelete\(\);/,
  );
  // Cancel/backdrop/selection changes never call the real delete; only the
  // confirmed helper does, and it calls the existing tray store function.
  assert.doesNotMatch(source, /deleteConceptTray\(/);
  assert.doesNotMatch(state, /deleteConceptTray\(/);
  assert.match(store, /export function confirmManageTraysDelete\(\): boolean/);
  assert.match(store, /if \(!deleteConceptTray\(id\)\)/);
  assert.match(store, /selectManageTraysTray\(CONCEPT_DEFAULT_TRAY_ID\)/);
  assert.match(store, /subscribeConceptTrayLayout\(\(\) => \{[\s\S]*?publishDeleteConfirm\(null\);/);
  assert.match(store, /export function cancelManageTraysDelete\(\): void \{\s*publishDeleteConfirm\(null\);\s*\}/);

  const css = await readModule('domains/concept/concept-manage-trays.css');
  assert.match(css, /\.concept-manage-trays \{\s*position: relative;/);
  assert.match(css, /\.concept-manage-trays__confirm-layer \{\s*position: absolute;\s*inset: 0;\s*z-index: 1;/);
  assert.match(css, /\.concept-manage-trays__confirm-button--delete/);
});

test('ConceptDialogs mounts the self-gated Manage Trays window next to the others', async () => {
  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  assert.match(host, /import \{ ManageTraysDialog \} from '\.\/ManageTraysDialog\.tsx';/);
  assert.match(host, /<ManageTraysDialog \/>/);
  assert.match(host, /<ConceptPreferencesDialog \/>/);
  assert.match(host, /<ConceptModelInfoDialog \/>/);
  assert.match(host, /\{open \? <ConceptToolbarsDialog \/> : null\}/);
  assert.match(host, /createPortal\(\s*<>[\s\S]*document\.body,/);
});

test('Window > Manage Trays is a real shell action opening the store', async () => {
  restoreDefaults();
  assert.equal(SHELL_ACTIONS.conceptManageTrays, 'conceptManageTrays');
  assert.equal(typeof PANEL_ACTIONS.conceptManageTrays, 'function');
  PANEL_ACTIONS.conceptManageTrays();
  assert.equal(manageTraysDialogOpen(), true);
  closeManageTraysDialog();

  const windowTab = CONCEPT_MENUS.find(tab => tab.id === 'window');
  const defaultTray = windowTab?.panels.find(entry => entry.id === 'concept.window.default_tray');
  const trays = windowTab?.panels.find(entry => entry.id === 'concept.window.trays');
  const panel = windowTab?.panels.find(entry => entry.id === 'concept.window.preferences');
  assert.ok(defaultTray, 'the Window Default Tray submenu panel exists');
  assert.ok(trays, 'the Window trays panel exists');
  assert.ok(panel, 'the Window preferences panel exists');
  assert.deepEqual(defaultTray.items[0]?.id, 'DEFAULTTRAY');
  assert.deepEqual(trays.items.map(item => item.id), ['MANAGETRAYS', 'NEWTRAY']);
  assert.deepEqual(panel.items.map(item => item.id), ['MODELINFO', 'PREFERENCES']);
  const item = trays.items.find(entry => entry.id === 'MANAGETRAYS');
  assert.equal(item?.action, SHELL_ACTIONS.conceptManageTrays);
  assert.equal(item?.labelKey, 'concept.trays.manage');
  assert.equal(item?.command, undefined, 'the menu opens the window, not the router command');
  assert.equal(item?.pendingKey, undefined);
  assert.equal(item?.standardView, undefined);
  const newTray = trays.items.find(entry => entry.id === 'NEWTRAY');
  assert.equal(newTray?.action, SHELL_ACTIONS.conceptNewTray);
  assert.equal(newTray?.labelKey, 'concept.tool.new_tray');
  assert.equal(newTray?.command, undefined);
  assert.equal(newTray?.pendingKey, undefined);
  assert.equal(newTray?.standardView, undefined);

  // The existing rows keep their wiring.
  const tray = defaultTray.items.find(entry => entry.id === 'DEFAULTTRAY');
  assert.equal(tray?.action, SHELL_ACTIONS.domainTray);
  const modelInfo = panel.items.find(entry => entry.id === 'MODELINFO');
  assert.equal(modelInfo?.action, SHELL_ACTIONS.conceptModelInfo);
  const preferences = panel.items.find(entry => entry.id === 'PREFERENCES');
  assert.equal(preferences?.action, SHELL_ACTIONS.conceptPreferences);

  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /import \{[\s\S]*?openManageTraysDialog,[\s\S]*?\} from '\.\.\/domains\/concept\/manage-trays-dialog\.ts';/);
  assert.match(actions, /conceptManageTrays: openManageTraysDialog,/);
  assert.match(actions, /conceptNewTray: openManageTraysDialogForNewTray,/);
});

test('the tray title and panel header menu add the real Manage Trays entry', async () => {
  const hook = await readModule('domains/concept/useDefaultTrayMenu.ts');
  const menu = await readModule('domains/concept/ConceptTrayMenu.tsx');
  assert.match(hook, /import \{ openManageTraysDialog \} from '\.\/manage-trays-dialog\.ts';/);
  assert.match(menu, /role="menuitem"/);
  assert.match(menu, /t\('concept\.trays\.manage'\)/);
  assert.match(menu, /onClick=\{onManage\}/);
  assert.match(hook, /openManageTraysDialog\(\)/);
  // The existing visibility toggle stays the row's action.
  assert.match(hook, /toggleConceptTrayPanel\(id\)/);
  assert.match(menu, /onClick=\{\(\) => onTogglePanel\(row\.id\)\}/);
  // Arrow/Home/End navigation now includes the plain menuitem as well.
  assert.match(hook, /'\[role="menuitemcheckbox"\], \[role="menuitem"\]'/);
});

test('the Manage Trays stylesheet carries the measured geometry and colors', async () => {
  const fx = await fixture();
  const css = await readModule('domains/concept/concept-manage-trays.css');

  assert.match(css, new RegExp(`width:\\s*min\\(${fx.window.width}px, calc\\(100vw - 32px\\)\\)`));
  assert.match(css, new RegExp(`height:\\s*${fx.window.height}px`));
  assert.match(css, new RegExp(`border:\\s*1px solid ${fx.borders.window}`));
  assert.match(css, new RegExp(`height:\\s*${fx.title.height}px[\\s\\S]*?background:\\s*${fx.title.background}`));
  assert.match(css, new RegExp(`border-bottom:\\s*1px solid ${fx.title.separator}`));
  assert.match(css, new RegExp(`background:\\s*${fx.backgrounds.client}`));

  assert.match(css, new RegExp(`flex:\\s*0 0 ${fx.list.columnWidth}px`));
  assert.match(css, new RegExp(`width:\\s*${fx.list.columnWidth}px`));
  assert.match(css, new RegExp(`border:\\s*1px solid ${fx.borders.list}[\\s\\S]*?background:\\s*${fx.backgrounds.list}`));
  assert.match(css, new RegExp(`\\.concept-manage-trays__tray\\.is-selected \\{\\s*background:\\s*${fx.list.selected}`));
  assert.match(css, new RegExp(`height:\\s*${fx.list.rowHeight}px`));
  assert.match(css, new RegExp(`\\.concept-manage-trays__check \\{[\\s\\S]*?width:\\s*${fx.list.checkboxSize}px[\\s\\S]*?height:\\s*${fx.list.checkboxSize}px`));

  assert.match(css, new RegExp(`\\.concept-manage-trays__button \\{[^}]*width:\\s*${fx.button.width}px;[^}]*height:\\s*${fx.button.height}px;[^}]*border:\\s*1px solid ${fx.button.border};[^}]*background:\\s*${fx.button.background};`));
  assert.match(css, new RegExp(`\\.concept-manage-trays__button:disabled \\{[^}]*border-color:\\s*${fx.button.disabledBorder};[^}]*background:\\s*${fx.button.disabledBackground};[^}]*color:\\s*${fx.button.disabledText};`));
  assert.match(css, /\.concept-manage-trays__button--close \{\s*margin-top: auto;/);
});

test('the Manage Trays copy is bilingual, key-consistent and free of branding', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.trays.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.trays.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'the two catalogs carry the same Manage Trays keys');
  assert.ok(zhKeys.length >= 10, `only ${zhKeys.length} Manage Trays keys were found`);
  assert.equal(zh['concept.trays.title'], '管理托盘');
  assert.equal(en['concept.trays.title'], 'Manage Trays');
  assert.ok(zh['concept.trays.manage'].includes('管理托盘'));
  assert.match(en['concept.trays.manage'], /^Manage Trays/);
  for (const key of zhKeys) {
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses development wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses development wording`);
  }
  assert.equal(zh['concept.trays.delete_confirm_title'], '删除托盘');
  assert.equal(en['concept.trays.delete_confirm_title'], 'Delete Tray');
  assert.equal(
    zh['concept.trays.delete_confirm_message'],
    '确定删除“{name}”吗？其中的面板将回到默认托盘。',
  );
  assert.equal(
    en['concept.trays.delete_confirm_message'],
    'Delete “{name}”? Its panels return to the Default Tray.',
  );
  assert.equal(zh['concept.trays.delete_confirm'], '删除');
  assert.equal(en['concept.trays.delete_confirm'], 'Delete');
  assert.equal(zh['concept.trays.delete_cancel'], '取消');
  assert.equal(en['concept.trays.delete_cancel'], 'Cancel');
  assert.ok(zh['concept.trays.delete_confirm_message'].includes('{name}'));
  assert.ok(en['concept.trays.delete_confirm_message'].includes('{name}'));

  for (const file of [
    'domains/concept/manage-trays-dialog.ts',
    'domains/concept/ManageTraysDialog.tsx',
    'domains/concept/useManageTraysState.ts',
    'domains/concept/ManageTraysChrome.tsx',
    'domains/concept/ManageTraysList.tsx',
    'domains/concept/ManageTraysDock.tsx',
    'domains/concept/ManageTraysPanels.tsx',
    'domains/concept/concept-manage-trays.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
