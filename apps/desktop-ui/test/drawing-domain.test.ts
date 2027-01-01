// Drawing-surface contracts inside the mechanical domain: the
// sheet/title/dimension/BOM surface and its explicit pending set. No DOM is
// rendered; these pin the declarative profile.
import test from 'node:test';
import assert from 'node:assert/strict';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { DOMAIN_PROFILES } from '../src/domains/domains.ts';
import {
  bomClearCommand,
  bomColumnAddCommand,
  bomColumnDeleteCommand,
  bomCopyCommand,
  bomDeleteCommand,
  bomInsertCommand,
  bomMoveDownCommand,
  bomMoveUpCommand,
  bomRenumberCommand,
  bomSetQuantityCommand,
  bomSortCommand,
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
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';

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
    // A chrome-local panel row (the View Palette, like the assembly mates list)
    // carries a shell action instead of a command; every other live row is a
    // real command spelling.
    if (item.pendingKey === undefined) {
      assert.ok(typeof item.command === 'string' || typeof item.action === 'string', item.id);
    }
  }
});

test('the mechanical tray keeps the real sheet/field panels, including the View Palette', () => {
  const drawingKinds = new Set([
    'drawingSheets', 'drawingFields', 'drawingSection', 'drawingDetail',
    'drawingNote', 'drawingBom', 'drawingViewPalette', 'drawingModelViews',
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
      ['drawing.view_palette', 'drawingViewPalette'],
      ['drawing.model_views', 'drawingModelViews'],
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

test('section view write line appends an optional finite hatch angle', () => {
  assert.equal(sectionViewCommand(0, 30, 100, 30, '30'), 'SECTIONVIEW 0 30 100 30 ANGLE 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, 30), 'SECTIONVIEW 0 30 100 30 ANGLE 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, '-30'), 'SECTIONVIEW 0 30 100 30 ANGLE -30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, '45.5'), 'SECTIONVIEW 0 30 100 30 ANGLE 45.5');
  // Omitted or blank keeps the host default (45°) with no ANGLE token.
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, ''), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, '   '), 'SECTIONVIEW 0 30 100 30');
  // A non-finite angle refuses the whole command, like a non-finite coordinate.
  assert.equal(sectionViewCommand(0, 30, 100, 30, 'NaN'), null);
  assert.equal(sectionViewCommand(0, 30, 100, 30, 'Infinity'), null);
  assert.equal(sectionViewCommand(0, 30, 100, 30, Number.NaN), null);
  assert.equal(sectionViewCommand(0, 30, 100, 30, 'x'), null);
  assert.equal(sectionViewCommand(0, 30, 100, 30, '30'), 'SECTIONVIEW 0 30 100 30 ANGLE 30');
});

test('section view write line appends an optional hatch scale after the angle', () => {
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, '2'), 'SECTIONVIEW 0 30 100 30 SCALE 2');
  assert.equal(sectionViewCommand(0, 30, 100, 30, '30', '0.5'), 'SECTIONVIEW 0 30 100 30 ANGLE 30 SCALE 0.5');
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, ''), 'SECTIONVIEW 0 30 100 30');
  // A non-positive or over-limit scale refuses the whole command.
  for (const bad of ['0', '-1', '1000.1', 'NaN', 'Infinity', 'x']) {
    assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, bad), null, bad);
  }
});

test('section view write line appends an optional view scale after the hatch scale', () => {
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, '2'),
    'SECTIONVIEW 0 30 100 30 VIEWSCALE 2',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '30', '2', '0.5'),
    'SECTIONVIEW 0 30 100 30 ANGLE 30 SCALE 2 VIEWSCALE 0.5',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, ''),
    'SECTIONVIEW 0 30 100 30',
  );
  // A non-positive or over-limit view scale refuses the whole command.
  for (const bad of ['0', '-1', '1000.1', 'NaN', 'Infinity', 'x']) {
    assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, undefined, bad), null, bad);
  }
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
  assert.equal(drawNoteCommand(35, 200, 'NOTE', '', '', true), 'DRAWNOTE BORDER 35 200 NOTE');
  assert.equal(drawNoteCommand(35, 200, 'NOTE', '', '', false, '5'), 'DRAWNOTE 35 200 HEIGHT 5 NOTE');
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', 80, 220, true, '5.5'),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5.5 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, '5', '-45'),
    'DRAWNOTE 35 200 HEIGHT 5 ANGLE -45 NOTE',
  );
  assert.equal(drawNoteCommand(35, 200, '   '), null);
  assert.equal(drawNoteCommand(35, 200, 'x'.repeat(257)), null);
  assert.equal(drawNoteCommand(35, 200, 'BAD\nLINE'), null);
  assert.equal(drawNoteCommand('x', 200, 'NOTE'), null);
  assert.equal(drawNoteCommand(35, 200, 'NOTE', '', '', false, '0'), null);
  assert.equal(drawNoteCommand(35, 200, 'NOTE', '', '', false, '1000.1'), null);
  assert.equal(drawNoteCommand(35, 200, 'NOTE', '', '', false, 'x'), null);
  assert.equal(drawNoteCommand(35, 200, 'NOTE', '', '', false, '', 'x'), null);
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
  assert.equal(bomSetValueCommand(1, 'DESCRIPTION', ''), 'BOMSET 1 DESCRIPTION');
  assert.equal(bomSetValueCommand(1, 'DESCRIPTION', '   '), 'BOMSET 1 DESCRIPTION');
  assert.equal(bomSetValueCommand(0, 'DESCRIPTION', 'X'), null);
  assert.equal(bomSetValueCommand(0, 'DESCRIPTION', ''), null);
  assert.equal(bomSetValueCommand(1, 'description', 'X'), null);
  assert.equal(bomSetValueCommand(1, 'description', ''), null);
});

test('BOM roll-up command is the bare aggregate line', () => {
  assert.equal(bomRollupCommand(), 'BOMROLLUP');
});

test('BOM clear and renumber commands are the bare lines', () => {
  assert.equal(bomClearCommand(), 'BOMCLEAR');
  assert.equal(bomRenumberCommand(), 'BOMRENUMBER');
});

test('BOM row insert/copy/move/sort write lines are exact and bounded', () => {
  assert.equal(bomInsertCommand('PART_A'), 'BOMINSERT PART_A');
  assert.equal(bomInsertCommand('PART_A', 5), 'BOMINSERT PART_A 5');
  assert.equal(bomInsertCommand('PART_A', '0'), 'BOMINSERT PART_A 0');
  assert.equal(bomInsertCommand('PART A'), 'BOMINSERT "PART A"');
  assert.equal(bomInsertCommand('  PART A  '), 'BOMINSERT "PART A"');
  assert.equal(bomInsertCommand(''), null);
  assert.equal(bomInsertCommand('   '), null);
  assert.equal(bomInsertCommand('x'.repeat(129)), null);
  assert.equal(bomInsertCommand('BAD\nPART'), null);
  assert.equal(bomInsertCommand('QUOTED"PART'), null);
  assert.equal(bomInsertCommand('PART_A', '-1'), null);
  assert.equal(bomInsertCommand('PART_A', '1.5'), null);
  assert.equal(bomCopyCommand(2), 'BOMCOPY 2');
  assert.equal(bomCopyCommand(2, 3), 'BOMCOPY 2 3');
  assert.equal(bomCopyCommand(2, '0'), 'BOMCOPY 2 0');
  assert.equal(bomCopyCommand(0), null);
  assert.equal(bomCopyCommand(-1), null);
  assert.equal(bomCopyCommand(2, '-1'), null);
  assert.equal(bomMoveUpCommand(2), 'BOMMOVEUP 2');
  assert.equal(bomMoveDownCommand(2), 'BOMMOVEDOWN 2');
  assert.equal(bomMoveUpCommand(0), null);
  assert.equal(bomMoveDownCommand(-2), null);
  assert.equal(bomSortCommand('PART'), 'BOMSORT PART');
  assert.equal(bomSortCommand('QTY'), 'BOMSORT QTY');
  assert.equal(bomSortCommand('NAME'), null);
  assert.equal(bomSortCommand(''), null);
});

test('BOM template preset write lines are exact and bounded', () => {
  assert.equal(bomTemplateSaveCommand('WELD-STD'), 'BOMTEMPLATESAVE WELD-STD');
  assert.equal(bomTemplateApplyCommand('WELD-STD'), 'BOMTEMPLATEAPPLY WELD-STD');
  assert.equal(bomTemplateDeleteCommand('WELD-STD'), 'BOMTEMPLATEDELETE WELD-STD');
  assert.equal(bomTemplateSaveCommand('bad name'), null);
  assert.equal(bomTemplateSaveCommand(''), null);
});

test('BALLOON/DATUMFEATURE/GEOMTOL argument shapes mirror the host grammar', () => {
  const balloon = (text: string) => ARGUMENT_COMMANDS.BALLOON.parse(text);
  assert.equal(balloon('3 35 200'), true);
  assert.equal(balloon('1 -10 2.5'), true);
  assert.equal(balloon('0 35 200'), false);
  assert.equal(balloon('3 35'), false);
  assert.equal(balloon('3 NaN 200'), false);
  assert.equal(balloon('3 35 200 4'), false);
  assert.equal(balloon('x 35 200'), false);
  assert.equal(balloon('3 35 200 LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 leader 80 220'), true);
  assert.equal(balloon('3 35 200 Leader -10.5 2.5'), true);
  assert.equal(balloon('3 35 200 SHAPE CIRCLE'), true);
  assert.equal(balloon('3 35 200 SHAPE SQUARE'), true);
  assert.equal(balloon('3 35 200 shape triangle'), true);
  assert.equal(balloon('3 35 200 Shape Hexagon'), true);
  assert.equal(balloon('3 35 200 SHAPE DIAMOND'), true);
  assert.equal(balloon('3 35 200 shape diamond'), true);
  assert.equal(balloon('3 35 200 Shape Flag'), true);
  assert.equal(balloon('3 35 200 SHAPE flag'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE SQUARE'), true);
  assert.equal(balloon('3 35 200 SHAPE TRIANGLE LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 shape hexagon leader 80 220'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE DIAMOND'), true);
  assert.equal(balloon('3 35 200 SHAPE FLAG LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 SHAPE PENTAGON'), true);
  assert.equal(balloon('3 35 200 shape pentagon'), true);
  assert.equal(balloon('3 35 200 Shape PeNtAgOn'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE PENTAGON'), true);
  assert.equal(balloon('3 35 200 SHAPE PENTAGON LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 SHAPE FLAG_TRIANGLE'), true);
  assert.equal(balloon('3 35 200 shape flag_triangle'), true);
  assert.equal(balloon('3 35 200 Shape FlAg_TrIaNgLe'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE FLAG_TRIANGLE'), true);
  assert.equal(balloon('3 35 200 SHAPE FLAG_TRIANGLE LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 SHAPE CIRCULAR_SPLIT_LINE'), true);
  assert.equal(balloon('3 35 200 shape circular_split_line'), true);
  assert.equal(balloon('3 35 200 Shape CiRcUlAr_SpLiT_LiNe'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE CIRCULAR_SPLIT_LINE'), true);
  assert.equal(balloon('3 35 200 SHAPE CIRCULAR_SPLIT_LINE LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 SHAPE BOX'), true);
  assert.equal(balloon('3 35 200 shape box'), true);
  assert.equal(balloon('3 35 200 Shape BoX'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE BOX'), true);
  assert.equal(balloon('3 35 200 SHAPE BOX LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 SHAPE SQUARE_SPLIT_LINE'), true);
  assert.equal(balloon('3 35 200 shape square_split_line'), true);
  assert.equal(balloon('3 35 200 Shape SqUaRe_SpLiT_LiNe'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE SQUARE_SPLIT_LINE'), true);
  assert.equal(balloon('3 35 200 SHAPE SQUARE_SPLIT_LINE LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 SHAPE SQUARE_CIRCLE_INSPECTION'), true);
  assert.equal(balloon('3 35 200 shape square_circle_inspection'), true);
  assert.equal(balloon('3 35 200 Shape SqUaRe_CiRcLe_InSpEcTiOn'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE SQUARE_CIRCLE_INSPECTION'), true);
  assert.equal(balloon('3 35 200 SHAPE SQUARE_CIRCLE_INSPECTION LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 SHAPE NONE'), true);
  assert.equal(balloon('3 35 200 shape none'), true);
  assert.equal(balloon('3 35 200 Shape NoNe'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE NONE'), true);
  assert.equal(balloon('3 35 200 SHAPE NONE LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 SHAPE UNDERLINE'), true);
  assert.equal(balloon('3 35 200 shape underline'), true);
  assert.equal(balloon('3 35 200 Shape UnDeRlInE'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE UNDERLINE'), true);
  assert.equal(balloon('3 35 200 SHAPE UNDERLINE LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 SHAPE'), false);
  assert.equal(balloon('3 35 200 SHAPE OCTAGON'), false);
  assert.equal(balloon('3 35 200 SHAPE SQUARE SHAPE HEXAGON'), false);
  assert.equal(balloon('3 35 200 SHAPE DIAMOND SHAPE FLAG'), false);
  assert.equal(balloon('3 35 200 SHAPE PENTAGON SHAPE PENTAGON'), false);
  assert.equal(balloon('3 35 200 SHAPE FLAG_TRIANGLE SHAPE FLAG_TRIANGLE'), false);
  assert.equal(balloon('3 35 200 SHAPE FLAG_TRIANGLES'), false);
  assert.equal(balloon('3 35 200 SHAPE CIRCULAR_SPLIT_LINE SHAPE CIRCULAR_SPLIT_LINE'), false);
  assert.equal(balloon('3 35 200 SHAPE BOX SHAPE BOX'), false);
  assert.equal(balloon('3 35 200 SHAPE BOXS'), false);
  assert.equal(balloon('3 35 200 SHAPE BOXES'), false);
  assert.equal(balloon('3 35 200 SHAPE SQUARE_SPLIT_LINE SHAPE SQUARE_SPLIT_LINE'), false);
  assert.equal(balloon('3 35 200 SHAPE SQUARE_SPLIT_LINES'), false);
  assert.equal(balloon('3 35 200 SHAPE SQUARE_SPLITS'), false);
  assert.equal(balloon('3 35 200 SHAPE SQUARE_CIRCLE_INSPECTION SHAPE SQUARE_CIRCLE_INSPECTION'), false);
  assert.equal(balloon('3 35 200 SHAPE SQUARE_CIRCLE_INSPECTIONS'), false);
  assert.equal(balloon('3 35 200 SHAPE SQUARECIRCLEINSPECTION'), false);
  assert.equal(balloon('3 35 200 SHAPE NONE SHAPE NONE'), false);
  assert.equal(balloon('3 35 200 SHAPE NONES'), false);
  assert.equal(balloon('3 35 200 SHAPE UNDERLINE SHAPE UNDERLINE'), false);
  assert.equal(balloon('3 35 200 SHAPE UNDERLINES'), false);
  assert.equal(balloon('3 35 200 SHAPE UNDERLINED'), false);
  assert.equal(balloon('3 35 200 SHAPE NONE SHAPE UNDERLINE'), false);
  assert.equal(balloon('3 35 200 SHAPE CIRCULAR_SPLIT_LINES'), false);
  assert.equal(balloon('3 35 200 SHAPE DIAMONDS'), false);
  assert.equal(balloon('3 35 200 SHAPE FLAGGY'), false);
  assert.equal(balloon('3 35 200 SHAPE SQUARE 1'), false);
  assert.equal(balloon('3 35 200 SHAPE SQUARE LEADER 80 220 EXTRA'), false);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE'), false);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE SQUARE SHAPE TRIANGLE'), false);
  assert.equal(balloon('3 35 200 SHAPE LEADER 80 220'), false);
  assert.equal(balloon('3 35 200 LEADER'), false);
  assert.equal(balloon('3 35 200 LEADER 80'), false);
  assert.equal(balloon('3 35 200 LEADER 80 220 1'), false);
  assert.equal(balloon('3 35 200 TRAILER 80 220'), false);
  assert.equal(balloon('3 35 200 LEADER x 220'), false);
  assert.equal(balloon('3 35 200 LEADER 80 y'), false);
  assert.equal(balloon('3 35 200 LEADER 80 NaN'), false);
  assert.equal(balloon('3 35 200 LEADER 80 inf'), false);
  assert.equal(balloon('3 35 200 SIZE TIGHT'), true);
  assert.equal(balloon('3 35 200 size tight'), true);
  assert.equal(balloon('3 35 200 Size TiGhT'), true);
  assert.equal(balloon('3 35 200 SIZE 10'), true);
  assert.equal(balloon('3 35 200 size 0.5'), true);
  assert.equal(balloon('3 35 200 SIZE 12.5'), true);
  assert.equal(balloon('3 35 200 SIZE 1000'), true);
  assert.equal(balloon('3 35 200 SIZE TIGHT LEADER 80 220 SHAPE BOX'), true);
  assert.equal(balloon('3 35 200 LEADER 80 220 SHAPE NONE SIZE 50'), true);
  assert.equal(balloon('3 35 200 SIZE 7 SHAPE CIRCLE LEADER 80 220'), true);
  assert.equal(balloon('3 35 200 SIZE'), false);
  assert.equal(balloon('3 35 200 SIZE 0'), false);
  assert.equal(balloon('3 35 200 SIZE -1'), false);
  assert.equal(balloon('3 35 200 SIZE 1000.1'), false);
  assert.equal(balloon('3 35 200 SIZE NaN'), false);
  assert.equal(balloon('3 35 200 SIZE inf'), false);
  assert.equal(balloon('3 35 200 SIZE abc'), false);
  assert.equal(balloon('3 35 200 SIZE 0x10'), false);
  assert.equal(balloon('3 35 200 SIZE TIGHT SIZE TIGHT'), false);
  assert.equal(balloon('3 35 200 SIZE 10 SIZE 20'), false);
  assert.equal(balloon('3 35 200 SIZE TIGHT SIZE'), false);
  assert.equal(balloon('3 35 200 SIZE SHAPE BOX'), false);

  const datum = (text: string) => ARGUMENT_COMMANDS.DATUMFEATURE.parse(text);
  assert.equal(datum('A 10 20'), true);
  assert.equal(datum('12 0 0'), true);
  assert.equal(datum('a 10 20'), false);
  assert.equal(datum('ABC 10 20'), false);
  assert.equal(datum('A 10'), false);
  assert.equal(datum('A x 20'), false);
  assert.equal(datum('A 10 20 LEADER 80 220'), true);
  assert.equal(datum('A 10 20 leader 80 220'), true);
  assert.equal(datum('A 10 20 Leader 80.5 -220'), true);
  assert.equal(datum('A 10 20 LEADER'), false);
  assert.equal(datum('A 10 20 LEADER 80'), false);
  assert.equal(datum('A 10 20 LEADER 80 220 1'), false);
  assert.equal(datum('A 10 20 TRAILER 80 220'), false);
  assert.equal(datum('A 10 20 LEADER x 220'), false);
  assert.equal(datum('A 10 20 LEADER 80 y'), false);
  assert.equal(datum('A 10 20 LEADER 80 NaN'), false);
  assert.equal(datum('A 10 20 LEADER 80 inf'), false);

  const geomtol = (text: string) => ARGUMENT_COMMANDS.GEOMTOL.parse(text);
  assert.equal(geomtol('10 20 0.05'), true);
  assert.equal(geomtol('10 20 flatness 0.05'), true);
  assert.equal(geomtol('10 20 LEADER 80 220 0.05'), true);
  assert.equal(geomtol('10 20 leader 80.5 -220 Flatness 0.05'), true);
  // A LEADER-prefixed tail that is not a numeric leader stays old free text.
  assert.equal(geomtol('10 20 LEADER foo'), true);
  assert.equal(geomtol('10 20 LEADER NaN 220'), true);
  assert.equal(geomtol('10 20 LEADER 80 220'), true);
  assert.equal(geomtol('10 20'), false);
  assert.equal(geomtol('x 20 flatness'), false);
  assert.equal(geomtol('10 NaN flatness'), false);
  assert.equal(geomtol('10 inf flatness'), false);
  assert.equal(geomtol('10 20   '), false);

  const surface = (text: string) => ARGUMENT_COMMANDS.SURFACEFINISH.parse(text);
  assert.equal(surface('10 20 Ra 3.2'), true);
  assert.equal(surface('0 0 TWO  SPACES'), true);
  assert.equal(surface('10 20 LEADER 80 220 Ra 3.2'), true);
  assert.equal(surface('10 20 leader 80.5 -220 Profile 0.1'), true);
  // A LEADER-prefixed tail that is not a numeric leader stays old free text.
  assert.equal(surface('10 20 LEADER foo'), true);
  assert.equal(surface('10 20 LEADER NaN 220'), true);
  assert.equal(surface('10 20 LEADER 80 220'), true);
  assert.equal(surface('10 20'), false);
  assert.equal(surface('x 20 Ra 3.2'), false);
  assert.equal(surface('10 NaN Ra 3.2'), false);
  assert.equal(surface('10 inf Ra 3.2'), false);
  assert.equal(surface('10 20   '), false);

  const hole = (text: string) => ARGUMENT_COMMANDS.HOLECALLOUT.parse(text);
  assert.equal(hole('10 20 2X 10 THRU'), true);
  assert.equal(hole('0 0 M8x1.25'), true);
  assert.equal(hole('10 20 LEADER 80 220 2X 10 THRU'), true);
  assert.equal(hole('10 20 leader 80.5 -220 4x Ø8'), true);
  // A LEADER-prefixed tail that is not a numeric leader stays old free text.
  assert.equal(hole('10 20 LEADER foo'), true);
  assert.equal(hole('10 20 LEADER NaN 220'), true);
  assert.equal(hole('10 20 LEADER 80 220'), true);
  assert.equal(hole('10 20'), false);
  assert.equal(hole('x 20 2X 10'), false);
  assert.equal(hole('10 inf 2X 10'), false);
  assert.equal(hole('10 20   '), false);
});

test('the paper annotation catalog rows name their i18n keys', () => {
  for (const [id, labelKey, icon] of [
    ['BALLOON', 'draw.kind.balloon', 'circle'],
    ['DATUMFEATURE', 'draw.kind.datumfeature', 'axes'],
    ['GEOMTOL', 'draw.kind.geomtol', 'check'],
    ['SURFACEFINISH', 'draw.kind.surfacefinish', 'check'],
    ['HOLECALLOUT', 'draw.kind.holecallout', 'pencil'],
  ]) {
    const row = COMMAND_CATALOG.find(command => command.id === id);
    assert.ok(row, `${id} is catalogued`);
    assert.equal(row.labelKey, labelKey);
    assert.equal(row.icon, icon);
    assert.equal(row.group, 'annotate');
  }
});
