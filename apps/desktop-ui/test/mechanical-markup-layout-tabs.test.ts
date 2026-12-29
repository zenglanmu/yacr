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
import { ACTION_ROWS, EXPLICIT_HINTS, LAYOUT_ACTIONS, LAYOUT_COMMANDS, LAYOUT_PANEL_ID, LAYOUT_TAB_ID, MARKUP_ACTIONS, MARKUP_COMMANDS, MARKUP_PANEL_ID, MARKUP_TAB_ID, allItems, allPanels, tabById } from "./registered-after.ts";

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
