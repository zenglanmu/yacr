// Custom metric trapezoidal `HOLE ... THREAD Tr<major>x<pitch>` support: the
// host-mirrored resolver, the local builder, the command-line syntax gate and
// the unchanged standard-table panel options.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  customMetricThread,
  customTrapezoidalThread,
  holeCommand,
  INCH_THREADS,
  METRIC_THREADS,
  THREAD_STANDARDS,
  threadStandard,
} from '../src/domains/mechanical/hole.ts';
import { isHoleArgument } from '../src/commands/argument-hole-grammar.ts';

test('the standard tables stay 76 names and trapezoidal threads do not enter them', () => {
  assert.equal(METRIC_THREADS.length, 26);
  assert.equal(INCH_THREADS.length, 23);
  assert.equal(THREAD_STANDARDS.length, 76, '26 metric plus 23 unified inch plus 9 BSPP plus 9 BSPT plus 9 NPT pipe');
  assert.equal(
    THREAD_STANDARDS.some(thread => thread.name.startsWith('Tr')),
    false,
    'a custom trapezoidal designation is not a table entry',
  );
  assert.equal(threadStandard('Tr10x2')?.name, 'Tr10x2', 'the lookup falls back to custom trapezoidal');
  assert.equal(threadStandard('tr10X2')?.name, 'Tr10x2');
  assert.equal(threadStandard('TR10.0x2.00')?.name, 'Tr10x2');
  assert.equal(threadStandard('Tr6x1')?.tapDrill, 5);
  assert.equal(threadStandard('Tr20x3')?.tapDrill, 17);
  assert.equal(threadStandard('M10x1.25')?.tapDrill, 8.8, 'the standard table is unchanged');
  assert.equal(customMetricThread('Tr10x2'), null, 'the metric parser ignores Tr');
});

test('the custom trapezoidal resolver canonicalises and derives the major-minus-pitch tap drill', () => {
  assert.deepEqual(customTrapezoidalThread('Tr10x2'), {
    name: 'Tr10x2',
    nominal: 10,
    tapDrill: 8,
  });
  assert.deepEqual(customTrapezoidalThread('tr10X2'), {
    name: 'Tr10x2',
    nominal: 10,
    tapDrill: 8,
  });
  assert.deepEqual(customTrapezoidalThread('TR10.0x2.00'), {
    name: 'Tr10x2',
    nominal: 10,
    tapDrill: 8,
  });
  assert.deepEqual(customTrapezoidalThread('Tr6x1'), {
    name: 'Tr6x1',
    nominal: 6,
    tapDrill: 5,
  });
  assert.deepEqual(customTrapezoidalThread('Tr20x3'), {
    name: 'Tr20x3',
    nominal: 20,
    tapDrill: 17,
  });
  assert.equal(customTrapezoidalThread('Tr+10x+2')?.name, 'Tr10x2', 'the Rust decimal shape allows a plus sign');
  assert.equal(threadStandard('Tr10x2')?.name, 'Tr10x2');
});

test('the custom trapezoidal resolver refuses malformed and out-of-range designations', () => {
  for (const token of [
    'Tr10',
    'Tr10x',
    'Tr10x12',
    'Tr10x10',
    'Tr0x2',
    'Tr10x0',
    'Tr10x-1',
    'Tr-10x1',
    'Tr10xabc',
    'Tr10x1x2',
    'Tr10xNaN',
    'Tr10x1.5foo',
    'Tr10x1e0',
    'Tr1000001x1',
    'Tr10x1000001',
    'Tr10.5',
    'Trx2',
    'Tr10x1.',
    'MTr10x2',
    'TrM10x2',
    'M7x1',
    '#12-24',
    '7x2',
  ]) {
    assert.equal(customTrapezoidalThread(token), null, token);
    if (token !== 'M7x1') {
      assert.equal(threadStandard(token), null, token);
    }
  }
});

test('the hole builder accepts trapezoidal threads at their major-minus-pitch tap drill', () => {
  assert.equal(
    holeCommand(0, 0, 8, 5, false, null, null, false, false, 'Tr10x2'),
    'HOLE 0 0 8 5 THREAD Tr10x2',
  );
  assert.equal(
    holeCommand(0, 0, 8, 5, false, null, null, false, false, 'tr10X2'),
    'HOLE 0 0 8 5 THREAD Tr10x2',
    'lowercase tr / uppercase X canonicalise',
  );
  assert.equal(
    holeCommand(0, 0, 8, 5, false, null, null, false, false, 'TR10.0x2.00'),
    'HOLE 0 0 8 5 THREAD Tr10x2',
    'trailing zeros are dropped',
  );
  assert.equal(
    holeCommand(0, 0, 5, 5, false, null, null, false, false, 'Tr6x1'),
    'HOLE 0 0 5 5 THREAD Tr6x1',
  );
  assert.equal(
    holeCommand(0, 0, 17, 5, false, null, null, false, false, 'Tr20x3'),
    'HOLE 0 0 17 5 THREAD Tr20x3',
  );
  assert.equal(
    holeCommand(0, 0, 8, 5, false, null, null, true, false, 'Tr10x2'),
    'HOLE POINT 8 5 THREAD Tr10x2',
  );
  assert.equal(
    holeCommand(0, 0, 8, 5, false, null, null, false, true, 'Tr10x2'),
    'HOLE FACE 8 5 THREAD Tr10x2',
  );
  assert.equal(
    holeCommand(0, 0, 8, 5, false, { diameter: 14, depth: 2 }, null, false, false, 'Tr10x2'),
    'HOLE 0 0 8 5 CBORE 14 2 THREAD Tr10x2',
  );
});

test('the hole builder refuses a trapezoidal thread at the wrong tap drill', () => {
  for (const [diameter, name] of [
    [9, 'Tr10x2'],
    [7, 'Tr10x2'],
    [8, 'Tr6x1'],
    [16, 'Tr20x3'],
    [8, 'Tr20x3'],
  ] as const) {
    assert.equal(
      holeCommand(0, 0, diameter, 5, false, null, null, false, false, name),
      null,
      `${name} at ${diameter}`,
    );
  }
});

test('the numeric and unknown thread paths stay unchanged with Tr tokens', () => {
  assert.equal(
    holeCommand(0, 0, 5, 5, false, null, null, false, false, '8'),
    'HOLE 0 0 5 5 THREAD 8',
    'a numeric THREAD keeps the old no-tap-drill path',
  );
  assert.equal(
    holeCommand(0, 0, 8, 5, false, null, null, false, false, '8'),
    null,
    'a numeric nominal not larger than the hole stays refused',
  );
  for (const name of ['Tr10', 'Tr10x', 'Tr10x12', 'Tr10x10', 'Tr0x2', 'Tr10x0', 'Tr10xabc', 'MTr10x2', 'TrM10x2']) {
    assert.equal(
      holeCommand(0, 0, 8, 5, false, null, null, false, false, name),
      null,
      name,
    );
  }
});

test('the command-line syntax gate admits trapezoidal thread tokens', () => {
  for (const admitted of [
    '1 2 8 5 THREAD Tr10x2',
    '1 2 8 5 THREAD tr10X2',
    '1 2 8 5 THREAD TR10.0x2.00',
    '1 2 8 5 CBORE 10 2 THREAD Tr10x2',
    '1 2 8 5 CSINK 10 90 THREAD Tr10x2',
    'POINT 8 5 THREAD Tr10x2',
    'FACE 8 THROUGH THREAD tr6x1',
    '1 2 8 5 THREAD Tr1000000x999999',
  ]) {
    assert.equal(isHoleArgument(admitted), true, admitted);
  }
  for (const refused of [
    '1 2 8 5 THREAD Tr10',
    '1 2 8 5 THREAD Tr10x',
    '1 2 8 5 THREAD Tr10x12',
    '1 2 8 5 THREAD Tr10x10',
    '1 2 8 5 THREAD Tr0x2',
    '1 2 8 5 THREAD Tr10x0',
    '1 2 8 5 THREAD Tr10x-1',
    '1 2 8 5 THREAD Tr10xabc',
    '1 2 8 5 THREAD Tr10x1e2',
    '1 2 8 5 THREAD MTr10x2',
    '1 2 8 5 THREAD TrM10x2',
    '1 2 8 5 THREAD Tr1000001x1',
    'POINT 8 5 THREAD Tr10x12',
    'FACE 8 THROUGH THREAD Tr10x0',
  ]) {
    assert.equal(isHoleArgument(refused), false, refused);
  }
});

test('the hole tray panel keeps its 76-name standard select and takes Tr as text', async () => {
  const source = await readModule('domains/mechanical/HolePanel.tsx');
  assert.match(source, /THREAD_GROUPS\.map\(group =>/, 'the options come from the grouped table');
  assert.match(source, /<option key=\{entry\.name\} value=\{entry\.name\}>\{entry\.name\}<\/option>/);
  assert.doesNotMatch(source, /customTrapezoidalThread/, 'the panel has no separate trapezoidal picker');
});

test('the hole hints mention the custom trapezoidal Tr<major>x<pitch> and its tap drill', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  assert.match(en['hole.hint'], /Tr<major>x<pitch>/, 'the English hint mentions Tr');
  assert.match(en['hole.hint'], /custom metric trapezoidal/, 'the English hint names the trapezoidal family');
  assert.match(zh['hole.hint'], /Tr<公称直径>x<螺距>/, 'the Chinese hint mentions Tr');
  assert.match(zh['hole.hint'], /自定义梯形螺纹/, 'the Chinese hint names the trapezoidal family');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
});
