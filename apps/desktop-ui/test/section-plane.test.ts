// The View > Section Planes submenu and the SECTIONPLANE command boundary.
//
// The parent row keeps the bare `SECTIONPLANE` toggle for the command catalog,
// shortcuts and Help Center; its five command rows are the same typed forms the
// command line admits. The `SET` form needs an origin and a normal, so its row
// opens the numeric dialog (a real shell action) instead of carrying fabricated
// coordinates.
import assert from 'node:assert/strict';
import test from 'node:test';

import { isSectionPlaneArgument } from '../src/commands/argument-section-grammar.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { ribbonMenuEntriesFor } from '../src/ribbon/ribbon-menu.ts';
import {
  EMPTY_CONCEPT_SHORTCUT_OVERRIDES,
  itemShortcutLabel,
} from '../src/domains/concept/shortcut-overrides.ts';
import { CONCEPT_HELP_ENTRIES, conceptHelpEntryForCommand } from '../src/domains/concept/help.ts';
import { CONCEPT_SHORTCUT_COMMANDS } from '../src/domains/concept/shortcut-commands.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  conceptTrayMenuChecked,
  conceptTrayMenuLabel,
} from '../src/domains/concept/tray-menu.ts';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = Object.freeze({
  documentLabel: 'demo.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
});

const OPTION_COMMANDS = Object.freeze([
  'SECTIONPLANE ON',
  'SECTIONPLANE OFF',
  'SECTIONPLANE TOGGLE',
  'SECTIONPLANE LIST',
  'SECTIONPLANE CLEAR',
]);

const OPTION_KEYS = Object.freeze([
  'concept.tool.section_plane_on',
  'concept.tool.section_plane_off',
  'concept.tool.section_plane_toggle',
  'concept.tool.section_plane_list',
  'concept.tool.section_plane_clear',
]);

const SET_ROW_ID = 'SECTIONPLANE SET';
const SET_LABEL_KEY = 'concept.tool.section_plane_set';

const BRAND_OR_DEV_COPY = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|\bpending\b/i;

function viewTab() {
  const tab = CONCEPT_MENUS.find(entry => entry.id === 'view');
  assert.ok(tab, 'the View menu exists');
  return tab;
}

function displayPanel() {
  const panel = viewTab().panels.find(entry => entry.id === 'concept.view.display');
  assert.ok(panel, 'the View > Display panel exists');
  return panel;
}

function sectionRow() {
  const row = displayPanel().items.find(entry => entry.id === 'SECTIONPLANES');
  assert.ok(row, 'the View > Display > Section Planes row exists');
  return row;
}

function optionRows() {
  const rows = (sectionRow().variants ?? []).filter(row => row.id !== SET_ROW_ID);
  assert.equal(rows.length, OPTION_COMMANDS.length);
  return rows;
}

function setRow() {
  const row = (sectionRow().variants ?? []).find(entry => entry.id === SET_ROW_ID);
  assert.ok(row, 'the View > Display > Section Planes > Set Section Plane... row exists');
  return row;
}

test('the section-plane grammar admits the shipped options and the typed SET form', () => {
  for (const accepted of [
    'ON',
    'off',
    'TOGGLE',
    'clear',
    'LIST',
    'SET 0 0 0 0 0 1',
    'SET -1.5 2 3 0 0 -2',
  ]) {
    assert.equal(isSectionPlaneArgument(accepted), true, accepted);
  }
  for (const accepted of OPTION_COMMANDS) {
    assert.equal(
      isSectionPlaneArgument(accepted.slice('SECTIONPLANE '.length)),
      true,
      accepted,
    );
  }
  for (const refused of ['', 'SET 1 2 3', 'SET 1 2 3 0 0 NaN', 'ON NOW', 'MAYBE']) {
    assert.equal(isSectionPlaneArgument(refused), false, refused);
  }
});

test('the command line admits the bare selector and every option row', () => {
  const status = { documentLabel: 'demo', loading: false };
  for (const line of [
    'SECTIONPLANE',
    ...OPTION_COMMANDS,
    'SECTIONPLANE SET 0 0 0 0 0 1',
    'SECTIONPLANE OFF',
  ]) {
    assert.deepEqual(
      admitCommandText(line, { status }),
      { kind: 'admitted', command: line, reasonKey: null },
      line,
    );
  }
  assert.equal(
    admitCommandText('SECTIONPLANE BOGUS', { status }).kind,
    'unsupported',
  );
});

test('View > Display keeps the inline section and turns Section Planes into a real submenu', () => {
  const entries = ribbonMenuEntriesFor(viewTab(), true);
  const display = entries.find(entry => entry.id === 'concept.view.display');
  assert.ok(display, 'the View > Display entry is projected');
  // Two rows stay below the seven-row submenu threshold: the panel remains an
  // inline titled section, and the Section Planes row is its one submenu.
  assert.equal(display.kind, 'section');
  assert.deepEqual(display.rows.map(row => row.id), ['SECTIONPLANES', 'HIDDENGEOMETRY']);

  const row = display.rows[0];
  assert.equal(row.item.command, 'SECTIONPLANE');
  assert.equal(row.item.labelKey, 'concept.tool.section_plane');
  assert.equal(row.item.pendingKey, undefined);
  assert.deepEqual(row.children.map(child => child.id), [...OPTION_COMMANDS, SET_ROW_ID]);
  assert.deepEqual(
    row.children.slice(0, OPTION_COMMANDS.length).map(child => child.item.command),
    OPTION_COMMANDS,
  );
  const setChild = row.children[row.children.length - 1];
  assert.equal(setChild.item.action, SHELL_ACTIONS.conceptSectionPlane);
  assert.equal(setChild.item.command, undefined, 'SET opens the dialog, not a fabricated command');
  assert.ok(row.children.every(child => child.children.length === 0));
});

test('every option row is a live command on the shared funnel, with no SET or fake row', () => {
  const row = sectionRow();
  assert.equal(row.pendingKey, undefined);
  assert.equal(row.action, undefined);
  assert.equal(row.standardView, undefined);
  assert.equal(row.viewPreset, undefined);

  const rows = optionRows();
  assert.deepEqual(rows.map(option => option.command), OPTION_COMMANDS);
  assert.deepEqual(rows.map(option => option.labelKey), OPTION_KEYS);
  const iconNames = new Set();
  for (const option of rows) {
    assert.equal(typeof option.id, 'string');
    assert.ok(option.id.length > 0);
    assert.equal(option.command, option.id, 'the row id is the typed selector it dispatches');
    assert.equal(option.pendingKey, undefined, `${option.id} must be a live row`);
    assert.equal(option.action, undefined, `${option.id} must dispatch a command, not an action`);
    assert.equal(option.standardView, undefined);
    assert.equal(option.viewPreset, undefined);
    assert.equal(option.activeKey, undefined, `${option.id} has no local toggle state`);
    assert.equal(option.label, undefined, `${option.id} uses the shared catalog`);
    assert.ok(typeof option.icon === 'string' && option.icon.length > 0);
    iconNames.add(option.icon);
    assert.deepEqual(
      admitCommandText(option.command, { status: LOADED }),
      { kind: 'admitted', command: option.command, reasonKey: null },
      option.command,
    );
  }
  assert.ok(iconNames.size >= 3, 'the option rows distinguish show, hide, list and clear');

  const set = setRow();
  assert.equal(set.id, SET_ROW_ID);
  assert.equal(set.labelKey, SET_LABEL_KEY);
  assert.equal(set.action, SHELL_ACTIONS.conceptSectionPlane);
  assert.equal(set.command, undefined);
  assert.equal(set.pendingKey, undefined);
  assert.equal(set.standardView, undefined);
  assert.equal(set.viewPreset, undefined);
  assert.equal(set.activeKey, undefined);
  assert.ok(typeof set.icon === 'string' && set.icon.length > 0);

  // No menu row anywhere in View fabricates a SET with made-up coordinates;
  // the dialog row is an action and the typed form remains on the command line.
  const view = viewTab();
  const commandTokens = [];
  const collect = item => {
    if (typeof item.command === 'string') commandTokens.push(item.command);
    for (const variant of item.variants ?? []) collect(variant);
  };
  for (const panel of view.panels) for (const item of panel.items) collect(item);
  assert.equal(
    commandTokens.some(command => command.startsWith('SECTIONPLANE SET')),
    false,
    'SET stays a typed command-line form',
  );
  assert.equal(
    commandTokens.filter(command => command.startsWith('SECTIONPLANE')).length,
    OPTION_COMMANDS.length + 1,
    'only the parent toggle and the five option rows carry SECTIONPLANE',
  );
});

test('shortcut hints and menu resolvers stay on the shared path without duplication', () => {
  const row = sectionRow();
  const rows = optionRows();
  const set = setRow();

  // No default binding: no row invents a key hint.
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, row), undefined);
  for (const option of rows) {
    assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, option), undefined);
  }
  assert.equal(itemShortcutLabel(EMPTY_CONCEPT_SHORTCUT_OVERRIDES, set), undefined);

  // A binding on the parent toggle shows on the parent row only; the option
  // rows never inherit it, so one key is never advertised twice.
  assert.equal(itemShortcutLabel({ SECTIONPLANE: 'p' }, row), 'P');
  for (const option of rows) {
    assert.equal(itemShortcutLabel({ SECTIONPLANE: 'p' }, option), undefined, option.id);
  }
  assert.equal(itemShortcutLabel({ SECTIONPLANE: 'p' }, set), undefined);
  assert.equal(itemShortcutLabel({ 'SECTIONPLANE TOGGLE': 't' }, row), undefined);
  const toggle = rows.find(option => option.command === 'SECTIONPLANE TOGGLE');
  assert.ok(toggle);
  assert.equal(itemShortcutLabel({ 'SECTIONPLANE TOGGLE': 't' }, toggle), 'T');

  // The Default Tray resolvers return nothing for this row and its options:
  // they stay plain menu items (no fabricated checkmark or dynamic label).
  const label = conceptTrayMenuLabel(key => key);
  assert.equal(conceptTrayMenuChecked(row), undefined);
  assert.equal(label(row), undefined);
  for (const option of rows) {
    assert.equal(conceptTrayMenuChecked(option), undefined, option.id);
    assert.equal(label(option), undefined, option.id);
  }
  assert.equal(conceptTrayMenuChecked(set), undefined);
  assert.equal(label(set), undefined);
});

test('Help Center and the shortcut vocabulary collect the parent and every option', () => {
  const expected = ['SECTIONPLANE', ...OPTION_COMMANDS];
  assert.deepEqual(
    CONCEPT_HELP_ENTRIES
      .filter(entry => entry.command.startsWith('SECTIONPLANE'))
      .map(entry => entry.command),
    expected,
  );
  const helpCommands = CONCEPT_HELP_ENTRIES.map(entry => entry.command);
  assert.equal(new Set(helpCommands).size, helpCommands.length, 'no duplicate help rows');
  for (const command of expected) {
    const entry = conceptHelpEntryForCommand(command);
    assert.ok(entry, `Help Center is missing ${command}`);
    assert.equal(entry.category, 'view');
    assert.ok(CONCEPT_SHORTCUT_COMMANDS.some(candidate => candidate.command === command), command);
  }
  for (let index = 0; index < OPTION_COMMANDS.length; index += 1) {
    const entry = conceptHelpEntryForCommand(OPTION_COMMANDS[index]);
    assert.equal(entry.labelKey, OPTION_KEYS[index]);
    assert.equal(entry.hintKey, null);
  }
});

test('option labels resolve in both catalogs without brand or development wording', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of ['concept.tool.section_plane', SET_LABEL_KEY, ...OPTION_KEYS]) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BRAND_OR_DEV_COPY, `${locale} ${key}: ${catalog[key]}`);
    }
  }
  assert.equal(zh['concept.tool.section_plane_on'], '显示剖切平面');
  assert.equal(en['concept.tool.section_plane_on'], 'Show Section Plane');
  assert.equal(zh[SET_LABEL_KEY], '设置剖切平面…');
  assert.equal(en[SET_LABEL_KEY], 'Set Section Plane...');
});

test('the menu model dispatches through the shared renderer, never a direct invoke', async () => {
  const source = await readModule('domains/concept/menus.ts');
  assert.equal(source.includes('invoke('), false, 'the menu model must not call the host directly');
  assert.equal(source.includes('@tauri-apps/api'), false);
  // The parent row remains one item with variants, so the shared menu, band,
  // Help Center and shortcut editor all keep reading the same definition.
  assert.match(source, /id: 'SECTIONPLANES'/);
  assert.match(source, /command: 'SECTIONPLANE'/);
  assert.equal((source.match(/command: 'SECTIONPLANE'/g) ?? []).length, 1);
});
