// BIM-domain contracts (ADR-0053 stage 4): the Revit-derived ribbon and tray
// transcription, the domain `ribbon` slot, and the honest pending set.
//
// The fixture is a hand transcription of the reference **structure** (tab order,
// panel order, pending tool set), not of its artwork: every label is our own
// catalog string and every glyph our own line icon. A rename, reorder or invented
// live tool fails here before it ships.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog } from './helpers.ts';
import { BIM_RIBBON_TABS } from '../src/domains/bim/ribbon.ts';
import { bimContextualTab } from '../src/domains/bim/contextual.ts';
import { BIM_TRAY } from '../src/domains/bim/tray.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { LOCAL_CHROME_COMMANDS } from '../src/commands/gating.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { isSupportedCommand, setCommandCatalog } from '../src/commands/command-support.ts';
import { HOST_NAMES } from './helpers.ts';
import { BIM_ACTION } from '../src/ribbon/bim-panel.ts';
import { STANDARD_VIEW_KEYS } from '../src/cad/view3d.ts';
import { SET_VIEW_PRESETS } from '../src/cad/set-view.ts';
import { DOMAIN_PROFILES } from '../src/domains/domains.ts';
import {
  registerDomainUi,
  registerPluginUi,
  resetDomainUi,
  uiLayoutFor,
  unregisterPluginUi,
} from '../src/domains/ui/registry.ts';
import type { RibbonItem, RibbonPanel, RibbonTab } from '../src/ribbon/ribbon-model.ts';

const FIXTURE = new URL('./fixtures/revit-2024-bim.json', import.meta.url);

// The host vocabulary mirror every admission test loads.
setCommandCatalog(HOST_NAMES);

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

function allPanels(tabs: readonly RibbonTab[]): RibbonPanel[] {
  return tabs.flatMap(tab => [...tab.panels]);
}

function allItems(tabs: readonly RibbonTab[]): readonly RibbonItem[] {
  return allPanels(tabs).flatMap(panel => [...panel.items]);
}

test('the fourteen tabs (File + the thirteen reference tabs) and their panel order are the reference order', async () => {
  const expected = await fixture();
  assert.deepEqual(BIM_RIBBON_TABS.map(tab => tab.id), expected.ribbonOrder);
  for (const tab of BIM_RIBBON_TABS) {
    assert.deepEqual(tab.panels.map(panel => panel.id), expected.tabs[tab.id], `${tab.id} panel order drifted`);
  }
});

test('the File tab leads the band and reaches every file command', () => {
  const file = BIM_RIBBON_TABS[0];
  assert.equal(file.id, 'bim.file');
  assert.equal(file.accent, true);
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

test('the Analyze schedule row opens the live tray schedule', () => {
  const analyze = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.analyze');
  const item = analyze?.panels.flatMap(panel => [...panel.items]).find(entry => entry.id === 'bim.schedule');
  assert.equal(item?.action, SHELL_ACTIONS.schedule);
  assert.equal(item?.pendingKey, undefined);
  assert.equal(BIM_TRAY.find(panel => panel.id === 'bim.schedule_view')?.kind, 'bimSchedule');
});

test('the View tab owns showing/hiding the tray', () => {
  const view = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.view');
  const item = view?.panels.flatMap(panel => [...panel.items]).find(entry => entry.id === 'bim.domain_tray');
  assert.equal(item?.action, SHELL_ACTIONS.domainTray);
  assert.equal(item?.pendingKey, undefined);
});

test('the Steel, Precast, Systems and Add-Ins tabs keep their reference position and stay honest', () => {
  const ids = BIM_RIBBON_TABS.map(tab => tab.id);
  const at = (id: string) => ids.indexOf(id);
  assert.ok(at('bim.structure') < at('bim.steel'), 'Steel follows Structure');
  assert.ok(at('bim.steel') < at('bim.precast'), 'Precast follows Steel');
  assert.ok(at('bim.precast') < at('bim.systems'), 'Systems follows Precast');
  assert.ok(at('bim.systems') < at('bim.insert'), 'Systems precedes Insert');
  assert.equal(ids.at(-1), 'bim.addins', 'Add-Ins is the last tab');
  const systems = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.systems');
  const systemsItems = systems?.panels.flatMap(panel => [...panel.items]) ?? [];
  assert.ok(systemsItems.length >= 10, 'the MEP tab keeps its tool rows');
  const liveSystems: readonly (readonly [string, string])[] = [
    ['bim.duct', 'DUCT'],
    ['bim.pipe', 'PIPE'],
    ['bim.cable_tray', 'CABLETRAY'],
    ['bim.conduit', 'CONDUIT'],
    ['bim.duct_fitting', 'DUCTFITTING'],
    ['bim.mechanical_equipment', 'MECHANICALEQUIPMENT'],
    ['bim.pipe_fitting', 'PIPEFITTING'],
    ['bim.plumbing_fixture', 'PLUMBINGFIXTURE'],
    ['bim.electrical_equipment', 'ELECTRICALEQUIPMENT'],
    ['bim.lighting_fixture', 'LIGHTINGFIXTURE'],
    ['bim.hvac_zone', 'HVACZONE'],
    ['bim.check_systems', 'CHECKSYSTEMS'],
  ];
  for (const [id, command] of liveSystems) {
    const item = systemsItems.find(entry => entry.id === id);
    assert.ok(item, `${id} is present`);
    assert.equal(item.command, command, `${id} dispatches ${command}`);
    assert.equal(item.pendingKey, undefined, `${id} is live, not pending`);
  }
  const browser = systemsItems.find(item => item.id === 'bim.system_browser');
  assert.equal(browser?.action, SHELL_ACTIONS.systemBrowser, 'system browser opens its tray panel');
  assert.equal(browser?.command, undefined, 'the browser row is an action, not the report command');
  assert.equal(browser?.pendingKey, undefined);
  assert.equal(systemsItems.filter(item => item.pendingKey !== undefined).length, 0,
    'every system tool is live now');
  const browserPanel = BIM_TRAY.find(panel => panel.id === 'bim.system_browser');
  assert.equal(browserPanel?.kind, 'bimSystemBrowser');
  assert.equal(browserPanel?.titleKey, 'bim.item.system_browser');
  const steel = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.steel');
  const steelItems = steel?.panels.flatMap(panel => [...panel.items]) ?? [];
  for (const [id, command] of [
    ['bim.plate', 'PLATE'],
    ['bim.bolts', 'BOLTS'],
    ['bim.welds', 'WELDS'],
    ['bim.shorten', 'SHORTEN'],
    ['bim.miter', 'MITER'],
    ['bim.structural_connection', 'STRUCTURALCONNECTION'],
    ['bim.steel_automation', 'STEELAUTOMATION'],
    ['bim.corner_cut', 'CORNERCUT'],
    ['bim.cope', 'COPE'],
  ] as const) {
    const item = steelItems.find(entry => entry.id === id);
    assert.ok(item, `${id} is present`);
    assert.equal(item.command, command, `${id} dispatches ${command}`);
    assert.equal(item.pendingKey, undefined, `${id} is live, not pending`);
  }
  assert.equal(steelItems.filter(item => item.pendingKey !== undefined).length, 0,
    'every steel tool is live now');
  assert.ok(steelItems.every(item => item.command !== undefined),
    'every steel tool dispatches a real command');
  const precast = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.precast');
  const precastItems = precast?.panels.flatMap(panel => [...panel.items]) ?? [];
  const livePrecast: readonly (readonly [string, string])[] = [
    ['bim.precast_element', 'PRECASTELEMENT'],
    ['bim.precast_rebar', 'PRECASTREBAR'],
    ['bim.precast_connection', 'PRECASTCONNECTION'],
    ['bim.segmentation', 'PRECASTSEGMENT'],
  ];
  for (const [id, command] of livePrecast) {
    const item = precastItems.find(entry => entry.id === id);
    assert.ok(item, `${id} is present`);
    assert.equal(item.command, command, `${id} dispatches ${command}`);
    assert.equal(item.pendingKey, undefined, `${id} is live, not pending`);
  }
  assert.equal(precastItems.filter(item => item.pendingKey !== undefined).length, 0,
    'every precast tool is live now');
  const massing = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.massing');
  const siteSplit = massing?.panels.flatMap(panel => [...panel.items])
    .find(entry => entry.id === 'bim.site_split');
  assert.ok(siteSplit, 'bim.site_split is present');
  assert.equal(siteSplit.command, 'SITESPLIT', 'bim.site_split dispatches SITESPLIT');
  assert.equal(siteSplit.pendingKey, undefined, 'bim.site_split is live, not pending');
  const addins = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.addins');
  const addinItems = addins?.panels.flatMap(panel => [...panel.items]) ?? [];
  // The plugin page is one of the shared File utilities, not a second manager
  // row on the Add-Ins tab; the manifest row opens the Add-Ins tray panel.
  const manifestRow = addinItems.find(item => item.id === 'bim.addin_manifest');
  assert.equal(manifestRow?.action, SHELL_ACTIONS.addins, 'the manifest row opens the Add-Ins panel');
  assert.equal(manifestRow?.pendingKey, undefined, 'the manifest row is live, not pending');
  const file = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.file');
  assert.ok(file?.panels.flatMap(panel => [...panel.items]).some(item => item.action === SHELL_ACTIONS.plugins));
});

test('the Add-Ins row opens the Add-Ins tray panel', () => {
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.addins');
  assert.ok(panel, 'bim.addins is a tray panel');
  assert.equal(panel.kind, 'bimAddins');
  assert.equal(panel.titleKey, 'bim.item.addin_manifest');
  assert.equal(panel.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.addins();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.addins');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the contextual Modify tab appears only with a selection and appends last', async () => {
  const { BIM_CONTEXTUAL_TAB_ID, bimContextualTab, withBimContextualTab } = await import('../src/domains/bim/contextual.ts');
  assert.equal(bimContextualTab(null), null);
  assert.equal(bimContextualTab({ count: 0, empty: true }), null);
  const tab = bimContextualTab({ count: 2, empty: false });
  assert.ok(tab);
  assert.equal(tab.id, BIM_CONTEXTUAL_TAB_ID);
  assert.equal(tab.contextual, true);
  assert.deepEqual(tab.panels.map(panel => panel.id), [
    'bim.context.select', 'bim.context.modify', 'bim.context.geometry', 'bim.context.clipboard',
  ]);
  const commands = tab.panels.flatMap(panel => panel.items).map(item => item.command);
  for (const expected of ['MOVE', 'COPY', 'ROTATE', 'ERASE', 'UNION', 'CUTCLIP', 'PASTECLIP', 'SELECTSIMILAR']) {
    assert.ok(commands.includes(expected), `contextual tab is missing ${expected}`);
  }
  const withTab = withBimContextualTab(BIM_RIBBON_TABS, { count: 1, empty: false });
  assert.equal(withTab.length, BIM_RIBBON_TABS.length + 1);
  assert.equal(withTab.at(-1)?.id, BIM_CONTEXTUAL_TAB_ID);
  assert.equal(withBimContextualTab(BIM_RIBBON_TABS, { count: 0, empty: true }), BIM_RIBBON_TABS);
});

test('the tray carries the documented panel list', async () => {
  const expected = await fixture();
  assert.deepEqual(BIM_TRAY.map(panel => panel.id), expected.tray);
  // Exactly one live BIM-query launcher; every other panel is either a real body
  // or an explicit pending sentence.
  assert.equal(BIM_TRAY.filter(panel => panel.kind === 'bimQuery').length, 1);
});

test('every item is either exactly one dispatch token or an explicit pending sentence', () => {
  const knownCommands = new Set(COMMAND_CATALOG.map(command => command.id));
  // The clipboard family is a real host vocabulary but not a catalog row.
  for (const id of ['CUTCLIP', 'COPYCLIP', 'PASTECLIP']) knownCommands.add(id);
  const local = new Set(LOCAL_CHROME_COMMANDS);
  const actions = new Set<string>([...Object.values(SHELL_ACTIONS), BIM_ACTION]);
  const contextual = bimContextualTab({ count: 1, empty: false });
  const items = [...allItems(BIM_RIBBON_TABS), ...(contextual ? contextual.panels.flatMap(panel => [...panel.items]) : [])];
  for (const item of items) {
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
      assert.ok(knownCommands.has(item.command) || local.has(item.command), `${item.id}: unknown command ${item.command}`);
    }
    if (typeof item.standardView === 'string') {
      assert.ok(STANDARD_VIEW_KEYS.includes(item.standardView), `${item.id}: unknown standard view`);
    }
    if (typeof item.viewPreset === 'string') {
      assert.ok((SET_VIEW_PRESETS as readonly string[]).includes(item.viewPreset), `${item.id}: unknown view preset`);
    }
    if (typeof item.action === 'string') {
      assert.ok(actions.has(item.action), `${item.id}: unknown action ${item.action}`);
    }
  }
});

test('the pending tool set is exactly the BIM tools this kernel cannot run', async () => {
  const expected = await fixture();
  const pending = [...new Set(allItems(BIM_RIBBON_TABS)
    .filter(item => typeof item.pendingKey === 'string')
    .map(item => item.id))].sort();
  assert.deepEqual(pending, [...expected.pendingTools].sort());
});

test('every label, title and pending sentence resolves in both catalogs', async () => {
  const { bimContextualTab } = await import('../src/domains/bim/contextual.ts');
  const contextual = bimContextualTab({ count: 1, empty: false });
  const tabs = contextual ? [...BIM_RIBBON_TABS, contextual] : BIM_RIBBON_TABS;
  const keys = new Set<string>();
  for (const tab of tabs) keys.add(tab.labelKey);
  for (const panel of tabs.flatMap(tab => [...tab.panels])) keys.add(panel.titleKey);
  for (const item of tabs.flatMap(tab => tab.panels.flatMap(panel => [...panel.items]))) {
    keys.add(item.labelKey);
    if (item.hintKey) keys.add(item.hintKey);
    if (item.pendingKey) keys.add(item.pendingKey);
  }
  for (const panel of BIM_TRAY) {
    keys.add(panel.titleKey);
    if (panel.pendingKey) keys.add(panel.pendingKey);
  }
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) assert.ok(catalog[key], `${locale} is missing ${key}`);
  }
});

test('the BIM profile is wired as a domain ribbon and no profile is a placeholder', () => {
  assert.deepEqual(
    {
      ribbon: DOMAIN_PROFILES.bim.ribbon,
      surface: DOMAIN_PROFILES.bim.surface,
      placeholder: DOMAIN_PROFILES.bim.placeholder,
    },
    { ribbon: true, surface: 'domain-ribbon', placeholder: false },
  );
  assert.equal(DOMAIN_PROFILES.bim.traySide, 'left', 'Revit docks its palettes on the left');
  assert.equal(DOMAIN_PROFILES.mechanical.placeholder, false);
});

test('the registry stores the registered BIM ribbon and a patch appends panels', () => {
  resetDomainUi();
  registerDomainUi('bim', { ribbon: BIM_RIBBON_TABS, tray: BIM_TRAY });
  const before = uiLayoutFor('bim');
  assert.deepEqual(before.ribbon?.map(tab => tab.id), BIM_RIBBON_TABS.map(tab => tab.id));
  registerPluginUi({
    id: 'test.bim-extension',
    domain: 'bim',
    ribbon: [{
      id: 'bim.architecture',
      labelKey: 'bim.tab.architecture',
      panels: [{
        id: 'bim.build',
        titleKey: 'bim.panel.build',
        items: [{ id: 'EXTRA', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE' }],
      }],
    }],
  });
  const architecture = uiLayoutFor('bim').ribbon?.find(tab => tab.id === 'bim.architecture');
  const build = architecture?.panels.find(panel => panel.id === 'bim.build');
  assert.equal(build?.items.at(-1)?.id, 'EXTRA');
  assert.equal(
    before.ribbon?.find(tab => tab.id === 'bim.architecture')?.panels.find(panel => panel.id === 'bim.build')?.items.length,
    build ? build.items.length - 1 : -1,
  );
  assert.equal(unregisterPluginUi('test.bim-extension'), true);
  resetDomainUi();
});

test('the architecture and view rows dispatch the real selector commands', async () => {
  const live: readonly (readonly [string, string])[] = [
    ['bim.wall', 'WALL'],
    ['bim.room', 'ROOM'],
    ['bim.level', 'LEVEL'],
    ['bim.grid', 'GRIDLINE'],
    ['bim.reference_plane', 'DATUMPLANE'],
    ['bim.elevation', 'ELEVATION'],
    ['bim.door', 'DOOR'],
    ['bim.window', 'WINDOW'],
    ['bim.opening', 'OPENING'],
    ['bim.model_line', 'LINE'],
    ['bim.floor', 'FLOOR'],
    ['bim.roof', 'ROOF'],
    ['bim.beam', 'BEAM'],
    ['bim.brace', 'BRACE'],
    ['bim.column', 'COLUMN'],
    ['bim.ceiling', 'CEILING'],
    ['bim.stair', 'STAIR'],
    ['bim.ramp', 'RAMP'],
    ['bim.area', 'BIMAREA'],
    ['bim.space', 'BIMSPACE'],
    ['bim.isolated_foundation', 'FOOTING'],
    ['bim.duct', 'DUCT'],
    ['bim.pipe', 'PIPE'],
    ['bim.cable_tray', 'CABLETRAY'],
    ['bim.conduit', 'CONDUIT'],
    ['bim.railing', 'RAILING'],
    ['bim.truss', 'TRUSS'],
    ['bim.wall_foundation', 'WALLFOUNDATION'],
    ['bim.pile_foundation', 'PILEFOUNDATION'],
    ['bim.rebar', 'REBAR'],
    ['bim.rebar_set', 'REBARSET'],
    ['bim.mechanical_equipment', 'MECHANICALEQUIPMENT'],
    ['bim.plumbing_fixture', 'PLUMBINGFIXTURE'],
    ['bim.electrical_equipment', 'ELECTRICALEQUIPMENT'],
    ['bim.lighting_fixture', 'LIGHTINGFIXTURE'],
    ['bim.duct_fitting', 'DUCTFITTING'],
    ['bim.pipe_fitting', 'PIPEFITTING'],
    ['bim.tag', 'TAG'],
    ['bim.symbol', 'SYMBOL'],
    ['bim.callout', 'CALLOUT'],
    ['bim.duplicate_view', 'DUPLICATEVIEW'],
    ['bim.toposurface', 'TOPOSURFACE'],
    ['bim.building_pad', 'BUILDINGPAD'],
    ['bim.zone', 'BIMZONE'],
    ['bim.hvac_zone', 'HVACZONE'],
    ['bim.mass_insitu', 'MASSINSITU'],
    ['bim.material_tag', 'MATERIALTAG'],
    ['bim.color_fill_legend', 'COLORFILLLEGEND'],
    ['bim.connection', 'CONNECTION'],
    ['bim.modify_connection', 'MODIFYCONNECTION'],
    ['bim.structural_connection', 'STRUCTURALCONNECTION'],
    ['bim.steel_automation', 'STEELAUTOMATION'],
    ['bim.corner_cut', 'CORNERCUT'],
    ['bim.cope', 'COPE'],
    ['bim.copy_monitor', 'COPYMONITOR'],
    ['bim.coordination_review', 'COORDINATIONREVIEW'],
    ['bim.wall_by_face', 'WALLBYFACE'],
    ['bim.roof_by_face', 'ROOFBYFACE'],
    ['bim.work_plane_set', 'WORKPLANESET'],
    ['bim.work_plane_show', 'WORKPLANESHOW'],
  ];
  const items = allItems(BIM_RIBBON_TABS);
  for (const [id, command] of live) {
    const item = items.find(entry => entry.id === id);
    assert.ok(item, `${id} is present`);
    assert.equal(item.command, command, `${id} dispatches ${command}`);
    assert.equal(item.pendingKey, undefined, `${id} is not a pending row`);
    assert.ok(isSupportedCommand(command), `${command} is admitted`);
  }
});

test('the BIM cover row opens the live cover settings panel', async () => {
  const items = allItems(BIM_RIBBON_TABS);
  const row = items.find(entry => entry.id === 'bim.cover');
  assert.ok(row, 'bim.cover ribbon row');
  assert.equal(row.action, SHELL_ACTIONS.cover);
  assert.equal(row.command, undefined);
  assert.equal(row.pendingKey, undefined);
  assert.equal(row.labelKey, 'bim.item.cover');
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.cover');
  assert.ok(panel, 'bim.cover tray panel');
  assert.equal(panel.kind, 'bimCover');
  assert.equal(panel.titleKey, 'bim.item.cover');
  assert.equal(panel.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.cover();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.cover');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the BIM phasing row opens the live phasing settings panel', async () => {
  const items = allItems(BIM_RIBBON_TABS);
  const row = items.find(entry => entry.id === 'bim.phasing');
  assert.ok(row, 'bim.phasing ribbon row');
  assert.equal(row.action, SHELL_ACTIONS.phasing);
  assert.equal(row.command, undefined);
  assert.equal(row.pendingKey, undefined);
  assert.equal(row.labelKey, 'bim.item.phasing');
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.phasing');
  assert.ok(panel, 'bim.phasing tray panel');
  assert.equal(panel.kind, 'bimPhasing');
  assert.equal(panel.titleKey, 'bim.item.phasing');
  assert.equal(panel.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.phasing();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.phasing');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the Massing curtain-by-face row opens the live curtain-by-face panel', () => {
  const items = allItems(BIM_RIBBON_TABS);
  const row = items.find(entry => entry.id === 'bim.curtain_by_face');
  assert.ok(row, 'bim.curtain_by_face ribbon row');
  assert.equal(row.labelKey, 'bim.item.curtain_by_face');
  assert.equal(row.icon, 'bimCurtainByFace');
  assert.equal(row.action, SHELL_ACTIONS.curtainByFace);
  assert.equal(row.command, undefined, 'the row opens a panel, not the bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.curtainbyface');
  assert.ok(panel, 'bim.curtainbyface tray panel');
  assert.equal(panel.kind, 'bimCurtainByFace');
  assert.equal(panel.titleKey, 'bim.curtainbyface.title');
  assert.equal(panel.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.curtainByFace();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.curtainbyface');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the Library load-family rows open the live load-family panel', () => {
  const items = allItems(BIM_RIBBON_TABS);
  for (const [id, labelKey] of [
    ['bim.load_family', 'bim.item.load_family'],
    ['bim.load_family_type', 'bim.item.load_family_type'],
  ] as const) {
    const row = items.find(entry => entry.id === id);
    assert.ok(row, `${id} ribbon row`);
    assert.equal(row.action, SHELL_ACTIONS.loadFamily, `${id} opens the load-family panel`);
    assert.equal(row.command, undefined, `${id} is an action, not the family command`);
    assert.equal(row.pendingKey, undefined, `${id} is live, not pending`);
    assert.equal(row.labelKey, labelKey, `${id} label`);
  }
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.load_family');
  assert.ok(panel, 'bim.load_family tray panel');
  assert.equal(panel.kind, 'bimLoadFamily');
  assert.equal(panel.titleKey, 'bim.item.load_family');
  assert.equal(panel.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.loadFamily();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.load_family');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the BIM color scheme row opens the live color scheme settings panel', () => {
  const items = allItems(BIM_RIBBON_TABS);
  const row = items.find(entry => entry.id === 'bim.color_scheme');
  assert.ok(row, 'bim.color_scheme ribbon row');
  assert.equal(row.action, SHELL_ACTIONS.colorScheme);
  assert.equal(row.command, undefined);
  assert.equal(row.pendingKey, undefined);
  assert.equal(row.labelKey, 'bim.item.color_scheme');
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.color_scheme');
  assert.ok(panel, 'bim.color_scheme tray panel');
  assert.equal(panel.kind, 'bimColorScheme');
  assert.equal(panel.titleKey, 'bim.item.color_scheme');
  assert.equal(panel.pendingKey, undefined);
  resetDomainStore();
  PANEL_ACTIONS.colorScheme();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.color_scheme');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the round-13 tray panels open their bodies from the ribbon rows', async () => {
  const rows = [
    {
      id: 'bim.view_templates',
      kind: 'bimViewTemplates',
      titleKey: 'bim.viewtemplates.title',
      action: 'viewTemplates',
      tab: 'bim.manage',
      panel: 'bim.project_settings',
      icon: 'bimVisualStyle',
    },
    {
      id: 'bim.opening_tools',
      kind: 'bimOpeningTools',
      titleKey: 'bim.openingtools.title',
      action: 'openingTools',
      tab: 'bim.architecture',
      panel: 'bim.model',
      icon: 'bimOpening',
    },
    {
      id: 'bim.placement_tables',
      kind: 'bimPlacementTables',
      titleKey: 'bim.placement.tables.title',
      action: 'placementTables',
      tab: 'bim.analyze',
      panel: 'bim.schedules',
      icon: 'bimSchedule',
    },
  ] as const;
  for (const expected of rows) {
    const tab = BIM_RIBBON_TABS.find(entry => entry.id === expected.tab);
    assert.ok(tab, `${expected.tab} tab`);
    const panel = tab.panels.find(entry => entry.id === expected.panel);
    assert.ok(panel, `${expected.panel} panel`);
    const row = panel.items.find(item => item.id === expected.id);
    assert.ok(row, `${expected.id} ribbon row`);
    assert.equal(row.labelKey, expected.titleKey, `${expected.id} label`);
    assert.equal(row.icon, expected.icon, `${expected.id} icon`);
    assert.equal(row.action, SHELL_ACTIONS[expected.action], `${expected.id} action`);
    assert.equal(row.command, undefined, `${expected.id} opens a panel, not the bare command`);
    assert.equal(row.pendingKey, undefined, `${expected.id} is live`);
    const tray = BIM_TRAY.find(entry => entry.id === expected.id);
    assert.ok(tray, `${expected.id} tray panel`);
    assert.equal(tray.kind, expected.kind, `${expected.id} tray kind`);
    assert.equal(tray.titleKey, expected.titleKey, `${expected.id} tray title`);
    assert.equal(tray.pendingKey, undefined, `${expected.id} tray is live`);
    resetDomainStore();
    PANEL_ACTIONS[expected.action]();
    assert.equal(domainStoreSnapshot().focusedPanel, expected.id);
    assert.equal(domainStoreSnapshot().trayHidden, false);
    resetDomainStore();
  }
});

test('the round-14 design options panel opens from the project settings row', () => {
  const items = allItems(BIM_RIBBON_TABS);
  const row = items.find(entry => entry.id === 'bim.design_options');
  assert.ok(row, 'bim.design_options ribbon row');
  assert.equal(row.labelKey, 'bim.designoptions.title');
  assert.equal(row.icon, 'bimDomainTray');
  assert.equal(row.action, SHELL_ACTIONS.designOptions);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(
    items.filter(entry => entry.id === 'bim.design_options').length,
    1,
    'bim.design_options row appears once',
  );
  const manage = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.manage');
  const projectSettings = manage?.panels.find(panel => panel.id === 'bim.project_settings');
  assert.ok(
    projectSettings?.items.some(item => item.id === 'bim.design_options'),
    'bim.design_options sits in Manage > Project Settings',
  );
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.design_options');
  assert.ok(panel, 'bim.design_options tray panel');
  assert.equal(panel.kind, 'bimDesignOptions');
  assert.equal(panel.titleKey, 'bim.designoptions.title');
  assert.equal(panel.pendingKey, undefined, 'the tray panel is live');
  resetDomainStore();
  PANEL_ACTIONS.designOptions();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.design_options');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the round-15 view filters panel opens from the project settings row', () => {
  const items = allItems(BIM_RIBBON_TABS);
  const row = items.find(entry => entry.id === 'bim.view_filters');
  assert.ok(row, 'bim.view_filters ribbon row');
  assert.equal(row.labelKey, 'bim.viewfilters.title');
  assert.equal(row.icon, 'bimVisualStyle');
  assert.equal(row.action, SHELL_ACTIONS.viewFilters);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(
    items.filter(entry => entry.id === 'bim.view_filters').length,
    1,
    'bim.view_filters row appears once',
  );
  const manage = BIM_RIBBON_TABS.find(tab => tab.id === 'bim.manage');
  const projectSettings = manage?.panels.find(panel => panel.id === 'bim.project_settings');
  assert.ok(
    projectSettings?.items.some(item => item.id === 'bim.view_filters'),
    'bim.view_filters sits in Manage > Project Settings',
  );
  const panel = BIM_TRAY.find(entry => entry.id === 'bim.view_filters');
  assert.ok(panel, 'bim.view_filters tray panel');
  assert.equal(panel.kind, 'bimViewFilters');
  assert.equal(panel.titleKey, 'bim.viewfilters.title');
  assert.equal(panel.pendingKey, undefined, 'the tray panel is live');
  resetDomainStore();
  PANEL_ACTIONS.viewFilters();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.view_filters');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the round-16 global parameters and annotation tools panels open from their rows', () => {
  const expected = [
    {
      id: 'bim.global_parameters',
      kind: 'bimGlobalParameters',
      titleKey: 'bim.globalparams.title',
      action: 'globalParameters',
      tab: 'bim.manage',
      panel: 'bim.project_settings',
      icon: 'bimParameters',
    },
    {
      id: 'bim.annotation_tools',
      kind: 'bimAnnotationTools',
      titleKey: 'bim.annotationtools.title',
      action: 'annotationTools',
      tab: 'bim.annotate',
      panel: 'bim.tag',
      icon: 'bimTag',
    },
  ] as const;
  const items = allItems(BIM_RIBBON_TABS);
  for (const row of expected) {
    const item = items.find(entry => entry.id === row.id);
    assert.ok(item, `${row.id} ribbon row`);
    assert.equal(item.labelKey, row.titleKey);
    assert.equal(item.icon, row.icon);
    assert.equal(item.action, SHELL_ACTIONS[row.action]);
    assert.equal(item.command, undefined, 'the row opens a panel, not a bare command');
    assert.equal(item.pendingKey, undefined, 'the row is live');
    assert.equal(
      items.filter(entry => entry.id === row.id).length,
      1,
      `${row.id} row appears once`,
    );
    const tab = BIM_RIBBON_TABS.find(entry => entry.id === row.tab);
    assert.ok(tab, `${row.tab} tab`);
    const panel = tab.panels.find(entry => entry.id === row.panel);
    assert.ok(panel?.items.some(entry => entry.id === row.id), `${row.id} sits in ${row.tab} > ${row.panel}`);
    const tray = BIM_TRAY.find(entry => entry.id === row.id);
    assert.ok(tray, `${row.id} tray panel`);
    assert.equal(tray.kind, row.kind);
    assert.equal(tray.titleKey, row.titleKey);
    assert.equal(tray.pendingKey, undefined, 'the tray panel is live');
    resetDomainStore();
    PANEL_ACTIONS[row.action]();
    assert.equal(domainStoreSnapshot().focusedPanel, row.id);
    assert.equal(domainStoreSnapshot().trayHidden, false);
    resetDomainStore();
  }
});

test('the round-18 keynote library panel opens from the tag row', () => {
  const items = allItems(BIM_RIBBON_TABS);
  const row = items.find(entry => entry.id === 'bim.keynote_library');
  assert.ok(row, 'bim.keynote_library ribbon row');
  assert.equal(row.labelKey, 'bim.keynotelib.title');
  assert.equal(row.icon, 'bimTag');
  assert.equal(row.action, SHELL_ACTIONS.keynoteLibrary);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(
    items.filter(entry => entry.id === 'bim.keynote_library').length,
    1,
    'bim.keynote_library row appears once',
  );
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.annotate');
  const panel = tab?.panels.find(entry => entry.id === 'bim.tag');
  assert.ok(
    panel?.items.some(entry => entry.id === 'bim.keynote_library'),
    'bim.keynote_library sits in Annotate > Tag',
  );
  const tray = BIM_TRAY.find(entry => entry.id === 'bim.keynote_library');
  assert.ok(tray, 'bim.keynote_library tray panel');
  assert.equal(tray.kind, 'bimKeynoteLibrary');
  assert.equal(tray.titleKey, 'bim.keynotelib.title');
  assert.equal(tray.pendingKey, undefined, 'the tray panel is live');
  resetDomainStore();
  PANEL_ACTIONS.keynoteLibrary();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.keynote_library');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the datum-and-scope panel opens from the project settings row', () => {
  const items = allItems(BIM_RIBBON_TABS);
  const row = items.find(entry => entry.id === 'bim.datum_tools');
  assert.ok(row, 'bim.datum_tools ribbon row');
  assert.equal(row.labelKey, 'bim.datumtools.title');
  assert.equal(row.icon, 'bimReferencePlane');
  assert.equal(row.action, SHELL_ACTIONS.datumTools);
  assert.equal(row.command, undefined, 'the row opens a panel, not a bare command');
  assert.equal(row.pendingKey, undefined, 'the row is live');
  assert.equal(
    items.filter(entry => entry.id === 'bim.datum_tools').length,
    1,
    'bim.datum_tools row appears once',
  );
  const tab = BIM_RIBBON_TABS.find(entry => entry.id === 'bim.manage');
  const panel = tab?.panels.find(entry => entry.id === 'bim.project_settings');
  assert.ok(
    panel?.items.some(entry => entry.id === 'bim.datum_tools'),
    'bim.datum_tools sits in Manage > Project Settings',
  );
  const tray = BIM_TRAY.find(entry => entry.id === 'bim.datum_tools');
  assert.ok(tray, 'bim.datum_tools tray panel');
  assert.equal(tray.kind, 'bimDatumTools');
  assert.equal(tray.titleKey, 'bim.datumtools.title');
  assert.equal(tray.pendingKey, undefined, 'the tray panel is live');
  resetDomainStore();
  PANEL_ACTIONS.datumTools();
  assert.equal(domainStoreSnapshot().focusedPanel, 'bim.datum_tools');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});
