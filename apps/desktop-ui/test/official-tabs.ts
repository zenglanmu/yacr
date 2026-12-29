// Split out of `ucs-dialog.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { isUcsArgument } from '../src/commands/argument-ucs-grammar.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';
import {
  UCS_ICON_SETTINGS_ROWS,
  UCS_NAMED_MENU_IDS,
  UCS_NAMED_MENU_ORDER,
  UCS_ORTHO_DEPTH_PLACEHOLDER,
  UCS_ORTHO_MENU_IDS,
  UCS_ORTHO_MENU_ORDER,
  UCS_ORTHO_ROWS,
  UCS_ORTHO_TOLERANCE,
  UCS_SETTINGS_ROWS,
  UCS_TABS,
  UCS_WORLD_PLANE,
  ucsCurrentNameKey,
  ucsDetailsOf,
  ucsDialogRows,
  ucsIconCommand,
  ucsIconVisible,
  ucsIsUnnamed,
  ucsIsWorldName,
  ucsNamedContextMenu,
  ucsOrthoCurrentKey,
  ucsOrthoPlane,
  ucsOrthoRow,
  ucsOrthoSetCurrentCommand,
  ucsOrthographicContextMenu,
  ucsPlaneMatchesPreset,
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

/** The exact typed line each preset must submit (derived from the host basis). */
const PRESET_COMMANDS = {
  top: 'UCS WORLD',
  bottom: 'UCS 3POINT 0 0 0 -1 0 0 0 1 0',
  front: 'UCS 3POINT 0 0 0 1 0 0 0 0 1',
  back: 'UCS 3POINT 0 0 0 -1 0 0 0 0 1',
  left: 'UCS 3POINT 0 0 0 0 -1 0 0 0 1',
  right: 'UCS 3POINT 0 0 0 0 1 0 0 0 1',
};

/** A `cad_status.ucs`-shaped plane for one preset row. */
const planeOf = row => ({
  name: row.key,
  origin: [...row.origin],
  xAxis: [...row.xAxis],
  yAxis: [...row.yAxis],
  zAxis: [...row.zAxis],
  iconVisible: true,
});

test('Orthographic UCSs are six real presets with exact UCS commands and a right-handed basis', () => {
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
    assert.equal(row.depth, UCS_ORTHO_DEPTH_PLACEHOLDER, row.key);
    assert.equal(row.depth, '0.0000', row.key);
    assert.equal(row.command, PRESET_COMMANDS[row.key], row.key);
    assert.deepEqual([...row.origin], [0, 0, 0], row.key);
    assert.equal(ucsOrthoSetCurrentCommand(row.key), PRESET_COMMANDS[row.key], row.key);
    assert.deepEqual(ucsOrthoRow(row.key), row, row.key);
    assert.equal(typeof en[row.labelKey], 'string', `en ${row.labelKey}`);
    assert.equal(typeof zh[row.labelKey], 'string', `zh ${row.labelKey}`);
    // Unit-length, mutually orthogonal axes with local Z = X × Y (right-handed,
    // so the host's `WorkPlane` accepts the basis verbatim).
    const [x, y, z] = [row.xAxis, row.yAxis, row.zAxis];
    const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    for (const axis of [x, y, z]) {
      assert.equal(Math.abs(Math.hypot(...axis) - 1) < 1e-12, true, `${row.key} unit axis`);
    }
    assert.equal(Math.abs(dot(x, y)) < 1e-12, true, `${row.key} x ⟂ y`);
    assert.equal(Math.abs(dot(x, z)) < 1e-12, true, `${row.key} x ⟂ z`);
    assert.equal(Math.abs(dot(y, z)) < 1e-12, true, `${row.key} y ⟂ z`);
    const cross = [
      x[1] * y[2] - x[2] * y[1],
      x[2] * y[0] - x[0] * y[2],
      x[0] * y[1] - x[1] * y[0],
    ].map(value => (value === 0 ? 0 : value)); // normalise -0
    assert.deepEqual(cross, [...z], `${row.key} z = x × y`);
    // The typed 3POINT line is exactly origin + +X point + +Y point.
    if (row.command.startsWith('UCS 3POINT ')) {
      const numbers = row.command.split(' ').slice(2).map(Number);
      assert.equal(numbers.length, 9, row.key);
      assert.deepEqual(numbers.slice(0, 3), [...row.origin], row.key);
      assert.deepEqual(numbers.slice(3, 6), [...x], row.key);
      assert.deepEqual(numbers.slice(6, 9), [...y], row.key);
    }
  }
  // Top is the world plane, so it must be the existing `UCS WORLD` path.
  assert.equal(UCS_ORTHO_ROWS[0].command, 'UCS WORLD');
  assert.deepEqual(ucsOrthoPlane(UCS_ORTHO_ROWS[2]), {
    name: 'front',
    origin: [0, 0, 0],
    xAxis: [1, 0, 0],
    yAxis: [0, 0, 1],
    zAxis: [0, -1, 0],
  });
  assert.equal(ucsOrthoRow('nope'), null);
  assert.equal(ucsOrthoRow(''), null);
  assert.equal(ucsOrthoRow(null), null);
  assert.equal(ucsOrthoSetCurrentCommand('nope'), null);

  // Every Set Current line clears the chrome's own UCS admission gate and
  // round-trips through the shared funnel byte-for-byte (so the host receives
  // exactly this text, with the signs the preset needs).
  for (const row of UCS_ORTHO_ROWS) {
    const split = splitCommandText(row.command);
    assert.equal(split.name, 'UCS', row.key);
    assert.equal(isUcsArgument(split.argument), true, `${row.key} clears the UCS grammar`);
    assert.equal(commandTextForHost(split, row.command), row.command, row.key);
  }
});

test('the current orthographic row is decided from cad_status.ucs inside a stated tolerance', () => {
  assert.equal(UCS_ORTHO_TOLERANCE, 1e-6);
  assert.equal(ucsOrthoCurrentKey(status(worldUcs)), 'top', 'World is the Top preset');
  for (const row of UCS_ORTHO_ROWS) {
    assert.equal(ucsOrthoCurrentKey(status(planeOf(row))), row.key, row.key);
  }
  // A world-oriented plane lifted to z = 5 shares the Top axes but not its
  // origin, so no row is current (the preset origin is depth 0).
  assert.equal(ucsOrthoCurrentKey(status({ ...worldUcs, origin: [0, 0, 5] })), null);
  // A saved/unnamed plane that is not one of the six presets matches nothing.
  assert.equal(ucsOrthoCurrentKey(status({ ...named, iconVisible: true })), null);
  assert.equal(ucsOrthoCurrentKey(status({ ...unnamedUcs, origin: [5, 0, 0] })), null,
    'the Top basis at a shifted origin is not the Top preset (depth 0)');
  assert.equal(ucsOrthoCurrentKey(null), null);
  assert.equal(ucsOrthoCurrentKey({}), null);
  assert.equal(ucsOrthoCurrentKey({ documentLabel: 'x.dwg' }), null);

  const front = UCS_ORTHO_ROWS[2];
  const nudged = { ...planeOf(front), xAxis: [1, 1e-9, 0] };
  assert.equal(ucsPlaneMatchesPreset(nudged, front), true, 'a 1e-9 nudge is the same plane');
  const rotated = { ...planeOf(front), xAxis: [0, 0, 1] };
  assert.equal(ucsPlaneMatchesPreset(rotated, front), false, 'a 90° rotated basis is another plane');
  assert.equal(ucsPlaneMatchesPreset({ ...planeOf(front), origin: [1e-3, 0, 0] }, front), false);
  assert.equal(ucsPlaneMatchesPreset(null, front), false);
  assert.equal(ucsPlaneMatchesPreset(undefined, front), false);
  assert.equal(ucsPlaneMatchesPreset({ ...planeOf(front), xAxis: [Number.NaN, 0, 0] }, front), false);
  assert.equal(ucsPlaneMatchesPreset(nudged, front, 1e-12), false, 'the tolerance is a parameter');
  assert.equal(ucsOrthoCurrentKey(status({ ...planeOf(front), xAxis: [0, 0, 1] })), null);
});

test('the Orthographic shortcut menu keeps Reset/Depth pending while Relative to stays pending', () => {
  assert.deepEqual([...UCS_ORTHO_MENU_ORDER], [UCS_ORTHO_MENU_IDS.reset, UCS_ORTHO_MENU_IDS.depth]);
  const menu = ucsOrthographicContextMenu();
  const items = menu.sections.flatMap(section => section.items);
  assert.deepEqual(items.map(item => item.id), [...UCS_ORTHO_MENU_ORDER]);
  for (const item of items) {
    assert.equal(item.enabled, false, item.id);
    assert.equal(item.command, null, item.id);
    assert.equal(item.pendingKey, 'ucs_manager.pending.ortho_menu', item.id);
  }
  for (const catalog of [en, zh]) {
    for (const key of ['ucs_manager.reset', 'ucs_manager.depth', 'ucs_manager.name',
      'ucs_manager.ortho_relative_to', 'ucs_manager.world', 'ucs_manager.ortho_note',
      'ucs_manager.ortho_preset_section', 'ucs_manager.ortho_already_current',
      'ucs_manager.details_preset_note',
      'ucs_manager.pending.orthographic', 'ucs_manager.pending.ortho_menu']) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(en['ucs_manager.ortho_relative_to'], 'Relative to:');
  // The remaining pending sentence must describe only what is still missing: the
  // six presets themselves are real now.
  assert.match(en['ucs_manager.pending.orthographic'], /Depth/);
  assert.match(en['ucs_manager.pending.orthographic'], /Relative to/);
  assert.equal(/disabled placeholders/i.test(en['ucs_manager.pending.orthographic']), false);
  assert.equal(/six presets/i.test(en['ucs_manager.pending.orthographic']), false);
  assert.match(zh['ucs_manager.pending.orthographic'], /深度/);
  assert.equal(/六个预设.*禁用/.test(zh['ucs_manager.pending.orthographic']), false);
  // No reference-product name in any user-visible UCS copy.
  for (const catalog of [en, zh]) {
    for (const [key, value] of Object.entries(catalog)) {
      if (!key.startsWith('ucs_manager.')) continue;
      assert.equal(/autocad|2024/i.test(value), false, key);
    }
  }
});

test('Settings wires only the icon On switch to UCSICON and pins the five pending rows', () => {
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
  assert.deepEqual([...UCS_ICON_SETTINGS_ROWS.map(row => row.wired)], [true, false, false, false],
    'only the icon On switch has a host command');
  assert.deepEqual([...UCS_SETTINGS_ROWS.map(row => row.labelKey)], [
    'ucs_manager.settings.save_viewport',
    'ucs_manager.settings.update_plan',
  ]);
  assert.deepEqual([...UCS_SETTINGS_ROWS.map(row => en[row.labelKey])], [
    'Save UCS with viewport', 'Update view to Plan when UCS is changed',
  ]);
  assert.deepEqual([...UCS_SETTINGS_ROWS.map(row => row.referenceChecked)], [true, false]);
  assert.deepEqual([...UCS_SETTINGS_ROWS.map(row => row.wired)], [false, false]);

  // The live switch reads `cad_status.ucs.iconVisible` and writes UCSICON ON|OFF.
  assert.equal(ucsIconVisible(status(worldUcs)), true);
  assert.equal(ucsIconVisible(status(unnamedUcs)), false);
  assert.equal(ucsIconVisible({}), null, 'no UCS block is "not readable", never false');
  assert.equal(ucsIconVisible(null), null);
  assert.equal(ucsIconVisible({ ucs: { ...worldUcs, iconVisible: 'yes' } }), null);
  assert.equal(ucsIconCommand(true), 'UCSICON ON');
  assert.equal(ucsIconCommand(false), 'UCSICON OFF');

  for (const catalog of [en, zh]) {
    for (const key of ['ucs_manager.settings.icon_group', 'ucs_manager.settings.ucs_group',
      'ucs_manager.settings.icon_note', 'ucs_manager.settings.icon_unreadable',
      'ucs_manager.pending.settings',
      ...UCS_ICON_SETTINGS_ROWS.map(row => row.labelKey),
      ...UCS_SETTINGS_ROWS.map(row => row.labelKey)]) {
      assert.equal(typeof catalog[key], 'string', key);
      assert.ok(catalog[key].trim().length > 0, key);
    }
  }
  assert.equal(en['ucs_manager.pending.settings'].includes('reference defaults'), true);
  assert.match(en['ucs_manager.settings.icon_note'], /UCSICON ON\/OFF/);
  assert.match(zh['ucs_manager.settings.icon_note'], /UCSICON ON\/OFF/);
  assert.equal(/autocad|2024/i.test(en['ucs_manager.pending.settings']), false);
  assert.equal(/autocad|2024/i.test(zh['ucs_manager.settings.icon_note']), false);
});
export { CJK, PRESET_COMMANDS, en, named, planeOf, status, unnamedUcs, worldUcs, zh };
