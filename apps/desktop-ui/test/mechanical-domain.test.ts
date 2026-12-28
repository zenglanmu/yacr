// Mechanical-domain contracts (ADR-0053 mechanical stage): the preliminary
// ribbon/tray structure, the design tree wire and the honest pending set.
//
// Mechanical design is one application domain: part, assembly and drawing are
// tabs on the same band. The fixture pins the fixed subset this build models
// rather than a whole reference product. Every label is our own catalog string
// and every glyph our own line icon.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog } from './helpers.ts';
import { SELECTION_REQUIREMENTS } from '../src/commands/gating.ts';
import {
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import { MECHANICAL_HEADSUP_ITEMS } from '../src/domains/mechanical/headsup.ts';
import { headsupViewSettingsMenu } from '../src/domains/mechanical/headsup-view-settings.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_MANAGER_TABS } from '../src/domains/mechanical/manager-tabs.ts';
import {
  MECHANICAL_TREE_COMMAND,
  bodyKindKey,
  featureEditCommand,
  featureOperationKey,
  featureRollbackCommand,
  featureRollforwardCommand,
  featureSuppressCommand,
  mechanicalStatusKey,
  parseMechanicalTreeAnswer,
  readMechanicalTree,
} from '../src/domains/mechanical/tree.ts';
import {
  endCapCommand,
  endTrimCommand,
  gussetCommand,
  structuralMemberCommand,
  structuralMemberProfileCommand,
  weldBeadCommand,
  weldSymbolCommand,
  weldProfileAddRectCommand,
  weldProfileAddTubeCommand,
  weldProfileDeleteCommand,
  weldProfileRenameCommand,
} from '../src/domains/mechanical/weldment.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandOwnerDomains } from '../src/commands/command-domains.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';
import { DOMAIN_IDS, DOMAIN_PROFILES } from '../src/domains/domains.ts';
import {
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
  unregisterPluginUi,
} from '../src/domains/ui/registry.ts';
import type { RibbonItem, RibbonPanel, RibbonTab } from '../src/ribbon/ribbon-model.ts';

const FIXTURE = new URL('./fixtures/mechanical-2024.json', import.meta.url);

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

function allPanels(tabs: readonly RibbonTab[]): RibbonPanel[] {
  return tabs.flatMap(tab => [...tab.panels]);
}

function allItems(tabs: readonly RibbonTab[]): readonly RibbonItem[] {
  return allPanels(tabs).flatMap(panel => [...panel.items]);
}

test('the seven CommandManager tabs and their panel order follow the fixture', async () => {
  const expected = await fixture();
  assert.deepEqual(MECHANICAL_RIBBON_TABS.map(tab => tab.id), expected.ribbonOrder);
  for (const tab of MECHANICAL_RIBBON_TABS) {
    assert.deepEqual(tab.panels.map(panel => panel.id), expected.tabs[tab.id], `${tab.id} panel order drifted`);
  }
});

test('the CommandManager opens on Features and has no File or accented application-menu tab', async () => {
  const expected = await fixture();
  assert.equal(MECHANICAL_RIBBON_TABS.length, 7);
  assert.equal(MECHANICAL_RIBBON_TABS[0].id, 'mechanical.features');
  assert.equal(MECHANICAL_RIBBON_TABS.some(tab => tab.id === 'mechanical.file'), false);
  assert.equal(MECHANICAL_RIBBON_TABS.some(tab => tab.accent), false);
  // The band opens on the first non-accented tab; with no accented tab that is
  // the first registered tab (Features).
  const reopening = MECHANICAL_RIBBON_TABS.find(tab => !tab.accent) ?? MECHANICAL_RIBBON_TABS[0];
  assert.equal(reopening.id, 'mechanical.features');
  assert.equal(expected.ribbonOrder[0], 'mechanical.features');
  assert.equal(expected.ribbonTabsPosition, 'below');
  assert.equal('mechanical.file' in expected.tabs, false, 'File is not a CommandManager tab');
});

test('the seven menus and their sections follow the fixture', async () => {
  const expected = await fixture();
  assert.deepEqual(MECHANICAL_MENU.map(tab => tab.id), expected.menuOrder);
  for (const menu of MECHANICAL_MENU) {
    assert.deepEqual(menu.panels.map(panel => panel.id), expected.menus[menu.id], `${menu.id} menu sections drifted`);
  }
});

test('the heads-up toolbar rows carry one real view token or a shared dropdown menu entry', () => {
  const knownCommands = new Set(COMMAND_CATALOG.map(command => command.id));
  // SHOWOBJECTS is a real session command (ADR-0091) that has no display
  // catalog row yet; it is not a new command introduced by the toolbar row.
  knownCommands.add('SHOWOBJECTS');
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13);
  const hideShow = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.hide_show');
  assert.ok(hideShow, 'the real hide/show menu entry exists');
  assert.equal(hideShow.labelKey, 'toolbar.hide_show');
  assert.equal(hideShow.icon, 'eye');
  assert.equal(hideShow.group, 'hideShow');
  assert.equal(hideShow.menu, 'hideShow');
  assert.equal(hideShow.command, undefined);
  assert.equal(hideShow.standardView, undefined);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.hide'), undefined);
  assert.equal(MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.show'), undefined);
  const appearance = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.appearance');
  assert.ok(appearance, 'the real appearance entry exists');
  assert.equal(appearance.command, 'MATERIALS');
  assert.equal(appearance.group, 'appearance');
  const viewSettings = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.view_settings');
  assert.ok(viewSettings, 'the view-settings menu entry exists');
  assert.equal(viewSettings.labelKey, 'mechanical.headsup.view_settings');
  assert.equal(viewSettings.icon, 'settings');
  assert.equal(viewSettings.group, 'viewSettings');
  assert.equal(viewSettings.menu, 'viewSettings');
  assert.equal(viewSettings.command, undefined);
  assert.equal(viewSettings.standardView, undefined);
  const ids = MECHANICAL_HEADSUP_ITEMS.map(item => item.id);
  const scene = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.scene');
  assert.ok(scene, 'the scenes entry exists between appearance and view settings');
  assert.equal(scene.labelKey, 'concept.panel.scenes');
  assert.equal(scene.icon, 'image');
  assert.equal(scene.group, 'scene');
  assert.equal(scene.action, SHELL_ACTIONS.sceneManager);
  assert.equal(scene.command, undefined);
  assert.equal(scene.standardView, undefined);
  assert.equal(ids.indexOf('mechanical.headsup.scene'), ids.indexOf('mechanical.headsup.appearance') + 1);
  assert.equal(ids.indexOf('mechanical.headsup.view_settings'), ids.indexOf('mechanical.headsup.scene') + 1);
  assert.equal(ids.indexOf('mechanical.headsup.orbit'), ids.indexOf('mechanical.headsup.view_settings') + 1);
  const orientation = MECHANICAL_HEADSUP_ITEMS.find(item => item.id === 'mechanical.headsup.isometric');
  assert.ok(orientation, 'the orientation menu entry exists');
  assert.equal(orientation.labelKey, 'view.standard_label');
  const viewSettingsRows = headsupViewSettingsMenu(() => true, null, {
    shadows: { enabled: false, cast: false, azimuth: 135, elevation: 45 },
    fog: { enabled: false, start: 100, end: 1000, color: [200, 210, 220] },
  }).sections.flatMap(section => section.items);
  assert.deepEqual(
    viewSettingsRows.map(row => [row.id, row.key, row.command, row.icon]),
    [
      ['headsup.grid', 'overlay.grid', 'GRID', 'grid'],
      ['headsup.ucsicon', 'draw.kind.ucsicon', 'UCSICON TOGGLE', 'axes'],
      ['headsup.shadows', 'concept.panel.shadows', 'SHADOWS ON', 'sun'],
      ['headsup.fog', 'concept.panel.fog', 'FOG ON', 'view'],
    ],
  );
  for (const item of MECHANICAL_HEADSUP_ITEMS) {
    const tokens = [item.command ?? null, item.standardView ?? null, item.menu ?? null, item.action ?? null]
      .filter(value => value !== null);
    assert.equal(tokens.length, 1, `${item.id} must carry exactly one token`);
    if (item.command) assert.ok(knownCommands.has(item.command), `${item.id}: unknown command ${item.command}`);
    if (item.standardView) assert.ok(STANDARD_VIEW_KEYS.includes(item.standardView), `${item.id}: unknown view`);
    if (item.action) assert.ok(Object.values(SHELL_ACTIONS).includes(item.action), `${item.id}: unknown action`);
  }
});

test('the View workspace panel keeps the moved rows and appends the real TOOLBAR command', () => {
  const view = MECHANICAL_MENU.find(tab => tab.id === 'mechanical.menu.view');
  assert.ok(view, 'the mechanical View menu exists');
  const display = view.panels.find(panel => panel.id === 'mechanical.menu.view_display');
  assert.ok(display, 'the View display panel exists');
  assert.equal(display.items.length, 3, 'the Display panel keeps only the three pure display rows');
  const workspace = view.panels.find(panel => panel.id === 'mechanical.menu.view_workspace');
  assert.ok(workspace, 'the View workspace panel exists');
  assert.equal(workspace.items.length, 7, 'the Workspace panel holds the six moved rows plus TOOLBAR');
  const tail = workspace.items.slice(-4).map(item => item.id);
  assert.deepEqual(
    tail,
    [
      'mechanical.menu.task_pane',
      'mechanical.menu.headsup_toolbar',
      'mechanical.menu.simplified_interface',
      'mechanical.menu.toolbar',
    ],
    'the moved rows keep their relative order and TOOLBAR follows Simplified Interface',
  );
  const item = workspace.items.find(entry => entry.id === 'mechanical.menu.headsup_toolbar');
  assert.ok(item, 'the heads-up toolbar row exists');
  assert.equal(item.labelKey, 'mechanical.headsup.label', 'the row reuses the existing heads-up label');
  assert.equal(item.icon, 'view');
  assert.equal(item.action, SHELL_ACTIONS.headsupToolbar);
  assert.equal(SHELL_ACTIONS.headsupToolbar, 'headsupToolbar');
  assert.equal(item.command, undefined, 'the row adds no CAD command');
  assert.equal(item.pendingKey, undefined, 'the row is real, not pending');
  const simplified = workspace.items[5];
  assert.equal(simplified.id, 'mechanical.menu.simplified_interface', 'the Simplified Interface row keeps its moved position');
  assert.equal(simplified.labelKey, 'mechanical.menu.simplified_interface');
  assert.equal(simplified.icon, 'view');
  assert.equal(simplified.action, SHELL_ACTIONS.simplifiedInterface);
  assert.equal(simplified.command, undefined, 'the row adds no CAD command');
  assert.equal(simplified.pendingKey, undefined, 'the row is real, not pending');
  const toolbar = workspace.items[6];
  assert.equal(toolbar.id, 'mechanical.menu.toolbar');
  assert.equal(toolbar.labelKey, 'draw.kind.toolbar');
  assert.equal(toolbar.icon, 'app');
  assert.equal(toolbar.command, 'TOOLBAR');
  assert.equal(toolbar.action, undefined, 'TOOLBAR stays the shared command, not a new action');
  assert.equal(MECHANICAL_HEADSUP_ITEMS.length, 13, 'the floating toolbar keeps its 13 rows');
});

test('the File menu leads the menu bar and reaches every file command', () => {
  const file = MECHANICAL_MENU[0];
  assert.equal(file.id, 'mechanical.menu.file');
  const items = file.panels.flatMap(panel => [...panel.items]);
  assert.deepEqual(
    items.map(item => item.command ?? item.action ?? null),
    [
      'OPEN', 'NEW', 'SAVE', 'EXPORT', 'PLOT', 'CLOSE',
      SHELL_ACTIONS.fileinfo, SHELL_ACTIONS.diagnostics, 'AUDIT', 'RECOVER', 'PURGE', 'DWGPROPS',
      SHELL_ACTIONS.cleanScreen, SHELL_ACTIONS.commandLine, SHELL_ACTIONS.about,
      SHELL_ACTIONS.options, SHELL_ACTIONS.plugins, SHELL_ACTIONS.sqlConsole,
      SHELL_ACTIONS.domainSwitcher,
    ],
  );
});

test('the View tab owns showing/hiding the FeatureManager tray', () => {
  const view = MECHANICAL_RIBBON_TABS.find(tab => tab.id === 'mechanical.view');
  const item = view?.panels.flatMap(panel => [...panel.items]).find(entry => entry.id === 'mechanical.domain_tray');
  assert.equal(item?.action, SHELL_ACTIONS.domainTray);
  assert.equal(item?.pendingKey, undefined);
});

test('an applied feature row has its own status label', () => {
  assert.equal(mechanicalStatusKey('applied'), 'mechanical.status.applied');
  assert.equal(mechanicalStatusKey('schema_only'), 'mechanical.status.schema_only');
  assert.equal(mechanicalStatusKey('suppressed'), 'mechanical.status.suppressed');
  assert.equal(mechanicalStatusKey('rolled_back'), 'mechanical.status.rolled_back');
});

test('the tray carries the FeatureManager, PropertyManager and the honest pending panels', async () => {
  const expected = await fixture();
  assert.deepEqual(MECHANICAL_TRAY.map(panel => panel.id), expected.tray);
  assert.equal(MECHANICAL_TRAY.filter(panel => panel.kind === 'mechanicalTree').length, 1);
  assert.equal(MECHANICAL_TRAY.filter(panel => panel.kind === 'mechanicalProperty').length, 1);
  assert.equal(
    MECHANICAL_TRAY.find(panel => panel.id === 'mechanical.properties')?.kind,
    'mechanicalProperty',
  );
  assert.equal(MECHANICAL_TRAY.filter(panel => panel.kind === 'configurations').length, 1);
  const display = MECHANICAL_TRAY.find(panel => panel.id === 'mechanical.display');
  assert.equal(display?.titleKey, 'mechanical.manager.display');
  assert.equal(display?.kind, 'mechanicalDisplay');
  assert.equal(
    MECHANICAL_TRAY.some(panel => panel.id === 'mechanical.appearance'),
    false,
    'the appearance tray panel is now the DisplayManager',
  );
  assert.equal(
    MECHANICAL_TRAY.some(panel => panel.kind === 'materials'),
    false,
    'the old raw materials tray entry is gone from the mechanical tray',
  );
  for (const panel of MECHANICAL_TRAY.filter(entry => entry.kind === 'pending')) {
    assert.ok(panel.pendingKey, `${panel.id} needs its own sentence`);
  }
});

test('the manager pane tabs match the four real primary mechanical tray panels', () => {
  assert.deepEqual(
    MECHANICAL_MANAGER_TABS.map(tab => tab.id),
    ['mechanical.tree', 'mechanical.properties', 'mechanical.configurations', 'mechanical.display'],
    'the Manager Pane lists the four real primary managers in strip order',
  );
  for (const tab of MECHANICAL_MANAGER_TABS) {
    const panel = MECHANICAL_TRAY.find(entry => entry.id === tab.id);
    assert.ok(panel, `${tab.id} is a real registered mechanical tray panel`);
    assert.equal(panel.kind === 'pending', false, `${tab.id} is not a placeholder panel`);
  }
  assert.equal(
    MECHANICAL_MANAGER_TABS.some(tab => /dimxpert/i.test(tab.id) || /dimxpert/i.test(tab.labelKey)),
    false,
    'there is no fabricated DimXpertManager tab',
  );
});

test('every item is either exactly one dispatch token or an explicit pending sentence', () => {
  const knownCommands = new Set(COMMAND_CATALOG.map(command => command.id));
  // Clipboard rows are chrome-local; the assembly/drawing surfaces dispatch
  // document commands that predate the catalog table.
  for (const id of [
    'CUTCLIP', 'COPYCLIP', 'PASTECLIP',
    'MAKEDRAWING', 'NEWSHEET', 'DRAWVIEW', 'DRAWBOM', 'BOMROLLUP', 'DRAWMODELITEMS', 'DRAWSMARTDIM', 'WELDSYMBOL', 'DATUMPLANE', 'DATUMAXIS', 'SECTIONPROPS',
    'INTERFERENCECHECK', 'DRAFTCHECK', 'THICKEN', 'LOFT',
  ]) knownCommands.add(id);
  const local = new Set(LOCAL_CHROME_COMMANDS);
  const actions = new Set<string>(Object.values(SHELL_ACTIONS));
  for (const item of [...allItems(MECHANICAL_RIBBON_TABS), ...allItems(MECHANICAL_MENU)]) {
    const tokens = [
      typeof item.command === 'string' ? item.command : null,
      typeof item.standardView === 'string' ? item.standardView : null,
      typeof item.viewPreset === 'string' ? item.viewPreset : null,
      typeof item.action === 'string' ? item.action : null,
    ].filter(value => value !== null);
    const pending = typeof item.pendingKey === 'string';
    assert.ok(tokens.length + (pending ? 1 : 0) === 1, `${item.id} must carry one token or one pending key`);
    if (pending) {
      assert.equal(tokens.length, 0, `${item.id} must not pretend to dispatch`);
      continue;
    }
    if (typeof item.command === 'string') {
      // An argument form (`GEOMCONSTRAINT HORIZONTAL`) is admitted by its base
      // selector plus the shared argument grammar; it is not a catalog row.
      const base = item.command.split(/\s+/)[0];
      assert.ok(
        knownCommands.has(item.command) || local.has(item.command) || knownCommands.has(base),
        `${item.id}: unknown command ${item.command}`,
      );
    }
    if (typeof item.standardView === 'string') {
      assert.ok(STANDARD_VIEW_KEYS.includes(item.standardView), `${item.id}: unknown standard view`);
    }
    if (typeof item.action === 'string') {
      assert.ok(actions.has(item.action), `${item.id}: unknown action ${item.action}`);
    }
  }
});

test('the pending tool set is exactly the mechanical tools this kernel cannot run', async () => {
  const expected = await fixture();
  const pending = [...new Set(allItems(MECHANICAL_RIBBON_TABS)
    .filter(item => typeof item.pendingKey === 'string')
    .map(item => item.id))].sort();
  assert.deepEqual(pending, [...expected.pendingTools].sort());
});

test('the mechanical Sweep entry dispatches the solid SWEEP tool', () => {
  const item = allItems(MECHANICAL_RIBBON_TABS).find(entry => entry.id === 'mechanical.sweep');
  assert.ok(item, 'the Sweep entry exists');
  assert.equal(item.command, 'SWEEP', 'Sweep is the exact solid sweep');
  assert.equal(item.pendingKey, undefined, 'Sweep is no longer a pending placeholder');
  assert.ok(
    COMMAND_CATALOG.some(entry => entry.id === 'SWEEP'),
    'SWEEP is a real catalog command',
  );
});

test('the mechanical datum entries start the DATUMPLANE/DATUMAXIS tools', () => {
  const items = [...allItems(MECHANICAL_RIBBON_TABS), ...allItems(MECHANICAL_MENU)];
  for (const [command, min] of [['DATUMPLANE', 2], ['DATUMAXIS', 2]] as const) {
    const found = items.filter(entry => entry.command === command);
    assert.ok(found.length >= min, `ribbon and menu both expose ${command}`);
    for (const item of found) {
      assert.equal(item.command, command);
      assert.equal(item.pendingKey, undefined);
    }
  }
});

test('the mechanical Section Properties entry dispatches SECTIONPROPS', () => {
  const item = allItems(MECHANICAL_RIBBON_TABS).find(entry => entry.id === 'mechanical.section_props');
  assert.ok(item, 'the Section Properties entry exists');
  assert.equal(item.command, 'SECTIONPROPS');
  assert.equal(item.pendingKey, undefined);
});

test('the mechanical Interference entry dispatches INTERFERENCECHECK', () => {
  // An empty selection is allowed: the host auto-collects every model body/mesh.
  assert.equal(SELECTION_REQUIREMENTS.INTERFERENCECHECK.count, 0);
  const items = [...allItems(MECHANICAL_RIBBON_TABS), ...allItems(MECHANICAL_MENU)];
  const found = items.filter(entry => entry.command === 'INTERFERENCECHECK');
  assert.ok(found.length >= 3, 'assembly tab, evaluate tab and menu expose the check');
  for (const item of found) {
    assert.equal(item.pendingKey, undefined);
  }
});

test('the mechanical Draft Analysis entry dispatches DRAFTCHECK', () => {
  const item = allItems(MECHANICAL_RIBBON_TABS).find(entry => entry.id === 'mechanical.draft_check');
  assert.ok(item, 'the Draft Analysis entry exists');
  assert.equal(item.command, 'DRAFTCHECK');
  assert.equal(item.pendingKey, undefined);
});

test('the mechanical Thicken entry dispatches THICKEN', () => {
  const item = allItems(MECHANICAL_RIBBON_TABS).find(entry => entry.id === 'mechanical.thicken');
  assert.ok(item, 'the Thicken entry exists');
  assert.equal(item.command, 'THICKEN');
  assert.equal(item.pendingKey, undefined);
});

const PRIMITIVE_ENTRIES = [
  ['BOX', 'mechanical.box', 'draw.kind.box', 'rectang'],
  ['CONE', 'mechanical.cone', 'draw.kind.cone', 'dot'],
  ['CYLINDER', 'mechanical.cylinder', 'draw.kind.cylinder', 'dot'],
  ['SPHERE', 'mechanical.sphere', 'draw.kind.sphere', 'circle'],
  ['TORUS', 'mechanical.torus', 'draw.kind.torus', 'circle'],
  ['WEDGE', 'mechanical.wedge', 'draw.kind.wedge', 'dot'],
  ['PYRAMID', 'mechanical.pyramid', 'draw.kind.pyramid', 'dot'],
] as const;

function primitivePanel(): RibbonPanel {
  const features = MECHANICAL_RIBBON_TABS.find(tab => tab.id === 'mechanical.features');
  assert.ok(features, 'the Features tab exists');
  const panel = features.panels.find(entry => entry.id === 'mechanical.feature.primitives');
  assert.ok(panel, 'the Primitives panel exists');
  return panel;
}

test('the Features tab exposes the seven primitive solids in the Primitives panel', () => {
  const features = MECHANICAL_RIBBON_TABS.find(tab => tab.id === 'mechanical.features');
  assert.ok(features, 'the Features tab exists');
  assert.equal(
    features.panels.findIndex(entry => entry.id === 'mechanical.feature.primitives'),
    1,
    'the Primitives panel follows Boss/Base and precedes Cut',
  );
  const primitives = primitivePanel();
  assert.equal(primitives.titleKey, 'mechanical.panel.feature_primitives');
  assert.equal(primitives.items.length, 7, 'exactly the seven primitive commands');
  assert.deepEqual(
    primitives.items.map(item => item.command),
    PRIMITIVE_ENTRIES.map(([command]) => command),
    'the panel order matches the catalog primitive order',
  );
  for (const [index, [command, id, labelKey, icon]] of PRIMITIVE_ENTRIES.entries()) {
    const item = primitives.items[index];
    assert.equal(item.id, id);
    assert.equal(item.command, command);
    assert.equal(item.pendingKey, undefined, `${command} is a real row, not pending`);
    assert.equal(item.action, undefined);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.icon, icon);
    assert.equal(item.hintKey, `${labelKey}.hint`);
    const row = COMMAND_CATALOG.find(entry => entry.id === command);
    assert.ok(row, `${command} is a catalog row`);
    assert.equal(item.labelKey, row.labelKey, `${command} takes its label from the catalog`);
    assert.equal(item.icon, row.icon, `${command} takes its glyph from the catalog`);
    const ribbonRows = allItems(MECHANICAL_RIBBON_TABS).filter(entry => entry.command === command);
    assert.equal(ribbonRows.length, 1, `${command} has exactly one ribbon entry`);
  }
});

test('the Primitives panel copy resolves in both catalogs without product names', async () => {
  const primitives = primitivePanel();
  const keys = [
    primitives.titleKey,
    ...primitives.items.flatMap(item => [item.labelKey, ...(item.hintKey ? [item.hintKey] : [])]),
  ];
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      const value = catalog[key];
      assert.equal(typeof value, 'string', `${locale} is missing ${key}`);
      assert.ok(value.trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(value, /autocad|2024/i, `${locale} ${key} must not name a reference product or year`);
    }
  }
});

test('the seven primitive commands stay shared-base and are admitted in mechanical', () => {
  for (const [command] of PRIMITIVE_ENTRIES) {
    assert.deepEqual(
      [...commandOwnerDomains(command)],
      [],
      `${command} is a shared-base command (admitted in every profile)`,
    );
  }
});

test('the mechanical Loft entry dispatches the LOFT tool', () => {
  const items = [...allItems(MECHANICAL_RIBBON_TABS), ...allItems(MECHANICAL_MENU)];
  const found = items.filter(entry => entry.command === 'LOFT');
  assert.ok(found.length >= 2, 'ribbon and menu expose the loft');
  for (const item of found) {
    assert.equal(item.pendingKey, undefined);
  }
});

test('the mechanical menu mirrors the real smart-dimension, sweep, section-properties, material and appearance commands', () => {
  const menuItems = allItems(MECHANICAL_MENU);
  const expected = [
    ['mechanical.menu.smart_dimension', 'DIMCONSTRAINT'],
    ['mechanical.menu.sweep', 'SWEEP'],
    ['mechanical.menu.section_props', 'SECTIONPROPS'],
    ['mechanical.menu.material', 'MATERIALS'],
    ['mechanical.menu.appearance', 'MATERIALS'],
  ] as const;
  for (const [id, command] of expected) {
    const item = menuItems.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.command, command, `${id} dispatches ${command}`);
    assert.equal(item.pendingKey, undefined, `${id} is no longer a pending placeholder`);
  }
});

test('the mechanical assembly "More mates" row opens the mates tray panel', () => {
  const item = allItems(MECHANICAL_RIBBON_TABS).find(entry => entry.id === 'mechanical.more_mates');
  assert.ok(item, 'the More mates row exists');
  assert.equal(item.action, SHELL_ACTIONS.assemblyMates);
  assert.equal(item.command, undefined, 'the row must not fire a value-less MATE');
  assert.equal(item.pendingKey, undefined);
});

test('every label, title and pending sentence resolves in both catalogs', async () => {
  const keys = new Set<string>();
  const ribbonTabs = [
    ...MECHANICAL_RIBBON_TABS,
    ...(['part', 'assembly', 'drawing'] as const).flatMap(
      kind => [...MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind]],
    ),
  ];
  for (const tab of [...ribbonTabs, ...MECHANICAL_MENU]) keys.add(tab.labelKey);
  for (const panel of [...allPanels(ribbonTabs), ...allPanels(MECHANICAL_MENU)]) keys.add(panel.titleKey);
  for (const item of [...allItems(ribbonTabs), ...allItems(MECHANICAL_MENU)]) {
    keys.add(item.labelKey);
    if (item.hintKey) keys.add(item.hintKey);
    if (item.pendingKey) keys.add(item.pendingKey);
  }
  for (const item of MECHANICAL_HEADSUP_ITEMS) keys.add(item.labelKey);
  for (const panel of MECHANICAL_TRAY) {
    keys.add(panel.titleKey);
    if (panel.pendingKey) keys.add(panel.pendingKey);
  }
  for (const key of ['mechanical.tree.empty', 'mechanical.tree.refresh', 'mechanical.tree.loading',
    'mechanical.tree.no_rows', 'mechanical.tree.error', 'mechanical.tree.truncated',
    'mechanical.sketch.node', 'mechanical.tree.sketch_meta']) keys.add(key);
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) assert.ok(catalog[key], `${locale} is missing ${key}`);
  }
});

test('the mechanical profile is wired as a domain ribbon with a left tray', () => {
  assert.deepEqual(
    {
      ribbon: DOMAIN_PROFILES.mechanical.ribbon,
      surface: DOMAIN_PROFILES.mechanical.surface,
      placeholder: DOMAIN_PROFILES.mechanical.placeholder,
    },
    { ribbon: true, surface: 'domain-ribbon', placeholder: false },
  );
  assert.equal(DOMAIN_PROFILES.mechanical.traySide, 'left', 'the manager tray docks on the left');
  assert.deepEqual([...DOMAIN_IDS].filter(id => DOMAIN_PROFILES[id].placeholder), []);
});

test('the registry stores the registered mechanical ribbon and a patch appends panels', () => {
  resetDomainUi();
  registerDomainUi('mechanical', { ribbon: MECHANICAL_RIBBON_TABS, tray: MECHANICAL_TRAY });
  const before = uiLayoutFor('mechanical');
  assert.deepEqual(before.ribbon?.map(tab => tab.id), MECHANICAL_RIBBON_TABS.map(tab => tab.id));
  registerPluginUi({
    id: 'test.mechanical-extension',
    domain: 'mechanical',
    tray: [{ id: 'mechanical.tree', titleKey: 'mechanical.panel.tree', kind: 'mechanicalTree' }],
  });
  assert.equal(uiLayoutFor('mechanical').tray?.length, MECHANICAL_TRAY.length);
  assert.equal(unregisterPluginUi('test.mechanical-extension'), true);
  resetDomainUi();
});

test('the tree answer is normalised without inventing rows or a complete page', () => {
  const answer = parseMechanicalTreeAnswer({
    revision: 7,
    rows: [
      { kind: 'sketch', id: 3, token: 'sketch', status: 'ready', order: null, inputs: 2, parameters: 1, members: [3, 4] },
      { kind: 'feature', id: 7, token: 'extrude', status: 'schema_only', order: 0, inputs: 1, parameters: 2 },
      { kind: 'feature', id: 8, token: 'extrude', status: 'applied', order: 1, inputs: 4, parameters: 1, value: 9.0 },
      { kind: 'body', id: 9, token: 'solid', status: 'ready', order: null, inputs: 0, parameters: 0 },
      { kind: 'body', id: '9', token: 'solid', status: 'ready' },
      { kind: 'body', id: 10, token: '', status: 'ready' },
      null,
    ],
    total: 12,
    truncated: true,
  });
  assert.equal(answer.revision, 7);
  assert.equal(answer.rows.length, 4, 'structurally unusable rows are dropped');
  assert.equal(answer.total, 12, 'the host total survives a short page');
  assert.equal(answer.truncated, true);
  assert.deepEqual(answer.rows[0], {
    kind: 'sketch', id: 3, token: 'sketch', status: 'ready', order: null, inputs: 2, parameters: 1, value: null, members: [3, 4], mirrored: false,
  });
  assert.deepEqual(answer.rows[1], {
    kind: 'feature', id: 7, token: 'extrude', status: 'schema_only', order: 0, inputs: 1, parameters: 2, value: null, members: [], mirrored: false,
  });
  assert.equal(answer.rows[2].value, 9);
  assert.equal(answer.rows[3].order, null);
  // A missing/empty payload is an empty answer, never a guessed tree.
  assert.deepEqual(parseMechanicalTreeAnswer(null), { revision: 0, rows: [], total: 0, truncated: false });
});

test('suppress and unsuppress lines name one applied order', () => {
  assert.equal(featureSuppressCommand(0, true), 'FEATURESUPPRESS 0');
  assert.equal(featureSuppressCommand('2', false), 'FEATUREUNSUPPRESS 2');
  assert.equal(featureSuppressCommand(-1, true), null);
  assert.equal(featureSuppressCommand('x', false), null);
});

test('a feature rebuild line is formed only from a usable order and distance', () => {
  assert.equal(featureEditCommand(0, 18), 'FEATUREEDIT 0 18');
  assert.equal(featureEditCommand('2', '3.5'), 'FEATUREEDIT 2 3.5');
  for (const [order, value] of [['-1', 3], ['1.5', 3], ['0', 0], ['0', 'x'], ['0', '']] as const) {
    assert.equal(featureEditCommand(order, value), null, `${order}/${value}`);
  }
});

test('the tree token maps name only what this build knows', () => {
  assert.equal(featureOperationKey('extrude'), 'mechanical.op.extrude');
  assert.equal(featureOperationKey('boolean_subtract'), 'mechanical.op.boolean_subtract');
  assert.equal(featureOperationKey('future_op'), null);
  assert.equal(bodyKindKey('solid'), 'mechanical.body.solid');
  assert.equal(bodyKindKey('future_body'), null);
  assert.equal(mechanicalStatusKey('schema_only'), 'mechanical.status.schema_only');
  assert.equal(mechanicalStatusKey('suppressed'), 'mechanical.status.suppressed');
  assert.equal(mechanicalStatusKey('rolled_back'), 'mechanical.status.rolled_back');
  assert.equal(mechanicalStatusKey('future_status'), null);
});

test('the tree read goes through the one IPC command', async () => {
  const calls: string[] = [];
  const answer = await readMechanicalTree(async (command: string) => {
    calls.push(command);
    return { revision: 1, rows: [], total: 0, truncated: false };
  });
  assert.deepEqual(calls, [MECHANICAL_TREE_COMMAND]);
  assert.equal(answer.revision, 1);
});

test('rollback/rollforward write lines are exact', () => {
  assert.equal(featureRollbackCommand(0), 'ROLLBACK 0');
  assert.equal(featureRollbackCommand('2'), 'ROLLBACK 2');
  assert.equal(featureRollbackCommand(-1), null);
  assert.equal(featureRollbackCommand('x'), null);
  assert.equal(featureRollforwardCommand(), 'ROLLFORWARD');
});

test('weldment structural-member write line is exact and bounded', () => {
  assert.equal(structuralMemberCommand(5), 'STRUCTURALMEMBER 5');
  assert.equal(structuralMemberCommand('12.5'), 'STRUCTURALMEMBER 12.5');
  assert.equal(structuralMemberCommand(0), null);
  assert.equal(structuralMemberCommand(201), null);
  assert.equal(structuralMemberCommand('x'), null);
});

test('weldment end-cap write line is exact and bounded', () => {
  assert.equal(endCapCommand(3), 'ENDCAP 3');
  assert.equal(endCapCommand('0.5'), 'ENDCAP 0.5');
  assert.equal(endCapCommand(0), null);
  assert.equal(endCapCommand(51), null);
  assert.equal(endCapCommand('x'), null);
});

test('weldment gusset write line is exact and bounded', () => {
  assert.equal(gussetCommand(40, 4), 'GUSSET 40 4');
  assert.equal(gussetCommand('40', '0.5'), 'GUSSET 40 0.5');
  assert.equal(gussetCommand(0, 4), null);
  assert.equal(gussetCommand(40, 0), null);
  assert.equal(gussetCommand(40, 51), null);
  assert.equal(gussetCommand('x', 4), null);
});

test('weld bead write line is exact and bounded', () => {
  assert.equal(weldBeadCommand(6, 40), 'WELDBEAD 6 40');
  assert.equal(weldBeadCommand('0.5', '40'), null);
  assert.equal(weldBeadCommand(6, 0), null);
  assert.equal(weldBeadCommand(51, 40), null);
  assert.equal(weldBeadCommand('x', 40), null);
});

test('weldment profile catalog write lines are exact and bounded', () => {
  assert.equal(weldProfileAddRectCommand('R20x30', 20, 30), 'WELDPROFILE ADD R20x30 RECT 20 30');
  assert.equal(weldProfileAddTubeCommand('T40x4', 40, 4), 'WELDPROFILE ADD T40x4 TUBE 40 4');
  assert.equal(weldProfileAddTubeCommand('T40x4', 40, 20), null);
  assert.equal(weldProfileAddRectCommand('bad name', 20, 30), null);
  assert.equal(weldProfileAddRectCommand('R', 0, 30), null);
  assert.equal(weldProfileRenameCommand('A', 'B'), 'WELDPROFILE RENAME A B');
  assert.equal(weldProfileRenameCommand('A', 'bad name'), null);
  assert.equal(weldProfileDeleteCommand('A'), 'WELDPROFILE DELETE A');
  assert.equal(weldProfileDeleteCommand(''), null);
  assert.equal(structuralMemberProfileCommand('T40x4'), 'STRUCTURALMEMBER PROFILE T40x4');
  assert.equal(structuralMemberProfileCommand('bad name'), null);
});

test('a cut-list row keeps its section token, quantity and length', () => {
  const parsed = parseMechanicalTreeAnswer({
    revision: 1,
    rows: [
      {
        kind: 'cutlist',
        id: 0,
        token: 'T40x4',
        status: 'ready',
        order: null,
        inputs: 2,
        parameters: 0,
        value: 160,
        members: [],
      },
    ],
    total: 1,
    truncated: false,
  });
  assert.equal(parsed.rows[0].kind, 'cutlist');
  assert.equal(parsed.rows[0].token, 'T40x4');
  assert.equal(parsed.rows[0].inputs, 2);
  assert.equal(parsed.rows[0].value, 160);
});

test('weldment end-trim write line follows the typed syntax; the host owns the angle range', () => {
  assert.equal(endTrimCommand(20), 'ENDTRIM 20');
  assert.equal(endTrimCommand('1'), 'ENDTRIM 1');
  assert.equal(endTrimCommand('0.5'), 'ENDTRIM 0.5');
  assert.equal(endTrimCommand(61), 'ENDTRIM 61');
  assert.equal(endTrimCommand(0), null);
  assert.equal(endTrimCommand(-1), null);
  assert.equal(endTrimCommand(NaN), null);
  assert.equal(endTrimCommand(Infinity), null);
  assert.equal(endTrimCommand('x'), null);
});

test('weld symbol write line is exact and bounded', () => {
  assert.equal(weldSymbolCommand('fillet', 40, 45), 'WELDSYMBOL FILLET 40 45');
  assert.equal(weldSymbolCommand('V', '10', '0'), 'WELDSYMBOL V 10 0');
  assert.equal(weldSymbolCommand('BAD', 40, 45), null);
  assert.equal(weldSymbolCommand('FILLET', 0, 45), null);
  assert.equal(weldSymbolCommand('FILLET', 40, 91), null);
});
