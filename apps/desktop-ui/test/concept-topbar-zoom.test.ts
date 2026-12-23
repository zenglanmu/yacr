// Round 147/150: the shared real Zoom Window item.
//
// `ZOOM WINDOW` is the existing typed argument form of the real `ZOOM`
// selector, offered by the View tab's navigate panel. The Getting Started top
// bar, the View menu's Navigate submenu and the Large Tool Set camera group all
// reuse that exact RibbonItem instead of defining a second row: the same
// label/icon/hint, the same shared admission (`shell.canCommand('ZOOM WINDOW')`)
// and the same `runCommand('ZOOM WINDOW')` dispatch. It stays out of the
// display catalog (there is no `ZOOM WINDOW` command id) and never lights as
// the active tool, and it adds no command, shell action or IPC.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import {
  CONCEPT_TOOLBAR,
  CONCEPT_EXTENSION_WAREHOUSE_ID,
  CONCEPT_LAYOUT_APP_ID,
  CONCEPT_TOP_TOOLBAR,
  CONCEPT_TOP_ZOOM_WINDOW_ID,
  CONCEPT_WAREHOUSE_3D_ID,
  conceptItemActive,
  conceptToolKeyForCommand,
} from '../src/domains/concept/toolbar.ts';
import { VIEW_NAVIGATE_PANEL } from '../src/ribbon/panel-items.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { CONCEPT_SHORTCUTS } from '../src/domains/concept/shortcut-defaults.ts';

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

const TOP_ITEMS = CONCEPT_TOP_TOOLBAR.flatMap(group => [...group.items]);
const TOOL_ITEMS = CONCEPT_TOOLBAR.flatMap(group => [...group.items]);
const BANNED_COPY = /SketchUp|Trimble|2026|2027|not implemented|pending|not modeled|未建模|尚未实现|ADR|contract|stub/i;

function topZoomItem() {
  const item = TOP_ITEMS.find(entry => entry.id === CONCEPT_TOP_ZOOM_WINDOW_ID);
  assert.ok(item, 'the Getting Started top bar must offer Zoom Window');
  return item;
}

function viewZoomItem() {
  const item = VIEW_NAVIGATE_PANEL.items.find(entry => entry.id === 'ZOOM WINDOW');
  assert.ok(item, 'the View navigate panel must keep Zoom Window');
  return item;
}

test('Zoom Window sits in the navigate run between Zoom Out and Zoom Extents', () => {
  const navigate = CONCEPT_TOP_TOOLBAR.find(group => group.id === 'navigate');
  assert.ok(navigate, 'the Getting Started top bar keeps its navigate group');
  assert.deepEqual(navigate.items.map(item => item.id), [
    'ORBIT', 'PAN', 'ZOOMIN', 'ZOOMOUT', 'ZOOM WINDOW', 'FIT',
  ]);
  assert.equal(CONCEPT_TOP_ZOOM_WINDOW_ID, 'ZOOM WINDOW');

  const item = topZoomItem();
  assert.equal(item, viewZoomItem(), 'the top bar reuses the View navigate row itself');
  assert.equal(item.command, 'ZOOM WINDOW');
  assert.equal(item.labelKey, 'toolbar.zoom_window');
  assert.equal(item.icon, 'zoomWindow');
  assert.equal(item.hintKey, 'toolbar.zoom_window.hint');
  assert.equal(item.action, undefined, 'Zoom Window is a command, not a shell action');
  assert.equal(item.standardView, undefined);
  assert.equal(item.viewPreset, undefined);
  assert.equal(item.variants, undefined, 'Zoom Window is a single button, not a dropdown');
  assert.equal(item.pendingKey, undefined, 'Zoom Window is live, not a placeholder');

  // The bar keeps Search first and Extension Manager last; the groups stay in
  // the documented order.
  assert.deepEqual(CONCEPT_TOP_TOOLBAR.map(group => group.id), [
    'search', 'select', 'draw', 'edit', 'measure', 'navigate', 'services', 'extensions',
  ]);
  assert.equal(TOP_ITEMS[0].id, 'concept.search');
  assert.equal(TOP_ITEMS.at(-1).id, 'concept.extensions');
  const topActions = TOP_ITEMS
    .filter(entry => typeof entry.action === 'string')
    .map(entry => entry.action)
    .sort();
  assert.deepEqual(
    topActions,
    ['conceptExtensionManager', 'conceptSearch', 'select'],
    'Zoom Window adds no top-bar action row',
  );
  assert.deepEqual(
    CONCEPT_TOP_TOOLBAR.find(group => group.id === 'services')?.items.map(entry => entry.id),
    [CONCEPT_WAREHOUSE_3D_ID, CONCEPT_EXTENSION_WAREHOUSE_ID, CONCEPT_LAYOUT_APP_ID],
    'Zoom Window keeps the documented services order ahead of Extension Manager',
  );
});

test('Zoom Window is one shared item across the top bar, View menu and Large Tool Set', () => {
  const item = topZoomItem();
  assert.equal(TOOL_ITEMS.includes(item), true, 'the left column carries the same View navigate row');
  assert.equal(TOOL_ITEMS.filter(entry => entry.id === 'ZOOM WINDOW').length, 1, 'no duplicate toolbar cell');

  const camera = CONCEPT_TOOLBAR.find(group => group.id === 'concept.camera');
  assert.ok(camera, 'the Large Tool Set keeps its camera group');
  assert.deepEqual(camera.items.map(entry => entry.id), [
    'ORBIT', 'PAN', 'ZOOMIN', 'ZOOMOUT', 'ZOOM WINDOW', 'FIT', 'VIEWBACK',
    'CAMERA', 'WALK', 'LOOKAROUND', 'SECTIONPLANES',
  ]);
  assert.equal(
    camera.items.find(entry => entry.id === 'ZOOM WINDOW'),
    item,
    'the camera group reuses the top bar item itself',
  );
  assert.equal(camera.items.at(-1)?.id, 'SECTIONPLANES', 'Section Plane stays the last camera row');

  const cameraMenu = CONCEPT_MENUS.find(tab => tab.id === 'camera');
  const navigate = cameraMenu?.panels.find(panel => panel.id === 'concept.camera.navigate');
  assert.ok(navigate, 'the View/Camera Navigate submenu exists');
  assert.deepEqual(navigate.items.map(entry => entry.id), [
    'ORBIT', 'PAN', 'ZOOMIN', 'ZOOMOUT', 'ZOOM WINDOW', 'FIT', 'VIEWBACK',
  ]);
  assert.equal(
    navigate.items.find(entry => entry.id === 'ZOOM WINDOW'),
    item,
    'the View menu reuses the top bar item itself',
  );

  assert.equal(
    COMMAND_CATALOG.some(entry => entry.id === 'ZOOM WINDOW'),
    false,
    'ZOOM WINDOW is an argument form of ZOOM, not a new display-catalog command',
  );
  assert.equal(LOCAL_CHROME_COMMANDS.includes('ZOOM WINDOW'), false);
  const shortcutCommands = new Set(Object.values(CONCEPT_SHORTCUTS));
  assert.equal(shortcutCommands.has('ZOOM WINDOW'), false, 'no default key binds the typed form');
  assert.equal(shortcutCommands.has(CONCEPT_TOP_ZOOM_WINDOW_ID), false);

  // Like the other one-shot zoom forms it starts no capture and never lights as
  // the active tool.
  assert.equal(conceptToolKeyForCommand('ZOOM WINDOW'), null);
  assert.equal(conceptItemActive(item, { key: 'draw.line' }), false);
  assert.equal(conceptItemActive(item, null), false);
  assert.equal(conceptItemActive(item, undefined), false);
});

test('Zoom Window enables and disables only through the shared command admission', async () => {
  const item = topZoomItem();
  assert.deepEqual(
    admitCommandText(item.command, { status: LOADED }),
    { kind: 'admitted', command: 'ZOOM WINDOW', reasonKey: null },
  );
  assert.deepEqual(
    admitCommandText(item.command, { status: LOADED, domain: 'concept' }),
    { kind: 'admitted', command: 'ZOOM WINDOW', reasonKey: null },
    'the concept profile runs the shared ZOOM selector',
  );
  // No status yet and a command already in flight disable the row through the
  // same admission the command line uses.
  assert.equal(admitCommandText(item.command, { status: null }).kind, 'unavailable');
  assert.equal(admitCommandText(item.command, { status: LOADED, pending: true }).kind, 'unavailable');
  // No local document rule is added for this row: it answers exactly like the
  // base ZOOM selector, so the shared command layer stays the one authority.
  const noDocument = { ...LOADED, documentLabel: null };
  const noDocumentWindow = admitCommandText(item.command, { status: noDocument });
  const noDocumentBase = admitCommandText('ZOOM', { status: noDocument });
  assert.equal(noDocumentWindow.kind, noDocumentBase.kind);
  assert.equal(noDocumentWindow.reasonKey, noDocumentBase.reasonKey);
  // Without the base ZOOM selector in the host vocabulary the row is refused
  // as unsupported, exactly like the plain ZOOM line.
  setCommandCatalog(HOST_NAMES.filter(name => name !== 'ZOOM'));
  try {
    assert.deepEqual(
      admitCommandText(item.command, { status: LOADED }),
      { kind: 'unsupported', command: 'ZOOM WINDOW', reasonKey: 'command.unsupported' },
    );
  } finally {
    setCommandCatalog(HOST_NAMES);
  }
  assert.deepEqual(
    admitCommandText(item.command, { status: LOADED }),
    { kind: 'admitted', command: 'ZOOM WINDOW', reasonKey: null },
  );

  // The renderer is the shared TopToolButton path: no bespoke click handler,
  // no second admission gate, no direct host call, and the command text never
  // appears in the component. 3D refusal stays the host's own sentence.
  const top = await readModule('domains/concept/ConceptTopToolbar.tsx');
  assert.ok(top.includes('onClick={enabled ? () => runItem(shell, item) : undefined}'));
  assert.ok(top.includes('itemEnabled(shell, item)'));
  assert.equal(top.includes('invoke('), false, 'no direct host call');
  assert.equal(top.includes('canCommand('), false, 'the top bar must not re-derive admission');
  assert.equal(top.includes('ZOOM WINDOW'), false, 'the component never special-cases the command text');
  const ribbon = await readModule('components/Ribbon.tsx');
  assert.ok(ribbon.includes('if (item.command) return shell.runCommand(item.command);'));

  const toolbarSource = await readModule('domains/concept/toolbar.ts');
  assert.ok(toolbarSource.includes("from '../../ribbon/panel-items.ts'"));
  assert.ok(toolbarSource.includes('VIEW_NAVIGATE_PANEL.items.find'));
  assert.ok(toolbarSource.includes('VIEW_ZOOM_WINDOW_ITEM'));
  assert.equal(toolbarSource.includes('invoke('), false, 'no new IPC');
});

test('Zoom Window labels and limits reuse the neutral catalogs in both locales', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  assert.equal(zh['toolbar.zoom_window'], '窗口缩放');
  assert.equal(en['toolbar.zoom_window'], 'Zoom window');
  for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of ['toolbar.zoom_window', 'toolbar.zoom_window.hint']) {
      assert.equal(typeof catalog[key], 'string', `${locale} missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], BANNED_COPY, `${locale} ${key} carries brand or developer wording`);
    }
  }
  assert.match(en['toolbar.zoom_window.hint'], /2D only/i);
  assert.match(en['toolbar.zoom_window.hint'], /3D/);
});
