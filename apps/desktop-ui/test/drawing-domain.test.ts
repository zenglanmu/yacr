// Drawing-surface contracts inside the mechanical domain: the
// sheet/title/dimension/BOM surface and its explicit pending set. No DOM is
// rendered; these pin the declarative profile.
import test from 'node:test';
import assert from 'node:assert/strict';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { DOMAIN_PROFILES } from '../src/domains/domains.ts';
import {
  bomColumnAddCommand,
  bomColumnDeleteCommand,
  bomDeleteCommand,
  bomSetQuantityCommand,
  bomTemplateApplyCommand,
  bomTemplateDeleteCommand,
  bomTemplateSaveCommand,
  bomSetValueCommand,
  bomTemplateHeaderCommand,
  bomTemplateHeightCommand,
  bomTemplateResetCommand,
  bomTemplateWidthCommand,
} from '../src/domains/drawing/bom.ts';
import { sectionViewCommand } from '../src/domains/drawing/section.ts';
import { bomRollupCommand } from '../src/domains/drawing/bom.ts';
import { detailViewCommand } from '../src/domains/drawing/detail.ts';
import { drawNoteCommand } from '../src/domains/drawing/note.ts';

const DRAWING_TAB = MECHANICAL_RIBBON_TABS.find(tab => tab.id === 'mechanical.drawing');

function items() {
  return DRAWING_TAB?.panels.flatMap(panel => [...panel.items]) ?? [];
}

test('the drawing tab exposes make-drawing and the derived BOM', () => {
  assert.ok(DRAWING_TAB, 'mechanical keeps a drawing tab');
  const commands = items().map(item => item.command ?? null);
  assert.ok(commands.includes('MAKEDRAWING'));
  assert.ok(commands.includes('DRAWBOM'));
  assert.ok(commands.includes('NEWSHEET'));
  assert.ok(commands.includes('BOMROLLUP'));
  const bom = items().find(item => item.id === 'mechanical.bom');
  assert.equal(bom?.command, 'DRAWBOM');
  assert.equal(bom?.pendingKey, undefined);
  // Row editing is a real tray panel, not a pending ribbon item.
  assert.equal(items().find(item => item.id === 'mechanical.bom_edit'), undefined);
  assert.ok(MECHANICAL_TRAY.some(panel => panel.kind === 'drawingBom'));
  for (const item of items()) {
    if (item.pendingKey === undefined) assert.ok(typeof item.command === 'string', item.id);
  }
});

test('the mechanical tray keeps the real sheet/field panels and pending palettes', () => {
  const drawingKinds = new Set([
    'drawingSheets', 'drawingFields', 'drawingSection', 'drawingDetail',
    'drawingNote', 'drawingBom', 'pending',
  ]);
  assert.deepEqual(
    MECHANICAL_TRAY.filter(panel => drawingKinds.has(panel.kind)).map(panel => [panel.id, panel.kind]),
    [
      ['drawing.sheets', 'drawingSheets'],
      ['drawing.fields', 'drawingFields'],
      ['drawing.section_panel', 'drawingSection'],
      ['drawing.detail_panel', 'drawingDetail'],
      ['drawing.note_panel', 'drawingNote'],
      ['drawing.bom_panel', 'drawingBom'],
      ['drawing.view_palette', 'pending'],
    ],
  );
  assert.equal(DOMAIN_PROFILES.mechanical.surface, 'domain-ribbon');
  assert.equal('commandLine' in DOMAIN_PROFILES.mechanical, false, 'the command line is application-global');
});

test('BOM panel write lines are exact and validate the row inputs', () => {
  assert.equal(bomSetQuantityCommand(1, '5'), 'BOMSET 1 QTY 5');
  assert.equal(bomSetQuantityCommand(2, 0), 'BOMSET 2 QTY 0');
  assert.equal(bomDeleteCommand(3), 'BOMDELETE 3');
  assert.equal(bomSetQuantityCommand(0, '5'), null);
  assert.equal(bomSetQuantityCommand(1, '-1'), null);
  assert.equal(bomSetQuantityCommand(1, '1.5'), null);
  assert.equal(bomDeleteCommand(-2), null);
});

test('BOM template write lines are exact and bounded', () => {
  assert.equal(bomTemplateHeaderCommand('PART', 'PART NAME'), 'BOMTEMPLATE HEADER PART PART NAME');
  assert.equal(bomTemplateWidthCommand('ITEM', '30'), 'BOMTEMPLATE WIDTH ITEM 30');
  assert.equal(bomTemplateWidthCommand('QTY', 30), 'BOMTEMPLATE WIDTH QTY 30');
  assert.equal(bomTemplateHeightCommand('4.5'), 'BOMTEMPLATE HEIGHT 4.5');
  assert.equal(bomTemplateResetCommand(), 'BOMTEMPLATE RESET');
  assert.equal(bomTemplateHeaderCommand('DESC', 'PART'), null);
  assert.equal(bomTemplateHeaderCommand('PART', '   '), null);
  assert.equal(bomTemplateHeaderCommand('PART', 'x'.repeat(25)), null);
  assert.equal(bomTemplateWidthCommand('PART', '2'), null);
  assert.equal(bomTemplateWidthCommand('PART', '400'), null);
  assert.equal(bomTemplateHeightCommand('1'), null);
  assert.equal(bomTemplateHeightCommand('NaN'), null);
});

test('section view write line is exact and rejects degenerate input', () => {
  assert.equal(sectionViewCommand(0, 30, 100, 30), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand('0', '30', '0', '60'), 'SECTIONVIEW 0 30 0 60');
  assert.equal(sectionViewCommand(5, 5, 5, 5), null);
  assert.equal(sectionViewCommand('0', 'x', '100', '30'), null);
  assert.equal(sectionViewCommand('Infinity', 0, 100, 0), null);
});

test('detail view write line is exact and rejects bad circles', () => {
  assert.equal(detailViewCommand(75, 40, 18), 'DETAILVIEW 75 40 18');
  assert.equal(detailViewCommand('75', '40', '18'), 'DETAILVIEW 75 40 18');
  assert.equal(detailViewCommand(75, 40, 0), null);
  assert.equal(detailViewCommand(75, 40, -1), null);
  assert.equal(detailViewCommand('x', 40, 18), null);
  assert.equal(detailViewCommand(75, 'NaN', 18), null);
});

test('note write line keeps free text and rejects bad input', () => {
  assert.equal(drawNoteCommand(35, 200, 'ROUGH MACHINED FINISH'), 'DRAWNOTE 35 200 ROUGH MACHINED FINISH');
  assert.equal(drawNoteCommand('35', '200', '  TWO SPACES  '), 'DRAWNOTE 35 200 TWO SPACES');
  assert.equal(drawNoteCommand(35, 200, '   '), null);
  assert.equal(drawNoteCommand(35, 200, 'x'.repeat(257)), null);
  assert.equal(drawNoteCommand(35, 200, 'BAD\nLINE'), null);
  assert.equal(drawNoteCommand('x', 200, 'NOTE'), null);
});

test('extra BOM column write lines are exact and bounded', () => {
  assert.equal(bomColumnAddCommand('description', 'Description'), 'BOMCOLUMN ADD DESCRIPTION Description');
  assert.equal(bomColumnAddCommand('MATERIAL', ''), 'BOMCOLUMN ADD MATERIAL');
  assert.equal(bomColumnDeleteCommand('material'), 'BOMCOLUMN DELETE MATERIAL');
  assert.equal(bomColumnAddCommand('PART', 'PART'), null);
  assert.equal(bomColumnAddCommand('bad-key', 'X'), null);
  assert.equal(bomColumnDeleteCommand(''), null);
  assert.equal(bomSetValueCommand(1, 'DESCRIPTION', 'BRACKET'), 'BOMSET 1 DESCRIPTION BRACKET');
  assert.equal(bomSetValueCommand(1, 'DESCRIPTION', '  BRACKET  '), 'BOMSET 1 DESCRIPTION BRACKET');
  assert.equal(bomSetValueCommand(1, 'DESCRIPTION', '   '), null);
  assert.equal(bomSetValueCommand(0, 'DESCRIPTION', 'X'), null);
  assert.equal(bomSetValueCommand(1, 'description', 'X'), null);
});

test('BOM roll-up command is the bare aggregate line', () => {
  assert.equal(bomRollupCommand(), 'BOMROLLUP');
});

test('BOM template preset write lines are exact and bounded', () => {
  assert.equal(bomTemplateSaveCommand('WELD-STD'), 'BOMTEMPLATESAVE WELD-STD');
  assert.equal(bomTemplateApplyCommand('WELD-STD'), 'BOMTEMPLATEAPPLY WELD-STD');
  assert.equal(bomTemplateDeleteCommand('WELD-STD'), 'BOMTEMPLATEDELETE WELD-STD');
  assert.equal(bomTemplateSaveCommand('bad name'), null);
  assert.equal(bomTemplateSaveCommand(''), null);
});
