// The Drawing tray's detail-view panel polygonal boundary section (round 118).
// The pure builder is imported and executed. The panel JSX is read as text
// (the Node runner has no JSX loader): it must expose an empty-by-default
// polygon text input, validate locally before the one `cad_command` funnel,
// and share the existing alert/notice lines. No DOM or host is claimed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { detailPolyCommand, detailRectCommand, detailViewCommand } from '../src/domains/drawing/detail.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PANEL_PATH = 'domains/drawing/DetailPanel.tsx';
const DETAIL_PATH = 'domains/drawing/detail.ts';

const POLY_KEYS = [
  'drawing.detail_panel.poly_title',
  'drawing.detail_panel.poly_label',
  'drawing.detail_panel.poly_placeholder',
  'drawing.detail_panel.poly_button',
  'drawing.detail_panel.poly_invalid',
] as const;

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('detailPolyCommand emits the exact polygon line for three and five vertices', () => {
  assert.equal(detailPolyCommand('0 0 10 0 5 10'), 'DETAILVIEW POLY 0 0 10 0 5 10');
  assert.equal(detailPolyCommand('0 0 10 0 12 5 5 8 -1 4'), 'DETAILVIEW POLY 0 0 10 0 12 5 5 8 -1 4');
  assert.equal(detailPolyCommand('-5 -2.5 0 0.25 3 4'), 'DETAILVIEW POLY -5 -2.5 0 0.25 3 4');
  assert.equal(detailPolyCommand('0 0 10 0 10 10 0 10'), 'DETAILVIEW POLY 0 0 10 0 10 10 0 10');
});

test('detailPolyCommand collapses whitespace and normalizes numbers like the rectangle line', () => {
  assert.equal(detailPolyCommand('  0   0\t10\n0  5 10  '), 'DETAILVIEW POLY 0 0 10 0 5 10');
  assert.equal(detailPolyCommand('0\t0\r\n10 0\n5 10'), 'DETAILVIEW POLY 0 0 10 0 5 10');
  assert.equal(detailPolyCommand('1e2 2e1 3 4 5 6'), 'DETAILVIEW POLY 100 20 3 4 5 6');
  assert.equal(detailPolyCommand('007 1.0 +2 3.50 -0.0 4'), 'DETAILVIEW POLY 7 1 2 3.5 0 4');
});

test('detailPolyCommand rejects wrong vertex counts, blanks and non-finite tokens', () => {
  const bad = [
    '',
    '   ',
    '\n\t',
    '0',
    '0 0',
    '0 0 10',
    '0 0 10 0',
    '0 0 10 0 5',
    '0 0 10 0 5 10 7',
    'x 0 10 0 5 10',
    '0 0 10 x 5 10',
    '0 0 10 0 5 x',
    'NaN 0 10 0 5 10',
    '0 0 Infinity 0 5 10',
    '0 0 10 0 -Infinity 10',
    '0 0 10 0 5 10 NaN',
  ];
  for (const text of bad) {
    assert.equal(detailPolyCommand(text), null, JSON.stringify(text));
  }
});

test('the circle and rectangle write lines stay exact alongside the polygon builder', () => {
  assert.equal(detailViewCommand(75, 40, 18), 'DETAILVIEW 75 40 18');
  assert.equal(detailRectCommand(10, 10, 60, 40), 'DETAILVIEW RECT 10 10 60 40');
});

test('the detail panel adds a polygonal section with one empty text input and its own button', async () => {
  const source = await readModule(PANEL_PATH);
  assert.ok(
    source.includes("const [polyText, setPolyText] = useState('');"),
    'polyText starts empty',
  );
  assert.ok(
    source.includes('<fieldset className="drawing-detail__poly">'),
    'the polygon boundary is its own fieldset',
  );
  assert.ok(source.includes("<legend>{t('drawing.detail_panel.poly_title')}</legend>"));
  assert.ok(source.includes("<span>{t('drawing.detail_panel.poly_label')}</span>"));
  assert.ok(source.includes('type="text"'), 'the polygon input is a text field');
  assert.ok(source.includes('value={polyText}'), 'the polygon input is controlled');
  assert.ok(
    source.includes("placeholder={t('drawing.detail_panel.poly_placeholder')}"),
    'the placeholder is translated',
  );
  assert.ok(
    source.includes('onChange={event => setPolyText(event.currentTarget.value)}'),
    'typing updates polyText',
  );
  for (const key of POLY_KEYS) {
    assert.ok(source.includes(`t('${key}')`), `the panel reads ${key}`);
  }
  assert.equal(
    (source.match(/<button\b/g) ?? []).length,
    4,
    'circle, rectangle, polygon and ellipse buttons',
  );
  assert.ok(source.includes('onClick={() => void applyPoly()}'), 'the polygon button uses its own apply');
  assert.ok(source.includes('detailPolyCommand(polyText, scale)'), 'the polygon builder receives the typed text');
  assert.ok(source.includes('role="alert"'), 'invalid input and host refusals share the alert line');
  assert.equal((source.match(/const \[error, setError\] = useState\(''\);/g) ?? []).length, 1);
  assert.equal((source.match(/const \[notice, setNotice\] = useState\(''\);/g) ?? []).length, 1);
  const rectAt = source.indexOf('<fieldset className="drawing-detail__rect">');
  const polyAt = source.indexOf('<fieldset className="drawing-detail__poly">');
  const polyButtonAt = source.indexOf('onClick={() => void applyPoly()}');
  assert.ok(
    rectAt >= 0 && polyAt > rectAt && polyButtonAt > polyAt,
    'the polygon section follows the rectangle section',
  );
});

test('the polygon validates locally before the one cad_command funnel', async () => {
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
  const applyPolyAt = source.indexOf('const applyPoly = async');
  const builderAt = source.indexOf('detailPolyCommand(polyText, scale)');
  assert.ok(applyPolyAt >= 0 && builderAt > applyPolyAt, 'the polygon builds its line through the helper');
  const applyPolyBlock = source.slice(applyPolyAt, source.indexOf('};', applyPolyAt) + 2);
  assert.ok(
    applyPolyBlock.includes("t('drawing.detail_panel.poly_invalid')"),
    'the polygon reports its own invalid message',
  );
  assert.equal(
    applyPolyBlock.includes('setPolyText'),
    false,
    'no optimistic polygon state change on dispatch',
  );
  assert.equal(
    /disabled\s*=/.test(source),
    false,
    'the polygon button mirrors the existing circle button (no disabled gate)',
  );
});

test('the polygon section adds no IPC channel, storage or hard-coded CJK', async () => {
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

test('both catalogs carry the polygon keys with exact copy', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  for (const key of POLY_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `copy for ${key}`);
  }
  assert.equal(zh['drawing.detail_panel.poly_title'], '多边形局部视图');
  assert.equal(en['drawing.detail_panel.poly_title'], 'Polygonal detail');
  assert.equal(zh['drawing.detail_panel.poly_label'], '多边形边界（模型坐标）');
  assert.equal(en['drawing.detail_panel.poly_label'], 'Polygon boundary (model coordinates)');
  assert.equal(zh['drawing.detail_panel.poly_placeholder'], 'x1 y1 x2 y2 …（每对为模型坐标顶点）');
  assert.equal(en['drawing.detail_panel.poly_placeholder'], 'x1 y1 x2 y2 … (pairs of model coordinates)');
  assert.equal(zh['drawing.detail_panel.poly_button'], '创建多边形局部视图');
  assert.equal(en['drawing.detail_panel.poly_button'], 'Create polygonal detail');
  assert.equal(
    zh['drawing.detail_panel.poly_invalid'],
    '多边形边界无效：需要至少 3 个顶点（偶数个有限数值），按 x1 y1 x2 y2 … 顺序输入。',
  );
  assert.equal(
    en['drawing.detail_panel.poly_invalid'],
    'The polygon boundary is invalid: at least three vertices (an even list of finite numbers) are required, as x1 y1 x2 y2 …',
  );
  for (const hint of [zh['drawing.detail_panel.hint'], en['drawing.detail_panel.hint']]) {
    assert.ok(hint.includes('DETAILVIEW POLY x1 y1 x2 y2 …'), 'the hint names the polygon command line');
    assert.ok(hint.includes('DETAILVIEW RECT x1 y1 x2 y2'), 'the hint keeps the rectangle command line');
  }
  assert.match(zh['drawing.detail_panel.hint'], /多边形边界/);
  assert.match(zh['drawing.detail_panel.hint'], /圆形边界/);
  assert.match(zh['drawing.detail_panel.hint'], /矩形边界/);
  assert.match(en['drawing.detail_panel.hint'], /polygonal boundary/i);
  assert.match(en['drawing.detail_panel.hint'], /circular boundary/i);
  assert.match(en['drawing.detail_panel.hint'], /rectangular boundary/i);
});

test('the polygon section has mechanical-scoped fieldset CSS', async () => {
  const css = await readModule('style.css');
  assert.ok(css.includes(':root[data-domain="mechanical"] .drawing-detail__poly {'));
  assert.ok(css.includes(':root[data-domain="mechanical"] .drawing-detail__poly > legend {'));
});

test('the detail-panel work stays within the code-file size gate', async () => {
  for (const [name, text] of [
    ['DetailPanel.tsx', await readModule(PANEL_PATH)],
    ['detail.ts', await readModule(DETAIL_PATH)],
    [
      'detail-poly-panel.test.ts',
      await readFile(new URL('./detail-poly-panel.test.ts', import.meta.url), 'utf8'),
    ],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
});
