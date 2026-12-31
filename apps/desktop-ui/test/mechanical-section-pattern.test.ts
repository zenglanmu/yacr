// The Drawing tray's section-view panel hatch-pattern control: the pure
// builder is executed and the panel JSX and command-line predicate are read
// as text (the Node runner has no JSX loader). The panel must add an optional,
// empty-by-default pattern select below the view scale, pass it to the helper
// after the view scale, and keep the single `cad_command` funnel. No DOM or
// host is claimed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { sectionViewCommand } from '../src/domains/drawing/section.ts';
import { isSectionViewArgument } from '../src/commands/argument-bom-grammar.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');

const PANEL_PATH = 'domains/drawing/SectionPanel.tsx';

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('sectionViewCommand appends PATTERN only for the three ANSI names', () => {
  assert.equal(sectionViewCommand(0, 30, 100, 30), 'SECTIONVIEW 0 30 100 30');
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, undefined, undefined),
    'SECTIONVIEW 0 30 100 30',
  );
  assert.equal(sectionViewCommand(0, 30, 100, 30, undefined, undefined, undefined, ''), 'SECTIONVIEW 0 30 100 30');
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, undefined, '   '),
    'SECTIONVIEW 0 30 100 30',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, undefined, 'ANSI31'),
    'SECTIONVIEW 0 30 100 30 PATTERN ANSI31',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, undefined, ' ansi32 '),
    'SECTIONVIEW 0 30 100 30 PATTERN ANSI32',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, undefined, undefined, 'AnSi37'),
    'SECTIONVIEW 0 30 100 30 PATTERN ANSI37',
  );
  // The pattern always follows ANGLE, SCALE and VIEWSCALE, whatever the panel
  // input order.
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '30', '2', '0.5', 'ansi32'),
    'SECTIONVIEW 0 30 100 30 ANGLE 30 SCALE 2 VIEWSCALE 0.5 PATTERN ANSI32',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '', '', '', 'ansi37'),
    'SECTIONVIEW 0 30 100 30 PATTERN ANSI37',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, undefined, '2', undefined, 'ANSI31'),
    'SECTIONVIEW 0 30 100 30 SCALE 2 PATTERN ANSI31',
  );
  // Invalid pattern names refuse the whole command.
  for (const bad of ['ANSI30', 'ANSI33', 'ANSI310', 'ansi3', '31', 'x', 'ANSI31 ANSI32']) {
    assert.equal(
      sectionViewCommand(0, 30, 100, 30, '30', '2', '0.5', bad),
      null,
      bad,
    );
  }
  // Earlier validation (cut line, angle, scale, view scale) still wins.
  assert.equal(sectionViewCommand(5, 5, 5, 5, '30', '2', '0.5', 'ANSI32'), null);
  assert.equal(sectionViewCommand(0, 30, 100, 30, 'NaN', '2', '0.5', 'ANSI32'), null);
  assert.equal(sectionViewCommand(0, 30, 100, 30, '30', '0', '0.5', 'ANSI32'), null);
  assert.equal(sectionViewCommand(0, 30, 100, 30, '30', '2', '0', 'ANSI32'), null);
  // The five-, six- and seven-argument legacy call shapes keep their old output.
  assert.equal(sectionViewCommand(0, 30, 100, 30, '30'), 'SECTIONVIEW 0 30 100 30 ANGLE 30');
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '30', '2'),
    'SECTIONVIEW 0 30 100 30 ANGLE 30 SCALE 2',
  );
  assert.equal(
    sectionViewCommand(0, 30, 100, 30, '30', '2', '0.5'),
    'SECTIONVIEW 0 30 100 30 ANGLE 30 SCALE 2 VIEWSCALE 0.5',
  );
});

test('isSectionViewArgument accepts PATTERN in any order and refuses bad pattern tokens', () => {
  for (const argument of [
    '0 0 10 10',
    '0 0 10 10 PATTERN ANSI31',
    '0 0 10 10 pattern ansi32',
    '0 0 10 10 PATTERN ANSI37',
    '0 0 10 10 ANGLE 45 PATTERN ANSI31',
    '0 0 10 10 PATTERN ANSI32 SCALE 2',
    '0 0 10 10 VIEWSCALE 0.5 PATTERN ANSI37',
    '0 0 10 10 PATTERN ANSI31 ANGLE 45 SCALE 2 VIEWSCALE 0.5',
    '0 0 10 10 viewscale 0.5 scale 2 angle 30 pattern ansi37',
    '0 0 10 10 scale 2 pattern ansi32 angle -30 viewscale 1000',
  ]) {
    assert.equal(isSectionViewArgument(argument), true, argument);
  }
  for (const argument of [
    '0 0 10 10 PATTERN',
    '0 0 10 10 PATTERN ANSI33',
    '0 0 10 10 PATTERN ANSI30',
    '0 0 10 10 pattern 31',
    '0 0 10 10 PATTERN ANSI31 PATTERN ANSI32',
    '0 0 10 10 PATTERN ANSI31 PATTERN',
    '0 0 10 10 ANGLE 30 PATTERN',
    '0 0 10 10 PATTERN ANSI31 BOGUS 1',
    '0 0 1 1 PATTERN ANSI31 ANGLE 45 ANGLE 30',
  ]) {
    assert.equal(isSectionViewArgument(argument), false, argument);
  }
});

test('the section panel adds the hatch pattern select and passes it to the helper', async () => {
  const source = await readModule(PANEL_PATH);
  assert.ok(
    source.includes("const [pattern, setPattern] = useState('');"),
    'pattern starts empty',
  );
  assert.ok(
    source.includes("<span>{t('drawing.section.pattern')}</span>"),
    'the pattern select is labelled',
  );
  assert.ok(source.includes('<select value={pattern}'), 'the pattern select is controlled');
  assert.ok(
    source.includes('onChange={event => setPattern(event.currentTarget.value)}'),
    'the pattern select updates its state',
  );
  for (const option of [
    '<option value="ANSI31">{t(\'drawing.section.pattern_ansi31\')}</option>',
    '<option value="ANSI32">{t(\'drawing.section.pattern_ansi32\')}</option>',
    '<option value="ANSI37">{t(\'drawing.section.pattern_ansi37\')}</option>',
  ]) {
    assert.ok(source.includes(option), option);
  }
  assert.ok(
    source.includes("<option value=\"\">{t('drawing.note_panel.justify_default')}</option>"),
    'the empty default option reuses the existing Default copy',
  );
  const viewScaleAt = source.indexOf("t('drawing.section.viewscale')");
  const patternAt = source.indexOf("t('drawing.section.pattern')");
  assert.ok(viewScaleAt >= 0 && patternAt > viewScaleAt, 'pattern sits below view scale');
  assert.ok(
    source.includes(
      'sectionViewCommand(values.x1, values.y1, values.x2, values.y2, angle, scale, viewScale, pattern)',
    ),
    'the helper receives the pattern after the view scale',
  );
  assert.equal((source.match(/invoke\('cad_command'/g) ?? []).length, 1, 'one command funnel');
  assert.doesNotMatch(source, /[\u4e00-\u9fff]/, 'no hard-coded CJK in the panel source');
  assert.ok(physicalLines(source) <= 1000, 'the panel stays within the code-file size gate');
});

test('both catalogs carry the four pattern keys with exact copy and the 11519-key set', () => {
  assert.equal(Object.keys(zh).length, 11519);
  assert.equal(Object.keys(en).length, 11519);
  assert.equal(zh['drawing.section.pattern'], '剖面线图案');
  assert.equal(en['drawing.section.pattern'], 'Hatch pattern');
  assert.equal(zh['drawing.section.pattern_ansi31'], 'ANSI31');
  assert.equal(en['drawing.section.pattern_ansi31'], 'ANSI31');
  assert.equal(zh['drawing.section.pattern_ansi32'], 'ANSI32');
  assert.equal(en['drawing.section.pattern_ansi32'], 'ANSI32');
  assert.equal(zh['drawing.section.pattern_ansi37'], 'ANSI37');
  assert.equal(en['drawing.section.pattern_ansi37'], 'ANSI37');
});
