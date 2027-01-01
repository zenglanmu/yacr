// The Drawing tray's detail-view panel optional SCALE input. The pure helper is
// imported and executed; the panel JSX is read as text (the Node runner has no
// JSX loader). Empty/blank means the automatic fit; invalid factors are
// refused locally before the one `cad_command` funnel.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  DETAIL_SCALE_MAX,
  detailPolyCommand,
  detailRectCommand,
  detailScale,
  detailViewCommand,
} from '../src/domains/drawing/detail.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PANEL_PATH = 'domains/drawing/DetailPanel.tsx';
const DETAIL_PATH = 'domains/drawing/detail.ts';

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('detailScale normalizes a valid factor and treats blank as the automatic fit', () => {
  assert.equal(DETAIL_SCALE_MAX, 1000);
  assert.equal(detailScale(undefined), '');
  assert.equal(detailScale(''), '');
  assert.equal(detailScale('   '), '');
  assert.equal(detailScale('\t\n'), '');
  assert.equal(detailScale(2), '2');
  assert.equal(detailScale('2'), '2');
  assert.equal(detailScale(' 0.5 '), '0.5');
  assert.equal(detailScale(1000), '1000');
  assert.equal(detailScale('1e2'), '100');
  assert.equal(detailScale(0.25), '0.25');
});

test('detailScale refuses non-finite, non-positive and over-limit factors', () => {
  const bad = [
    '0', '-0', '-1', '-0.5', 'NaN', 'Infinity', '-Infinity', 'inf', 'x', '2 3',
    '1000.1', '1001',
    0, -0, -1, NaN, Infinity, -Infinity, 1000.1,
  ];
  for (const value of bad) {
    assert.equal(detailScale(value), null, JSON.stringify(value));
  }
});

test('the circle helper appends SCALE only when a factor is present', () => {
  assert.equal(detailViewCommand(75, 40, 18), 'DETAILVIEW 75 40 18');
  assert.equal(detailViewCommand(75, 40, 18, undefined), 'DETAILVIEW 75 40 18');
  assert.equal(detailViewCommand(75, 40, 18, ''), 'DETAILVIEW 75 40 18');
  assert.equal(detailViewCommand(75, 40, 18, '   '), 'DETAILVIEW 75 40 18');
  assert.equal(detailViewCommand(75, 40, 18, '2'), 'DETAILVIEW 75 40 18 SCALE 2');
  assert.equal(detailViewCommand('75', '40', '18', 0.5), 'DETAILVIEW 75 40 18 SCALE 0.5');
  assert.equal(detailViewCommand(75, 40, 18, ' 1000 '), 'DETAILVIEW 75 40 18 SCALE 1000');
  for (const bad of ['0', '-1', 'NaN', 'inf', '1000.1', 0, -1, NaN, Infinity]) {
    assert.equal(detailViewCommand(75, 40, 18, bad), null, JSON.stringify(bad));
  }
});

test('the rectangle helper appends SCALE only when a factor is present', () => {
  assert.equal(detailRectCommand(10, 10, 60, 40), 'DETAILVIEW RECT 10 10 60 40');
  assert.equal(detailRectCommand(10, 10, 60, 40, ''), 'DETAILVIEW RECT 10 10 60 40');
  assert.equal(detailRectCommand(10, 10, 60, 40, '  '), 'DETAILVIEW RECT 10 10 60 40');
  assert.equal(
    detailRectCommand('10', '10', '60', '40', '2'),
    'DETAILVIEW RECT 10 10 60 40 SCALE 2',
  );
  assert.equal(
    detailRectCommand(-5, -2.5, 0, 0.25, 0.5),
    'DETAILVIEW RECT -5 -2.5 0 0.25 SCALE 0.5',
  );
  for (const bad of ['0', '-1', 'NaN', 'inf', '1000.1', 0, -1, NaN, Infinity]) {
    assert.equal(detailRectCommand(10, 10, 60, 40, bad), null, JSON.stringify(bad));
  }
});

test('the polygon helper appends SCALE only when a factor is present', () => {
  assert.equal(detailPolyCommand('0 0 10 0 5 10'), 'DETAILVIEW POLY 0 0 10 0 5 10');
  assert.equal(detailPolyCommand('0 0 10 0 5 10', undefined), 'DETAILVIEW POLY 0 0 10 0 5 10');
  assert.equal(detailPolyCommand('0 0 10 0 5 10', ''), 'DETAILVIEW POLY 0 0 10 0 5 10');
  assert.equal(detailPolyCommand('0 0 10 0 5 10', '  '), 'DETAILVIEW POLY 0 0 10 0 5 10');
  assert.equal(
    detailPolyCommand('  0   0\t10 0  5 10 ', '2'),
    'DETAILVIEW POLY 0 0 10 0 5 10 SCALE 2',
  );
  assert.equal(
    detailPolyCommand('0 0 10 0 5 10', 0.5),
    'DETAILVIEW POLY 0 0 10 0 5 10 SCALE 0.5',
  );
  for (const bad of ['0', '-1', 'NaN', 'inf', '1000.1', 0, -1, NaN, Infinity]) {
    assert.equal(detailPolyCommand('0 0 10 0 5 10', bad), null, JSON.stringify(bad));
  }
});

test('the detail panel adds a blank-by-default scale input wired into all three applies', async () => {
  const source = await readModule(PANEL_PATH);
  assert.ok(
    source.includes("const [scale, setScale] = useState('');"),
    'the scale input starts empty (automatic fit)',
  );
  assert.ok(source.includes("<span>{t('drawing.detail_panel.scale')}</span>"));
  assert.ok(source.includes('value={scale}'), 'the scale input is controlled');
  assert.ok(source.includes('onChange={event => setScale(event.currentTarget.value)}'));
  assert.ok(source.includes('type="number"'), 'the scale input is numeric');
  assert.ok(source.includes('step="any"'), 'fractional factors are accepted');
  assert.ok(
    source.includes(
      "import { detailEllipseCommand, detailPolyCommand, detailRectCommand, detailScale, detailViewCommand } from './detail.ts';",
    ),
    'the helpers and the scale validator come from the drawing detail module',
  );
  assert.ok(
    source.includes('detailViewCommand(cx, cy, radius, scale)'),
    'the circle apply passes the scale',
  );
  assert.ok(
    source.includes('detailRectCommand(rectX1, rectY1, rectX2, rectY2, scale)'),
    'the rectangle apply passes the scale',
  );
  assert.ok(
    source.includes('detailPolyCommand(polyText, scale)'),
    'the polygon apply passes the scale',
  );
  assert.equal(
    (source.match(/detailScale\(scale\) === null/g) ?? []).length,
    4,
    'all four applies validate the scale locally',
  );
  assert.equal(
    (source.match(/t\('drawing\.detail_panel\.scale_invalid'\)/g) ?? []).length,
    4,
    'all four applies share the scale-invalid alert',
  );
  assert.ok(source.includes('setError(invalid);'), 'invalid scale uses the existing alert line');
  assert.ok(source.includes("invoke('cad_command'"), 'the one cad_command funnel is kept');
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'no second IPC channel');
  assert.equal(
    (source.match(/<button\b/g) ?? []).length,
    4,
    'circle, rectangle, polygon and ellipse buttons',
  );
  assert.equal(
    /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/.test(source),
    false,
    'no hard-coded CJK in the panel',
  );
});

test('both catalogs carry the scale keys with exact copy and the 11567-key set', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(Object.keys(zh).length, 11567);
  assert.equal(Object.keys(en).length, 11567);
  assert.equal(zh['drawing.detail_panel.scale'], '比例（SCALE，留空自动适配）');
  assert.equal(en['drawing.detail_panel.scale'], 'Scale (SCALE, blank = automatic fit)');
  assert.equal(
    zh['drawing.detail_panel.scale_invalid'],
    '比例无效：需要大于 0 且不超过 1000 的有限数值，或留空使用自动适配。',
  );
  assert.equal(
    en['drawing.detail_panel.scale_invalid'],
    'The scale is invalid: enter a finite number greater than 0 and at most 1000, or leave it blank for the automatic fit.',
  );
});

test('the scale work stays within the code-file size gate', async () => {
  for (const [name, text] of [
    ['DetailPanel.tsx', await readModule(PANEL_PATH)],
    ['detail.ts', await readModule(DETAIL_PATH)],
    [
      'detail-scale.test.ts',
      await readFile(new URL('./detail-scale.test.ts', import.meta.url), 'utf8'),
    ],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
});
