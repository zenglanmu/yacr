// AutoCAD 2024 UCS dialog contract: three official tabs, Named UCSs real
// model/menu/Details dialog, Orthographic UCSs and Settings disabled
// placeholders, and the bilingual catalog.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  UCS_ICON_SETTINGS_ROWS,
  UCS_NAMED_MENU_IDS,
  UCS_NAMED_MENU_ORDER,
  UCS_ORTHO_DEPTH_PLACEHOLDER,
  UCS_ORTHO_MENU_IDS,
  UCS_ORTHO_MENU_ORDER,
  UCS_ORTHO_ROWS,
  UCS_SETTINGS_ROWS,
  UCS_TABS,
  UCS_WORLD_PLANE,
  ucsCurrentNameKey,
  ucsDetailsOf,
  ucsDialogRows,
  ucsIsUnnamed,
  ucsIsWorldName,
  ucsNamedContextMenu,
  ucsOrthographicContextMenu,
  ucsRowIsCurrent,
  ucsSetCurrentCommand,
} from '../src/cad/ucs-manager.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;

const named = {
  name: 'Wall',
  origin: [1, 2, 3],
  xAxis: [0.8660254, 0.5, 0],
  yAxis: [-0.5, 0.8660254, 0],
  zAxis: [0, 0, 1],
};
const worldUcs = {
  name: 'World',
  origin: [0, 0, 0],
  xAxis: [1, 0, 0],
  yAxis: [0, 1, 0],
  zAxis: [0, 0, 1],
  iconVisible: true,
};
const unnamedUcs = {
  name: '*UNNAMED*',
  origin: [5, 0, 0],
  xAxis: [1, 0, 0],
  yAxis: [0, 1, 0],
  zAxis: [0, 0, 1],
  iconVisible: false,
};
const status = (ucs, ucsNamed = [named]) => ({
  documentLabel: 'plan.dwg',
  loading: false,
  ucs,
  ucsNamed,
});

test('the official UCS tabs are Named UCSs, Orthographic UCSs and Settings in order', () => {
  assert.deepEqual(UCS_TABS.map(tab => tab.id), ['named', 'orthographic', 'settings']);
  assert.deepEqual(UCS_TABS.map(tab => tab.labelKey), [
    'ucs_manager.tab.named', 'ucs_manager.tab.orthographic', 'ucs_manager.tab.settings',
  ]);
  assert.equal(en['ucs_manager.title'], 'UCS');
  assert.equal(zh['ucs_manager.title'], 'UCS');
  assert.equal(en['ucs_manager.tab.named'], 'Named UCSs');
  assert.equal(en['ucs_manager.tab.orthographic'], 'Orthographic UCSs');
  assert.equal(en['ucs_manager.tab.settings'], 'Settings');
  for (const tab of UCS_TABS) {
    assert.equal(typeof en[tab.labelKey], 'string', tab.labelKey);
    assert.equal(typeof zh[tab.labelKey], 'string', tab.labelKey);
    assert.ok(en[tab.labelKey].trim() && zh[tab.labelKey].trim(), tab.labelKey);
  }
  assert.equal(en['ucs_manager.current_ucs'], 'Current UCS: {name}');
  assert.equal(en['ucs_manager.names_list'], 'UCS Names List');
  assert.equal(en['ucs_manager.set_current'], 'Set Current');
  assert.equal(en['ucs_manager.details'], 'Details');
  assert.equal(en['ucs_manager.restore'], 'Set Current');
  assert.equal(en['ucs_manager.rename'], 'Rename');
  assert.match(en['ucs_manager.hint'], /named UCS list is saved with the drawing \(\.ymodel\)/);
  assert.match(zh['ucs_manager.hint'], /命名 UCS 列表随图形（\.ymodel）保存/);
});

test('Named UCSs rows are World + saved rows + the real unnamed current plane', () => {
  assert.equal(ucsIsWorldName('World'), true);
  assert.equal(ucsIsWorldName(' world '), true);
  assert.equal(ucsIsWorldName('Wall'), false);
  assert.equal(ucsIsUnnamed('*UNNAMED*'), true);
  assert.equal(ucsIsUnnamed(''), true);
  assert.equal(ucsIsUnnamed('unnamed'), true);
  assert.equal(ucsIsUnnamed('Wall'), false);
  assert.equal(ucsCurrentNameKey('World'), 'ucs_manager.world');
  assert.equal(ucsCurrentNameKey('*UNNAMED*'), 'ucs_manager.unnamed');
  assert.equal(ucsCurrentNameKey('Wall'), null);

  const worldRows = ucsDialogRows(status(worldUcs));
  assert.deepEqual(worldRows.map(row => row.name), ['World', 'Wall']);
  assert.deepEqual(worldRows.map(row => row.kind), ['world', 'named']);
  assert.equal(ucsRowIsCurrent(worldRows[0], 'World'), true);
  assert.equal(ucsRowIsCurrent(worldRows[1], 'World'), false);
  assert.equal(ucsRowIsCurrent(worldRows[1], 'wall'), true);

  const wallRows = ucsDialogRows(status({ ...worldUcs, name: 'Wall' }));
  assert.equal(ucsRowIsCurrent(wallRows[0], 'Wall'), false);
  assert.equal(ucsRowIsCurrent(wallRows[1], 'Wall'), true);

  const unnamedRows = ucsDialogRows(status(unnamedUcs));
  assert.deepEqual(unnamedRows.map(row => row.name), ['World', 'Wall', '*UNNAMED*']);
  assert.deepEqual(unnamedRows.map(row => row.kind), ['world', 'named', 'unnamed']);
  assert.equal(unnamedRows[2].origin[0], 5);
  assert.equal(ucsRowIsCurrent(unnamedRows[2], '*UNNAMED*'), true);
  assert.equal(ucsRowIsCurrent(unnamedRows[0], '*UNNAMED*'), false);

  assert.deepEqual(ucsDialogRows(null).map(row => row.kind), ['world']);
  assert.deepEqual(ucsDialogRows({ ucs: worldUcs }).map(row => row.kind), ['world']);

  // Set Current uses the real host paths: UCS WORLD for World, UCSMAN RESTORE for saved rows.
  assert.equal(ucsSetCurrentCommand('World'), 'UCS WORLD');
  assert.equal(ucsSetCurrentCommand('Wall Plane'), 'UCSMAN RESTORE Wall Plane');
  assert.equal(ucsSetCurrentCommand('*UNNAMED*'), null);
  assert.equal(ucsSetCurrentCommand(''), null);
});

test('UCS Details model carries Name / Origin / axes and Relative To = World', () => {
  const details = ucsDetailsOf(named);
  assert.deepEqual(details, {
    name: 'Wall',
    nameKey: null,
    origin: '1.000000, 2.000000, 3.000000',
    xAxis: '0.866025, 0.500000, 0.000000',
    yAxis: '-0.500000, 0.866025, 0.000000',
    zAxis: '0.000000, 0.000000, 1.000000',
    relativeToKey: 'ucs_manager.world',
  });
  assert.equal(ucsDetailsOf(UCS_WORLD_PLANE).nameKey, 'ucs_manager.world');
  assert.equal(ucsDetailsOf(UCS_WORLD_PLANE).origin, '0.000000, 0.000000, 0.000000');
  assert.equal(ucsDetailsOf(unnamedUcs).nameKey, 'ucs_manager.unnamed');
  assert.equal(ucsDetailsOf(unnamedUcs).relativeToKey, 'ucs_manager.world');
  assert.equal(ucsDetailsOf(null), null);
  assert.equal(ucsDetailsOf(undefined), null);
});

test('the Named UCSs shortcut menu exposes real Set Current/Delete and pending Rename/world protection', () => {
  assert.deepEqual([...UCS_NAMED_MENU_ORDER], [
    UCS_NAMED_MENU_IDS.setCurrent, UCS_NAMED_MENU_IDS.rename, UCS_NAMED_MENU_IDS.delete,
  ]);
  const itemsOf = model => Object.fromEntries(
    model.sections.flatMap(section => section.items).map(item => [item.id, item]),
  );

  const namedMenu = ucsNamedContextMenu({ rowName: 'Wall', rowKind: 'named', ready: true, busy: false });
  const namedItems = itemsOf(namedMenu);
  assert.deepEqual(Object.keys(namedItems), [...UCS_NAMED_MENU_ORDER]);
  assert.equal(namedItems[UCS_NAMED_MENU_IDS.setCurrent].enabled, true);
  assert.equal(namedItems[UCS_NAMED_MENU_IDS.setCurrent].command, 'UCSMAN RESTORE Wall');
  assert.equal(namedItems[UCS_NAMED_MENU_IDS.rename].enabled, false);
  assert.equal(namedItems[UCS_NAMED_MENU_IDS.rename].command, null);
  assert.equal(namedItems[UCS_NAMED_MENU_IDS.rename].pendingKey, 'ucs_manager.pending.rename');
  assert.equal(namedItems[UCS_NAMED_MENU_IDS.delete].enabled, true);
  assert.equal(namedItems[UCS_NAMED_MENU_IDS.delete].command, 'UCSMAN DELETE Wall');

  const worldMenu = itemsOf(ucsNamedContextMenu({ rowName: 'World', rowKind: 'world', ready: true }));
  assert.equal(worldMenu[UCS_NAMED_MENU_IDS.setCurrent].enabled, true);
  assert.equal(worldMenu[UCS_NAMED_MENU_IDS.setCurrent].command, 'UCS WORLD');
  assert.equal(worldMenu[UCS_NAMED_MENU_IDS.rename].enabled, false);
  assert.equal(worldMenu[UCS_NAMED_MENU_IDS.rename].pendingKey, 'ucs_manager.pending.world_protected');
  assert.equal(worldMenu[UCS_NAMED_MENU_IDS.delete].enabled, false);
  assert.equal(worldMenu[UCS_NAMED_MENU_IDS.delete].command, null);
  assert.equal(worldMenu[UCS_NAMED_MENU_IDS.delete].pendingKey, 'ucs_manager.pending.world_protected');

  const unnamedMenu = itemsOf(ucsNamedContextMenu({
    rowName: '*UNNAMED*', rowKind: 'unnamed', ready: true,
  }));
  for (const id of UCS_NAMED_MENU_ORDER) {
    assert.equal(unnamedMenu[id].enabled, false, id);
  }
  assert.equal(unnamedMenu[UCS_NAMED_MENU_IDS.setCurrent].pendingKey, 'ucs_manager.pending.unnamed_current');
  assert.equal(unnamedMenu[UCS_NAMED_MENU_IDS.rename].pendingKey, 'ucs_manager.pending.unnamed_current');
  assert.equal(unnamedMenu[UCS_NAMED_MENU_IDS.delete].pendingKey, 'ucs_manager.pending.unnamed_current');

  const closedMenu = itemsOf(ucsNamedContextMenu({ rowName: 'Wall', rowKind: 'named', ready: false }));
  assert.equal(closedMenu[UCS_NAMED_MENU_IDS.setCurrent].enabled, false);
  assert.equal(closedMenu[UCS_NAMED_MENU_IDS.delete].enabled, false);
  const busyMenu = itemsOf(ucsNamedContextMenu({
    rowName: 'Wall', rowKind: 'named', ready: true, busy: true,
  }));
  assert.equal(busyMenu[UCS_NAMED_MENU_IDS.setCurrent].enabled, false);
  assert.equal(busyMenu[UCS_NAMED_MENU_IDS.delete].enabled, false);

  for (const catalog of [en, zh]) {
    for (const key of ['ucs_manager.set_current', 'ucs_manager.rename', 'ucs_manager.delete',
      'ucs_manager.pending.rename', 'ucs_manager.pending.world_protected',
      'ucs_manager.pending.unnamed_current']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
});

test('Orthographic UCSs pins six disabled rows, Relative to World and Reset/Depth pending', () => {
  assert.deepEqual([...UCS_ORTHO_ROWS.map(row => row.key)], [
    'top', 'bottom', 'front', 'back', 'left', 'right',
  ]);
  assert.deepEqual([...UCS_ORTHO_ROWS.map(row => row.labelKey)], [
    'ucs_manager.ortho.top', 'ucs_manager.ortho.bottom', 'ucs_manager.ortho.front',
    'ucs_manager.ortho.back', 'ucs_manager.ortho.left', 'ucs_manager.ortho.right',
  ]);
  assert.deepEqual([...UCS_ORTHO_ROWS.map(row => en[row.labelKey])], [
    'Top', 'Bottom', 'Front', 'Back', 'Left', 'Right',
  ]);
  for (const row of UCS_ORTHO_ROWS) {
    assert.equal(row.depth, UCS_ORTHO_DEPTH_PLACEHOLDER);
    assert.equal(row.depth, '0.0000');
    assert.equal(typeof en[row.labelKey], 'string', `en ${row.labelKey}`);
    assert.equal(typeof zh[row.labelKey], 'string', `zh ${row.labelKey}`);
  }
  assert.deepEqual([...UCS_ORTHO_MENU_ORDER], [UCS_ORTHO_MENU_IDS.reset, UCS_ORTHO_MENU_IDS.depth]);
  const menu = ucsOrthographicContextMenu();
  const items = menu.sections.flatMap(section => section.items);
  assert.deepEqual(items.map(item => item.id), [...UCS_ORTHO_MENU_ORDER]);
  for (const item of items) {
    assert.equal(item.enabled, false, item.id);
    assert.equal(item.command, null, item.id);
    assert.equal(item.pendingKey, 'ucs_manager.pending.orthographic', item.id);
  }
  for (const catalog of [en, zh]) {
    for (const key of ['ucs_manager.reset', 'ucs_manager.depth', 'ucs_manager.name',
      'ucs_manager.ortho_relative_to', 'ucs_manager.world',
      'ucs_manager.pending.orthographic']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(en['ucs_manager.ortho_relative_to'], 'Relative to:');
  assert.equal(en['ucs_manager.pending.orthographic'].includes('<Name> Depth'), true);
  assert.equal(en['ucs_manager.pending.orthographic'].includes('Select New Origin'), true);
});

test('Settings pins the six disabled reference checkboxes in the official groups', () => {
  assert.deepEqual([...UCS_ICON_SETTINGS_ROWS.map(row => row.labelKey)], [
    'ucs_manager.settings.on',
    'ucs_manager.settings.icon_origin',
    'ucs_manager.settings.icon_all_viewports',
    'ucs_manager.settings.icon_select',
  ]);
  assert.deepEqual([...UCS_ICON_SETTINGS_ROWS.map(row => en[row.labelKey])], [
    'On', 'Display at UCS origin point', 'Apply to all active viewports', 'Allow Selecting UCS icon',
  ]);
  assert.deepEqual([...UCS_ICON_SETTINGS_ROWS.map(row => row.referenceChecked)], [true, true, false, false]);
  assert.deepEqual([...UCS_SETTINGS_ROWS.map(row => row.labelKey)], [
    'ucs_manager.settings.save_viewport',
    'ucs_manager.settings.update_plan',
  ]);
  assert.deepEqual([...UCS_SETTINGS_ROWS.map(row => en[row.labelKey])], [
    'Save UCS with viewport', 'Update view to Plan when UCS is changed',
  ]);
  assert.deepEqual([...UCS_SETTINGS_ROWS.map(row => row.referenceChecked)], [true, false]);
  for (const catalog of [en, zh]) {
    for (const key of ['ucs_manager.settings.icon_group', 'ucs_manager.settings.ucs_group',
      'ucs_manager.pending.settings',
      ...UCS_ICON_SETTINGS_ROWS.map(row => row.labelKey),
      ...UCS_SETTINGS_ROWS.map(row => row.labelKey)]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(en['ucs_manager.pending.settings'].includes('reference defaults'), true);
});

test('UcsManagerDialog source pins tabs, modal/focus mechanics, pending placeholders and footer', async () => {
  const dialog = await readModule('components/UcsManagerDialog.tsx');
  assert.ok(dialog.includes('createPortal('));
  assert.ok(dialog.includes('role="dialog"'));
  assert.ok(dialog.includes('aria-modal="true"'));
  assert.ok(dialog.includes('aria-labelledby="ucs-manager-heading"'));
  assert.ok(dialog.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.ok(dialog.includes('useState<UcsTabId>(\'named\')'), 'Named UCSs is the default tab');
  assert.ok(dialog.includes('role="tablist"'));
  assert.ok(dialog.includes('role="tab"'));
  assert.ok(dialog.includes('role="tabpanel"'));
  assert.ok(dialog.includes('aria-selected={tab === item.id}'));
  for (const key of ['ArrowLeft', 'ArrowRight', 'Home', 'End']) {
    assert.ok(dialog.includes(`'${key}'`), key);
  }
  assert.ok(dialog.includes('window.addEventListener(\'keydown\''));
  assert.ok(dialog.includes('firstTabRef.current?.focus({ preventScroll: true })'));
  assert.ok(dialog.includes('restore.focus({ preventScroll: true })'));
  assert.ok(dialog.includes('role="alert"'));
  assert.ok(dialog.includes('ucsDialogRows(shell.status)'));
  assert.ok(dialog.includes('ucsSetCurrentCommand('));
  assert.ok(dialog.includes('ucsDeleteCommand('));
  assert.ok(dialog.includes('ucsSaveCommand('));
  assert.ok(dialog.includes('ucsNameErrorKey('));
  assert.ok(dialog.includes('await shell.submitCommand(line)'));
  assert.ok(dialog.includes('ucsNamedContextMenu('));
  assert.ok(dialog.includes('ucsOrthographicContextMenu('));
  assert.ok(dialog.includes('<ContextMenu'));
  assert.ok(dialog.includes('openNamedMenu'));
  assert.ok(dialog.includes('openOrthoMenu'));
  assert.ok(dialog.includes('openMenuFromKeyboard'));
  assert.ok(dialog.includes('ucsRowIsCurrent(row, activeName)'));
  assert.ok(dialog.includes('aria-current={current ? \'true\' : undefined}'));
  assert.ok(dialog.includes('UCS_ORTHO_ROWS.map'));
  assert.ok(dialog.includes('UCS_ICON_SETTINGS_ROWS.map'));
  assert.ok(dialog.includes('UCS_SETTINGS_ROWS.map'));
  assert.ok(dialog.includes('data-pending="true"'));
  assert.ok(dialog.includes('aria-disabled="true"'));
  assert.ok(dialog.includes('ucs_manager.pending.orthographic'));
  assert.ok(dialog.includes('ucs_manager.pending.settings'));
  assert.ok(dialog.includes('ucs_manager.pending.world_protected'));
  assert.ok(dialog.includes('ucs_manager.pending.unnamed_current'));
  assert.ok(dialog.includes('ucs_manager.current_ucs'));
  assert.ok(dialog.includes('ucs_manager.names_list'));
  assert.ok(dialog.includes('ucs_manager.save_current'));
  assert.ok(dialog.includes('ucs_manager.set_current'));
  assert.ok(dialog.includes('ucs_manager.details'));
  assert.ok(dialog.includes('ucs_manager.delete_confirm'));
  assert.ok(dialog.includes('ucs_manager.ok_note'));
  assert.ok(dialog.includes('<UcsDetailsDialog'));
  assert.ok(dialog.includes('openDetails'));
  assert.ok(dialog.includes('dialog.options.ok'));
  assert.ok(dialog.includes('dialog.options.cancel'));
  assert.ok(dialog.includes('dialog.options.help'));
  assert.ok(dialog.includes('dialog.options.help_pending'));
  assert.ok(dialog.includes('import \'./ucs-manager.css\''));
  assert.equal(CJK.test(dialog), false, 'no hardcoded CJK');
  // Real Named actions still go through the host command funnel; no fabricated
  // rename command or local mutation of the named UCS table.
  assert.equal(/submitCommand\(\s*['"`]UCS RENAME/.test(dialog), false);
  assert.equal(/submitCommand\(\s*['"`]UCSMAN RENAME/.test(dialog), false);
});

test('UCS Details dialog source is read-only and shows Name/Origin/axes/Relative To World', async () => {
  const details = await readModule('components/UcsDetailsDialog.tsx');
  assert.ok(details.includes('createPortal('));
  assert.ok(details.includes('role="dialog"'));
  assert.ok(details.includes('aria-modal="true"'));
  assert.ok(details.includes('aria-labelledby="ucs-details-heading"'));
  assert.ok(details.includes('ucsDetailsOf(plane)'));
  for (const key of ['ucs_manager.details_title', 'ucs_manager.name', 'ucs_manager.origin',
    'ucs_manager.x_axis', 'ucs_manager.y_axis', 'ucs_manager.z_axis', 'ucs_manager.relative_to',
    'ucs_manager.details_relative_note', 'dialog.options.close']) {
    assert.ok(details.includes(`'${key}'`), key);
  }
  assert.ok(details.includes('details.nameKey !== null ? t(details.nameKey) : details.name'));
  assert.ok(details.includes('t(details.relativeToKey)'));
  assert.ok(details.includes('closeRef.current?.focus({ preventScroll: true })'));
  assert.ok(details.includes('restore.focus({ preventScroll: true })'));
  assert.ok(details.includes('event.stopImmediatePropagation()'));
  assert.ok(details.includes('onPointerDown={event => { if (event.target === event.currentTarget) onClose(); }}'));
  assert.equal(details.includes('submitCommand'), false, 'details dialog never edits state');
  assert.equal(CJK.test(details), false, 'no hardcoded CJK');
  assert.equal(en['ucs_manager.details_title'], 'UCS Details');
  assert.equal(en['ucs_manager.relative_to'], 'Relative To');
  assert.equal(en['ucs_manager.name'], 'Name');
  assert.equal(en['ucs_manager.origin'], 'Origin');
  assert.equal(en['ucs_manager.x_axis'], 'X Axis');
  assert.equal(en['ucs_manager.y_axis'], 'Y Axis');
  assert.equal(en['ucs_manager.z_axis'], 'Z Axis');
  assert.equal(typeof en['ucs_manager.details_relative_note'], 'string');
  assert.equal(typeof zh['ucs_manager.details_relative_note'], 'string');
});
