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
import { BANNED, FIXTURE, fixture, restoreDefaults } from "./open-flag.ts";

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
