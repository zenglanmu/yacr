// Drawing-tab Annotation panel Note and Balloon buttons (round 292).
//
// The Drawing tab's Annotation panel now carries the paper Note and part
// Balloon tools next to the general Symbols row. The Note row opens the
// existing Note tray panel (which owns the paper coordinates/text/border and
// dispatches `DRAWNOTE`); the Balloon row opens the existing Symbols tray
// panel filtered to its balloon tool section (which owns the item/coordinates
// and dispatches `BALLOON`). Both rows reuse the Markup rows' shell action
// tokens and catalog label/glyph (no new command id, i18n key, schema, minor,
// backend or pending row).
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
  'mechanical.drawing_symbols',
];

function annotatePanel() {
  const tab = MECHANICAL_RIBBON_TABS.find(entry => entry.id === 'mechanical.drawing');
  assert.ok(tab, 'the Drawing tab exists');
  const panel = tab.panels.find(entry => entry.id === 'mechanical.drawing.annotate');
  assert.ok(panel, 'the Drawing Annotation panel exists');
  return panel;
}

test('the Drawing Annotation panel carries the Note and Balloon action rows', () => {
  const panel = annotatePanel();
  const items: readonly RibbonItem[] = panel.items;
  assert.deepEqual(
    items.map(item => item.id),
    ANNOTATE_ROW_IDS,
    'Note and Balloon sit after the centre line and before the general Symbols row',
  );
  assert.equal(items.length, 13, 'the Annotation panel has thirteen rows');
  assert.equal(
    new Set(items.map(item => item.id)).size,
    items.length,
    'the Annotation row ids are unique',
  );
  const actionRows = items.filter(item => typeof item.action === 'string');
  assert.deepEqual(
    actionRows.map(item => item.id),
    ['mechanical.drawing_note', 'mechanical.drawing_balloon', 'mechanical.drawing_symbols'],
    'only Note, Balloon and the general Symbols row carry shell actions',
  );
  const commands = items.filter(item => typeof item.command === 'string');
  assert.equal(commands.length, 10, 'the ten existing command rows keep their command tokens');

  const expected = [
    ['mechanical.drawing_note', SHELL_ACTIONS.drawingNote, 'draw.kind.drawnote', 'pencil'],
    ['mechanical.drawing_balloon', SHELL_ACTIONS.drawingBalloon, 'draw.kind.balloon', 'circle'],
  ] as const;
  for (const [id, action, labelKey, icon] of expected) {
    const item = items.find(entry => entry.id === id);
    assert.ok(item, `${id} exists`);
    assert.equal(item.action, action, `${id} opens its tray panel`);
    assert.equal(item.labelKey, labelKey);
    assert.equal(item.icon, icon);
    assert.equal(item.command, undefined, `${id} fires no value-less command`);
    assert.equal(item.pendingKey, undefined, `${id} is a real tool, not pending`);
    assert.equal(item.hintKey, undefined, `${id} adds no new i18n key`);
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
  assert.equal(typeof PANEL_ACTIONS.drawingNote, 'function');
  assert.equal(typeof PANEL_ACTIONS.drawingBalloon, 'function');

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

  assert.deepEqual(
    MECHANICAL_HELP_ENTRIES
      .filter(entry => entry.kind === 'action' && (entry.action === 'drawingNote' || entry.action === 'drawingBalloon'))
      .map(entry => [entry.action, entry.id, entry.category, entry.labelKey]),
    [
      ['drawingNote', 'mechanical.drawing_note', 'mechanical.tab.drawing', 'draw.kind.drawnote'],
      ['drawingBalloon', 'mechanical.drawing_balloon', 'mechanical.tab.drawing', 'draw.kind.balloon'],
    ],
    'each reused action token appears once, in Drawing-tab order',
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
  assert.equal(MECHANICAL_HELP_ENTRIES.length, 180, 'the Help entry count is unchanged');

  const en = await readCatalog('en') as Record<string, string>;
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  assert.equal(en['draw.kind.drawnote'], 'Drawing Note');
  assert.equal(en['draw.kind.balloon'], 'Balloon');
  assert.equal(zh['draw.kind.drawnote'], '图纸注释');
  assert.equal(zh['draw.kind.balloon'], '零件序号');
  assert.equal(en['draw.kind.drawnote.hint'], undefined, 'no new hint key is added');
  assert.equal(en['draw.kind.balloon.hint'], undefined, 'no new hint key is added');
  assert.equal(Object.keys(en).length, 11127, 'the catalog key count is unchanged');
  assert.equal(Object.keys(zh).length, 11127, 'the catalog key count is unchanged');
});
