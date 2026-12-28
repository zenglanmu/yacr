// The Drawing tray's section-view panel hatch-scale input: the pure builder is
// imported and executed, and the panel JSX is read as text (the Node runner has
// no JSX loader). The panel must add an optional, empty-by-default scale input
// below the angle input, validate it locally (finite, >0, <=1000), pass it to
// the helper after the angle, and keep the single `cad_command` funnel. No DOM
// or host is claimed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { sectionViewCommand } from '../src/domains/drawing/section.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PANEL_PATH = 'domains/drawing/SectionPanel.tsx';

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('sectionViewCommand appends SCALE only for a finite positive factor up to 1000', () => {
  assert.equal(sectionViewCommand(0, 30, 100, 30), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, undefined), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, ''), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, '   '), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, '2'), 'SECTIONVIEW 0 30 100 30 SCALE 2');
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, 2), 'SECTIONVIEW 0 30 100 30 SCALE 2');
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, ' 0.5 '), 'SECTIONVIEW 0 30 100 30 SCALE 0.5');
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, '1000'), 'SECTIONVIEW 0 30 100 30 SCALE 1000');
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, 1000), 'SECTIONVIEW 0 30 100 30 SCALE 1000');
  // ANGLE always precedes SCALE, whatever the panel input order.
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '30', '2'),
    'SECTIONVIEW 0 30 100 30 ANGLE 30 SCALE 2',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '', '2'),
    'SECTIONVIEW 0 30 100 30 SCALE 2',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '45.5', 0.5),
    'SECTIONVIEW 0 30 100 30 ANGLE 45.5 SCALE 0.5',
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
  ]) {
    assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, bad), null, String(bad));
  }
  // A bad angle or degenerate cut line still refuses the whole command.
  assert.equal(sectionViewCommand(0, 30, 100, 30, 'NaN', '2'), null);
  assert.equal(sectionViewCommand(5, 5, 5, 5, '30', '2'), null);
  // The five-argument legacy call shape keeps its old output.
  assert.equal(sectionViewCommand(0, 30, 100, 30, '30'), 'SECTIONVIEW 0 30 100 30 ANGLE 30');
});

test('the section panel adds an optional scale input after the angle', async () => {
  const source = await readModule(PANEL_PATH);
  assert.ok(source.includes("const [scale, setScale] = useState('');"), 'scale starts empty');
  assert.ok(source.includes("<span>{t('drawing.section.scale')}</span>"), 'the scale input is labelled');
  assert.ok(source.includes('value={scale}'), 'the scale input is controlled');
  assert.ok(
    source.includes('onChange={event => setScale(event.currentTarget.value)}'),
    'the scale input updates its state',
  );
  const coordinatesAt = source.indexOf('COORDS.map(key => (');
  const angleAt = source.indexOf("t('drawing.section.angle')");
  const scaleAt = source.indexOf("t('drawing.section.scale')");
  assert.ok(coordinatesAt >= 0 && angleAt > coordinatesAt, 'angle sits below the four coordinates');
  assert.ok(scaleAt > angleAt, 'scale sits below the angle');
  assert.ok(
    source.includes('sectionViewCommand(values.x1, values.y1, values.x2, values.y2, angle, scale, viewScale, pattern)'),
    'the helper receives the angle and scale',
  );
  assert.ok(source.includes("scale.trim() !== ''"), 'a blank scale keeps the host default');
  assert.ok(
    source.includes("factor > 0 && factor <= SECTION_HATCH_SCALE_MAX"),
    'a non-positive or over-limit scale is rejected locally',
  );
  assert.ok(
    source.includes("t('drawing.section.scale_invalid')"),
    'the local scale refusal is localized',
  );
  assert.ok(source.includes('role="alert"'), 'invalid input and host refusals share the alert line');
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 1, 'one command funnel');
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'no hard-coded CJK in the panel source');
  assert.ok(physicalLines(source) <= 1000, 'the panel stays within the code-file size gate');
});

test('the hatch-scale catalog keys exist in both locales', () => {
  for (const key of ['drawing.section.scale', 'drawing.section.scale_invalid'] as const) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
  }
});
