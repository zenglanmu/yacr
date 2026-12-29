// Round 273: `DRAWNOTE ... JUSTIFY LEFT|CENTER|RIGHT`.
//
// The pure builder is executed, the command-line predicate is executed
// directly, and the panel JSX is read as text (no JSX loader in the Node
// runner). The catalogs keep the five new note-panel keys and the 11306-key
// set.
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

test('drawNoteCommand emits JUSTIFY after HEIGHT/ANGLE and before the TEXT marker', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, '5', '30', 'center'),
    'DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 JUSTIFY CENTER NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', 80, 220, true, '', '-45', 'right'),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 ANGLE -45 JUSTIFY RIGHT NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'HEIGHT 5', '', '', false, '5', '30', 'left'),
    'DRAWNOTE 35 200 HEIGHT 5 ANGLE 30 JUSTIFY LEFT TEXT HEIGHT 5',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', 'Left'),
    'DRAWNOTE 35 200 JUSTIFY LEFT NOTE',
  );
  for (const value of ['', '   ']) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', value),
      'DRAWNOTE 35 200 NOTE',
      `blank justify ${JSON.stringify(value)} keeps the legacy output`,
    );
  }
  for (const value of ['middle', 'centerx', '0', 'left right', 'JUSTIFY']) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', value),
      null,
      `invalid justify ${value}`,
    );
  }
});

test('isDrawNoteArgument admits JUSTIFY and refuses bad values and duplicates', () => {
  for (const argument of [
    '10 20 JUSTIFY LEFT Note',
    '10 20 justify center Note',
    '10 20 Justify Right Note',
    'BORDER 10 20 LEADER 1 2 JUSTIFY CENTER HEIGHT 5 ANGLE 30 Note',
    '10 20 HEIGHT 5 JUSTIFY RIGHT ANGLE 30 Note',
    '10 20 JUSTIFY CENTER TEXT JUSTIFY LEFT',
    '10 20 TEXT JUSTIFY CENTER',
    '10 20 HEIGHT 5 ANGLE 30 JUSTIFY LEFT TEXT HEIGHT 5',
  ]) {
    assert.equal(isDrawNoteArgument(argument), true, argument);
  }
  for (const argument of [
    '',
    '10 20 JUSTIFY',
    '10 20 JUSTIFY LEFT',
    '10 20 JUSTIFY MIDDLE Note',
    '10 20 JUSTIFY x Note',
    '10 20 JUSTIFY CENTERX Note',
    '10 20 JUSTIFY LEFT JUSTIFY RIGHT Note',
    '10 20 HEIGHT 5 JUSTIFY',
    '10 20 JUSTIFY CENTER TEXT',
    'BORDER 10 20 JUSTIFY',
  ]) {
    assert.equal(isDrawNoteArgument(argument), false, argument);
  }
});

test('the note panel exposes the justify select and keeps one cad_command funnel', async () => {
  const source = await readModule(PANEL_PATH);
  assert.match(source, /const \[justify, setJustify\] = useState\(''\);/);
  assert.match(source, /drawNoteCommand\(x, y, text, leaderX, leaderY, border, height, angle, justify, padding, borderShape\)/);
  assert.match(source, /<select value=\{justify\} onChange=\{event => setJustify\(event\.currentTarget\.value\)\}>/);
  for (const value of ['', 'left', 'center', 'right']) {
    assert.match(source, new RegExp(`<option value="${value}">`));
  }
  assert.match(source, /t\('drawing\.note_panel\.justify'\)/);
  assert.match(source, /t\('drawing\.note_panel\.justify_default'\)/);
  assert.match(source, /t\('drawing\.note_panel\.justify_left'\)/);
  assert.match(source, /t\('drawing\.note_panel\.justify_center'\)/);
  assert.match(source, /t\('drawing\.note_panel\.justify_right'\)/);
  assert.equal(
    source.match(/invoke\('cad_command'/g)?.length,
    1,
    'the panel dispatches through one funnel',
  );
});

test('both catalogs carry the five justify keys and the 11306-key set', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(Object.keys(zh).length, 11306);
  assert.equal(Object.keys(en).length, 11306);
  assert.equal(zh['drawing.note_panel.justify'], '文本对齐');
  assert.equal(en['drawing.note_panel.justify'], 'Text alignment');
  assert.equal(zh['drawing.note_panel.justify_default'], '默认');
  assert.equal(en['drawing.note_panel.justify_default'], 'Default');
  assert.equal(zh['drawing.note_panel.justify_left'], '左');
  assert.equal(en['drawing.note_panel.justify_left'], 'Left');
  assert.equal(zh['drawing.note_panel.justify_center'], '居中');
  assert.equal(en['drawing.note_panel.justify_center'], 'Center');
  assert.equal(zh['drawing.note_panel.justify_right'], '右');
  assert.equal(en['drawing.note_panel.justify_right'], 'Right');
  assert.match(zh['drawing.note_panel.hint'], /JUSTIFY/);
  assert.match(en['drawing.note_panel.hint'], /JUSTIFY/);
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
