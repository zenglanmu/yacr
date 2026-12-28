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
} from '../src/domains/mechanical/mechanical-help.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import type { RibbonItem, RibbonTab } from '../src/ribbon/ribbon-model.ts';

const MARKUP_TAB_ID = 'mechanical.markup';
const MARKUP_PANEL_ID = 'mechanical.markup.panel';
const LAYOUT_TAB_ID = 'mechanical.layout';
const LAYOUT_PANEL_ID = 'mechanical.layout.panel';

// [row id, command, labelKey, icon] — the exact existing command spellings.
const MARKUP_COMMANDS = [
  ['mechanical.markup.revcloud', 'REVCLOUD', 'draw.kind.revcloud', 'polyline'],
  ['mechanical.markup.revcloud_properties', 'REVCLOUDPROPERTIES', 'draw.kind.revcloudproperties', 'properties'],
  ['mechanical.markup.note', 'DRAWNOTE', 'draw.kind.drawnote', 'pencil'],
  ['mechanical.markup.balloon', 'BALLOON', 'draw.kind.balloon', 'circle'],
  ['mechanical.markup.datum_feature', 'DATUMFEATURE', 'draw.kind.datumfeature', 'axes'],
  ['mechanical.markup.geom_tol', 'GEOMTOL', 'draw.kind.geomtol', 'check'],
  ['mechanical.markup.surface_finish', 'SURFACEFINISH', 'draw.kind.surfacefinish', 'check'],
  ['mechanical.markup.hole_callout', 'HOLECALLOUT', 'draw.kind.holecallout', 'pencil'],
  ['mechanical.markup.weld_symbol', 'WELDSYMBOL', 'drawing.item.weld_symbol', 'hatch'],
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

// [row id, action, labelKey, icon] — existing shell actions only.
const ACTION_ROWS = [
  ['mechanical.markup.symbols', SHELL_ACTIONS.drawingSymbols, 'drawing.panel.symbols', 'check'],
  ['mechanical.layout.drawing_tables', SHELL_ACTIONS.drawingTables, 'drawing.panel.tables', 'table'],
  ['mechanical.layout.view_palette', SHELL_ACTIONS.viewPalette, 'drawing.panel.view_palette', 'drawing'],
] as const;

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
  assert.equal(markupPanel.items.length, MARKUP_COMMANDS.length + 1);

  const layoutTab = tabById(MECHANICAL_RIBBON_TABS, LAYOUT_TAB_ID);
  assert.equal(layoutTab.labelKey, 'mechanical.tab.layout');
  assert.equal(layoutTab.icon, 'layers');
  assert.deepEqual(layoutTab.panels.map(panel => panel.id), [LAYOUT_PANEL_ID]);
  const layoutPanel = layoutTab.panels[0];
  assert.equal(layoutPanel.titleKey, 'mechanical.panel.layout');
  assert.equal(layoutPanel.items.length, LAYOUT_COMMANDS.length + 2);

  const markupItems = [...markupPanel.items];
  const layoutItems = [...layoutPanel.items];
  const symbols = markupItems.find(item => item.id === 'mechanical.markup.symbols');
  assert.ok(symbols, 'the Symbols panel row exists');
  assert.equal(symbols.action, SHELL_ACTIONS.drawingSymbols);
  assert.equal(symbols.labelKey, 'drawing.panel.symbols');
  assert.equal(symbols.icon, 'check');
  assert.equal(symbols.command, undefined);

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
  for (const [id, action, labelKey, icon] of ACTION_ROWS.filter(row => row[0].startsWith('mechanical.layout.'))) {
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
    ['DRAWNOTE', 'mechanical.markup.note', 'mechanical.tab.markup'],
    ['BALLOON', 'mechanical.markup.balloon', 'mechanical.tab.markup'],
    ['DATUMFEATURE', 'mechanical.markup.datum_feature', 'mechanical.tab.markup'],
    ['GEOMTOL', 'mechanical.markup.geom_tol', 'mechanical.tab.markup'],
    ['SURFACEFINISH', 'mechanical.markup.surface_finish', 'mechanical.tab.markup'],
    ['HOLECALLOUT', 'mechanical.markup.hole_callout', 'mechanical.tab.markup'],
    ['LAYOUT LIST', 'mechanical.layout.layout_list', 'mechanical.tab.layout'],
  ] as const;
  for (const [command, id, category] of expected) {
    const entry = MECHANICAL_HELP_ENTRIES.find(row => row.kind === 'command' && row.command === command);
    assert.ok(entry, `${command} is a Help Center row`);
    assert.equal(entry.id, id, `${command} keeps its first ribbon row id`);
    assert.equal(entry.category, category, `${command} names its new source tab`);
  }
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
