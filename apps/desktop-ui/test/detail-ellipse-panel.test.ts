// The Drawing tray's detail-view panel elliptical boundary section (round 181).
// The pure builder is imported and executed. The panel JSX is read as text
// (the Node runner has no JSX loader): it must expose empty-by-default model
// inputs for the center, the two semi-axes and the optional rotation angle,
// validate the shared scale locally before the one `cad_command` funnel, and
// share the existing alert/notice lines. No DOM or host is claimed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import { detailEllipseCommand } from '../src/domains/drawing/detail.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PANEL_PATH = 'domains/drawing/DetailPanel.tsx';
const DETAIL_PATH = 'domains/drawing/detail.ts';

const ELLIPSE_KEYS = [
  'drawing.detail_panel.ellipse_title',
  'drawing.detail_panel.ellipse_cx',
  'drawing.detail_panel.ellipse_cy',
  'drawing.detail_panel.ellipse_rx',
  'drawing.detail_panel.ellipse_ry',
  'drawing.detail_panel.ellipse_angle',
  'drawing.detail_panel.ellipse_button',
  'drawing.detail_panel.ellipse_invalid',
] as const;

function physicalLines(text) {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('detailEllipseCommand emits the exact elliptical line without angle or scale', () => {
  assert.equal(detailEllipseCommand(1, 2, 3, 4), 'DETAILVIEW ELLIPSE 1 2 3 4');
  assert.equal(detailEllipseCommand('1', '2', '3', '4'), 'DETAILVIEW ELLIPSE 1 2 3 4');
  assert.equal(detailEllipseCommand(' 1 ', ' 2.5 ', '3', '4'), 'DETAILVIEW ELLIPSE 1 2.5 3 4');
  assert.equal(detailEllipseCommand(-5, -2.5, 0.25, 1e2), 'DETAILVIEW ELLIPSE -5 -2.5 0.25 100');
  assert.equal(detailEllipseCommand('1e2', '2e1', '0.5', '4e1'), 'DETAILVIEW ELLIPSE 100 20 0.5 40');
});

test('detailEllipseCommand appends the optional angle and/or SCALE suffix', () => {
  assert.equal(detailEllipseCommand(1, 2, 3, 4, 30), 'DETAILVIEW ELLIPSE 1 2 3 4 30');
  assert.equal(detailEllipseCommand('1', '2', '3', '4', '30'), 'DETAILVIEW ELLIPSE 1 2 3 4 30');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, -45.5), 'DETAILVIEW ELLIPSE 1 2 3 4 -45.5');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, ' 30 '), 'DETAILVIEW ELLIPSE 1 2 3 4 30');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, undefined, 2), 'DETAILVIEW ELLIPSE 1 2 3 4 SCALE 2');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, undefined, '0.5'), 'DETAILVIEW ELLIPSE 1 2 3 4 SCALE 0.5');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, 30, 0.5), 'DETAILVIEW ELLIPSE 1 2 3 4 30 SCALE 0.5');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, ' 30 ', ' 2 '), 'DETAILVIEW ELLIPSE 1 2 3 4 30 SCALE 2');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, 0, 1000), 'DETAILVIEW ELLIPSE 1 2 3 4 0 SCALE 1000');
});

test('detailEllipseCommand treats an undefined or blank angle as omitted', () => {
  assert.equal(detailEllipseCommand(1, 2, 3, 4, undefined), 'DETAILVIEW ELLIPSE 1 2 3 4');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, ''), 'DETAILVIEW ELLIPSE 1 2 3 4');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, '   '), 'DETAILVIEW ELLIPSE 1 2 3 4');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, '\t\n'), 'DETAILVIEW ELLIPSE 1 2 3 4');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, '', 2), 'DETAILVIEW ELLIPSE 1 2 3 4 SCALE 2');
  assert.equal(detailEllipseCommand(1, 2, 3, 4, '  ', '2'), 'DETAILVIEW ELLIPSE 1 2 3 4 SCALE 2');
});

test('detailEllipseCommand rejects bad centers, non-positive axes, bad angles and bad scales', () => {
  const badCentersAndAxes = [
    ['', 2, 3, 4],
    ['   ', 2, 3, 4],
    [1, '', 3, 4],
    [1, 2, '', 4],
    [1, 2, 3, ''],
    [1, 2, 3, '  '],
    ['x', 2, 3, 4],
    [1, 'NaN', 3, 4],
    [1, 2, 'Infinity', 4],
    [1, 2, 3, '-Infinity'],
    [NaN, 2, 3, 4],
    [1, Infinity, 3, 4],
    [1, 2, -Infinity, 4],
    [1, 2, 0, 4],
    [1, 2, -1, 4],
    [1, 2, 3, 0],
    [1, 2, 3, -0.5],
    [1, 2, -0, 4],
    [1, 2, 3, -0],
  ];
  for (const args of badCentersAndAxes) {
    assert.equal(detailEllipseCommand(...args), null, args.map(String).join(','));
  }
  for (const angle of ['x', 'NaN', 'Infinity', '-Infinity', 'inf', '2 3', NaN, Infinity, -Infinity]) {
    assert.equal(detailEllipseCommand(1, 2, 3, 4, angle), null, JSON.stringify(angle));
  }
  for (const scale of ['0', '-1', 'NaN', 'Infinity', 'inf', '1000.1', 0, -1, NaN, Infinity, 1000.1]) {
    assert.equal(detailEllipseCommand(1, 2, 3, 4, 30, scale), null, JSON.stringify(scale));
  }
  // One bad part refuses the whole line even when the other parts are valid.
  assert.equal(detailEllipseCommand(1, 2, 3, 4, 'abc', 2), null);
  assert.equal(detailEllipseCommand(1, 2, 3, 0, 30, 2), null);
  assert.equal(detailEllipseCommand(1, 2, 3, 4, 30, '1000.1'), null);
});

test('the detail panel adds an elliptical section with five empty inputs and its own button', async () => {
  const source = await readModule(PANEL_PATH);
  for (const [name, setter] of [
    ['ellipseCx', 'setEllipseCx'],
    ['ellipseCy', 'setEllipseCy'],
    ['ellipseRx', 'setEllipseRx'],
    ['ellipseRy', 'setEllipseRy'],
    ['ellipseAngle', 'setEllipseAngle'],
  ]) {
    assert.ok(
      source.includes(`const [${name}, ${setter}] = useState('');`),
      `${name} starts empty`,
    );
  }
  assert.ok(
    source.includes('<fieldset className="drawing-detail__ellipse">'),
    'the ellipse boundary is its own fieldset',
  );
  assert.ok(source.includes("<legend>{t('drawing.detail_panel.ellipse_title')}</legend>"));
  for (const key of ['ellipse_cx', 'ellipse_cy', 'ellipse_rx', 'ellipse_ry', 'ellipse_angle']) {
    assert.ok(
      source.includes(`<span>{t('drawing.detail_panel.${key}')}</span>`),
      `${key} labels its input`,
    );
  }
  for (const key of ELLIPSE_KEYS) {
    assert.ok(source.includes(`t('${key}')`), `the panel reads ${key}`);
  }
  assert.equal(
    (source.match(/<button\b/g) ?? []).length,
    4,
    'circle, rectangle, polygon and ellipse buttons',
  );
  assert.ok(source.includes('onClick={() => void applyEllipse()}'), 'the ellipse button uses its own apply');
  assert.ok(
    source.includes('detailEllipseCommand(ellipseCx, ellipseCy, ellipseRx, ellipseRy, ellipseAngle, scale)'),
    'the ellipse builder receives the typed center, axes, angle and scale',
  );
  assert.ok(source.includes('role="alert"'), 'invalid input and host refusals share the alert line');
  assert.equal((source.match(/const \[error, setError\] = useState\(''\);/g) ?? []).length, 1);
  assert.equal((source.match(/const \[notice, setNotice\] = useState\(''\);/g) ?? []).length, 1);
  const polyAt = source.indexOf('<fieldset className="drawing-detail__poly">');
  const ellipseAt = source.indexOf('<fieldset className="drawing-detail__ellipse">');
  const ellipseButtonAt = source.indexOf('onClick={() => void applyEllipse()}');
  assert.ok(
    polyAt >= 0 && ellipseAt > polyAt && ellipseButtonAt > ellipseAt,
    'the ellipse section follows the polygon section',
  );
});

test('the ellipse validates locally before the one cad_command funnel', async () => {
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
  const applyEllipseAt = source.indexOf('const applyEllipse = async');
  const builderAt = source.indexOf(
    'detailEllipseCommand(ellipseCx, ellipseCy, ellipseRx, ellipseRy, ellipseAngle, scale)',
  );
  assert.ok(applyEllipseAt >= 0 && builderAt > applyEllipseAt, 'the ellipse builds its line through the helper');
  const applyEllipseBlock = source.slice(applyEllipseAt, source.indexOf('};', applyEllipseAt) + 2);
  assert.ok(
    applyEllipseBlock.includes('detailScale(scale) === null'),
    'the ellipse validates the shared scale locally',
  );
  assert.ok(
    applyEllipseBlock.includes("t('drawing.detail_panel.scale_invalid')"),
    'an invalid scale uses the shared scale-invalid message',
  );
  assert.ok(
    applyEllipseBlock.includes("t('drawing.detail_panel.ellipse_invalid')"),
    'the ellipse reports its own invalid message',
  );
  assert.ok(
    applyEllipseBlock.includes(
      'detailEllipseCommand(ellipseCx, ellipseCy, ellipseRx, ellipseRy, ellipseAngle, scale)',
    ),
    'the apply block builds the ellipse line',
  );
  assert.equal(
    applyEllipseBlock.includes('setEllipse'),
    false,
    'no optimistic ellipse state change on dispatch',
  );
});

test('the ellipse section adds no IPC channel, storage or hard-coded CJK', async () => {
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

test('the ellipse section has mechanical-scoped fieldset CSS', async () => {
  const css = await readModule('style.css');
  assert.ok(css.includes(':root[data-domain="mechanical"] .drawing-detail__ellipse {'));
  assert.ok(css.includes(':root[data-domain="mechanical"] .drawing-detail__ellipse > legend {'));
});

test('both catalogs carry the ellipse keys with exact copy and the 11440-key set', () => {
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
  assert.equal(Object.keys(zh).length, 11440);
  assert.equal(Object.keys(en).length, 11440);
  for (const key of ELLIPSE_KEYS) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, `copy for ${key}`);
  }
  assert.equal(zh['drawing.detail_panel.ellipse_title'], '椭圆局部视图');
  assert.equal(en['drawing.detail_panel.ellipse_title'], 'Elliptical detail');
  assert.equal(zh['drawing.detail_panel.ellipse_cx'], '中心 X（模型）');
  assert.equal(zh['drawing.detail_panel.ellipse_cy'], '中心 Y（模型）');
  assert.equal(zh['drawing.detail_panel.ellipse_rx'], '长半轴 RX（模型）');
  assert.equal(zh['drawing.detail_panel.ellipse_ry'], '短半轴 RY（模型）');
  assert.equal(zh['drawing.detail_panel.ellipse_angle'], '旋转角（°，可选）');
  assert.equal(en['drawing.detail_panel.ellipse_cx'], 'Center X (model)');
  assert.equal(en['drawing.detail_panel.ellipse_cy'], 'Center Y (model)');
  assert.equal(en['drawing.detail_panel.ellipse_rx'], 'Major semi-axis RX (model)');
  assert.equal(en['drawing.detail_panel.ellipse_ry'], 'Minor semi-axis RY (model)');
  assert.equal(en['drawing.detail_panel.ellipse_angle'], 'Rotation angle (°, optional)');
  assert.equal(zh['drawing.detail_panel.ellipse_button'], '创建椭圆局部视图');
  assert.equal(en['drawing.detail_panel.ellipse_button'], 'Create elliptical detail');
  assert.equal(
    zh['drawing.detail_panel.ellipse_invalid'],
    '椭圆边界无效：需要有限圆心、正的长/短半轴，以及（可选的）有限旋转角。',
  );
  assert.equal(
    en['drawing.detail_panel.ellipse_invalid'],
    'The ellipse is invalid: a finite center, positive semi-axes (RX and RY), and an optional finite rotation angle are required.',
  );
  for (const hint of [zh['drawing.detail_panel.hint'], en['drawing.detail_panel.hint']]) {
    assert.ok(
      hint.includes('DETAILVIEW ELLIPSE cx cy rx ry [angle-deg]'),
      'the hint names the ellipse command line',
    );
    assert.ok(hint.includes('SCALE'), 'the hint explains the SCALE suffix');
  }
  assert.match(zh['drawing.detail_panel.hint'], /椭圆边界/);
  assert.match(zh['drawing.detail_panel.hint'], /SCALE <factor>/);
  assert.match(en['drawing.detail_panel.hint'], /elliptical boundary/i);
  assert.match(en['drawing.detail_panel.hint'], /SCALE <factor>/);
});

test('the ellipse work stays within the code-file size gate', async () => {
  for (const [name, text] of [
    ['DetailPanel.tsx', await readModule(PANEL_PATH)],
    ['detail.ts', await readModule(DETAIL_PATH)],
    [
      'detail-ellipse-panel.test.ts',
      await readFile(new URL('./detail-ellipse-panel.test.ts', import.meta.url), 'utf8'),
    ],
  ]) {
    assert.ok(physicalLines(text) <= 1000, `${name} is ${physicalLines(text)} lines`);
  }
});
