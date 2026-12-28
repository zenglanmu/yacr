// The Drawing tray's section-view panel view-scale input: the pure builder is
// imported and executed, and the panel JSX is read as text (the Node runner
// has no JSX loader). The panel must add an optional, empty-by-default view
// scale input below the hatch scale input, validate it locally (finite, >0,
// <=1000), pass it to the helper after the angle and hatch scale, and keep the
// single `cad_command` funnel. No DOM or host is claimed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { sectionViewCommand, SECTION_VIEW_SCALE_MAX } from '../src/domains/drawing/section.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PANEL_PATH = 'domains/drawing/SectionPanel.tsx';

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('sectionViewCommand appends VIEWSCALE only for a finite positive factor up to 1000', () => {
  assert.equal(SECTION_VIEW_SCALE_MAX, 1000);
  assert.equal(sectionViewCommand(0, 30, 100, 30), 'SECTIONVIEW 0 30 100 30');
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, undefined),
    'SECTIONVIEW 0 30 100 30',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, ''),
    'SECTIONVIEW 0 30 100 30',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, '   '),
    'SECTIONVIEW 0 30 100 30',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, '2'),
    'SECTIONVIEW 0 30 100 30 VIEWSCALE 2',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, 2),
    'SECTIONVIEW 0 30 100 30 VIEWSCALE 2',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, ' 0.5 '),
    'SECTIONVIEW 0 30 100 30 VIEWSCALE 0.5',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, '1000'),
    'SECTIONVIEW 0 30 100 30 VIEWSCALE 1000',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, 1000),
    'SECTIONVIEW 0 30 100 30 VIEWSCALE 1000',
  );
  // ANGLE, then SCALE, then VIEWSCALE, whatever the panel input order.
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '30', '2', '0.5'),
    'SECTIONVIEW 0 30 100 30 ANGLE 30 SCALE 2 VIEWSCALE 0.5',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '', '', '2'),
    'SECTIONVIEW 0 30 100 30 VIEWSCALE 2',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, '2', '0.5'),
    'SECTIONVIEW 0 30 100 30 SCALE 2 VIEWSCALE 0.5',
  );
  for (const bad of [
    '0',
    '-1',
    'NaN',
    'Infinity',
    '-Infinity',
    'x',
    '1000.1',
    Number.NaN,
    Number.POSITIVE_INFINITY,
    Number.NEGATIVE_INFINITY,
    0,
    -0.5,
    1000.5,
    -1000,
  ]) {
    assert.equal(
      sectionViewCommand(0, 30, 100, 30, undefined, undefined, bad),
      null,
      String(bad),
    );
  }
  // A bad angle, hatch scale or degenerate cut line still refuses the command.
  assert.equal(sectionViewCommand(0, 30, 100, 30, 'NaN', '2', '0.5'), null);
  assert.equal(sectionViewCommand(0, 30, 100, 30, '30', '0', '0.5'), null);
  assert.equal(sectionViewCommand(5, 5, 5, 5, '30', '2', '0.5'), null);
  // The six-argument legacy call shape keeps its old output.
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '30', '2'),
    'SECTIONVIEW 0 30 100 30 ANGLE 30 SCALE 2',
  );
});

test('the section panel adds an optional view scale input after the hatch scale', async () => {
  const source = await readModule(PANEL_PATH);
  assert.ok(
    source.includes("const [viewScale, setViewScale] = useState('');"),
    'view scale starts empty',
  );
  assert.ok(
    source.includes("<span>{t('drawing.section.viewscale')}</span>"),
    'the view scale input is labelled',
  );
  assert.ok(source.includes('value={viewScale}'), 'the view scale input is controlled');
  assert.ok(
    source.includes('onChange={event => setViewScale(event.currentTarget.value)}'),
    'the view scale input updates its state',
  );
  const scaleAt = source.indexOf("t('drawing.section.scale')");
  const viewScaleAt = source.indexOf("t('drawing.section.viewscale')");
  assert.ok(scaleAt >= 0, 'the hatch scale input stays present');
  assert.ok(viewScaleAt > scaleAt, 'view scale sits below the hatch scale');
  assert.ok(
    source.includes(
      'sectionViewCommand(values.x1, values.y1, values.x2, values.y2, angle, scale, viewScale, pattern)',
    ),
    'the helper receives the angle, hatch scale and view scale',
  );
  assert.ok(source.includes("viewScale.trim() !== ''"), 'a blank view scale keeps the automatic fit');
  assert.ok(
    source.includes('factor > 0 && factor <= SECTION_VIEW_SCALE_MAX'),
    'a non-positive or over-limit view scale is rejected locally',
  );
  assert.ok(
    source.includes("t('drawing.section.viewscale_invalid')"),
    'the local view scale refusal is localized',
  );
  assert.ok(source.includes('role="alert"'), 'invalid input and host refusals share the alert line');
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 1, 'one command funnel');
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'no hard-coded CJK in the panel source');
  assert.ok(physicalLines(source) <= 1000, 'the panel stays within the code-file size gate');
});

test('the view-scale catalog keys exist in both locales', () => {
  for (const key of [
    'drawing.section.viewscale',
    'drawing.section.viewscale_invalid',
  ] as const) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
  }
  assert.equal(zh['drawing.section.viewscale'], '视图比例（VIEWSCALE）');
  assert.equal(en['drawing.section.viewscale'], 'View scale (VIEWSCALE)');
  assert.equal(
    zh['drawing.section.viewscale_invalid'],
    '视图比例必须是大于 0 且不超过 1000 的有限数值',
  );
  assert.equal(
    en['drawing.section.viewscale_invalid'],
    'The view scale needs a finite number greater than 0 and no more than 1000.',
  );
});
