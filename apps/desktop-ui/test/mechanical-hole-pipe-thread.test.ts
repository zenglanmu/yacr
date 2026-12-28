// BSPP (ISO 228) parallel pipe `HOLE ... THREAD G1/8..G2` support (r266):
// the host-mirrored table (9 rows, 76 standards total), case-insensitive
// canonical lookup, the local builder's tap-drill check, the command-line
// syntax gate and the unchanged standard-table panel options.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  customMetricThread,
  customTrapezoidalThread,
  holeCommand,
  inchThread,
  metricThread,
  PIPE_THREADS,
  pipeThread,
  THREAD_STANDARDS,
  threadStandard,
} from '../src/domains/mechanical/hole.ts';
import { isHoleArgument } from '../src/commands/argument-hole-grammar.ts';

const HOST_PIPE = [
  ['G1/8', 9.728, 8.8],
  ['G1/4', 13.157, 11.8],
  ['G3/8', 16.662, 15.25],
  ['G1/2', 20.955, 19],
  ['G3/4', 26.441, 24.5],
  ['G1', 33.249, 30.75],
  ['G1-1/4', 41.91, 39],
  ['G1-1/2', 47.803, 44],
  ['G2', 59.614, 56],
] as const;

test('the nine BSPP pipe rows mirror the host table and total 76 standards', () => {
  assert.deepEqual(
    PIPE_THREADS.map(thread => [thread.name, thread.nominal, thread.tapDrill]),
    HOST_PIPE,
    'the pipe rows match the Rust host table',
  );
  assert.equal(PIPE_THREADS.length, 9);
  assert.equal(THREAD_STANDARDS.length, 76, '26 metric + 23 inch + 9 BSPP G + 9 BSPT R + 9 NPT');
  assert.deepEqual(
    THREAD_STANDARDS.slice(-27, -18).map(thread => thread.name),
    PIPE_THREADS.map(thread => thread.name),
    'the BSPP G names sit between metric+inch and the appended BSPT R and NPT names',
  );
  assert.equal(threadStandard('G1/2')?.name, 'G1/2');
  assert.equal(threadStandard('G1/2')?.nominal, 20.955);
  assert.equal(threadStandard('G1/2')?.tapDrill, 19);
  assert.equal(threadStandard('G1/8')?.nominal, 9.728);
  assert.equal(threadStandard('G1/8')?.tapDrill, 8.8);
  assert.equal(threadStandard('G1-1/4')?.nominal, 41.91);
  assert.equal(threadStandard('G1-1/4')?.tapDrill, 39);
  assert.equal(threadStandard('G1-1/2')?.tapDrill, 44);
  assert.equal(threadStandard('G2')?.nominal, 59.614);
  assert.equal(threadStandard('G2')?.tapDrill, 56);
  assert.equal(metricThread('G1/2'), null, 'the metric lookup ignores pipe names');
  assert.equal(inchThread('G1/2'), null, 'the inch lookup ignores pipe names');
  assert.equal(pipeThread('G1/2')?.name, 'G1/2');
  assert.equal(pipeThread('g1/2')?.name, 'G1/2');
});

test('pipe names resolve case-insensitively and refuse non-canonical spellings', () => {
  for (const [input, canonical] of [
    ['g1/8', 'G1/8'],
    [' g1/2 ', 'G1/2'],
    ['g3/4', 'G3/4'],
    ['g1', 'G1'],
    ['g1-1/4', 'G1-1/4'],
    [' G1-1/2 ', 'G1-1/2'],
    ['g2', 'G2'],
  ] as const) {
    assert.equal(threadStandard(input)?.name, canonical, input);
  }
  for (const refused of [
    'G1/16',
    'G1/2x',
    'G',
    'G1.1/4',
    'G1/2-14',
    'Gx1',
    'G1/2x1',
    'G21/2',
    'G-1/2',
  ]) {
    assert.equal(threadStandard(refused), null, refused);
  }
  assert.equal(threadStandard('G1/2')?.name, 'G1/2', 'the table lookup wins');
  assert.equal(threadStandard('M20x1.5')?.name, 'M20x1.5', 'custom metric is unchanged');
  assert.equal(threadStandard('Tr20x2')?.name, 'Tr20x2', 'custom trapezoidal is unchanged');
  assert.equal(customMetricThread('G1/2'), null, 'G never enters the custom metric parser');
  assert.equal(customTrapezoidalThread('G1/2'), null, 'G never enters the custom trapezoidal parser');
});

test('the hole builder accepts pipe standards only at their tap drill', () => {
  for (const [name, , tapDrill] of HOST_PIPE) {
    assert.equal(
      holeCommand(0, 0, tapDrill, 5, false, null, null, false, false, name),
      `HOLE 0 0 ${tapDrill} 5 THREAD ${name}`,
      `${name} at its tap drill`,
    );
    assert.equal(
      holeCommand(0, 0, tapDrill, 5, false, null, null, false, false, ` ${name.toLowerCase()} `),
      `HOLE 0 0 ${tapDrill} 5 THREAD ${name}`,
      `${name} lowercase input writes the canonical name`,
    );
    assert.equal(
      holeCommand(0, 0, tapDrill + 0.1, 5, false, null, null, false, false, name),
      null,
      `${name} refuses a wrong tap drill`,
    );
  }
  assert.equal(
    holeCommand(0, 0, 19, 5, false, null, null, false, false, 'g1/2'),
    'HOLE 0 0 19 5 THREAD G1/2',
  );
  assert.equal(
    holeCommand(0, 0, 19, 5, false, null, null, true, false, 'G1/2'),
    'HOLE POINT 19 5 THREAD G1/2',
  );
  assert.equal(
    holeCommand(0, 0, 19, 5, false, null, null, false, true, 'G1/2'),
    'HOLE FACE 19 5 THREAD G1/2',
  );
  assert.equal(
    holeCommand(0, 0, 19, 5, false, { diameter: 24, depth: 2 }, null, false, false, 'G1/2'),
    'HOLE 0 0 19 5 CBORE 24 2 THREAD G1/2',
  );
  assert.equal(
    holeCommand(0, 0, 19, 5, false, null, { diameter: 24, angle: 90 }, false, false, 'G1/2'),
    'HOLE 0 0 19 5 CSINK 24 90 THREAD G1/2',
  );
});

test('the hole argument grammar admits pipe names and refuses damaged ones', () => {
  for (const admitted of [
    '1 2 19 5 THREAD G1/2',
    '1 2 19 5 THREAD g1/2',
    '1 2 8.8 THROUGH THREAD G1/8',
    '1 2 39 5 THREAD G1-1/4',
    '1 2 56 5 THREAD g2',
    'POINT 19 5 THREAD G1/2',
    'FACE 19 THROUGH THREAD g1/2',
    '1 2 19 5 CBORE 24 2 THREAD G1/2',
    '1 2 19 5 CSINK 24 90 THREAD g1/2',
  ]) {
    assert.equal(isHoleArgument(admitted), true, admitted);
  }
  for (const refused of [
    '1 2 19 5 THREAD G1/16',
    '1 2 19 5 THREAD G1/2x',
    '1 2 19 5 THREAD G',
    '1 2 19 5 THREAD G1.1/4',
    '1 2 19 5 THREAD G1/2-14',
    'POINT 19 5 THREAD G1/16',
    'FACE 19 THROUGH THREAD G1.1/4',
  ]) {
    assert.equal(isHoleArgument(refused), false, refused);
  }
});

test('the hole tray panel select covers 76 names and fills the tap drill', async () => {
  const source = await readModule('domains/mechanical/HolePanel.tsx');
  assert.match(source, /THREAD_GROUPS\.map\(group =>/, 'the options come from the 76-name grouped table');
  assert.match(source, /<option key=\{entry\.name\} value=\{entry\.name\}>\{entry\.name\}<\/option>/);
  assert.match(source, /setThread\(standard\.name\);/, 'choosing a standard fills the thread field');
  assert.match(source, /setDiameter\(String\(standard\.tapDrill\)\);/, 'choosing a standard fills the tap drill');
  assert.doesNotMatch(source, /PIPE_THREADS/, 'the panel uses the combined table');
  assert.equal(THREAD_STANDARDS.length, 76);
});

test('the hole hints mention the BSPP parallel pipe names without new keys', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  assert.ok(
    en['hole.hint'].includes(
      'BSPP parallel pipe G1/8, G1/4, G3/8, G1/2, G3/4, G1, G1-1/4, G1-1/2, G2',
    ),
    'the English hint lists all nine BSPP pipe names in table order',
  );
  assert.ok(
    zh['hole.hint'].includes(
      'BSPP 平行管螺纹 G1/8、G1/4、G3/8、G1/2、G3/4、G1、G1-1/4、G1-1/2、G2',
    ),
    'the Chinese hint lists all nine BSPP pipe names in table order',
  );
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
});
