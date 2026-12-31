// Drawing-tab Annotation panel paper annotation and symbol buttons (rounds 292-293).
//
// The Drawing tab's Annotation panel carries the paper Note tool, the part
// Balloon tool and the five remaining symbol tools (datum feature, geometric
// tolerance, surface finish, hole callout, weld symbol) next to the general
// Symbols row. The Note row opens the existing Note tray panel (which owns the
// paper coordinates/text/border and dispatches `DRAWNOTE`); the six symbol
// rows open the existing Symbols tray panel filtered to their own tool section
// (which owns the paper coordinates/text/type and dispatches the real typed
// command). Every row reuses the Markup rows' shell action tokens and catalog
// label/glyph; the weld row keeps its existing catalog hint (no new command
// id, i18n key, schema, minor, backend or pending row).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import {
  currentDrawingSymbolTool,
  resetDrawingSymbolToolStore,
} from '../src/domains/drawing/symbol-tool.ts';
import {
  MECHANICAL_HELP_ENTRIES,
  mechanicalHelpEntryFor,
} from '../src/domains/mechanical/mechanical-help.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import type { RibbonItem } from '../src/ribbon/ribbon-model.ts';

const ANNOTATE_ROW_IDS = [
  'mechanical.dimlinear',
  'mechanical.dimaligned',
  'mechanical.dimradius',
  'mechanical.text',
  'mechanical.mtext',
  'mechanical.qleader',
  'mechanical.drawing_smart_dimension',
  'mechanical.model_items',
  'mechanical.center_mark',
  'mechanical.center_line',
  'mechanical.drawing_note',
  'mechanical.drawing_balloon',
  'mechanical.drawing_balloon_stack',
  'mechanical.drawing_datum_feature',
  'mechanical.drawing_geom_tol',
  'mechanical.drawing_surface_finish',
  'mechanical.drawing_hole_callout',
  'mechanical.drawing_weld_symbol',
  'mechanical.drawing_symbols',
];

function annotatePanel() {
  const tab = MECHANICAL_RIBBON_TABS.find(entry => entry.id === 'mechanical.drawing');
  assert.ok(tab, 'the Drawing tab exists');
  const panel = tab.panels.find(entry => entry.id === 'mechanical.drawing.annotate');
  assert.ok(panel, 'the Drawing Annotation panel exists');
  return panel;
}

test('the Drawing Annotation panel carries the Note and six symbol action rows', () => {
  const panel = annotatePanel();
  const items: readonly RibbonItem[] = panel.items;
  assert.deepEqual(
    items.map(item => item.id),
    ANNOTATE_ROW_IDS,
    'Note, Balloon and the five symbol rows sit after the centre line and before the general Symbols row',
  );
  assert.equal(items.length, 19, 'the Annotation panel has nineteen rows');
  assert.equal(
    new Set(items.map(item => item.id)).size,
    items.length,
    'the Annotation row ids are unique',
  );
  const actionRows = items.filter(item => typeof item.action === 'string');
  assert.deepEqual(
    actionRows.map(item => item.id),
    [
      'mechanical.drawing_note',
      'mechanical.drawing_balloon',
      'mechanical.drawing_balloon_stack',
      'mechanical.drawing_datum_feature',
      'mechanical.drawing_geom_tol',
      'mechanical.drawing_surface_finish',
      'mechanical.drawing_hole_callout',
      'mechanical.drawing_weld_symbol',
      'mechanical.drawing_symbols',
    ],
    'only Note, the six symbol tool rows and the general Symbols row carry shell actions',
  );
  assert.equal(actionRows.length, 9, 'the panel carries nine action rows (3 + 6)');
  const commands = items.filter(item => typeof item.command === 'string');
  assert.equal(commands.length, 10, 'the ten existing command rows keep their command tokens');

  const expected = [
    ['mechanical.drawing_note', SHELL_ACTIONS.drawingNote, 'draw.kind.drawnote', 'pencil', undefined],
    ['mechanical.drawing_balloon', SHELL_ACTIONS.drawingBalloon, 'draw.kind.balloon', 'circle', undefined],
    ['mechanical.drawing_balloon_stack', SHELL_ACTIONS.drawingBalloonStack, 'draw.kind.balloonstack', 'circle', undefined],
    ['mechanical.drawing_datum_feature', SHELL_ACTIONS.drawingDatumFeature, 'draw.kind.datumfeature', 'axes', undefined],
    ['mechanical.drawing_geom_tol', SHELL_ACTIONS.drawingGeomTol, 'draw.kind.geomtol', 'check', undefined],
    ['mechanical.drawing_surface_finish', SHELL_ACTIONS.drawingSurfaceFinish, 'draw.kind.surfacefinish', 'check', undefined],
    ['mechanical.drawing_hole_callout', SHELL_ACTIONS.drawingHoleCallout, 'draw.kind.holecallout', 'pencil', undefined],
    ['mechanical.drawing_weld_symbol', SHELL_ACTIONS.drawingWeldSymbol, 'drawing.item.weld_symbol', 'hatch', 'drawing.item.weld_symbol.hint'],
  ] as const;
  for (const [id, action, labelKey, icon, hintKey] of expected) {
    const item = items.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.action, action, `${id} opens its tray panel`);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.icon, icon);
    assert.equal(item.command, undefined, `${id} fires no value-less command`);
    assert.equal(item.pendingKey, undefined, `${id} is a real tool, not pending`);
    assert.equal(item.hintKey, hintKey, `${id} keeps the Markup row hint policy`);
  }

  const symbols = items.find(entry => entry.id === 'mechanical.drawing_symbols');
  assert.ok(symbols, 'the general Symbols row stays');
  assert.equal(symbols.action, SHELL_ACTIONS.drawingSymbols);
  assert.equal(symbols.labelKey, 'drawing.panel.symbols');
  assert.equal(symbols.icon, 'check');
  assert.equal(symbols.command, undefined);
  assert.equal(symbols.pendingKey, undefined);
});

test('the shell and panel actions focus the existing Note and Symbols panels', () => {
  assert.equal(SHELL_ACTIONS.drawingNote, 'drawingNote');
  assert.equal(SHELL_ACTIONS.drawingBalloon, 'drawingBalloon');
  assert.equal(SHELL_ACTIONS.drawingBalloonStack, 'drawingBalloonStack');
  assert.equal(SHELL_ACTIONS.drawingDatumFeature, 'drawingDatumFeature');
  assert.equal(SHELL_ACTIONS.drawingGeomTol, 'drawingGeomTol');
  assert.equal(SHELL_ACTIONS.drawingSurfaceFinish, 'drawingSurfaceFinish');
  assert.equal(SHELL_ACTIONS.drawingHoleCallout, 'drawingHoleCallout');
  assert.equal(SHELL_ACTIONS.drawingWeldSymbol, 'drawingWeldSymbol');
  assert.equal(typeof PANEL_ACTIONS.drawingNote, 'function');
  assert.equal(typeof PANEL_ACTIONS.drawingBalloon, 'function');
  assert.equal(typeof PANEL_ACTIONS.drawingBalloonStack, 'function');
  for (const token of [
    'drawingDatumFeature',
    'drawingGeomTol',
    'drawingSurfaceFinish',
    'drawingHoleCallout',
    'drawingWeldSymbol',
  ] as const) {
    assert.equal(typeof PANEL_ACTIONS[token], 'function', `${token} is a panel action`);
  }

  resetDomainStore();
  resetDrawingSymbolToolStore();
  PANEL_ACTIONS.drawingNote();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.note_panel');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  assert.equal(
    currentDrawingSymbolTool(),
    null,
    'the Note action never touches the symbol tool filter',
  );

  resetDomainStore();
  resetDrawingSymbolToolStore();
  PANEL_ACTIONS.drawingBalloon();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.symbols');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  assert.equal(
    currentDrawingSymbolTool(),
    'balloon',
    'the Balloon action requests the balloon tool section',
  );

  for (const [token, tool] of [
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
    assert.equal(
      domainStoreSnapshot().focusedPanel,
      'drawing.symbols',
      `${token} opens the Symbols panel`,
    );
    assert.equal(domainStoreSnapshot().trayHidden, false, `${token} shows the tray`);
    assert.equal(currentDrawingSymbolTool(), tool, `${token} requests the ${tool} tool section`);
  }
  resetDomainStore();
  resetDrawingSymbolToolStore();
});

test('the Note and Symbols tray panels keep their real dispatch funnels', async () => {
  const note = MECHANICAL_TRAY.find(panel => panel.id === 'drawing.note_panel');
  assert.ok(note, 'the Note tray panel exists');
  assert.equal(note.kind, 'drawingNote');
  assert.equal(note.titleKey, 'drawing.panel.note');
  const symbols = MECHANICAL_TRAY.find(panel => panel.id === 'drawing.symbols');
  assert.ok(symbols, 'the Symbols tray panel exists');
  assert.equal(symbols.kind, 'drawingSymbols');
  assert.equal(symbols.titleKey, 'drawing.panel.symbols');

  const notePanel = await readModule('domains/drawing/NotePanel.tsx');
  assert.ok(notePanel.includes('drawNoteCommand('), 'the Note panel builds DRAWNOTE');
  assert.ok(notePanel.includes("invoke('cad_command'"), 'the Note panel submits through the shared funnel');
  const noteBuilder = await readModule('domains/drawing/note.ts');
  assert.ok(noteBuilder.includes('DRAWNOTE'), 'the Note builder keeps the DRAWNOTE token');

  const symbolsPanel = await readModule('domains/drawing/SymbolsPanel.tsx');
  assert.ok(symbolsPanel.includes('balloonCommand('), 'the Symbols panel builds BALLOON');
  assert.ok(symbolsPanel.includes("invoke('cad_command'"), 'the Symbols panel submits through the shared funnel');
  assert.ok(
    symbolsPanel.includes('data-symbol-tool="balloon"'),
    'the Symbols panel keeps its balloon tool section',
  );
  const symbolsBuilder = await readModule('domains/drawing/symbols.ts');
  assert.ok(symbolsBuilder.includes('BALLOON'), 'the Symbols builder keeps the BALLOON token');
});

test('the Help Center first occurrences move to the Drawing tab action rows', async () => {
  const note = mechanicalHelpEntryFor('action', SHELL_ACTIONS.drawingNote);
  assert.ok(note && note.kind === 'action', 'drawingNote is a Help action row');
  assert.equal(note.id, 'mechanical.drawing_note');
  assert.equal(note.category, 'mechanical.tab.drawing');
  assert.equal(note.labelKey, 'draw.kind.drawnote');
  assert.equal(note.icon, 'pencil');
  assert.equal(note.hintKey, 'draw.kind.drawnote.hint');

  const balloon = mechanicalHelpEntryFor('action', SHELL_ACTIONS.drawingBalloon);
  assert.ok(balloon && balloon.kind === 'action', 'drawingBalloon is a Help action row');
  assert.equal(balloon.id, 'mechanical.drawing_balloon');
  assert.equal(balloon.category, 'mechanical.tab.drawing');
  assert.equal(balloon.labelKey, 'draw.kind.balloon');
  assert.equal(balloon.icon, 'circle');
  assert.equal(balloon.hintKey, 'draw.kind.balloon.hint');

  const stack = mechanicalHelpEntryFor('action', SHELL_ACTIONS.drawingBalloonStack);
  assert.ok(stack && stack.kind === 'action', 'drawingBalloonStack is a Help action row');
  assert.equal(stack.id, 'mechanical.drawing_balloon_stack');
  assert.equal(stack.category, 'mechanical.tab.drawing');
  assert.equal(stack.labelKey, 'draw.kind.balloonstack');
  assert.equal(stack.icon, 'circle');
  assert.equal(stack.hintKey, 'draw.kind.balloonstack.hint');

  const expectedSymbols = [
    [SHELL_ACTIONS.drawingBalloonStack, 'mechanical.drawing_balloon_stack', 'draw.kind.balloonstack', 'circle', 'draw.kind.balloonstack.hint'],
    [SHELL_ACTIONS.drawingDatumFeature, 'mechanical.drawing_datum_feature', 'draw.kind.datumfeature', 'axes', 'draw.kind.datumfeature.hint'],
    [SHELL_ACTIONS.drawingGeomTol, 'mechanical.drawing_geom_tol', 'draw.kind.geomtol', 'check', 'draw.kind.geomtol.hint'],
    [SHELL_ACTIONS.drawingSurfaceFinish, 'mechanical.drawing_surface_finish', 'draw.kind.surfacefinish', 'check', 'draw.kind.surfacefinish.hint'],
    [SHELL_ACTIONS.drawingHoleCallout, 'mechanical.drawing_hole_callout', 'draw.kind.holecallout', 'pencil', 'draw.kind.holecallout.hint'],
    [SHELL_ACTIONS.drawingWeldSymbol, 'mechanical.drawing_weld_symbol', 'drawing.item.weld_symbol', 'hatch', 'drawing.item.weld_symbol.hint'],
  ] as const;
  for (const [action, id, labelKey, icon, hintKey] of expectedSymbols) {
    const entry = mechanicalHelpEntryFor('action', action);
    assert.ok(entry && entry.kind === 'action', `${action} is a Help action row`);
    assert.equal(entry.id, id);
    assert.equal(entry.category, 'mechanical.tab.drawing');
    assert.equal(entry.labelKey, labelKey);
    assert.equal(entry.icon, icon);
    assert.equal(entry.hintKey, hintKey);
  }

  assert.deepEqual(
    MECHANICAL_HELP_ENTRIES
      .filter(entry => entry.kind === 'action' && (entry.action === 'drawingNote' || entry.action === 'drawingBalloon' || entry.action === 'drawingBalloonStack'))
      .map(entry => [entry.action, entry.id, entry.category, entry.labelKey]),
    [
      ['drawingNote', 'mechanical.drawing_note', 'mechanical.tab.drawing', 'draw.kind.drawnote'],
      ['drawingBalloon', 'mechanical.drawing_balloon', 'mechanical.tab.drawing', 'draw.kind.balloon'],
      ['drawingBalloonStack', 'mechanical.drawing_balloon_stack', 'mechanical.tab.drawing', 'draw.kind.balloonstack'],
    ],
    'each reused action token appears once, in Drawing-tab order',
  );
  assert.deepEqual(
    MECHANICAL_HELP_ENTRIES
      .filter(entry => entry.kind === 'action' && expectedSymbols.some(([action]) => action === entry.action))
      .map(entry => [entry.action, entry.id, entry.category, entry.labelKey, entry.icon, entry.hintKey]),
    [
      ['drawingBalloonStack', 'mechanical.drawing_balloon_stack', 'mechanical.tab.drawing', 'draw.kind.balloonstack', 'circle', 'draw.kind.balloonstack.hint'],
      ['drawingDatumFeature', 'mechanical.drawing_datum_feature', 'mechanical.tab.drawing', 'draw.kind.datumfeature', 'axes', 'draw.kind.datumfeature.hint'],
      ['drawingGeomTol', 'mechanical.drawing_geom_tol', 'mechanical.tab.drawing', 'draw.kind.geomtol', 'check', 'draw.kind.geomtol.hint'],
      ['drawingSurfaceFinish', 'mechanical.drawing_surface_finish', 'mechanical.tab.drawing', 'draw.kind.surfacefinish', 'check', 'draw.kind.surfacefinish.hint'],
      ['drawingHoleCallout', 'mechanical.drawing_hole_callout', 'mechanical.tab.drawing', 'draw.kind.holecallout', 'pencil', 'draw.kind.holecallout.hint'],
      ['drawingWeldSymbol', 'mechanical.drawing_weld_symbol', 'mechanical.tab.drawing', 'drawing.item.weld_symbol', 'hatch', 'drawing.item.weld_symbol.hint'],
    ],
    'each symbol action token appears once, in Drawing-tab order',
  );
  // The Markup rows still carry the same action tokens; Help deduplication
  // keeps only the first (Drawing) occurrence and adds no row.
  const markup = MECHANICAL_RIBBON_TABS.find(tab => tab.id === 'mechanical.markup');
  assert.ok(markup, 'the Markup tab exists');
  const markupItems = markup.panels[0].items;
  assert.equal(
    markupItems.find(item => item.id === 'mechanical.markup.note')?.action,
    SHELL_ACTIONS.drawingNote,
  );
  assert.equal(
    markupItems.find(item => item.id === 'mechanical.markup.balloon')?.action,
    SHELL_ACTIONS.drawingBalloon,
  );
  for (const [id, action] of [
    ['mechanical.markup.balloon_stack', SHELL_ACTIONS.drawingBalloonStack],
    ['mechanical.markup.datum_feature', SHELL_ACTIONS.drawingDatumFeature],
    ['mechanical.markup.geom_tol', SHELL_ACTIONS.drawingGeomTol],
    ['mechanical.markup.surface_finish', SHELL_ACTIONS.drawingSurfaceFinish],
    ['mechanical.markup.hole_callout', SHELL_ACTIONS.drawingHoleCallout],
    ['mechanical.markup.weld_symbol', SHELL_ACTIONS.drawingWeldSymbol],
  ] as const) {
    assert.equal(
      markupItems.find(item => item.id === id)?.action,
      action,
      `${id} still carries the same action token`,
    );
  }
  assert.equal(MECHANICAL_HELP_ENTRIES.length, 181, 'the Help entry count grows by the stacked-balloon row');

  const en = await readCatalog('en') as Record<string, string>;
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  assert.equal(en['draw.kind.drawnote'], 'Drawing Note');
  assert.equal(en['draw.kind.balloon'], 'Balloon');
  assert.equal(en['draw.kind.balloonstack'], 'Stacked Balloons');
  assert.equal(zh['draw.kind.drawnote'], '图纸注释');
  assert.equal(zh['draw.kind.balloon'], '零件序号');
  assert.equal(zh['draw.kind.balloonstack'], '成组序号');
  const labels = [
    ['draw.kind.datumfeature', 'Datum feature', '基准要素'],
    ['draw.kind.geomtol', 'Geometric tolerance', '几何公差'],
    ['draw.kind.surfacefinish', 'Surface finish', '表面粗糙度'],
    ['draw.kind.holecallout', 'Hole callout', '孔标注'],
    ['drawing.item.weld_symbol', 'Weld symbol', '焊接符号'],
  ] as const;
  for (const [key, enLabel, zhLabel] of labels) {
    assert.equal(en[key], enLabel, `${key} has its existing English label`);
    assert.equal(zh[key], zhLabel, `${key} has its existing Chinese label`);
  }
  assert.equal(en['draw.kind.drawnote.hint'], undefined, 'no new hint key is added');
  assert.equal(en['draw.kind.balloon.hint'], undefined, 'no new hint key is added');
  for (const key of [
    'draw.kind.datumfeature.hint',
    'draw.kind.geomtol.hint',
    'draw.kind.surfacefinish.hint',
    'draw.kind.holecallout.hint',
  ]) {
    assert.equal(en[key], undefined, `no new ${key} key`);
    assert.equal(zh[key], undefined, `no new ${key} key`);
  }
  assert.equal(typeof en['drawing.item.weld_symbol.hint'], 'string', 'the weld hint key already exists');
  assert.equal(typeof zh['drawing.item.weld_symbol.hint'], 'string', 'the weld hint key already exists');
  assert.equal(Object.keys(en).length, 11536, 'the catalog key count is unchanged');
  assert.equal(Object.keys(zh).length, 11536, 'the catalog key count is unchanged');
});
