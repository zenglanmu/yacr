// The Drawing tray's detail-view panel rectangular boundary section (round
// 117). The pure builder is imported and executed. The panel JSX is read as
// text (the Node runner has no JSX loader): it must expose four empty-by-default
// model-coordinate inputs, validate locally before the one `cad_command`
// funnel, and share the existing alert/notice lines. No DOM or host is claimed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { detailRectCommand, detailViewCommand } from '../src/domains/drawing/detail.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PANEL_PATH = 'domains/drawing/DetailPanel.tsx';
const DETAIL_PATH = 'domains/drawing/detail.ts';

const RECT_KEYS = [
  'drawing.detail_panel.rect_title',
  'drawing.detail_panel.rect_x1',
  'drawing.detail_panel.rect_y1',
  'drawing.detail_panel.rect_x2',
  'drawing.detail_panel.rect_y2',
  'drawing.detail_panel.rect_button',
  'drawing.detail_panel.rect_invalid',
] as const;

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('detailRectCommand emits the exact axis-aligned rectangle line', () => {
  assert.equal(detailRectCommand(10, 10, 60, 40), 'DETAILVIEW RECT 10 10 60 40');
  assert.equal(detailRectCommand('10', '10', '60', '40'), 'DETAILVIEW RECT 10 10 60 40');
  assert.equal(detailRectCommand(' 10 ', ' 10.5 ', '60', '40'), 'DETAILVIEW RECT 10 10.5 60 40');
  assert.equal(detailRectCommand(-5, -2.5, 0, 0.25), 'DETAILVIEW RECT -5 -2.5 0 0.25');
  assert.equal(detailRectCommand('1e2', '2e1', '2e2', '4e1'), 'DETAILVIEW RECT 100 20 200 40');
});

test('detailRectCommand rejects blanks, non-finite numbers and unordered bounds', () => {
  const bad = [
    ['', '0', '10', '10'],
    ['0', '', '10', '10'],
    ['0', '0', '', '10'],
    ['0', '0', '10', ''],
    ['   ', '0', '10', '10'],
    ['0', '  ', '10', '10'],
    ['0', '0', '10', '  '],
    ['x', '0', '10', '10'],
    ['0', 'x', '10', '10'],
    ['0', '0', 'x', '10'],
    ['0', '0', '10', 'x'],
    ['NaN', '0', '10', '10'],
    ['0', 'NaN', '10', '10'],
    ['0', '0', 'Infinity', '10'],
    ['0', '0', '10', '-Infinity'],
    [NaN, 0, 10, 10],
    [0, Infinity, 10, 10],
    [0, 0, 10, -Infinity],
    ['10', '0', '10', '10'],
    ['11', '0', '10', '10'],
    ['0', '10', '10', '10'],
    ['0', '11', '10', '10'],
    ['10', '10', '10', '10'],
  ];
  for (const args of bad) {
    assert.equal(detailRectCommand(...args), null, args.map(String).join(','));
  }
});

test('the circular write line stays exact', () => {
  assert.equal(detailViewCommand(75, 40, 18), 'DETAILVIEW 75 40 18');
  assert.equal(detailViewCommand('75', '40', '18'), 'DETAILVIEW 75 40 18');
  assert.equal(detailViewCommand(75, 40, 0), null);
  assert.equal(detailViewCommand(75, 40, -1), null);
});

test('the detail panel adds a rectangular section with four typed inputs and its own button', async () => {
  const source = await readModule(PANEL_PATH);
  for (const [name, setter] of [
    ['rectX1', 'setRectX1'],
    ['rectY1', 'setRectY1'],
    ['rectX2', 'setRectX2'],
    ['rectY2', 'setRectY2'],
  ]) {
    assert.ok(
      source.includes(`const [${name}, ${setter}] = useState('');`),
      `${name} starts empty`,
    );
  }
  assert.ok(
    source.includes('<fieldset className="drawing-detail__rect">'),
    'the rectangle boundary is its own fieldset',
  );
  assert.ok(source.includes('<legend>{t(\'drawing.detail_panel.rect_title\')}</legend>'));
  for (const key of ['rect_x1', 'rect_y1', 'rect_x2', 'rect_y2']) {
    assert.ok(
      source.includes(`<span>{t('drawing.detail_panel.${key}')}</span>`),
      `${key} labels its input`,
    );
  }
  for (const key of RECT_KEYS) {
    assert.ok(source.includes(`t('${key}')`), `the panel reads ${key}`);
  }
  assert.equal(
    (source.match(/<button\b/g) ?? []).length,
    4,
    'circle, rectangle, polygon and ellipse buttons',
  );
  assert.ok(source.includes('onClick={() => void apply()}'), 'the circle button is unchanged');
  assert.ok(source.includes('onClick={() => void applyRect()}'), 'the rectangle button uses its own apply');
  assert.ok(source.includes('detailRectCommand(rectX1, rectY1, rectX2, rectY2, scale)'));
  assert.ok(source.includes('role="alert"'), 'invalid input and host refusals share the alert line');
  assert.equal((source.match(/const \[error, setError\] = useState\(''\);/g) ?? []).length, 1);
  assert.equal((source.match(/const \[notice, setNotice\] = useState\(''\);/g) ?? []).length, 1);
  const circleButtonAt = source.indexOf('onClick={() => void apply()}');
  const rectAt = source.indexOf('<fieldset className="drawing-detail__rect">');
  const rectButtonAt = source.indexOf('onClick={() => void applyRect()}');
  assert.ok(
    circleButtonAt >= 0 && rectAt > circleButtonAt && rectButtonAt > rectAt,
    'the rectangle section follows the circle section',
  );
});

test('the rectangle validates locally before the one cad_command funnel', async () => {
  const source = await readModule(PANEL_PATH);
  assert.equal(
    (source.match(/invoke\('cad_command'/g) ?? []).length,
    1,
    'the panel dispatches through one funnel',
  );
  const runAt = source.indexOf('const run = async');
  const guardAt = source.indexOf('if (command === null)', runAt);
  const invokeAt = source.indexOf("invoke('cad_command'", runAt);
  assert.ok(runAt >= 0 && guardAt > runAt && invokeAt > guardAt, 'null commands return before dispatch');
  assert.ok(source.includes('setError(invalid);'), 'invalid input is reported locally');
  assert.ok(source.includes('setNotice(command);'), 'only a host-accepted command becomes the notice');
  const applyRectAt = source.indexOf('const applyRect = async');
  const builderAt = source.indexOf('detailRectCommand(rectX1, rectY1, rectX2, rectY2, scale)');
  assert.ok(applyRectAt >= 0 && builderAt > applyRectAt, 'the rectangle builds its line through the helper');
  const applyRectBlock = source.slice(applyRectAt, source.indexOf('};', applyRectAt) + 2);
  assert.equal(
    applyRectBlock.includes('setRect'),
    false,
    'no optimistic rectangle state change on dispatch',
  );
  assert.equal(
    /disabled\s*=/.test(source),
    false,
    'the rectangle button mirrors the existing circle button (no disabled gate)',
  );
});

test('the rectangle section adds no IPC channel, storage or hard-coded CJK', async () => {
  const source = await readModule(PANEL_PATH);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'only the existing cad_command invoke');
  assert.equal(source.includes('fetch('), false, 'no second command channel');
  assert.equal(source.includes('localStorage'), false, 'no new storage');
  assert.equal(source.includes('sessionStorage'), false, 'no new storage');
  assert.equal(
    /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(source),
    false,
    'no hard-coded CJK in the panel',
  );
  assert.ok(source.includes("import { invoke } from '../../host/invoke.ts';"));
  assert.ok(
    source.includes(
      "import { detailEllipseCommand, detailPolyCommand, detailRectCommand, detailScale, detailViewCommand } from './detail.ts';",
    ),
    'the pure helpers come from the drawing detail module',
  );
});

test('both catalogs carry the rectangle keys with exact copy', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of RECT_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `copy for ${key}`);
  }
  assert.equal(zh['drawing.detail_panel.rect_title'], '矩形局部视图');
  assert.equal(en['drawing.detail_panel.rect_title'], 'Rectangular detail');
  assert.equal(zh['drawing.detail_panel.rect_x1'], 'X1（模型）');
  assert.equal(zh['drawing.detail_panel.rect_y1'], 'Y1（模型）');
  assert.equal(zh['drawing.detail_panel.rect_x2'], 'X2（模型）');
  assert.equal(zh['drawing.detail_panel.rect_y2'], 'Y2（模型）');
  assert.equal(en['drawing.detail_panel.rect_x1'], 'X1 (model)');
  assert.equal(en['drawing.detail_panel.rect_y1'], 'Y1 (model)');
  assert.equal(en['drawing.detail_panel.rect_x2'], 'X2 (model)');
  assert.equal(en['drawing.detail_panel.rect_y2'], 'Y2 (model)');
  assert.equal(zh['drawing.detail_panel.rect_button'], '创建矩形局部视图');
  assert.equal(en['drawing.detail_panel.rect_button'], 'Create rectangular detail');
  assert.equal(
    zh['drawing.detail_panel.rect_invalid'],
    '矩形边界无效：需要四个有限数值，且 X1 < X2、Y1 < Y2。',
  );
  assert.equal(
    en['drawing.detail_panel.rect_invalid'],
    'The rectangle is invalid: four finite numbers with X1 < X2 and Y1 < Y2 are required.',
  );
  for (const hint of [zh['drawing.detail_panel.hint'], en['drawing.detail_panel.hint']]) {
    assert.ok(hint.includes('DETAILVIEW RECT x1 y1 x2 y2'), 'the hint keeps the rectangle command line');
  }
  assert.match(zh['drawing.detail_panel.hint'], /圆形边界/);
  assert.match(zh['drawing.detail_panel.hint'], /矩形边界/);
  assert.match(en['drawing.detail_panel.hint'], /circular boundary/i);
  assert.match(en['drawing.detail_panel.hint'], /rectangular boundary/i);
});

test('the rectangle section has mechanical-scoped fieldset CSS', async () => {
  const css = await readModule('style.css');
  assert.ok(css.includes(':root[data-domain="mechanical"] .drawing-detail__rect {'));
  assert.ok(css.includes(':root[data-domain="mechanical"] .drawing-detail__rect > legend {'));
});

test('the detail-panel work stays within the code-file size gate', async () => {
  for (const [name, text] of [
    ['DetailPanel.tsx', await readModule(PANEL_PATH)],
    ['detail.ts', await readModule(DETAIL_PATH)],
    [
      'detail-rect-panel.test.ts',
      await readFile(new URL('./detail-rect-panel.test.ts', import.meta.url), 'utf8'),
    ],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
});
