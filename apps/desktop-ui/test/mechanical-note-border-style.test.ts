// Round 275: `DRAWNOTE BORDER [BOX|CIRCLE|TRIANGLE|HEXAGON|DIAMOND|PENTAGON]`.
//
// The pure builder and the command-line predicate are executed; the panel JSX
// is read as text (no JSX loader in the Node runner). The optional border
// style reuses the six `drawing.balloon.shape.*` labels and adds exactly one
// new catalog key (`drawing.note_panel.border_style`), taking the catalogs from
// 11121 to 11122 keys.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { drawNoteCommand } from '../src/domains/drawing/note.ts';
import { isDrawNoteArgument } from '../src/commands/argument-bom-grammar.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const NOTE_PATH = 'domains/drawing/note.ts';
const PANEL_PATH = 'domains/drawing/NotePanel.tsx';
const GRAMMAR_PATH = 'commands/argument-bom-grammar.ts';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('drawNoteCommand emits the optional border style right after BORDER', () => {
  for (const [shape, token] of [
    ['circle', 'CIRCLE'],
    ['triangle', 'TRIANGLE'],
    ['hexagon', 'HEXAGON'],
    ['diamond', 'DIAMOND'],
    ['pentagon', 'PENTAGON'],
  ]) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', true, '', '', '', '', shape),
      `DRAWNOTE BORDER ${token} 35 200 NOTE`,
      shape,
    );
  }
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', true, '', '', '', '', '  Hexagon '),
    'DRAWNOTE BORDER HEXAGON 35 200 NOTE',
  );
  for (const shape of ['', '   ', 'box', 'BOX']) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', true, '', '', '', '', shape),
      'DRAWNOTE BORDER 35 200 NOTE',
      `blank/BOX keeps the legacy output: ${JSON.stringify(shape)}`,
    );
  }
  assert.equal(
    drawNoteCommand(35, 200, 'SEE DETAIL', 80, 220, true, '5', '-45', 'center', '2', 'pentagon'),
    'DRAWNOTE BORDER PENTAGON 35 200 LEADER 80 220 HEIGHT 5 ANGLE -45 JUSTIFY CENTER PADDING 2 SEE DETAIL',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'HEIGHT 5', '', '', true, '', '', '', '', 'triangle'),
    'DRAWNOTE BORDER TRIANGLE 35 200 TEXT HEIGHT 5',
  );
});

test('drawNoteCommand refuses unknown styles and a style without a border', () => {
  for (const shape of ['square', 'flag', 'CIRCLEX', '0', 'circle triangle']) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', true, '', '', '', '', shape),
      null,
      String(shape),
    );
  }
  for (const shape of ['box', 'circle', 'pentagon']) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', '', '', shape),
      null,
      `style ${shape} requires a border`,
    );
  }
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', '', '', ''),
    'DRAWNOTE 35 200 NOTE',
  );
});

test('isDrawNoteArgument admits BORDER shapes and refuses malformed ones', () => {
  for (const argument of [
    'BORDER BOX 10 20 Note',
    'BORDER CIRCLE 10 20 Note',
    'border triangle 10 20 Note',
    'BORDER HEXAGON 10 20 LEADER 1 2 Note',
    'BORDER DIAMOND 10 20 HEIGHT 5 ANGLE 30 JUSTIFY CENTER PADDING 2 Note',
    'BORDER PENTAGON 10 20 TEXT HEIGHT 5',
    'BORDER CIRCLE 10 20 LEADER 1 2 HEIGHT 5 ANGLE 30 JUSTIFY RIGHT PADDING 0 TEXT HEIGHT 5',
  ]) {
    assert.equal(isDrawNoteArgument(argument), true, argument);
  }
  for (const argument of [
    '',
    'BORDER CIRCLE',
    'BORDER CIRCLE 10',
    'BORDER CIRCLE 10 20',
    'BORDER CIRCLE 10 20 LEADER 1 2',
    'BORDER FOO 10 20 Note',
    'BORDER SQUARE 10 20 Note',
    'CIRCLE 10 20 Note',
    'BORDER BOX 10 20 HEIGHT 0 Note',
    'BORDER BOX 10 20 PADDING -1 Note',
  ]) {
    assert.equal(isDrawNoteArgument(argument), false, argument);
  }
  // The legacy shape-less forms still parse.
  for (const argument of [
    'BORDER 10 20 Note',
    'BORDER 10 20 LEADER 1 2 Note',
    '10 20 BORDER',
  ]) {
    assert.equal(isDrawNoteArgument(argument), true, argument);
  }
});

test('the note panel exposes the border-style select and links it to the border toggle', async () => {
  const source = await readModule(PANEL_PATH);
  assert.match(source, /const \[borderShape, setBorderShape\] = useState\(''\);/);
  assert.match(
    source,
    /drawNoteCommand\(x, y, text, leaderX, leaderY, border, height, angle, justify, padding, borderShape\)/,
  );
  assert.match(source, /t\('drawing\.note_panel\.border_style'\)/);
  assert.match(source, /<select\s+value=\{borderShape\}/);
  assert.match(source, /setBorderShape\(event\.currentTarget\.value\)/);
  assert.match(source, /if \(next !== ''\) setBorder\(true\)/);
  assert.match(source, /if \(!next\) setBorderShape\(''\)/);
  for (const value of ['', 'box', 'circle', 'triangle', 'hexagon', 'diamond', 'pentagon']) {
    assert.match(source, new RegExp(`<option value="${value}">`));
  }
  assert.equal(source.match(/<option /g)?.length, 11, 'four justify options plus seven style options');
  assert.equal(
    source.match(/invoke\('cad_command'/g)?.length,
    1,
    'the panel dispatches through one funnel',
  );
});

test('the catalogs reuse the balloon shape labels and add one border-style key', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(Object.keys(zh).length, 11122);
  assert.equal(Object.keys(en).length, 11122);
  assert.equal(zh['drawing.note_panel.border_style'], '边框样式');
  assert.equal(en['drawing.note_panel.border_style'], 'Border style');
  for (const [suffix, zhValue, enValue] of [
    ['box', '方框', 'Box'],
    ['circle', '圆形', 'Circle'],
    ['triangle', '三角形', 'Triangle'],
    ['hexagon', '六边形', 'Hexagon'],
    ['diamond', '菱形', 'Diamond'],
    ['pentagon', '五边形', 'Pentagon'],
  ]) {
    assert.equal(zh[`drawing.balloon.shape.${suffix}`], zhValue, suffix);
    assert.equal(en[`drawing.balloon.shape.${suffix}`], enValue, suffix);
  }
});

test('the note border-style sources stay small and free of hardcoded Chinese', async () => {
  for (const [name, path] of [
    ['note.ts', NOTE_PATH],
    ['NotePanel.tsx', PANEL_PATH],
    ['argument-bom-grammar.ts', GRAMMAR_PATH],
  ]) {
    const source = await readModule(path);
    assert.ok(physicalLines(source) <= 1000, `${name} is ${physicalLines(source)} lines`);
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name} has no hardcoded Chinese`);
  }
});
