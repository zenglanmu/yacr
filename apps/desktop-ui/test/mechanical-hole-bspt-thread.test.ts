// BSPT (ISO 7-1 / BS 21) taper pipe `HOLE ... THREAD R1/8..R2` support (r267):
// the host-mirrored table (9 rows, 76 standards total), case-insensitive
// canonical lookup, the local builder's tap-drill check, the command-line
// syntax gate and the unchanged standard-table panel options.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  BSPT_THREADS,
  bsptThread,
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

const HOST_BSPT = [
  ['R1/8', 9.728, 8.6],
  ['R1/4', 13.157, 11.5],
  ['R3/8', 16.662, 15],
  ['R1/2', 20.955, 18.5],
  ['R3/4', 26.441, 24],
  ['R1', 33.249, 30.25],
  ['R1-1/4', 41.91, 39],
  ['R1-1/2', 47.803, 45],
  ['R2', 59.614, 56.5],
] as const;

test('the nine BSPT pipe rows mirror the host table and total 76 standards', () => {
  assert.deepEqual(
    BSPT_THREADS.map(thread => [thread.name, thread.nominal, thread.tapDrill]),
    HOST_BSPT,
    'the taper pipe rows match the Rust host table',
  );
  assert.equal(BSPT_THREADS.length, 9);
  assert.equal(THREAD_STANDARDS.length, 76, '26 metric + 23 inch + 9 BSPP G + 9 BSPT R + 9 NPT');
  assert.deepEqual(
    THREAD_STANDARDS.slice(-18, -9).map(thread => thread.name),
    BSPT_THREADS.map(thread => thread.name),
    'the BSPT R names are appended after metric, inch and BSPP G and ahead of NPT',
  );
  assert.equal(threadStandard('R1/2')?.name, 'R1/2');
  assert.equal(threadStandard('R1/2')?.nominal, 20.955);
  assert.equal(threadStandard('R1/2')?.tapDrill, 18.5);
  assert.equal(threadStandard('R1/8')?.nominal, 9.728);
  assert.equal(threadStandard('R1/8')?.tapDrill, 8.6);
  assert.equal(threadStandard('R1-1/4')?.nominal, 41.91);
  assert.equal(threadStandard('R1-1/4')?.tapDrill, 39);
  assert.equal(threadStandard('R1-1/2')?.tapDrill, 45);
  assert.equal(threadStandard('R2')?.nominal, 59.614);
  assert.equal(threadStandard('R2')?.tapDrill, 56.5);
  assert.equal(metricThread('R1/2'), null, 'the metric lookup ignores BSPT names');
  assert.equal(inchThread('R1/2'), null, 'the inch lookup ignores BSPT names');
  assert.equal(pipeThread('R1/2'), null, 'the BSPP lookup ignores BSPT names');
  assert.equal(bsptThread('R1/2')?.name, 'R1/2');
  assert.equal(bsptThread('r1/2')?.name, 'R1/2');
  assert.equal(bsptThread('G1/2'), null, 'the BSPT lookup ignores BSPP names');
  // G and R stay separate tables: same nominal, different tap drill.
  assert.equal(PIPE_THREADS.find(thread => thread.name === 'G1/2')?.tapDrill, 19);
  assert.equal(BSPT_THREADS.find(thread => thread.name === 'R1/2')?.tapDrill, 18.5);
  assert.equal(threadStandard('G1/2')?.name, 'G1/2');
  assert.equal(threadStandard('G1/2')?.tapDrill, 19);
});

test('bspt names resolve case-insensitively and refuse non-canonical spellings', () => {
  for (const [input, canonical] of [
    ['r1/8', 'R1/8'],
    [' r1/4 ', 'R1/4'],
    ['R3/8', 'R3/8'],
    ['r1/2', 'R1/2'],
    ['r3/4', 'R3/4'],
    ['r1', 'R1'],
    ['r1-1/4', 'R1-1/4'],
    [' R1-1/2 ', 'R1-1/2'],
    ['r2', 'R2'],
  ] as const) {
    assert.equal(threadStandard(input)?.name, canonical, input);
  }
  for (const refused of [
    'R1/16',
    'R1/2x',
    'R',
    'R1.1/4',
    'R1/2-14',
    'Rx1',
    'R1/2x1',
    'R21/2',
    'R-1/2',
  ]) {
    assert.equal(threadStandard(refused), null, refused);
  }
  assert.equal(threadStandard('G1/2')?.name, 'G1/2', 'the BSPP table is unchanged');
  assert.equal(threadStandard('M20x1.5')?.name, 'M20x1.5', 'custom metric is unchanged');
  assert.equal(threadStandard('Tr20x2')?.name, 'Tr20x2', 'custom trapezoidal is unchanged');
  assert.equal(customMetricThread('R1/2'), null, 'R never enters the custom metric parser');
  assert.equal(customTrapezoidalThread('R1/2'), null, 'R never enters the custom trapezoidal parser');
});

test('the hole builder accepts bspt standards only at their tap drill', () => {
  for (const [name, , tapDrill] of HOST_BSPT) {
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
    holeCommand(0, 0, 18.5, 5, false, null, null, false, false, 'r1/2'),
    'HOLE 0 0 18.5 5 THREAD R1/2',
  );
  assert.equal(
    holeCommand(0, 0, 19, 5, false, null, null, false, false, 'R1/2'),
    null,
    'R1/2 refuses the G1/2 tap drill 19',
  );
  assert.equal(
    holeCommand(0, 0, 19, 5, false, null, null, false, false, 'G1/2'),
    'HOLE 0 0 19 5 THREAD G1/2',
    'G1/2 keeps its own 19 tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 18.5, 5, false, null, null, true, false, 'R1/2'),
    'HOLE POINT 18.5 5 THREAD R1/2',
  );
  assert.equal(
    holeCommand(0, 0, 18.5, 5, false, null, null, false, true, 'R1/2'),
    'HOLE FACE 18.5 5 THREAD R1/2',
  );
  assert.equal(
    holeCommand(0, 0, 18.5, 5, false, { diameter: 24, depth: 2 }, null, false, false, 'R1/2'),
    'HOLE 0 0 18.5 5 CBORE 24 2 THREAD R1/2',
  );
  assert.equal(
    holeCommand(0, 0, 18.5, 5, false, null, { diameter: 24, angle: 90 }, false, false, 'R1/2'),
    'HOLE 0 0 18.5 5 CSINK 24 90 THREAD R1/2',
  );
});

test('the hole argument grammar admits bspt names and refuses damaged ones', () => {
  for (const admitted of [
    '1 2 18.5 5 THREAD R1/2',
    '1 2 18.5 5 THREAD r1/2',
    '1 2 8.6 THROUGH THREAD R1/8',
    '1 2 39 5 THREAD R1-1/4',
    '1 2 56.5 5 THREAD r2',
    'POINT 18.5 5 THREAD R1/2',
    'FACE 18.5 THROUGH THREAD r1/2',
    '1 2 18.5 5 CBORE 24 2 THREAD R1/2',
    '1 2 18.5 5 CSINK 24 90 THREAD r1/2',
  ]) {
    assert.equal(isHoleArgument(admitted), true, admitted);
  }
  for (const refused of [
    '1 2 18.5 5 THREAD R1/16',
    '1 2 18.5 5 THREAD R1/2x',
    '1 2 18.5 5 THREAD R',
    '1 2 18.5 5 THREAD R1.1/4',
    '1 2 18.5 5 THREAD R1/2-14',
    'POINT 18.5 5 THREAD R1/16',
    'FACE 18.5 THROUGH THREAD R1.1/4',
  ]) {
    assert.equal(isHoleArgument(refused), false, refused);
  }
});

test('the hole tray panel select covers 76 names and fills the tap drill', async () => {
  const source = await readModule('domains/mechanical/HolePanel.tsx');
  assert.match(source, /THREAD_STANDARDS\.map\(entry =>/, 'the options come from the 76-name table');
  assert.match(source, /<option key=\{entry\.name\} value=\{entry\.name\}>\{entry\.name\}<\/option>/);
  assert.match(source, /setThread\(standard\.name\);/, 'choosing a standard fills the thread field');
  assert.match(source, /setDiameter\(String\(standard\.tapDrill\)\);/, 'choosing a standard fills the tap drill');
  assert.doesNotMatch(source, /BSPT_THREADS/, 'the panel uses the combined table');
  assert.equal(THREAD_STANDARDS.length, 76);
});

test('the hole hints mention the BSPT taper pipe names without new keys', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  assert.ok(
    en['hole.hint'].includes(
      'BSPT taper pipe R1/8, R1/4, R3/8, R1/2, R3/4, R1, R1-1/4, R1-1/2, R2',
    ),
    'the English hint lists all nine BSPT taper pipe names in table order',
  );
  assert.ok(
    zh['hole.hint'].includes(
      'BSPT 锥管螺纹 R1/8、R1/4、R3/8、R1/2、R3/4、R1、R1-1/4、R1-1/2、R2',
    ),
    'the Chinese hint lists all nine BSPT taper pipe names in table order',
  );
  assert.equal(Object.keys(zh).length, 11106, 'the key count stays 11106');
  assert.equal(Object.keys(en).length, 11106, 'the key count stays 11106');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
});
