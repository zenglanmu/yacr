// Custom metric `HOLE ... THREAD M<major>x<pitch>` support: the host-mirrored
// resolver, the local builder, the command-line syntax gate and the unchanged
// standard-table panel options.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  customMetricThread,
  holeCommand,
  INCH_THREADS,
  METRIC_THREADS,
  THREAD_STANDARDS,
  threadStandard,
} from '../src/domains/mechanical/hole.ts';
import { isHoleArgument } from '../src/commands/argument-hole-grammar.ts';

test('the standard tables stay 76 names and custom threads do not enter them', () => {
  assert.equal(METRIC_THREADS.length, 26);
  assert.equal(INCH_THREADS.length, 23);
  assert.equal(THREAD_STANDARDS.length, 76, '26 metric plus 23 unified inch plus 9 BSPP plus 9 BSPT plus 9 NPT pipe');
  assert.equal(
    THREAD_STANDARDS.some(thread => thread.name === 'M7x1'),
    false,
    'a custom designation is not a table entry',
  );
  assert.equal(threadStandard('M7x1')?.name, 'M7x1', 'the lookup falls back to custom metric');
  assert.equal(threadStandard('M6x1')?.name, 'M6x1');
  assert.equal(threadStandard('M10x1.25')?.tapDrill, 8.8, 'the standard table is unchanged');
});

test('the custom metric resolver canonicalises and derives the major-minus-pitch tap drill', () => {
  assert.deepEqual(customMetricThread('M7x1'), {
    name: 'M7x1',
    nominal: 7,
    tapDrill: 6,
  });
  assert.deepEqual(customMetricThread('m7.5X1.25'), {
    name: 'M7.5x1.25',
    nominal: 7.5,
    tapDrill: 6.25,
  });
  assert.equal(customMetricThread('M7x1.0')?.name, 'M7x1');
  assert.equal(customMetricThread('M7.50x1.250')?.name, 'M7.5x1.25');
  assert.equal(customMetricThread('M6x1')?.tapDrill, 5);
  assert.equal(customMetricThread('M+7x+1')?.name, 'M7x1', 'the Rust decimal shape allows a plus sign');
  assert.equal(threadStandard('M7x1')?.name, 'M7x1');
  assert.equal(threadStandard('M10x1.25')?.tapDrill, 8.8, 'the standard table wins');
  assert.equal(threadStandard('M6x0.75')?.tapDrill, 5.2, 'a listed fine pitch wins');
});

test('the custom metric resolver refuses malformed and out-of-range designations', () => {
  for (const token of [
    'M7',
    'M7x',
    'M7x0',
    'M7x8',
    'M7x7',
    'M-7x1',
    'M7x-1',
    'M7x1x2',
    'M7xNaN',
    'M7x1.5foo',
    'M7x1e0',
    'M1000001x1',
    'M7.5',
    'Mx1',
    'M7x1.',
    '.5x1',
    'M7x1000001',
    '#12-24',
    '7x1',
  ]) {
    assert.equal(customMetricThread(token), null, token);
    assert.equal(threadStandard(token), null, token);
  }
});

test('the hole builder accepts custom threads at their major-minus-pitch tap drill', () => {
  assert.equal(
    holeCommand(0, 0, 6, 5, false, null, null, false, false, 'M7x1'),
    'HOLE 0 0 6 5 THREAD M7x1',
  );
  assert.equal(
    holeCommand(0, 0, 6.25, 5, false, null, null, false, false, 'm7.5X1.25'),
    'HOLE 0 0 6.25 5 THREAD M7.5x1.25',
    'lowercase m / uppercase X canonicalise',
  );
  assert.equal(
    holeCommand(0, 0, 6, 5, false, null, null, false, false, 'M7x1.0'),
    'HOLE 0 0 6 5 THREAD M7x1',
    'trailing zeros are dropped',
  );
  assert.equal(
    holeCommand(0, 0, 6, 5, false, null, null, true, false, 'M7x1'),
    'HOLE POINT 6 5 THREAD M7x1',
  );
  assert.equal(
    holeCommand(0, 0, 6, 5, false, null, null, false, true, 'M7x1'),
    'HOLE FACE 6 5 THREAD M7x1',
  );
  assert.equal(
    holeCommand(0, 0, 6, 5, false, { diameter: 10, depth: 2 }, null, false, false, 'M7x1'),
    'HOLE 0 0 6 5 CBORE 10 2 THREAD M7x1',
  );
  assert.equal(
    holeCommand(0, 0, 5, 5, false, null, null, false, false, 'M6x1'),
    'HOLE 0 0 5 5 THREAD M6x1',
    'M6x1 is custom (not the table M6x0.75) and needs 5',
  );
});

test('the hole builder refuses a custom thread at the wrong tap drill', () => {
  for (const [diameter, name] of [
    [5, 'M7x1'],
    [6.5, 'M7x1'],
    [6, 'M7.5x1.25'],
    [8.75, 'M10x1.25'],
    [8, 'M8x1.5'],
  ] as const) {
    assert.equal(
      holeCommand(0, 0, diameter, 5, false, null, null, false, false, name),
      null,
      `${name} at ${diameter}`,
    );
  }
  assert.equal(
    holeCommand(0, 0, 8.8, 5, false, null, null, false, false, 'M10x1.25'),
    'HOLE 0 0 8.8 5 THREAD M10x1.25',
    'the standard table tap drill wins over major - pitch',
  );
});

test('the numeric and unknown thread paths stay unchanged', () => {
  assert.equal(
    holeCommand(0, 0, 6, 5, false, null, null, false, false, '7'),
    'HOLE 0 0 6 5 THREAD 7',
    'a numeric THREAD keeps the old no-tap-drill path',
  );
  assert.equal(
    holeCommand(0, 0, 7, 5, false, null, null, false, false, '7'),
    null,
    'a numeric nominal not larger than the hole stays refused',
  );
  for (const name of ['M7', 'M7x8', 'M7x0', 'M-7x1', '#12-24', 'M7x1.5foo']) {
    assert.equal(
      holeCommand(0, 0, 6, 5, false, null, null, false, false, name),
      null,
      name,
    );
  }
});

test('the command-line syntax gate admits custom metric thread tokens', () => {
  for (const admitted of [
    '1 2 6 5 THREAD M7x1',
    '1 2 6.25 5 THREAD m7.5X1.25',
    '1 2 6 5 THREAD M7x1.0',
    '1 2 6 5 CBORE 10 2 THREAD M7x1',
    '1 2 6 5 CSINK 10 90 THREAD M7x1',
    'POINT 6 5 THREAD M7x1',
    'FACE 6 THROUGH THREAD m7x1',
    '1 2 6 5 THREAD M1000000x999999',
  ]) {
    assert.equal(isHoleArgument(admitted), true, admitted);
  }
  for (const refused of [
    '1 2 6 5 THREAD M7',
    '1 2 6 5 THREAD M7x',
    '1 2 6 5 THREAD M7x0',
    '1 2 6 5 THREAD M7x8',
    '1 2 6 5 THREAD M7x7',
    '1 2 6 5 THREAD M-7x1',
    '1 2 6 5 THREAD M7x1x2',
    '1 2 6 5 THREAD M7xNaN',
    '1 2 6 5 THREAD M7x1.5foo',
    '1 2 6 5 THREAD M1000001x1',
    '1 2 6 5 THREAD #12-24',
    'POINT 6 5 THREAD M7x8',
    'FACE 6 THROUGH THREAD M7x0',
  ]) {
    assert.equal(isHoleArgument(refused), false, refused);
  }
});

test('the hole tray panel keeps its 76-name standard select', async () => {
  const source = await readModule('domains/mechanical/HolePanel.tsx');
  assert.match(source, /THREAD_GROUPS\.map\(group =>/, 'the options come from the grouped table');
  assert.match(source, /<option key=\{entry\.name\} value=\{entry\.name\}>\{entry\.name\}<\/option>/);
  assert.doesNotMatch(source, /customMetricThread/, 'the panel has no separate custom picker');
});
