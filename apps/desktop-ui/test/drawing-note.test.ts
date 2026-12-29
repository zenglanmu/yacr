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
import { NOTE_PATH, PANEL_PATH, en, physicalLines, zh } from "./command-keeps.ts";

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
  assert.match(source, /setBorderShape\(next\)/);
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
