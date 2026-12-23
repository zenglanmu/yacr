// Concept menu completeness (round 125): the official menu audit.
//
// The nine top-level menus keep their documented order, the shared File
// surface stays untouched, and the Window / Edit / Camera / Tools / Extensions
// / Help rows audited this round stay pinned to either a real command/action
// or an explicit pending sentence. Every real command must pass the one chrome
// admission funnel and every action must resolve in the shell/panel tables.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, NO_DOCUMENT_KEY, setCommandCatalog } from '../src/commands/commands.ts';
import { localSelectorFor } from '../src/commands/local-selectors.ts';
import { commandAllowedInDomain } from '../src/commands/command-domains.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';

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

const ORBIT_REFUSAL = Object.freeze({
  kind: 'unsupported',
  command: 'ORBIT',
  reasonKey: 'view.orbit.gesture',
});

const PENDING = 'concept.pending.kernel';
const BRAND_OR_DEV_COPY = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not modelled|not modeled|not implemented|\bADR\b|\bcontract\b|\bstub\b|\bpending\b/i;

function tab(id) {
  const found = CONCEPT_MENUS.find(entry => entry.id === id);
  assert.ok(found, `missing top-level menu ${id}`);
  return found;
}

function items(tabId) {
  return tab(tabId).panels.flatMap(entry => [...entry.items]);
}

function item(tabId, id) {
  const found = items(tabId).find(entry => entry.id === id);
  assert.ok(found, `missing ${tabId} row ${id}`);
  return found;
}

function allMenuItems() {
  const rows = [];
  const visit = entry => {
    rows.push(entry);
    for (const variant of entry.variants ?? []) visit(variant);
  };
  for (const tabEntry of CONCEPT_MENUS) {
    for (const group of tabEntry.panels) {
      for (const entry of group.items) visit(entry);
    }
  }
  return rows;
}

function addItemKeys(keys, item) {
  keys.add(item.labelKey);
  if (item.hintKey) keys.add(item.hintKey);
  if (item.pendingKey) keys.add(item.pendingKey);
  for (const variant of item.variants ?? []) addItemKeys(keys, variant);
}

function panelIds(tabId) {
  return [...tab(tabId).panels].map(entry => entry.id);
}

function rowIds(tabId) {
  return items(tabId).map(entry => entry.id);
}

test('the concept menubar keeps the nine documented menus and the shared File surface', () => {
  assert.deepEqual(CONCEPT_MENUS.map(entry => entry.id), [
    'file', 'edit', 'view', 'camera', 'draw', 'tools', 'window', 'extensions', 'help',
  ]);
  assert.deepEqual(panelIds('file'), ['file', 'utilities', 'domain']);
});

test('Window keeps the official tray, preference, service and component order and every live row', () => {
  assert.deepEqual(panelIds('window'), [
    'concept.window.default_tray',
    'concept.window.trays',
    'concept.window.preferences',
    'concept.window.services',
    'concept.window.components',
    'concept.window.panels',
  ]);
  assert.deepEqual(rowIds('window'), [
    'DEFAULTTRAY',
    'TRAY_ENTITY_INFO', 'TRAY_MATERIALS', 'TRAY_COMPONENTS', 'TRAY_STYLES', 'TRAY_TAGS',
    'TRAY_SCENES', 'TRAY_SHADOWS', 'TRAY_FOG', 'TRAY_MATCH_PHOTO', 'TRAY_MAKE2D',
    'TRAY_SOFTEN_EDGES', 'TRAY_OVERLAYS', 'TRAY_INSTRUCTOR', 'TRAY_OUTLINER',
    'MANAGETRAYS', 'NEWTRAY',
    'MODELINFO', 'PREFERENCES',
    'WAREHOUSE3D', 'COLLABORATIONBAR',
    'COMPONENTOPTIONS', 'COMPONENTATTRIBUTES',
    'MATERIALS', 'OUTLINER',
  ]);

  assert.equal(item('window', 'DEFAULTTRAY').action, SHELL_ACTIONS.domainTray);
  assert.equal(item('window', 'DEFAULTTRAY').labelKey, 'concept.tray.toggle');
  assert.equal(item('window', 'DEFAULTTRAY').pendingKey, undefined);
  assert.equal(item('window', 'MANAGETRAYS').action, SHELL_ACTIONS.conceptManageTrays);
  assert.equal(item('window', 'MANAGETRAYS').pendingKey, undefined);
  assert.equal(item('window', 'NEWTRAY').action, SHELL_ACTIONS.conceptNewTray);
  assert.equal(item('window', 'NEWTRAY').pendingKey, undefined);
  assert.equal(item('window', 'NEWTRAY').command, undefined);
  assert.equal(item('window', 'NEWTRAY').standardView, undefined);
  assert.equal(item('window', 'MODELINFO').action, SHELL_ACTIONS.conceptModelInfo);
  assert.equal(item('window', 'PREFERENCES').action, SHELL_ACTIONS.conceptPreferences);
  assert.equal(item('window', 'MATERIALS').command, 'MATERIALS');
  assert.equal(item('window', 'OUTLINER').action, SHELL_ACTIONS.outliner);

  for (const id of [
    'WAREHOUSE3D', 'COLLABORATIONBAR', 'COMPONENTOPTIONS',
  ]) {
    const row = item('window', id);
    assert.equal(row.pendingKey, PENDING, `${id} must carry the neutral pending sentence`);
    assert.equal(row.command, undefined, `${id} must not pretend to dispatch a command`);
    assert.equal(row.action, undefined, `${id} must not pretend to dispatch an action`);
    assert.equal(row.standardView, undefined, `${id} must not pretend to dispatch a view`);
  }

  const attributes = item('window', 'COMPONENTATTRIBUTES');
  assert.equal(attributes.pendingKey, undefined, 'Component Attributes is a live row');
  assert.equal(attributes.command, 'BATTMAN');
  assert.equal(attributes.labelKey, 'concept.tool.component_attributes');
  assert.equal(attributes.hintKey, 'concept.tool.component_attributes.hint');
  assert.equal(attributes.action, undefined, 'the row rides the one command funnel');
  assert.equal(attributes.standardView, undefined);
});

test('Component Attributes opens the real Block Attribute Manager through BATTMAN', async () => {
  const row = item('window', 'COMPONENTATTRIBUTES');
  assert.equal(row.command, 'BATTMAN');
  assert.equal(row.action, undefined);
  assert.equal(commandAllowedInDomain('BATTMAN', 'concept'), true);
  assert.deepEqual(
    admitCommandText('BATTMAN', { status: LOADED, domain: 'concept' }),
    { kind: 'admitted', command: 'BATTMAN', reasonKey: null },
  );
  // The bare selector is document-scoped: on the start page the row stays
  // disabled with the catalog's own no-drawing sentence, never a silent open.
  assert.deepEqual(
    admitCommandText('BATTMAN', {
      status: { ...LOADED, documentLabel: null },
      domain: 'concept',
    }),
    { kind: 'unavailable', command: 'BATTMAN', reasonKey: NO_DOCUMENT_KEY },
  );
  assert.deepEqual(localSelectorFor('BATTMAN', 'desktop'), { kind: 'blockAttributeManager' });
  assert.deepEqual(localSelectorFor('BATTMAN', 'mobile'), { kind: 'blockAttributeManager' });
  assert.equal(localSelectorFor('BATTMAN EDIT door DOOR1 TAG X', 'desktop'), null,
    'typed BATTMAN writes stay router lines');

  const menus = await readModule('domains/concept/menus.ts');
  assert.equal(menus.includes('openBlockAttributeManager'), false,
    'the menu row must not call the dialog opener directly');
  assert.equal(menus.includes('invoke('), false, 'the menu row owns no host call');
  const selectors = await readModule('commands/local-selectors.ts');
  assert.ok(selectors.includes("case 'blockAttributeManager': openBlockAttributeManager(); break;"));
  const surfaces = await readModule('chrome/surfaces.ts');
  assert.ok(surfaces.includes('export function openBlockAttributeManager()'));
});

test('Edit adds Purge Unused, Hide/Unhide and Make Component through real commands', () => {
  assert.deepEqual(panelIds('edit'), [
    'concept.edit.basic',
    'concept.edit.selection',
    'concept.edit.groups',
    'concept.edit.visibility',
    'concept.edit.cleanup',
  ]);
  assert.deepEqual(rowIds('edit'), [
    'UNDO', 'REDO', 'CUT', 'COPY', 'PASTE', 'ERASE',
    'SELECTALL',
    'GROUP', 'MAKECOMPONENT', 'UNGROUP', 'EXPLODE',
    'HIDE', 'UNHIDEALL',
    'PURGEUNUSED',
  ]);

  assert.equal(item('edit', 'GROUP').command, 'GROUP');
  assert.equal(item('edit', 'GROUP').labelKey, 'concept.tool.make_group');
  assert.equal(item('edit', 'MAKECOMPONENT').command, 'BLOCK');
  assert.equal(item('edit', 'MAKECOMPONENT').labelKey, 'concept.tool.make_component');
  assert.equal(item('edit', 'HIDE').command, 'HIDEOBJECTS');
  assert.equal(item('edit', 'HIDE').labelKey, 'concept.tool.hide');
  assert.equal(item('edit', 'UNHIDEALL').command, 'UNISOLATEOBJECTS');
  assert.equal(item('edit', 'UNHIDEALL').labelKey, 'concept.tool.unhide_all');
  assert.equal(item('edit', 'PURGEUNUSED').command, 'PURGE');
  assert.equal(item('edit', 'PURGEUNUSED').labelKey, 'concept.tool.purge_unused');
  for (const id of ['MAKECOMPONENT', 'HIDE', 'UNHIDEALL', 'PURGEUNUSED']) {
    assert.equal(item('edit', id).pendingKey, undefined, `${id} must be a live row`);
  }
});

test('Camera, Tools, Extensions, Help and View carry the audited rows', () => {
  const projection = item('camera', 'PROJECTION');
  assert.equal(projection.command, 'PROJECTION');
  assert.equal(projection.activeView, 'perspective');
  assert.equal(projection.pendingKey, undefined);

  const eraser = item('tools', 'TOOLSERASE');
  assert.equal(eraser.command, 'ERASE');
  assert.equal(eraser.labelKey, 'concept.tool.eraser');
  assert.equal(eraser.pendingKey, undefined);

  assert.deepEqual(rowIds('extensions'), ['EXTENSIONMANAGER', 'EXTENSIONWAREHOUSE']);
  const extensionManager = item('extensions', 'EXTENSIONMANAGER');
  assert.equal(extensionManager.action, SHELL_ACTIONS.conceptExtensionManager);
  assert.notEqual(extensionManager.action, SHELL_ACTIONS.plugins, 'the shared File action stays in File');
  assert.equal(extensionManager.pendingKey, undefined);
  assert.equal(extensionManager.command, undefined);
  assert.equal(item('extensions', 'EXTENSIONWAREHOUSE').pendingKey, PENDING);
  assert.equal(item('extensions', 'EXTENSIONWAREHOUSE').command, undefined);

  assert.deepEqual(rowIds('help'), ['HELPCENTER', 'ABOUT', 'SHORTCUTS']);
  assert.equal(item('help', 'ABOUT').action, SHELL_ACTIONS.about);
  const helpCenter = item('help', 'HELPCENTER');
  assert.equal(helpCenter.action, SHELL_ACTIONS.conceptHelp);
  assert.equal(helpCenter.labelKey, 'concept.tool.help_center');
  assert.equal(helpCenter.pendingKey, undefined);
  assert.equal(helpCenter.command, undefined);
  assert.equal(helpCenter.standardView, undefined);
  const shortcuts = item('help', 'SHORTCUTS');
  assert.equal(shortcuts.action, SHELL_ACTIONS.conceptShortcuts);
  assert.equal(shortcuts.pendingKey, undefined);
  assert.equal(shortcuts.command, undefined);

  assert.equal(item('view', 'TOOLBAR').action, SHELL_ACTIONS.conceptToolbars);
  assert.equal(item('view', 'SECTIONPLANES').command, 'SECTIONPLANE');
  assert.equal(item('view', 'HIDDENGEOMETRY').pendingKey, PENDING);

  // The existing live capabilities survive the audit.
  const live = new Set(rowIds('camera').concat(rowIds('tools'), rowIds('window')));
  for (const id of [
    'ORBIT', 'PAN', 'FIT', 'VIEWBACK', 'CAMERA', 'WALK', 'LOOKAROUND', 'MATCHPHOTO',
    'SELECT', 'MAKE2D', 'FOLLOWME', 'LAYER', 'DEFAULTTRAY', 'MANAGETRAYS', 'OUTLINER',
  ]) {
    assert.ok(live.has(id), `live entry ${id} must stay in the menubar`);
  }
});

test('every real menu command is admitted by the shared chrome funnel', () => {
  const commands = new Set();
  for (const row of allMenuItems()) {
    if (typeof row.command === 'string') commands.add(row.command);
  }
  assert.ok(commands.size >= 30, `only ${commands.size} unique menu commands were checked`);

  for (const command of commands) {
    if (command === 'ORBIT') {
      assert.deepEqual(admitCommandText('ORBIT', { status: LOADED }), ORBIT_REFUSAL);
      continue;
    }
    assert.deepEqual(
      admitCommandText(command, { status: LOADED }),
      { kind: 'admitted', command, reasonKey: null },
      `${command} is visible in the menubar but chrome admission refuses it`,
    );
  }
});

test('every menu action resolves in the shell or panel action table', () => {
  const shellActions = new Set(Object.values(SHELL_ACTIONS));
  for (const row of allMenuItems()) {
    if (typeof row.action !== 'string') continue;
    assert.ok(
      shellActions.has(row.action) || Object.prototype.hasOwnProperty.call(PANEL_ACTIONS, row.action),
      `${row.id}: unknown action ${row.action}`,
    );
  }

  for (const key of [
    'domainTray', 'conceptManageTrays', 'conceptNewTray', 'conceptModelInfo', 'conceptPreferences',
    'conceptShortcuts', 'conceptHelp', 'outliner', 'matchPhoto', 'conceptToolbars', 'make2d',
  ]) {
    assert.equal(typeof PANEL_ACTIONS[key], 'function', `PANEL_ACTIONS.${key} is not wired`);
  }
});

test('concept menu catalog copy resolves in both locales without brand or development wording', async () => {
  const keys = new Set();
  for (const entry of CONCEPT_MENUS) {
    keys.add(entry.labelKey);
    for (const group of entry.panels) {
      keys.add(group.titleKey);
      for (const row of group.items) {
        addItemKeys(keys, row);
      }
    }
  }

  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.ok(catalog[key], `${locale} is missing ${key}`);
      assert.doesNotMatch(catalog[key], BRAND_OR_DEV_COPY, `${locale} ${key}: ${catalog[key]}`);
    }
  }
});
