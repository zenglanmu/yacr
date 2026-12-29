// Mechanical drawing-context Markup and Layout ribbon tabs (round 269).
//
// The official drawing band has two more CommandManager tabs beyond the seven
// shared ones: Markup (标记) and Layout (布局). This round adds only the two
// declarative tabs, their panels and rows: every row reuses an existing real
// command token or shell action and its existing catalog label/glyph (no new
// command id, schema, minor or pending row). Both tabs belong to the drawing
// document-context set only; the Simplified Interface's fixed four-tab drawing
// set stays unchanged.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import {
  MECHANICAL_RIBBON_TABS,
  MECHANICAL_RIBBON_TABS_BY_KIND,
  MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND,
} from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_MENU } from '../src/domains/mechanical/menu.ts';
import {
  MECHANICAL_HELP_CATEGORIES,
  MECHANICAL_HELP_ENTRIES,
  mechanicalHelpEntryFor,
} from '../src/domains/mechanical/mechanical-help.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import {
  currentDrawingSymbolTool,
  resetDrawingSymbolToolStore,
} from '../src/domains/drawing/symbol-tool.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import type { RibbonItem, RibbonTab } from '../src/ribbon/ribbon-model.ts';

const MARKUP_TAB_ID = 'mechanical.markup';
const MARKUP_PANEL_ID = 'mechanical.markup.panel';
const LAYOUT_TAB_ID = 'mechanical.layout';
const LAYOUT_PANEL_ID = 'mechanical.layout.panel';

// [row id, command, labelKey, icon] — the exact existing command spellings that
// still dispatch bare/omitted-option commands. The Note and Symbol buttons are
// panel actions (listed in MARKUP_ACTIONS) because the panels own the required
// paper coordinates/text.
const MARKUP_COMMANDS = [
  ['mechanical.markup.revcloud', 'REVCLOUD', 'draw.kind.revcloud', 'polyline'],
  ['mechanical.markup.revcloud_properties', 'REVCLOUDPROPERTIES', 'draw.kind.revcloudproperties', 'properties'],
  ['mechanical.markup.smart_dimension', 'DRAWSMARTDIM', 'drawing.item.smart_dimension', 'dimlinear'],
  ['mechanical.markup.model_items', 'DRAWMODELITEMS', 'drawing.item.model_items', 'list'],
  ['mechanical.markup.center_mark', 'CENTERMARK', 'drawing.item.center_mark', 'circle'],
  ['mechanical.markup.center_line', 'CENTERLINE', 'drawing.item.center_line', 'line'],
] as const;

const LAYOUT_COMMANDS = [
  ['mechanical.layout.new_sheet', 'NEWSHEET', 'drawing.item.new_sheet', 'plus'],
  ['mechanical.layout.layout_list', 'LAYOUT LIST', 'draw.kind.layout', 'drawing'],
  ['mechanical.layout.bom', 'DRAWBOM', 'drawing.item.bom', 'table'],
  ['mechanical.layout.standard_3_view', 'DRAWVIEW STANDARD', 'mechanical.item.standard_3_view', 'viewTop'],
] as const;

// [row id, action, labelKey, icon] — existing shell actions only. The Note and
// Symbol buttons open the tray panels that own the typed placement payloads.
const MARKUP_ACTIONS = [
  ['mechanical.markup.symbols', SHELL_ACTIONS.drawingSymbols, 'drawing.panel.symbols', 'check'],
  ['mechanical.markup.note', SHELL_ACTIONS.drawingNote, 'draw.kind.drawnote', 'pencil'],
  ['mechanical.markup.balloon', SHELL_ACTIONS.drawingBalloon, 'draw.kind.balloon', 'circle'],
  ['mechanical.markup.balloon_stack', SHELL_ACTIONS.drawingBalloonStack, 'draw.kind.balloonstack', 'circle'],
  ['mechanical.markup.datum_feature', SHELL_ACTIONS.drawingDatumFeature, 'draw.kind.datumfeature', 'axes'],
  ['mechanical.markup.geom_tol', SHELL_ACTIONS.drawingGeomTol, 'draw.kind.geomtol', 'check'],
  ['mechanical.markup.surface_finish', SHELL_ACTIONS.drawingSurfaceFinish, 'draw.kind.surfacefinish', 'check'],
  ['mechanical.markup.hole_callout', SHELL_ACTIONS.drawingHoleCallout, 'draw.kind.holecallout', 'pencil'],
  ['mechanical.markup.weld_symbol', SHELL_ACTIONS.drawingWeldSymbol, 'drawing.item.weld_symbol', 'hatch'],
] as const;

const LAYOUT_ACTIONS = [
  ['mechanical.layout.drawing_tables', SHELL_ACTIONS.drawingTables, 'drawing.panel.tables', 'table'],
  ['mechanical.layout.view_palette', SHELL_ACTIONS.viewPalette, 'drawing.panel.view_palette', 'drawing'],
] as const;

const ACTION_ROWS = [...MARKUP_ACTIONS, ...LAYOUT_ACTIONS] as const;

const EXPLICIT_HINTS = [
  ['mechanical.markup.revcloud', 'draw.kind.revcloud.hint'],
  ['mechanical.markup.revcloud_properties', 'draw.kind.revcloudproperties.hint'],
  ['mechanical.markup.weld_symbol', 'drawing.item.weld_symbol.hint'],
  ['mechanical.markup.smart_dimension', 'drawing.item.smart_dimension.hint'],
  ['mechanical.markup.model_items', 'drawing.item.model_items.hint'],
  ['mechanical.layout.standard_3_view', 'mechanical.item.standard_3_view.hint'],
] as const;

function allPanels(tabs: readonly RibbonTab[]) {
  return tabs.flatMap(tab => [...tab.panels]);
}

function allItems(tabs: readonly RibbonTab[]): readonly RibbonItem[] {
  return allPanels(tabs).flatMap(panel => [...panel.items]);
}

function tabById(tabs: readonly RibbonTab[], id: string): RibbonTab {
  const tab = tabs.find(entry => entry.id === id);
  assert.ok(tab, `the ${id} tab exists`);
  return tab;
}

test('Markup and Layout are registered after Drawing and only shown in the drawing context', () => {
  assert.deepEqual(
    MECHANICAL_RIBBON_TABS.map(tab => tab.id),
    [
      'mechanical.features',
      'mechanical.sketch',
      'mechanical.assembly',
      'mechanical.drawing',
      'mechanical.markup',
      'mechanical.layout',
      'mechanical.evaluate',
      'mechanical.view',
      'mechanical.options',
    ],
    'the full nine-tab registration keeps Markup and Layout immediately after Drawing',
  );
  assert.deepEqual(
    MECHANICAL_RIBBON_TABS_BY_KIND.drawing.map(tab => tab.id),
    [
      'mechanical.drawing',
      'mechanical.markup',
      'mechanical.layout',
      'mechanical.sketch',
      'mechanical.evaluate',
      'mechanical.view',
      'mechanical.options',
    ],
    'the drawing CommandManager adds Markup and Layout after Drawing',
  );
  for (const kind of ['part', 'assembly'] as const) {
    const ids = MECHANICAL_RIBBON_TABS_BY_KIND[kind].map(tab => tab.id);
    assert.equal(ids.includes(MARKUP_TAB_ID), false, `${kind} hides the Markup tab`);
    assert.equal(ids.includes(LAYOUT_TAB_ID), false, `${kind} hides the Layout tab`);
  }
  const markup = tabById(MECHANICAL_RIBBON_TABS_BY_KIND.drawing, MARKUP_TAB_ID);
  const layout = tabById(MECHANICAL_RIBBON_TABS_BY_KIND.drawing, LAYOUT_TAB_ID);
  assert.equal(markup, tabById(MECHANICAL_RIBBON_TABS, MARKUP_TAB_ID), 'the drawing set reuses the registered Markup tab');
  assert.equal(layout, tabById(MECHANICAL_RIBBON_TABS, LAYOUT_TAB_ID), 'the drawing set reuses the registered Layout tab');
  const drawingSimplified = MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND.drawing.map(tab => tab.id);
  assert.deepEqual(
    drawingSimplified,
    [
      'mechanical.basic_drawing_tools',
      'mechanical.drawing',
      'mechanical.sketch',
      'mechanical.evaluate',
    ],
    'the Simplified Interface keeps its fixed four-tab drawing set',
  );
  assert.equal(drawingSimplified.includes(MARKUP_TAB_ID), false, 'Markup stays out of the simplified drawing set');
  assert.equal(drawingSimplified.includes(LAYOUT_TAB_ID), false, 'Layout stays out of the simplified drawing set');
});

test('the Markup and Layout tabs declare one panel each with real existing rows only', () => {
  const markupTab = tabById(MECHANICAL_RIBBON_TABS, MARKUP_TAB_ID);
  assert.equal(markupTab.labelKey, 'mechanical.tab.markup');
  assert.equal(markupTab.icon, 'pencil');
  assert.deepEqual(markupTab.panels.map(panel => panel.id), [MARKUP_PANEL_ID]);
  const markupPanel = markupTab.panels[0];
  assert.equal(markupPanel.titleKey, 'mechanical.panel.markup');
  assert.equal(markupPanel.items.length, MARKUP_COMMANDS.length + MARKUP_ACTIONS.length);

  const layoutTab = tabById(MECHANICAL_RIBBON_TABS, LAYOUT_TAB_ID);
  assert.equal(layoutTab.labelKey, 'mechanical.tab.layout');
  assert.equal(layoutTab.icon, 'layers');
  assert.deepEqual(layoutTab.panels.map(panel => panel.id), [LAYOUT_PANEL_ID]);
  const layoutPanel = layoutTab.panels[0];
  assert.equal(layoutPanel.titleKey, 'mechanical.panel.layout');
  assert.equal(layoutPanel.items.length, LAYOUT_COMMANDS.length + LAYOUT_ACTIONS.length);

  const markupItems = [...markupPanel.items];
  const layoutItems = [...layoutPanel.items];

  for (const [id, command, labelKey, icon] of MARKUP_COMMANDS) {
    const item = markupItems.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.command, command);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.icon, icon);
    assert.equal(item.action, undefined);
    assert.equal(item.pendingKey, undefined, `${id} is not pending`);
  }
  for (const [id, command, labelKey, icon] of LAYOUT_COMMANDS) {
    const item = layoutItems.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.command, command);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.icon, icon);
    assert.equal(item.action, undefined);
    assert.equal(item.pendingKey, undefined, `${id} is not pending`);
  }
  for (const [id, action, labelKey, icon] of MARKUP_ACTIONS) {
    const item = markupItems.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.action, action);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.icon, icon);
    assert.equal(item.command, undefined);
    assert.equal(item.pendingKey, undefined, `${id} is not pending`);
  }
  for (const [id, action, labelKey, icon] of LAYOUT_ACTIONS) {
    const item = layoutItems.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.action, action);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.icon, icon);
    assert.equal(item.command, undefined);
    assert.equal(item.pendingKey, undefined, `${id} is not pending`);
  }
  const all = [...markupItems, ...layoutItems];
  for (const [id, hintKey] of EXPLICIT_HINTS) {
    const item = all.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.hintKey, hintKey, `${id} keeps its existing hint key`);
  }
  for (const item of all) {
    const tokens = [item.command ?? null, item.action ?? null, item.standardView ?? null, item.viewPreset ?? null]
      .filter(value => value !== null);
    assert.equal(tokens.length, 1, `${item.id} carries exactly one dispatch token`);
    assert.equal(item.pendingKey, undefined, `${item.id} is never a pending row`);
  }
});

test('the Markup Note and Symbol buttons open the real tray panels instead of firing bare commands', () => {
  const markupTab = tabById(MECHANICAL_RIBBON_TABS, MARKUP_TAB_ID);
  const items = [...markupTab.panels[0].items];
  assert.equal(items.length, 15, 'the Markup panel keeps its fifteen rows');
  const commandRows = items.filter(item => typeof item.command === 'string');
  const actionRows = items.filter(item => typeof item.action === 'string');
  assert.deepEqual(
    commandRows.map(item => item.id),
    [
      'mechanical.markup.revcloud',
      'mechanical.markup.revcloud_properties',
      'mechanical.markup.smart_dimension',
      'mechanical.markup.model_items',
      'mechanical.markup.center_mark',
      'mechanical.markup.center_line',
    ],
    'only the six rows that can run bare keep a command token',
  );
  assert.equal(actionRows.length, 9, 'the Symbols row plus Note and the seven symbol tools are actions');
  const expected = [
    ['mechanical.markup.symbols', SHELL_ACTIONS.drawingSymbols, 'drawing.panel.symbols', 'check'],
    ['mechanical.markup.note', SHELL_ACTIONS.drawingNote, 'draw.kind.drawnote', 'pencil'],
    ['mechanical.markup.balloon', SHELL_ACTIONS.drawingBalloon, 'draw.kind.balloon', 'circle'],
    ['mechanical.markup.balloon_stack', SHELL_ACTIONS.drawingBalloonStack, 'draw.kind.balloonstack', 'circle'],
    ['mechanical.markup.datum_feature', SHELL_ACTIONS.drawingDatumFeature, 'draw.kind.datumfeature', 'axes'],
    ['mechanical.markup.geom_tol', SHELL_ACTIONS.drawingGeomTol, 'draw.kind.geomtol', 'check'],
    ['mechanical.markup.surface_finish', SHELL_ACTIONS.drawingSurfaceFinish, 'draw.kind.surfacefinish', 'check'],
    ['mechanical.markup.hole_callout', SHELL_ACTIONS.drawingHoleCallout, 'draw.kind.holecallout', 'pencil'],
    ['mechanical.markup.weld_symbol', SHELL_ACTIONS.drawingWeldSymbol, 'drawing.item.weld_symbol', 'hatch'],
  ] as const;
  for (const [id, action, labelKey, icon] of expected) {
    const item = items.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.action, action, `${id} opens its tray panel`);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.icon, icon);
    assert.equal(item.command, undefined, `${id} fires no value-less command`);
    assert.equal(item.pendingKey, undefined, `${id} is not pending`);
  }
  assert.equal(
    items.find(item => item.id === 'mechanical.markup.weld_symbol')?.hintKey,
    'drawing.item.weld_symbol.hint',
    'the weld-symbol action keeps its existing hint',
  );
  assert.equal(
    items.find(item => item.id === 'mechanical.markup.note')?.hintKey,
    undefined,
    'the Note action adds no new i18n key',
  );
  assert.equal(
    new Set(items.map(item => item.id)).size,
    items.length,
    'the Markup row ids stay unique',
  );

  assert.equal(SHELL_ACTIONS.drawingNote, 'drawingNote');
  assert.equal(SHELL_ACTIONS.drawingSymbols, 'drawingSymbols');
  assert.equal(SHELL_ACTIONS.drawingBalloon, 'drawingBalloon');
  assert.equal(SHELL_ACTIONS.drawingBalloonStack, 'drawingBalloonStack');
  assert.equal(SHELL_ACTIONS.drawingDatumFeature, 'drawingDatumFeature');
  assert.equal(SHELL_ACTIONS.drawingGeomTol, 'drawingGeomTol');
  assert.equal(SHELL_ACTIONS.drawingSurfaceFinish, 'drawingSurfaceFinish');
  assert.equal(SHELL_ACTIONS.drawingHoleCallout, 'drawingHoleCallout');
  assert.equal(SHELL_ACTIONS.drawingWeldSymbol, 'drawingWeldSymbol');
  assert.equal(typeof PANEL_ACTIONS.drawingNote, 'function');
  assert.equal(typeof PANEL_ACTIONS.drawingSymbols, 'function');
  for (const token of [
    'drawingBalloon',
    'drawingBalloonStack',
    'drawingDatumFeature',
    'drawingGeomTol',
    'drawingSurfaceFinish',
    'drawingHoleCallout',
    'drawingWeldSymbol',
  ] as const) {
    assert.equal(typeof PANEL_ACTIONS[token], 'function', `${token} has a panel action`);
  }
  const notePanel = MECHANICAL_TRAY.find(panel => panel.id === 'drawing.note_panel');
  assert.ok(notePanel, 'the Note tray panel exists');
  assert.equal(notePanel.kind, 'drawingNote');
  assert.equal(notePanel.titleKey, 'drawing.panel.note');
  const symbolsPanel = MECHANICAL_TRAY.find(panel => panel.id === 'drawing.symbols');
  assert.ok(symbolsPanel, 'the Symbols tray panel exists');
  assert.equal(symbolsPanel.kind, 'drawingSymbols');
  assert.equal(symbolsPanel.titleKey, 'drawing.panel.symbols');

  resetDomainStore();
  PANEL_ACTIONS.drawingNote();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.note_panel');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
  PANEL_ACTIONS.drawingSymbols();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.symbols');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  assert.equal(currentDrawingSymbolTool(), null, 'the general Symbols button shows all seven tool sections');
  for (const [token, tool] of [
    ['drawingBalloon', 'balloon'],
    ['drawingBalloonStack', 'balloon_stack'],
    ['drawingDatumFeature', 'datum_feature'],
    ['drawingGeomTol', 'geom_tol'],
    ['drawingSurfaceFinish', 'surface_finish'],
    ['drawingHoleCallout', 'hole_callout'],
    ['drawingWeldSymbol', 'weld_symbol'],
  ] as const) {
    resetDomainStore();
    resetDrawingSymbolToolStore();
    PANEL_ACTIONS[token]();
    assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.symbols', `${token} focuses the Symbols panel`);
    assert.equal(domainStoreSnapshot().trayHidden, false, `${token} shows the tray`);
    assert.equal(currentDrawingSymbolTool(), tool, `${token} requests its own tool section`);
  }
  resetDomainStore();
  resetDrawingSymbolToolStore();
  PANEL_ACTIONS.drawingSymbols();
  assert.equal(currentDrawingSymbolTool(), null, 'the general Symbols button clears a previous tool filter');
  resetDomainStore();
});

test('every Markup and Layout command is a real mechanical-admitted command and the rows are unique', () => {
  const known = new Set(COMMAND_CATALOG.map(entry => entry.id));
  const additions = [...MARKUP_COMMANDS, ...LAYOUT_COMMANDS];
  for (const [id, command] of additions) {
    const base = command.split(/\s+/)[0];
    assert.ok(known.has(command) || known.has(base), `${id}: ${command} is a real catalog command`);
    const owners = commandOwnerDomains(command);
    assert.ok(
      owners.length === 0 || owners.includes('mechanical'),
      `${id}: ${command} is admitted in the mechanical domain`,
    );
    assert.equal(commandAllowedInDomain(command, 'mechanical'), true, `${id}: ${command} admits in mechanical`);
  }
  for (const [id, command] of [
    ['DRAWNOTE', 'DRAWNOTE'],
    ['BALLOON', 'BALLOON'],
    ['DATUMFEATURE', 'DATUMFEATURE'],
    ['GEOMTOL', 'GEOMTOL'],
    ['SURFACEFINISH', 'SURFACEFINISH'],
    ['HOLECALLOUT', 'HOLECALLOUT'],
    ['NEWSHEET', 'NEWSHEET'],
    ['DRAWBOM', 'DRAWBOM'],
    ['WELDSYMBOL', 'WELDSYMBOL'],
    ['DRAWSMARTDIM', 'DRAWSMARTDIM'],
    ['DRAWMODELITEMS', 'DRAWMODELITEMS'],
    ['DRAWVIEW STANDARD', 'DRAWVIEW STANDARD'],
  ] as const) {
    assert.deepEqual([...commandOwnerDomains(command)], ['mechanical'], `${id} stays mechanical-owned`);
  }
  for (const command of [
    'CENTERMARK', 'CENTERLINE', 'LAYOUT LIST', 'REVCLOUD', 'REVCLOUDPROPERTIES',
  ]) {
    assert.equal(commandAllowedInDomain(command, 'mechanical'), true, `${command} admits in mechanical`);
    const base = command.split(/\s+/)[0];
    assert.equal(commandOwnerDomains(base).includes('mechanical'), false, `${base} stays shared base`);
  }

  // Quick saved tokens: the actual command rows pass the shared frontend
  // admission with an open document (no host call is made here).
  const status = {
    documentLabel: 'fixture.dwg',
    entityCount: 3,
    loading: false,
    canOpen: true,
    canNew: true,
    canSave: true,
    canPlot: true,
    canFit: true,
    selection: { count: 1 },
  };
  setCommandCatalog(HOST_NAMES);
  try {
    for (const [, command] of additions) {
      const admitted = admitCommandText(command, { status, domain: 'mechanical' });
      assert.equal(admitted.kind, 'admitted', `${command} passes frontend admission`);
      assert.equal(admitted.reasonKey, null, `${command} has no refusal reason`);
    }
  } finally {
    setCommandCatalog(HOST_NAMES);
  }

  const ribbonsAndMenu = [...MECHANICAL_RIBBON_TABS, ...MECHANICAL_MENU];
  const tabIds = ribbonsAndMenu.map(tab => tab.id);
  assert.equal(new Set(tabIds).size, tabIds.length, 'tab ids are unique across the ribbon and menu');
  for (const [label, tabs] of [
    ['ribbon', MECHANICAL_RIBBON_TABS],
    ['menu', MECHANICAL_MENU],
  ] as const) {
    const panelIds = allPanels(tabs).map(panel => panel.id);
    assert.equal(new Set(panelIds).size, panelIds.length, `${label} panel ids are unique`);
    const singleRowIds = allItems(tabs).map(item => item.id);
    assert.equal(new Set(singleRowIds).size, singleRowIds.length, `${label} row ids are unique`);
  }
  const rowIds = allItems(ribbonsAndMenu).map(item => item.id);
  const simplifiedIds = (['part', 'assembly', 'drawing'] as const)
    .flatMap(kind => MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND[kind])
    .flatMap(tab => tab.panels)
    .flatMap(panel => panel.items)
    .map(item => item.id);
  const additionIds = new Set(additions.map(([id]) => id));
  const otherIds = new Set([...rowIds.filter(id => !additionIds.has(id)), ...simplifiedIds]);
  for (const [id] of additions) {
    assert.equal(otherIds.has(id), false, `${id} does not collide with any existing row id`);
  }
});

test('the new tab and panel titles resolve in both catalogs with the official copy', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  assert.equal(en['mechanical.tab.markup'], 'Markup');
  assert.equal(en['mechanical.tab.layout'], 'Layout');
  assert.equal(en['mechanical.panel.markup'], 'Markup');
  assert.equal(en['mechanical.panel.layout'], 'Layout');
  assert.equal(zh['mechanical.tab.markup'], '标记');
  assert.equal(zh['mechanical.tab.layout'], '布局');
  assert.equal(zh['mechanical.panel.markup'], '标记');
  assert.equal(zh['mechanical.panel.layout'], '布局');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'both catalogs keep the same key set');

  const tabs = [tabById(MECHANICAL_RIBBON_TABS, MARKUP_TAB_ID), tabById(MECHANICAL_RIBBON_TABS, LAYOUT_TAB_ID)];
  const keys = new Set<string>();
  for (const tab of tabs) {
    keys.add(tab.labelKey);
    for (const panel of tab.panels) {
      keys.add(panel.titleKey);
      for (const item of panel.items) {
        keys.add(item.labelKey);
        if (item.hintKey) keys.add(item.hintKey);
      }
    }
  }
  for (const locale of [zh, en]) {
    for (const key of keys) {
      assert.equal(typeof locale[key], 'string', `missing ${key}`);
      assert.ok(locale[key].trim().length > 0, `${key} is empty`);
    }
  }
});

test('the Help Center lists both new tab categories and the new real rows', () => {
  const categoryIds = MECHANICAL_HELP_CATEGORIES.map(category => category.id);
  assert.ok(categoryIds.includes('mechanical.tab.markup'), 'the Markup category exists');
  assert.ok(categoryIds.includes('mechanical.tab.layout'), 'the Layout category exists');
  const expected = [
    ['REVCLOUD', 'mechanical.markup.revcloud', 'mechanical.tab.markup'],
    ['REVCLOUDPROPERTIES', 'mechanical.markup.revcloud_properties', 'mechanical.tab.markup'],
    ['LAYOUT LIST', 'mechanical.layout.layout_list', 'mechanical.tab.layout'],
  ] as const;
  for (const [command, id, category] of expected) {
    const entry = MECHANICAL_HELP_ENTRIES.find(row => row.kind === 'command' && row.command === command);
    assert.ok(entry, `${command} is a Help Center row`);
    assert.equal(entry.id, id, `${command} keeps its first ribbon row id`);
    assert.equal(entry.category, category, `${command} names its new source tab`);
  }
  // The Note and Symbol buttons now open their tray panels, so the Help Center
  // carries actions (not value-less commands) for them.
  for (const [action, id, category, labelKey, hintKey] of [
    [
      SHELL_ACTIONS.drawingSymbols, 'mechanical.drawing_symbols', 'mechanical.tab.drawing',
      'drawing.panel.symbols', 'drawing.panel.symbols.hint',
    ],
    [
      SHELL_ACTIONS.drawingNote, 'mechanical.drawing_note', 'mechanical.tab.drawing',
      'draw.kind.drawnote', 'draw.kind.drawnote.hint',
    ],
    [
      SHELL_ACTIONS.drawingBalloon, 'mechanical.drawing_balloon', 'mechanical.tab.drawing',
      'draw.kind.balloon', 'draw.kind.balloon.hint',
    ],
    [
      SHELL_ACTIONS.drawingBalloonStack, 'mechanical.drawing_balloon_stack', 'mechanical.tab.drawing',
      'draw.kind.balloonstack', 'draw.kind.balloonstack.hint',
    ],
    [
      SHELL_ACTIONS.drawingDatumFeature, 'mechanical.drawing_datum_feature', 'mechanical.tab.drawing',
      'draw.kind.datumfeature', 'draw.kind.datumfeature.hint',
    ],
    [
      SHELL_ACTIONS.drawingGeomTol, 'mechanical.drawing_geom_tol', 'mechanical.tab.drawing',
      'draw.kind.geomtol', 'draw.kind.geomtol.hint',
    ],
    [
      SHELL_ACTIONS.drawingSurfaceFinish, 'mechanical.drawing_surface_finish', 'mechanical.tab.drawing',
      'draw.kind.surfacefinish', 'draw.kind.surfacefinish.hint',
    ],
    [
      SHELL_ACTIONS.drawingHoleCallout, 'mechanical.drawing_hole_callout', 'mechanical.tab.drawing',
      'draw.kind.holecallout', 'draw.kind.holecallout.hint',
    ],
    [
      SHELL_ACTIONS.drawingWeldSymbol, 'mechanical.drawing_weld_symbol', 'mechanical.tab.drawing',
      'drawing.item.weld_symbol', 'drawing.item.weld_symbol.hint',
    ],
  ] as const) {
    const entry = mechanicalHelpEntryFor('action', action);
    assert.ok(entry && entry.kind === 'action', `${action} is a Help Center action row`);
    assert.equal(entry.id, id, `${action} keeps its first ribbon row id`);
    assert.equal(entry.category, category, `${action} names its source tab`);
    assert.equal(entry.labelKey, labelKey);
    assert.equal(entry.hintKey, hintKey, `${action} keeps its naming fallback candidate`);
  }
  for (const command of [
    'DRAWNOTE', 'BALLOON', 'DATUMFEATURE', 'GEOMTOL', 'SURFACEFINISH', 'HOLECALLOUT',
  ] as const) {
    assert.equal(
      mechanicalHelpEntryFor('command', command),
      null,
      `${command} is no longer a ribbon command row`,
    );
  }
  const weld = mechanicalHelpEntryFor('command', 'WELDSYMBOL');
  assert.ok(weld && weld.kind === 'command', 'the Drawing BOM weld-symbol row still dispatches WELDSYMBOL');
  assert.equal(weld.id, 'mechanical.weld_symbol', 'the first WELDSYMBOL row stays in the Drawing tab');
  assert.equal(weld.category, 'mechanical.tab.drawing');
  assert.equal(weld.hintKey, 'drawing.item.weld_symbol.hint');
  for (const [, command] of [...MARKUP_COMMANDS, ...LAYOUT_COMMANDS]) {
    assert.ok(
      MECHANICAL_HELP_ENTRIES.some(row => row.kind === 'command' && row.command === command),
      `${command} is listed in the Help Center`,
    );
  }
  for (const [, action] of ACTION_ROWS) {
    assert.ok(
      MECHANICAL_HELP_ENTRIES.some(row => row.kind === 'action' && row.action === action),
      `${action} is listed in the Help Center`,
    );
  }
});

test('the Markup revision-cloud rows reuse the shared-base commands and their real gating', () => {
  const markupTab = tabById(MECHANICAL_RIBBON_TABS, MARKUP_TAB_ID);
  const items = [...markupTab.panels[0].items];
  const expected = [
    [
      'mechanical.markup.revcloud', 'REVCLOUD', 'draw.kind.revcloud', 'polyline',
      'draw.kind.revcloud.hint',
    ],
    [
      'mechanical.markup.revcloud_properties', 'REVCLOUDPROPERTIES',
      'draw.kind.revcloudproperties', 'properties', 'draw.kind.revcloudproperties.hint',
    ],
  ] as const;
  for (const [id, command, labelKey, icon, hintKey] of expected) {
    const item = items.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.command, command);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.icon, icon);
    assert.equal(item.hintKey, hintKey, `${id} carries its existing catalog hint`);
    assert.equal(item.action, undefined);
    assert.equal(item.pendingKey, undefined, `${id} is not pending`);
    assert.equal(item.standardView, undefined);
    assert.equal(item.viewPreset, undefined);
    assert.equal(
      commandOwnerDomains(command).length,
      0,
      `${command} stays a shared base command (no domain owner)`,
    );
    assert.equal(commandAllowedInDomain(command, 'mechanical'), true);
    const catalogEntry = COMMAND_CATALOG.find(entry => entry.id === command);
    assert.ok(catalogEntry, `${command} has its existing catalog entry`);
    assert.equal(catalogEntry.labelKey, labelKey);
    assert.equal(catalogEntry.icon, icon);
    const help = MECHANICAL_HELP_ENTRIES.find(row => row.kind === 'command' && row.command === command);
    assert.ok(help, `${command} is a Help Center row`);
    assert.equal(help.id, id, `${command} keeps its first ribbon row id`);
    assert.equal(help.category, 'mechanical.tab.markup');
    assert.equal(help.hintKey, hintKey);
  }
  assert.equal(new Set(items.map(item => item.id)).size, items.length, 'the Markup row ids stay unique');

  const base = {
    documentLabel: 'fixture.dwg',
    entityCount: 3,
    loading: false,
    canOpen: true,
    canNew: true,
    canSave: true,
    canPlot: true,
    canFit: true,
    selection: { count: 1 },
  };
  const status = (selectionCount: number, documentLabel: string | null) => ({
    ...base,
    documentLabel,
    selection: { count: selectionCount },
  });
  setCommandCatalog(HOST_NAMES);
  try {
    // Bare REVCLOUD rewrites exactly one selected object; the coordinate
    // construction forms relax only that count check and still need a document.
    assert.equal(
      admitCommandText('REVCLOUD', { status: status(1, 'fixture.dwg'), domain: 'mechanical' }).kind,
      'admitted',
    );
    const noSelection = admitCommandText('REVCLOUD', {
      status: status(0, 'fixture.dwg'),
      domain: 'mechanical',
    });
    assert.equal(noSelection.kind, 'unavailable');
    assert.equal(noSelection.reasonKey, 'draw.kind.revcloud.hint');
    assert.equal(
      admitCommandText('REVCLOUD RECT 0,0 10,10', {
        status: status(0, 'fixture.dwg'),
        domain: 'mechanical',
      }).kind,
      'admitted',
    );
    // REVCLOUDPROPERTIES reports bare and accepts one positive length.
    assert.equal(
      admitCommandText('REVCLOUDPROPERTIES', {
        status: status(0, 'fixture.dwg'),
        domain: 'mechanical',
      }).kind,
      'admitted',
    );
    assert.equal(
      admitCommandText('REVCLOUDPROPERTIES 20', {
        status: status(0, 'fixture.dwg'),
        domain: 'mechanical',
      }).kind,
      'admitted',
    );
    const badLength = admitCommandText('REVCLOUDPROPERTIES abc', {
      status: status(0, 'fixture.dwg'),
      domain: 'mechanical',
    });
    assert.equal(badLength.kind, 'unsupported');
    assert.equal(badLength.reasonKey, 'command.unsupported');
    const noDocument = admitCommandText('REVCLOUDPROPERTIES', {
      status: status(0, null),
      domain: 'mechanical',
    });
    assert.equal(noDocument.kind, 'unavailable');
    assert.equal(noDocument.reasonKey, 'plot.no_document');
  } finally {
    setCommandCatalog(HOST_NAMES);
  }
});
