// The DRAWNOTE write line and note-panel contracts (round 102).
//
// The pure builder is imported and executed. The panel JSX is read as text
// (no JSX loader in the Node runner): it must expose the optional leader
// target inputs, dispatch through the single `cad_command` funnel, and report
// invalid input through `role="alert"`.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { drawNoteCommand } from '../src/domains/drawing/note.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PANEL_PATH = 'domains/drawing/NotePanel.tsx';
const NOTE_PATH = 'domains/drawing/note.ts';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('drawNoteCommand keeps the plain DRAWNOTE line without a leader', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'ROUGH MACHINED FINISH'),
    'DRAWNOTE 35 200 ROUGH MACHINED FINISH',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'ROUGH MACHINED FINISH', '', ''),
    'DRAWNOTE 35 200 ROUGH MACHINED FINISH',
  );
  assert.equal(drawNoteCommand('35', '200', '  TWO SPACES  '), 'DRAWNOTE 35 200 TWO SPACES');
  assert.equal(drawNoteCommand(35, 200, 'NOTE', '   ', '  '), 'DRAWNOTE 35 200 NOTE');
  assert.equal(drawNoteCommand(35, 200, '   '), null);
  assert.equal(drawNoteCommand(35, 200, 'x'.repeat(257)), null);
  assert.equal(drawNoteCommand(35, 200, 'BAD\nLINE'), null);
  assert.equal(drawNoteCommand('x', 200, 'NOTE'), null);
});

test('drawNoteCommand emits LEADER tx ty when both leader targets are finite numbers', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'SEE DETAIL', 80, 220),
    'DRAWNOTE 35 200 LEADER 80 220 SEE DETAIL',
  );
  assert.equal(
    drawNoteCommand('35', '200', '  TWO SPACES  ', '80', '220'),
    'DRAWNOTE 35 200 LEADER 80 220 TWO SPACES',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '80.50', '-12.25'),
    'DRAWNOTE 35 200 LEADER 80.5 -12.25 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '1e2', '2.5'),
    'DRAWNOTE 35 200 LEADER 100 2.5 NOTE',
  );
  assert.equal(drawNoteCommand(35, 200, 'NOTE', 0, -0), 'DRAWNOTE 35 200 LEADER 0 0 NOTE');
});

test('drawNoteCommand refuses half-filled or non-numeric leader targets', () => {
  for (const [leaderX, leaderY] of [
    ['80', ''],
    ['', '220'],
    ['80', '   '],
    ['x', '220'],
    ['80', 'NaN'],
    ['Infinity', '220'],
    [NaN, 220],
    [80, Infinity],
  ]) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', leaderX, leaderY),
      null,
      `${String(leaderX)} / ${String(leaderY)}`,
    );
  }
  assert.equal(
    drawNoteCommand(35, 200, '   ', '80', '220'),
    null,
    'text validation still applies with a leader',
  );
  assert.equal(
    drawNoteCommand('x', 200, 'NOTE', '80', '220'),
    null,
    'note coordinates stay validated',
  );
});

test('drawNoteCommand emits DRAWNOTE BORDER with and without a leader', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'ROUGH MACHINED FINISH', '', '', true),
    'DRAWNOTE BORDER 35 200 ROUGH MACHINED FINISH',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', 80, 220, true),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 NOTE',
  );
  assert.equal(
    drawNoteCommand('35', '200', '  TWO SPACES  ', '80', '220', true),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 TWO SPACES',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false),
    'DRAWNOTE 35 200 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', 80, '', true),
    null,
    'a half-filled leader is still refused with a border',
  );
  assert.equal(drawNoteCommand(35, 200, '   ', '', '', true), null);
  assert.equal(drawNoteCommand('x', 200, 'NOTE', '', '', true), null);
  assert.equal(drawNoteCommand(35, 200, 'x'.repeat(257), '', '', true), null);
  assert.equal(drawNoteCommand(35, 200, 'BAD\nLINE', '', '', true), null);
});

test('drawNoteCommand emits HEIGHT h between the leader and the text', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, '5'),
    'DRAWNOTE 35 200 HEIGHT 5 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, 5),
    'DRAWNOTE 35 200 HEIGHT 5 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', 80, 220, false, '5.5'),
    'DRAWNOTE 35 200 LEADER 80 220 HEIGHT 5.5 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', 80, 220, true, '5'),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', true, '1000'),
    'DRAWNOTE BORDER 35 200 HEIGHT 1000 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, ''),
    'DRAWNOTE 35 200 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', false, '   '),
    'DRAWNOTE 35 200 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', '', '', true),
    'DRAWNOTE BORDER 35 200 NOTE',
    'the legacy six-argument call emits no HEIGHT',
  );
});

test('drawNoteCommand refuses heights outside (0, 1000] and non-numeric heights', () => {
  for (const height of ['0', '-1', '1000.1', 'NaN', 'Infinity', 'x', 0, -1, 1000.1, NaN, Infinity]) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', false, height),
      null,
      String(height),
    );
  }
  assert.equal(drawNoteCommand(35, 200, 'NOTE', 80, 220, true, '0'), null);
});

test('drawNoteCommand emits ANGLE deg after the height and before the text', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '30'),
    'DRAWNOTE 35 200 ANGLE 30 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '5', '-45'),
    'DRAWNOTE 35 200 HEIGHT 5 ANGLE -45 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', 80, 220, false, '', '1e2'),
    'DRAWNOTE 35 200 LEADER 80 220 ANGLE 100 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', 80, 220, true, '5', '-45'),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE -45 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', 0),
    'DRAWNOTE 35 200 ANGLE 0 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', -30),
    'DRAWNOTE 35 200 ANGLE -30 TXT',
  );
  // Number(...) canonicalisation: trailing zeros, whitespace, scientific
  // notation and negative zero.
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '2.50'),
    'DRAWNOTE 35 200 ANGLE 2.5 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', ' 30 '),
    'DRAWNOTE 35 200 ANGLE 30 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '-0'),
    'DRAWNOTE 35 200 ANGLE 0 TXT',
  );
  // A blank angle keeps the legacy output verbatim.
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', ''),
    'DRAWNOTE 35 200 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '   '),
    'DRAWNOTE 35 200 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', 80, 220, true, '5', ''),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 TXT',
  );
});

test('drawNoteCommand refuses non-finite angles', () => {
  for (const angle of ['abc', 'NaN', 'Infinity', '-Infinity', '1e999', '30x', NaN, Infinity]) {
    assert.equal(
      drawNoteCommand(35, 200, 'TXT', '', '', false, '', angle),
      null,
      String(angle),
    );
  }
  assert.equal(drawNoteCommand(35, 200, 'TXT', '', '', false, '0', '30'), null);
  assert.equal(drawNoteCommand(35, 200, 'TXT', 80, '', false, '', '30'), null);
  assert.equal(drawNoteCommand(35, 200, '   ', '', '', false, '', '30'), null);
});

test('drawNoteCommand prefixes literal TEXT when the note starts with HEIGHT, ANGLE or TEXT', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'HEIGHT 5'),
    'DRAWNOTE 35 200 TEXT HEIGHT 5',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'ANGLE 30'),
    'DRAWNOTE 35 200 TEXT ANGLE 30',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TEXT HELLO'),
    'DRAWNOTE 35 200 TEXT TEXT HELLO',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'text hello'),
    'DRAWNOTE 35 200 TEXT text hello',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'HEIGHT'),
    'DRAWNOTE 35 200 TEXT HEIGHT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TEXT'),
    'DRAWNOTE 35 200 TEXT TEXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'HEIGHT 5', 80, 220, true, '5', '30'),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE 30 TEXT HEIGHT 5',
  );
  // A keyword after the first word stays plain text; ordinary notes keep the
  // legacy output verbatim.
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE HEIGHT 5'),
    'DRAWNOTE 35 200 NOTE HEIGHT 5',
  );
  assert.equal(drawNoteCommand(35, 200, 'HEIGHT5'), 'DRAWNOTE 35 200 HEIGHT5');
});

test('drawNoteCommand emits JUSTIFY after ANGLE and before the text', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', 'left'),
    'DRAWNOTE 35 200 JUSTIFY LEFT TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', 'center'),
    'DRAWNOTE 35 200 JUSTIFY CENTER TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', 'RIGHT'),
    'DRAWNOTE 35 200 JUSTIFY RIGHT TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', '  Center  '),
    'DRAWNOTE 35 200 JUSTIFY CENTER TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', 80, 220, true, '5', '-45', 'center'),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE -45 JUSTIFY CENTER TXT',
  );
  // Blank or omitted justification keeps every legacy output verbatim.
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', ''),
    'DRAWNOTE 35 200 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', '   '),
    'DRAWNOTE 35 200 TXT',
  );
  for (const justify of ['middle', 'x', 'centerx', 'left right', '0', 'LEFT;']) {
    assert.equal(
      drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', justify),
      null,
      String(justify),
    );
  }
});

test('drawNoteCommand prefixes literal TEXT for notes starting with JUSTIFY', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'JUSTIFY CENTER'),
    'DRAWNOTE 35 200 TEXT JUSTIFY CENTER',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'justify right'),
    'DRAWNOTE 35 200 TEXT justify right',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'JUSTIFY'),
    'DRAWNOTE 35 200 TEXT JUSTIFY',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'JUSTIFY CENTER', 80, 220, true, '5', '30', 'right'),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE 30 JUSTIFY RIGHT TEXT JUSTIFY CENTER',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE JUSTIFY CENTER'),
    'DRAWNOTE 35 200 NOTE JUSTIFY CENTER',
  );
});

test('drawNoteCommand emits PADDING after JUSTIFY and before the text', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', '', '2'),
    'DRAWNOTE 35 200 PADDING 2 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', '', 0),
    'DRAWNOTE 35 200 PADDING 0 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', '', '1000'),
    'DRAWNOTE 35 200 PADDING 1000 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', '', ' 2.50 '),
    'DRAWNOTE 35 200 PADDING 2.5 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', '', '-0'),
    'DRAWNOTE 35 200 PADDING 0 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', 80, 220, true, '5', '-45', 'center', '2'),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE -45 JUSTIFY CENTER PADDING 2 TXT',
  );
  // Blank or omitted padding keeps every legacy output verbatim.
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', '', ''),
    'DRAWNOTE 35 200 TXT',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', '', '   '),
    'DRAWNOTE 35 200 TXT',
  );
  for (const padding of ['-1', '-0.5', '1000.1', 'NaN', 'Infinity', 'x', '1 2', 1001, -1, NaN, Infinity]) {
    assert.equal(
      drawNoteCommand(35, 200, 'TXT', '', '', false, '', '', '', padding),
      null,
      String(padding),
    );
  }
});

test('drawNoteCommand prefixes literal TEXT for notes starting with PADDING', () => {
  assert.equal(
    drawNoteCommand(35, 200, 'PADDING 2'),
    'DRAWNOTE 35 200 TEXT PADDING 2',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'padding 0'),
    'DRAWNOTE 35 200 TEXT padding 0',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'PADDING'),
    'DRAWNOTE 35 200 TEXT PADDING',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'PADDING 2', 80, 220, true, '5', '30', 'right', '2'),
    'DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE 30 JUSTIFY RIGHT PADDING 2 TEXT PADDING 2',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE PADDING 2'),
    'DRAWNOTE 35 200 NOTE PADDING 2',
  );
});

test('drawNoteCommand emits the optional BORDER style and refuses bad styles', () => {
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
    drawNoteCommand(35, 200, 'NOTE', '', '', true, '', '', '', '', '  Circle  '),
    'DRAWNOTE BORDER CIRCLE 35 200 NOTE',
  );
  // Blank, BOX and the legacy no-shape form all keep the old output verbatim.
  for (const shape of ['', '   ', 'box', 'BOX']) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', true, '', '', '', '', shape),
      'DRAWNOTE BORDER 35 200 NOTE',
      JSON.stringify(shape),
    );
  }
  assert.equal(
    drawNoteCommand(35, 200, 'NOTE', 80, 220, true, '5', '-45', 'center', '2', 'hexagon'),
    'DRAWNOTE BORDER HEXAGON 35 200 LEADER 80 220 HEIGHT 5 ANGLE -45 JUSTIFY CENTER PADDING 2 NOTE',
  );
  assert.equal(
    drawNoteCommand(35, 200, 'HEIGHT 5', 80, 220, true, '', '', '', '', 'diamond'),
    'DRAWNOTE BORDER DIAMOND 35 200 LEADER 80 220 TEXT HEIGHT 5',
  );
  for (const shape of ['square', 'CIRCLEX', 'flag', '0', 'circle triangle']) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', true, '', '', '', '', shape),
      null,
      String(shape),
    );
  }
  for (const shape of ['circle', 'box', 'pentagon']) {
    assert.equal(
      drawNoteCommand(35, 200, 'NOTE', '', '', false, '', '', '', '', shape),
      null,
      `a style without a border is refused: ${shape}`,
    );
  }
});

test('the note panel exposes optional leader inputs and one cad_command funnel', async () => {
  const source = await readModule(PANEL_PATH);
  assert.match(source, /const \[leaderX, setLeaderX\] = useState\(''\);/);
  assert.match(source, /const \[leaderY, setLeaderY\] = useState\(''\);/);
  assert.match(source, /const \[border, setBorder\] = useState\(false\);/);
  assert.match(source, /const \[height, setHeight\] = useState\(''\);/);
  assert.match(source, /const \[angle, setAngle\] = useState\(''\);/);
  assert.match(source, /const \[justify, setJustify\] = useState\(''\);/);
  assert.match(source, /const \[borderShape, setBorderShape\] = useState\(''\);/);
  assert.match(source, /drawNoteCommand\(x, y, text, leaderX, leaderY, border, height, angle, justify, padding, borderShape\)/);
  assert.match(source, /drawing\.note_panel\.border_style/);
  assert.match(source, /value=\{borderShape\}/);
  assert.match(source, /setBorderShape\(event\.currentTarget\.value\)/);
  assert.match(source, /drawing\.note_panel\.leader_x/);
  assert.match(source, /drawing\.note_panel\.leader_y/);
  assert.match(source, /drawing\.note_panel\.height/);
  assert.match(source, /drawing\.note_panel\.angle/);
  assert.match(source, /drawing\.note_panel\.justify/);
  assert.match(source, /drawing\.note_panel\.justify_default/);
  assert.match(source, /drawing\.note_panel\.justify_left/);
  assert.match(source, /drawing\.note_panel\.justify_center/);
  assert.match(source, /drawing\.note_panel\.justify_right/);
  assert.match(source, /<select value=\{justify\} onChange=\{event => setJustify\(event\.currentTarget\.value\)\}>/);
  for (const value of ['', 'left', 'center', 'right']) {
    assert.match(source, new RegExp(`<option value="${value}">`));
  }
  assert.equal(
    source.match(/<option /g)?.length,
    11,
    'the justify select exposes four options and the border-style select six styles plus Default',
  );
  for (const value of ['box', 'circle', 'triangle', 'hexagon', 'diamond', 'pentagon']) {
    assert.match(source, new RegExp(`<option value="${value}">`));
  }
  assert.match(source, /drawing\.note\.border/);
  assert.match(source, /type="checkbox"/);
  assert.match(source, /checked=\{border\}/);
  assert.match(source, /const next = event\.currentTarget\.checked;/);
  assert.match(source, /if \(!next\) setBorderShape\(''\);/);
  assert.match(source, /t\('drawing\.note_panel\.invalid'\)/);
  assert.match(source, /role="alert"/);
  assert.equal(
    source.match(/invoke\('cad_command'/g)?.length,
    1,
    'the panel dispatches through one funnel',
  );
  assert.match(source, /type="number" step="any" value=\{leaderX\}/);
  assert.match(source, /type="number" step="any" value=\{leaderY\}/);
  assert.match(source, /type="number" step="any" value=\{height\}/);
  assert.match(source, /type="number" step="any" value=\{angle\}/);

  const applyAt = source.indexOf('const apply = async () =>');
  const guardAt = source.indexOf('if (command === null)');
  const invokeAt = source.indexOf("invoke('cad_command'");
  assert.ok(applyAt >= 0 && guardAt > applyAt && invokeAt > guardAt, 'local validation precedes dispatch');
});

test('both catalogs carry the same note-panel keys with leader copy', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of [
    'drawing.note_panel.hint',
    'drawing.note_panel.text',
    'drawing.note_panel.add',
    'drawing.note_panel.invalid',
    'drawing.note_panel.leader_x',
    'drawing.note_panel.leader_y',
    'drawing.note_panel.height',
    'drawing.note_panel.angle',
    'drawing.note_panel.justify',
    'drawing.note_panel.justify_default',
    'drawing.note_panel.justify_left',
    'drawing.note_panel.justify_center',
    'drawing.note_panel.justify_right',
    'drawing.note_panel.border_style',
    'drawing.note.border',
  ]) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `copy for ${key}`);
  }
  assert.match(zh['drawing.note_panel.hint'], /引线/);
  assert.match(en['drawing.note_panel.hint'], /leader/i);
  assert.match(zh['drawing.note_panel.invalid'], /引线/);
  assert.match(en['drawing.note_panel.invalid'], /leader/i);
  assert.match(zh['drawing.note_panel.leader_x'], /引线/);
  assert.match(en['drawing.note_panel.leader_x'], /Leader/);
  assert.match(zh['drawing.note_panel.height'], /高度/);
  assert.match(en['drawing.note_panel.height'], /height/i);
  assert.equal(zh['drawing.note_panel.angle'], '旋转角度（度，可选）');
  assert.equal(en['drawing.note_panel.angle'], 'Rotation angle (deg, optional)');
  assert.match(zh['drawing.note_panel.invalid'], /高度/);
  assert.match(en['drawing.note_panel.invalid'], /height/i);
  assert.match(zh['drawing.note_panel.invalid'], /角度/);
  assert.match(en['drawing.note_panel.invalid'], /angle/i);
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
  assert.equal(zh['drawing.note.border'], '边框');
  assert.equal(en['drawing.note.border'], 'Border');
  assert.equal(zh['drawing.note_panel.border_style'], '边框样式');
  assert.equal(en['drawing.note_panel.border_style'], 'Border style');
  assert.equal(zh['drawing.balloon.shape.circle'], '圆形');
  assert.equal(en['drawing.balloon.shape.circle'], 'Circle');
});

test('the note work stays within the code-file size gate', async () => {
  for (const [name, text] of [
    ['NotePanel.tsx', await readModule(PANEL_PATH)],
    ['note.ts', await readModule(NOTE_PATH)],
    [
      'drawing-note.test.ts',
      await readFile(new URL('./drawing-note.test.ts', import.meta.url), 'utf8'),
    ],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
});
