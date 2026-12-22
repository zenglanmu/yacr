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
  closeManageTraysDialog,
  manageTraysDialogOpen,
  manageTraysPanelRows,
  openManageTraysDialog,
  subscribeManageTraysDialog,
} from '../src/domains/concept/manage-trays-dialog.ts';
import { CONCEPT_TRAY } from '../src/domains/concept/tray.ts';
import {
  conceptTrayLayoutSnapshot,
  conceptTrayPanelIds,
  isConceptTrayPanelVisible,
  resetConceptTrayPanels,
  setConceptTrayPanelVisible,
} from '../src/domains/concept/tray-layout.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';

const FIXTURE = new URL('./fixtures/sketchup-2026-manage-trays-dialog.json', import.meta.url);
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bpending\b|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

function restoreDefaults() {
  resetConceptTrayPanels();
  closeManageTraysDialog();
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

test('the Manage Trays source is a self-gated fixed overlay without its own portal', async () => {
  const source = await readModule('domains/concept/ManageTraysDialog.tsx');
  assert.match(source, /export function ManageTraysDialog\(\)/);
  assert.match(source, /if \(!open\) return null;/);
  assert.doesNotMatch(source, /createPortal/, 'the window host owns the portal');
  assert.match(source, /subscribeManageTraysDialog/);
  assert.match(source, /manageTraysDialogOpen/);
  assert.match(source, /className="concept-manage-trays-layer"/);
  assert.match(source, /role="dialog"/);
  assert.match(source, /aria-modal="true"/);
  assert.match(source, /aria-labelledby="concept-manage-trays-title"/);
  assert.match(source, /event\.key !== 'Escape'/);
  assert.match(source, /event\.stopPropagation\(\)/);
  assert.match(source, /closeManageTraysDialog\(\)/);
  assert.match(source, /event\.target === event\.currentTarget/);
  assert.match(source, /firstCheckRef\.current\?\.focus\(\)/);
  assert.match(source, /previous\.isConnected\) previous\.focus\(\)/);
  assert.match(source, /t\('concept\.trays\.title'\)/);
  assert.match(source, /t\('concept\.trays\.trays'\)/);
  assert.match(source, /t\('concept\.trays\.dialogs'\)/);
  assert.match(source, /t\('concept\.trays\.default_tray'\)/);

  // The checkboxes are wired to the real tray visibility store, not a local copy.
  assert.match(source, /from '\.\/tray-layout\.ts';/);
  for (const symbol of [
    'conceptTrayLayoutSnapshot',
    'setConceptTrayPanel',
    'subscribeConceptTrayLayout',
    'createConceptTray',
    'renameConceptTray',
    'deleteConceptTray',
    'setConceptTrayVisible',
  ]) {
    assert.ok(source.includes(symbol), `Manage Trays must import ${symbol}`);
  }
  assert.match(source, /manageTraysPanelRows\(effectiveSelectedId\)/);
  assert.match(source, /checked=\{row\.visible\}/);
  assert.match(source, /setConceptTrayPanel\(effectiveSelectedId, row\.id, event\.target\.checked\)/);

  // Default Tray is the initial selected row; named trays join the same list.
  assert.match(source, /concept-manage-trays__tray\$\{effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID \? ' is-selected' : ''\}/);
  assert.match(source, /role="listitem"/);
  assert.match(source, /aria-current=\{effectiveSelectedId === CONCEPT_DEFAULT_TRAY_ID \? 'true' : undefined\}/);
  assert.match(source, /trays\.map\(tray =>/);
  assert.doesNotMatch(source, /concept\.trays\.pro/);

  const css = await readModule('domains/concept/concept-manage-trays.css');
  assert.match(css, /\.concept-manage-trays-layer \{\s*position: fixed;\s*inset: 0;/);
});

test('New is live, Rename/Delete are disabled for Default Tray with a neutral hint', async () => {
  const source = await readModule('domains/concept/ManageTraysDialog.tsx');
  assert.match(source, /const defaultFixed = t\('concept\.trays\.default_fixed'\);/);

  const newButton = source.match(/className="concept-manage-trays__button"[\s\S]*?>\s*\{t\('concept\.trays\.new'\)\}/);
  assert.ok(newButton, 'New keeps the action-button shape');
  assert.doesNotMatch(newButton[0], /\bdisabled\b/, 'New is live');
  assert.match(newButton[0], /openManageTraysNewInput\(\)/);

  for (const key of ['rename', 'delete']) {
    const button = source.match(
      new RegExp(`title=\\{selectedCustom === undefined \\? defaultFixed : undefined\\}[\\s\\S]*?\\{\\s*t\\('concept\\.trays\\.${key}'\\)\\}`),
    );
    assert.ok(button, `${key} keeps the disabled shape`);
    assert.match(button[0], /\bdisabled\b/, `${key} is disabled for Default Tray`);
  }
  assert.match(source, /onClick=\{beginRename\}/);
  assert.match(source, /onClick=\{deleteSelected\}/);
  assert.match(source, /createConceptTray\(name\)/);
  assert.match(source, /renameConceptTray\(renameTray\.id, name\)/);
  assert.match(source, /deleteConceptTray\(selectedCustom\.id\)/);
  assert.match(source, /setConceptTrayVisible\(selectedCustom\.id, event\.target\.checked\)/);
  assert.match(source, /data-concept-tray-edit="true"/);
  assert.match(source, /role="alert"/);
  assert.match(source, /concept\.trays\.name_required/);
  assert.match(source, /concept\.trays\.name_taken/);

  // The Close control is live and closes the window.
  const close = source.match(/concept-manage-trays__button--close[\s\S]*?onClick=\{closeManageTraysDialog\}/);
  assert.ok(close, 'Close is a live button');
  assert.doesNotMatch(close[0], /\bdisabled\b/);

  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    assert.equal(
      catalog['concept.trays.default_fixed'],
      locale === 'zh-CN' ? '默认托盘不能重命名或删除。' : "The Default Tray can't be renamed or deleted.",
    );
  }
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
  const source = await readModule('domains/concept/ConceptTray.tsx');
  assert.match(source, /import \{ openManageTraysDialog \} from '\.\/manage-trays-dialog\.ts';/);
  assert.match(source, /role="menuitem"/);
  assert.match(source, /t\('concept\.trays\.manage'\)/);
  assert.match(source, /openManageTraysDialog\(\)/);
  // The existing visibility toggle stays the row's action.
  assert.match(source, /toggleConceptTrayPanel\(row\.id\)/);
  // Arrow/Home/End navigation now includes the plain menuitem as well.
  assert.match(source, /'\[role="menuitemcheckbox"\], \[role="menuitem"\]'/);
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

  for (const file of [
    'domains/concept/manage-trays-dialog.ts',
    'domains/concept/ManageTraysDialog.tsx',
    'domains/concept/concept-manage-trays.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
