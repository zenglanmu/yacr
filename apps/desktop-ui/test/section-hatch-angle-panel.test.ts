// The Drawing tray's section-view panel hatch-angle input: the pure builder is
// imported and executed, and the panel JSX is read as text (the Node runner has
// no JSX loader). The panel must add an optional, empty-by-default angle input
// below the four coordinates, validate it locally, pass it to the helper, and
// keep the single `cad_command` funnel. No DOM or host is claimed.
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

test('sectionViewCommand appends ANGLE only for a finite angle', () => {
  assert.equal(sectionViewCommand(0, 30, 100, 30), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, ''), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, '   '), 'SECTIONVIEW 0 30 100 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, '30'), 'SECTIONVIEW 0 30 100 30 ANGLE 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, 30), 'SECTIONVIEW 0 30 100 30 ANGLE 30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, '-30'), 'SECTIONVIEW 0 30 100 30 ANGLE -30');
  assert.equal(sectionViewCommand(0, 30, 100, 30, ' 45.5 '), 'SECTIONVIEW 0 30 100 30 ANGLE 45.5');
  for (const bad of ['NaN', 'Infinity', '-Infinity', 'x', Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.equal(sectionViewCommand(0, 30, 100, 30, bad), null, String(bad));
  }
  // The cut-line validation still runs before the angle is considered.
  assert.equal(sectionViewCommand(5, 5, 5, 5, '30'), null);
});

test('the section panel adds an optional angle input after the coordinates', async () => {
  const source = await readModule(PANEL_PATH);
  assert.ok(source.includes("const [angle, setAngle] = useState('');"), 'angle starts empty');
  assert.ok(source.includes("<span>{t('drawing.section.angle')}</span>"), 'the angle input is labelled');
  assert.ok(
    source.includes('value={angle}'),
    'the angle input is controlled',
  );
  assert.ok(
    source.includes('onChange={event => setAngle(event.currentTarget.value)}'),
    'the angle input updates its state',
  );
  const coordinatesAt = source.indexOf("COORDS.map(key => (");
  const angleAt = source.indexOf("t('drawing.section.angle')");
  assert.ok(coordinatesAt >= 0 && angleAt > coordinatesAt, 'angle sits below the four coordinates');
  assert.ok(
    source.includes('sectionViewCommand(values.x1, values.y1, values.x2, values.y2, angle, scale, viewScale, pattern)'),
    'the helper receives the angle',
  );
  assert.ok(
    source.includes("angle.trim() !== '' && !Number.isFinite(Number(angle))"),
    'a non-finite angle is rejected locally',
  );
  assert.ok(source.includes("t('drawing.section.angle_invalid')"), 'the local angle refusal is localized');
  assert.ok(source.includes('role="alert"'), 'invalid input and host refusals share the alert line');
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 1, 'one command funnel');
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'no hard-coded CJK in the panel source');
  assert.ok(physicalLines(source) <= 1000, 'the panel stays within the code-file size gate');
});

test('the hatch-angle catalog keys exist in both locales', () => {
  for (const key of ['drawing.section.angle', 'drawing.section.angle_invalid'] as const) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].length > 0 && en[key].length > 0, key);
  }
});
