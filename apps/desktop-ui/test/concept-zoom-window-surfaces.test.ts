// Round 150: the shared Zoom Window item on the View menu, the Large Tool Set
// and the View navigate panel.
//
// `ZOOM WINDOW` is the typed argument form of the real `ZOOM` selector. One
// exported RibbonItem (`VIEW_ZOOM_WINDOW_ITEM`) is used by the View navigate
// panel, the View/Camera Navigate submenu, the Large Tool Set camera group and
// the Getting Started top bar, so the label, icon, hint and command cannot
// drift between surfaces. It rides the shared admission and dispatch funnel,
// adds no command id, shell action, IPC or active-tool key, and is listed once
// by the Help Center and Shortcuts editor as a bindable real command.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { HOST_NAMES, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { commandAllowedInDomain } from '../src/commands/command-domains.ts';
import {
  VIEW_NAVIGATE_PANEL,
  VIEW_ZOOM_WINDOW_ITEM,
} from '../src/ribbon/panel-items.ts';
import {
  CONCEPT_COMMAND_TOOL_KEYS,
  CONCEPT_TOOLBAR,
  CONCEPT_TOP_TOOLBAR,
  CONCEPT_TOP_ZOOM_WINDOW_ID,
  conceptItemActive,
  conceptToolKeyForCommand,
} from '../src/domains/concept/toolbar.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import {
  CONCEPT_HELP_ENTRIES,
  conceptHelpEntryForCommand,
} from '../src/domains/concept/help.ts';
import { CONCEPT_SHORTCUT_COMMANDS } from '../src/domains/concept/shortcut-commands.ts';
import { CONCEPT_SHORTCUT_FUNCTIONS } from '../src/domains/concept/preferences-shortcuts.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

const FIXTURE = new URL('./fixtures/sketchup-2024-concept.json', import.meta.url);

function topNavigate() {
  const group = CONCEPT_TOP_TOOLBAR.find(entry => entry.id === 'navigate');
  assert.ok(group, 'the Getting Started top bar keeps its navigate group');
  return group;
}

function cameraMenu() {
  const tab = CONCEPT_MENUS.find(entry => entry.id === 'camera');
  const panel = tab?.panels.find(entry => entry.id === 'concept.camera.navigate');
  assert.ok(panel, 'the View/Camera Navigate submenu exists');
  return panel;
}

function cameraGroup() {
  const group = CONCEPT_TOOLBAR.find(entry => entry.id === 'concept.camera');
  assert.ok(group, 'the Large Tool Set camera group exists');
  return group;
}

test('one shared Zoom Window item is used by the panel, top bar, View menu and tool column', () => {
  const panelItem = VIEW_NAVIGATE_PANEL.items.find(entry => entry.id === 'ZOOM WINDOW');
  assert.equal(panelItem, VIEW_ZOOM_WINDOW_ITEM, 'the navigate panel carries the shared item');
  assert.equal(CONCEPT_TOP_ZOOM_WINDOW_ID, VIEW_ZOOM_WINDOW_ITEM.id);

  const topItem = topNavigate().items.find(entry => entry.id === 'ZOOM WINDOW');
  const menuItem = cameraMenu().items.find(entry => entry.id === 'ZOOM WINDOW');
  const toolItem = cameraGroup().items.find(entry => entry.id === 'ZOOM WINDOW');
  assert.equal(topItem, VIEW_ZOOM_WINDOW_ITEM, 'the top bar reuses the shared item');
  assert.equal(menuItem, VIEW_ZOOM_WINDOW_ITEM, 'the View menu reuses the shared item');
  assert.equal(toolItem, VIEW_ZOOM_WINDOW_ITEM, 'the tool column reuses the shared item');

  for (const [name, items] of [
    ['View navigate panel', VIEW_NAVIGATE_PANEL.items],
    ['top bar navigate group', topNavigate().items],
    ['View Navigate submenu', cameraMenu().items],
    ['Large Tool Set camera group', cameraGroup().items],
  ]) {
    assert.equal(
      items.filter(entry => entry.id === 'ZOOM WINDOW').length,
      1,
      `${name} must list Zoom Window exactly once`,
    );
  }

  const item = VIEW_ZOOM_WINDOW_ITEM;
  assert.equal(item.command, 'ZOOM WINDOW');
  assert.equal(item.labelKey, 'toolbar.zoom_window');
  assert.equal(item.icon, 'zoomWindow');
  assert.equal(item.hintKey, 'toolbar.zoom_window.hint');
  assert.equal(item.variants, undefined, 'a single button, not a dropdown');
  assert.equal(item.action, undefined, 'a real command, not a shell action');
  assert.equal(item.pendingKey, undefined, 'a live row, not a placeholder');
  assert.equal(item.standardView, undefined);
  assert.equal(item.viewPreset, undefined);
});

test('View Navigate and camera order keep Zoom Window after Zoom Out and before Zoom Extents', () => {
  assert.deepEqual(cameraMenu().items.map(entry => entry.id), [
    'ORBIT', 'PAN', 'ZOOMIN', 'ZOOMOUT', 'ZOOM WINDOW', 'FIT', 'VIEWBACK',
  ]);
  assert.deepEqual(cameraGroup().items.map(entry => entry.id), [
    'ORBIT', 'PAN', 'ZOOMIN', 'ZOOMOUT', 'ZOOM WINDOW', 'FIT', 'VIEWBACK',
    'CAMERA', 'WALK', 'LOOKAROUND', 'SECTIONPLANES',
  ]);
  assert.deepEqual(topNavigate().items.map(entry => entry.id), [
    'ORBIT', 'PAN', 'ZOOMIN', 'ZOOMOUT', 'ZOOM WINDOW', 'FIT',
  ]);
  assert.equal(cameraGroup().items.at(-1)?.id, 'SECTIONPLANES');
});

test('Zoom Window rides the shared ZOOM selector admission with no local gate', () => {
  const command = VIEW_ZOOM_WINDOW_ITEM.command;
  assert.equal(commandAllowedInDomain('ZOOM WINDOW', 'concept'), true);
  assert.deepEqual(
    admitCommandText(command, { status: LOADED }),
    { kind: 'admitted', command: 'ZOOM WINDOW', reasonKey: null },
  );
  assert.deepEqual(
    admitCommandText(command, { status: LOADED, domain: 'concept' }),
    { kind: 'admitted', command: 'ZOOM WINDOW', reasonKey: null },
  );
  assert.equal(admitCommandText(command, { status: null }).kind, 'unavailable');
  assert.equal(admitCommandText(command, { status: LOADED, pending: true }).kind, 'unavailable');

  const noDocument = { ...LOADED, documentLabel: null };
  const windowRow = admitCommandText(command, { status: noDocument });
  const baseRow = admitCommandText('ZOOM', { status: noDocument });
  assert.equal(windowRow.kind, baseRow.kind);
  assert.equal(windowRow.reasonKey, baseRow.reasonKey);

  setCommandCatalog(HOST_NAMES.filter(name => name !== 'ZOOM'));
  try {
    assert.deepEqual(
      admitCommandText(command, { status: LOADED }),
      { kind: 'unsupported', command: 'ZOOM WINDOW', reasonKey: 'command.unsupported' },
    );
  } finally {
    setCommandCatalog(HOST_NAMES);
  }
  assert.deepEqual(
    admitCommandText(command, { status: LOADED }),
    { kind: 'admitted', command: 'ZOOM WINDOW', reasonKey: null },
  );
});

test('Zoom Window adds no command id, chrome action or active-tool mapping', () => {
  assert.equal(
    COMMAND_CATALOG.some(entry => entry.id === 'ZOOM WINDOW'),
    false,
    'the argument form has no display-catalog row of its own',
  );
  assert.equal(LOCAL_CHROME_COMMANDS.includes('ZOOM WINDOW'), false);
  assert.equal(conceptToolKeyForCommand('ZOOM WINDOW'), null);
  assert.equal(
    Object.prototype.hasOwnProperty.call(CONCEPT_COMMAND_TOOL_KEYS, 'ZOOM WINDOW'),
    false,
    'no active-tool key is invented for the instant zoom form',
  );
  for (const key of [null, undefined, { key: 'draw.line' }, { key: 'zoom.window' }, { key: 'draw.zoomwindow' }]) {
    assert.equal(conceptItemActive(VIEW_ZOOM_WINDOW_ITEM, key), false);
  }
});

test('Help Center and Shortcuts list the shared command once with its real label and hint', () => {
  const helpRows = CONCEPT_HELP_ENTRIES.filter(entry => entry.command === 'ZOOM WINDOW');
  assert.equal(helpRows.length, 1, 'one help row for the shared command');
  const helpRow = helpRows[0];
  assert.equal(conceptHelpEntryForCommand('ZOOM WINDOW'), helpRow);
  assert.equal(helpRow.labelKey, 'toolbar.zoom_window');
  assert.equal(helpRow.hintKey, 'toolbar.zoom_window.hint');
  assert.equal(helpRow.icon, 'zoomWindow');
  assert.equal(helpRow.category, 'view');

  const shortcutRows = CONCEPT_SHORTCUT_COMMANDS.filter(entry => entry.command === 'ZOOM WINDOW');
  assert.equal(shortcutRows.length, 1, 'one bindable shortcut command for the shared row');
  assert.equal(shortcutRows[0].labelKey, 'toolbar.zoom_window');

  const functions = CONCEPT_SHORTCUT_FUNCTIONS.filter(row => row.command === 'ZOOM WINDOW');
  assert.equal(functions.length, 1);
  assert.equal(functions[0].labelKey, 'toolbar.zoom_window');
  assert.equal(functions[0].defaultKey, null, 'no default key is fabricated');

  assert.equal(
    new Set(CONCEPT_HELP_ENTRIES.map(entry => entry.command)).size,
    CONCEPT_HELP_ENTRIES.length,
    'no duplicate help commands',
  );
  assert.equal(
    new Set(CONCEPT_SHORTCUT_COMMANDS.map(entry => entry.command)).size,
    CONCEPT_SHORTCUT_COMMANDS.length,
    'no duplicate shortcut commands',
  );
});

test('Zoom Window source stays on the shared item with no second definition or new IPC', async () => {
  const toolbar = await readModule('domains/concept/toolbar.ts');
  const menus = await readModule('domains/concept/menus.ts');
  const panelItems = await readModule('ribbon/panel-items.ts');
  assert.ok(toolbar.includes('VIEW_ZOOM_WINDOW_ITEM'));
  assert.ok(menus.includes('VIEW_ZOOM_WINDOW_ITEM'));
  assert.equal(toolbar.includes("command: 'ZOOM WINDOW'"), false, 'the toolbar imports the shared item');
  assert.equal(menus.includes("command: 'ZOOM WINDOW'"), false, 'the menu imports the shared item');
  assert.equal(
    panelItems.split("command: 'ZOOM WINDOW'").length - 1,
    1,
    'the command text is defined in one shared item only',
  );
  for (const [name, source] of [['toolbar', toolbar], ['menu', menus]]) {
    assert.equal(source.includes('invoke('), false, `${name} adds no IPC call`);
    assert.equal(source.includes('canCommand('), false, `${name} adds no local admission gate`);
  }
});

test('the concept fixture keeps its panel order and pending-tool list', async () => {
  const fixture = JSON.parse(await readFile(FIXTURE, 'utf8'));
  assert.deepEqual(fixture.toolbar, [
    'concept.getting_started', 'concept.drawing', 'concept.edit',
    'concept.construction', 'concept.camera', 'concept.views',
    'concept.solid', 'concept.standard',
  ]);
  assert.deepEqual(fixture.menus.camera, [
    'concept.camera.navigate', 'concept.view.standard', 'concept.camera.more',
  ]);
  assert.deepEqual(fixture.pendingTools, [
    'HIDDENGEOMETRY', 'EXTENSIONWAREHOUSE', 'WAREHOUSE3D',
    'COLLABORATIONBAR', 'COMPONENTOPTIONS',
  ]);
});
