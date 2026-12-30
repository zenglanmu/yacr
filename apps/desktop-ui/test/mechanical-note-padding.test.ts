// Round 274: `DRAWNOTE ... PADDING <mm>`.
//
// The pure builder is executed, the command-line predicate is executed
// directly, and the panel JSX is read as text (no JSX loader in the Node
// runner). The catalogs keep the new note-panel key and the 11459-key set.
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

test('drawNoteCommand emits PADDING after JUSTIFY and before the TEXT marker', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, '5', '30', 'center', '2'),
    'DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 JUSTIFY CENTER PADDING 2 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', 80, 220, true, '', '-45', 'right', '0'),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 ANGLE -45 JUSTIFY RIGHT PADDING 0 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'PADDING 2', '', '', false, '5', '30', 'left', '2'),
    'DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 JUSTIFY LEFT PADDING 2 TEXT PADDING 2',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', '', 1000),
    'DRAWNOTE 35 200 PADDING 1000 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', '', ' 2.50 '),
    'DRAWNOTE 35 200 PADDING 2.5 NOTE',
  );
  for (const value of ['', '   ']) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', '', value),
      'DRAWNOTE 35 200 NOTE',
      `blank padding ${JSON.stringify(value)} keeps the legacy output`,
    );
  }
  for (const value of ['-1', '-0.001', '1000.1', 'NaN', 'Infinity', 'x', '2 3', 1001, -1, NaN, Infinity]) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', '', value),
      null,
      `invalid padding ${String(value)}`,
    );
  }
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', '', 0),
    'DRAWNOTE 35 200 PADDING 0 NOTE',
  );
});

test('isDrawNoteArgument admits PADDING and refuses bad values and duplicates', () => {
  for (const argument of [
    '10 20 PADDING 0 Note',
    '10 20 PADDING 2 Note',
    '10 20 PADDING 1000 Note',
    '10 20 padding 2.5 Note',
    '10 20 PADDING 1e3 Note',
    'BORDER 10 20 LEADER 1 2 HEIGHT 5 ANGLE 30 JUSTIFY CENTER PADDING 2 Note',
    '10 20 HEIGHT 5 PADDING 2 JUSTIFY LEFT Note',
    '10 20 JUSTIFY CENTER PADDING 2 ANGLE 30 Note',
    '10 20 PADDING 2 TEXT PADDING 3',
    '10 20 TEXT PADDING 2',
    '10 20 HEIGHT 5 ANGLE 30 JUSTIFY LEFT PADDING 2 TEXT HEIGHT 5',
  ]) {
    assert.equal(isDrawNoteArgument(argument), true, argument);
  }
  for (const argument of [
    '',
    '10 20 PADDING',
    '10 20 PADDING 2',
    '10 20 PADDING -1 Note',
    '10 20 PADDING -0.001 Note',
    '10 20 PADDING 1000.1 Note',
    '10 20 PADDING NaN Note',
    '10 20 PADDING inf Note',
    '10 20 PADDING x Note',
    '10 20 PADDING 2 PADDING 3 Note',
    '10 20 HEIGHT 5 PADDING PADDING 3 Note',
    '10 20 PADDING 2 TEXT',
    'BORDER 10 20 PADDING',
    'BORDER 10 20 PADDING -1 Note',
  ]) {
    assert.equal(isDrawNoteArgument(argument), false, argument);
  }
});

test('the note panel exposes the padding input and keeps one cad_command funnel', async () => {
  const source = await readModule(PANEL_PATH);
  assert.match(source, /const \[padding, setPadding\] = useState\(''\);/);
  assert.match(source, /drawNoteCommand\(x, y, text, leaderX, leaderY, border, height, angle, justify, padding, borderShape\)/);
  assert.match(source, /t\('drawing\.note_panel\.padding'\)/);
  assert.match(source, /type="number" step="any" value=\{padding\}/);
  assert.match(source, /setPadding\(event\.currentTarget\.value\)/);
  assert.equal(
    source.match(/invoke\('cad_command'/g)?.length,
    1,
    'the panel dispatches through one funnel',
  );
});

test('both catalogs carry the padding key and the 11459-key set', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(Object.keys(zh).length, 11459);
  assert.equal(Object.keys(en).length, 11459);
  assert.equal(zh['drawing.note_panel.padding'], '边框内边距（mm，可选）');
  assert.equal(en['drawing.note_panel.padding'], 'Border padding (mm, optional)');
  assert.match(zh['drawing.note_panel.hint'], /PADDING/);
  assert.match(en['drawing.note_panel.hint'], /PADDING/);
});

test('the note sources stay small, relative and free of hardcoded Chinese', async () => {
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
