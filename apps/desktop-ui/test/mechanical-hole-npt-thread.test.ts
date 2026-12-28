// NPT (ASME B1.20.1) taper pipe `HOLE ... THREAD NPT1/8..NPT2` support (r268):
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
  NPT_THREADS,
  nptThread,
  PIPE_THREADS,
  pipeThread,
  THREAD_STANDARDS,
  threadStandard,
} from '../src/domains/mechanical/hole.ts';
import { isHoleArgument } from '../src/commands/argument-hole-grammar.ts';

const HOST_NPT = [
  ['NPT1/8', 10.287, 8.334],
  ['NPT1/4', 13.716, 11.113],
  ['NPT3/8', 17.145, 14.684],
  ['NPT1/2', 21.336, 18.259],
  ['NPT3/4', 26.67, 23.416],
  ['NPT1', 33.401, 29.369],
  ['NPT1-1/4', 42.164, 38.1],
  ['NPT1-1/2', 48.26, 44.45],
  ['NPT2', 60.325, 56.356],
] as const;

test('the nine NPT pipe rows mirror the host table and total 76 standards', () => {
  assert.deepEqual(
    NPT_THREADS.map(thread => [thread.name, thread.nominal, thread.tapDrill]),
    HOST_NPT,
    'the NPT rows match the Rust host table',
  );
  assert.equal(NPT_THREADS.length, 9);
  assert.equal(
    THREAD_STANDARDS.length,
    76,
    '26 metric + 23 inch + 9 BSPP G + 9 BSPT R + 9 NPT',
  );
  assert.deepEqual(
    THREAD_STANDARDS.slice(-9).map(thread => thread.name),
    NPT_THREADS.map(thread => thread.name),
    'the NPT names are appended after metric, inch, BSPP G and BSPT R',
  );
  assert.equal(threadStandard('NPT1/2')?.name, 'NPT1/2');
  assert.equal(threadStandard('NPT1/2')?.nominal, 21.336);
  assert.equal(threadStandard('NPT1/2')?.tapDrill, 18.259);
  assert.equal(threadStandard('NPT1/8')?.nominal, 10.287);
  assert.equal(threadStandard('NPT1/8')?.tapDrill, 8.334);
  assert.equal(threadStandard('NPT1-1/4')?.nominal, 42.164);
  assert.equal(threadStandard('NPT1-1/4')?.tapDrill, 38.1);
  assert.equal(threadStandard('NPT1-1/2')?.tapDrill, 44.45);
  assert.equal(threadStandard('NPT2')?.nominal, 60.325);
  assert.equal(threadStandard('NPT2')?.tapDrill, 56.356);
  assert.equal(metricThread('NPT1/2'), null, 'the metric lookup ignores NPT names');
  assert.equal(inchThread('NPT1/2'), null, 'the inch lookup ignores NPT names');
  assert.equal(pipeThread('NPT1/2'), null, 'the BSPP lookup ignores NPT names');
  assert.equal(bsptThread('NPT1/2'), null, 'the BSPT lookup ignores NPT names');
  assert.equal(nptThread('NPT1/2')?.name, 'NPT1/2');
  assert.equal(nptThread('npt1/2')?.name, 'NPT1/2');
  assert.equal(nptThread('G1/2'), null, 'the NPT lookup ignores BSPP names');
  assert.equal(nptThread('R1/2'), null, 'the NPT lookup ignores BSPT names');
  // G, R and NPT stay separate tables with their own tap drills.
  assert.equal(PIPE_THREADS.find(thread => thread.name === 'G1/2')?.tapDrill, 19);
  assert.equal(BSPT_THREADS.find(thread => thread.name === 'R1/2')?.tapDrill, 18.5);
  assert.equal(NPT_THREADS.find(thread => thread.name === 'NPT1/2')?.tapDrill, 18.259);
  assert.equal(threadStandard('G1/2')?.name, 'G1/2');
  assert.equal(threadStandard('G1/2')?.tapDrill, 19);
  assert.equal(threadStandard('R1/2')?.name, 'R1/2');
  assert.equal(threadStandard('R1/2')?.tapDrill, 18.5);
});

test('npt names resolve case-insensitively and refuse non-canonical spellings', () => {
  for (const [input, canonical] of [
    ['npt1/8', 'NPT1/8'],
    [' npt1/4 ', 'NPT1/4'],
    ['NPT3/8', 'NPT3/8'],
    ['npT1/2', 'NPT1/2'],
    ['Npt3/4', 'NPT3/4'],
    ['npt1', 'NPT1'],
    ['npt1-1/4', 'NPT1-1/4'],
    [' NPT1-1/2 ', 'NPT1-1/2'],
    ['npt2', 'NPT2'],
  ] as const) {
    assert.equal(threadStandard(input)?.name, canonical, input);
  }
  for (const refused of [
    'NPT1/16',
    'NPT1/2x',
    'NPT',
    'NPT1.1/4',
    'NPT1.1/2',
    'NPT1/2-14',
    'NPTx1',
    'NPT1/2x1',
    'NPT-1/2',
  ]) {
    assert.equal(threadStandard(refused), null, refused);
  }
  assert.equal(threadStandard('G1/2')?.name, 'G1/2', 'the BSPP table is unchanged');
  assert.equal(threadStandard('R1/2')?.name, 'R1/2', 'the BSPT table is unchanged');
  assert.equal(threadStandard('M20x1.5')?.name, 'M20x1.5', 'custom metric is unchanged');
  assert.equal(threadStandard('Tr20x2')?.name, 'Tr20x2', 'custom trapezoidal is unchanged');
  assert.equal(customMetricThread('NPT1/2'), null, 'NPT never enters the custom metric parser');
  assert.equal(
    customTrapezoidalThread('NPT1/2'),
    null,
    'NPT never enters the custom trapezoidal parser',
  );
});

test('the hole builder accepts npt standards only at their tap drill', () => {
  for (const [name, , tapDrill] of HOST_NPT) {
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
    holeCommand(0, 0, 18.259, 5, false, null, null, false, false, 'npT1/2'),
    'HOLE 0 0 18.259 5 THREAD NPT1/2',
    'mixed-case NPT prefix canonicalises',
  );
  assert.equal(
    holeCommand(0, 0, 19, 5, false, null, null, false, false, 'NPT1/2'),
    null,
    'NPT1/2 refuses the G1/2 tap drill 19',
  );
  assert.equal(
    holeCommand(0, 0, 18.5, 5, false, null, null, false, false, 'NPT1/2'),
    null,
    'NPT1/2 refuses the R1/2 tap drill 18.5',
  );
  assert.equal(
    holeCommand(0, 0, 18.259, 5, false, null, null, false, false, 'G1/2'),
    null,
    'G1/2 refuses the NPT1/2 tap drill 18.259',
  );
  assert.equal(
    holeCommand(0, 0, 18.259, 5, false, null, null, false, false, 'R1/2'),
    null,
    'R1/2 refuses the NPT1/2 tap drill 18.259',
  );
  assert.equal(
    holeCommand(0, 0, 38.1, 5, false, null, null, false, false, 'NPT1-1/4'),
    'HOLE 0 0 38.1 5 THREAD NPT1-1/4',
    'NPT1-1/4 keeps its 38.1 tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 56.356, 5, false, null, null, false, false, 'NPT2'),
    'HOLE 0 0 56.356 5 THREAD NPT2',
    'NPT2 keeps its 56.356 tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 18.259, 5, false, null, null, true, false, 'NPT1/2'),
    'HOLE POINT 18.259 5 THREAD NPT1/2',
  );
  assert.equal(
    holeCommand(0, 0, 18.259, 5, false, null, null, false, true, 'NPT1/2'),
    'HOLE FACE 18.259 5 THREAD NPT1/2',
  );
  assert.equal(
    holeCommand(0, 0, 18.259, 5, false, { diameter: 24, depth: 2 }, null, false, false, 'NPT1/2'),
    'HOLE 0 0 18.259 5 CBORE 24 2 THREAD NPT1/2',
  );
  assert.equal(
    holeCommand(0, 0, 18.259, 5, false, null, { diameter: 24, angle: 90 }, false, false, 'NPT1/2'),
    'HOLE 0 0 18.259 5 CSINK 24 90 THREAD NPT1/2',
  );
});

test('the hole argument grammar admits npt names and refuses damaged ones', () => {
  for (const admitted of [
    '1 2 18.259 5 THREAD NPT1/2',
    '1 2 18.259 5 THREAD npt1/2',
    '1 2 8.334 THROUGH THREAD NPT1/8',
    '1 2 38.1 5 THREAD NPT1-1/4',
    '1 2 56.356 5 THREAD npt2',
    '1 2 18.259 5 THREAD npT1/2',
    'POINT 18.259 5 THREAD NPT1/2',
    'FACE 18.259 THROUGH THREAD npT1/2',
    '1 2 18.259 5 CBORE 24 2 THREAD NPT1/2',
    '1 2 18.259 5 CSINK 24 90 THREAD npt1/2',
  ]) {
    assert.equal(isHoleArgument(admitted), true, admitted);
  }
  for (const refused of [
    '1 2 18.259 5 THREAD NPT1/16',
    '1 2 18.259 5 THREAD NPT1/2x',
    '1 2 18.259 5 THREAD NPT',
    '1 2 18.259 5 THREAD NPT1.1/4',
    '1 2 18.259 5 THREAD NPT1/2-14',
    'POINT 18.259 5 THREAD NPT1/16',
    'FACE 18.259 THROUGH THREAD NPT1.1/4',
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
  assert.doesNotMatch(source, /NPT_THREADS/, 'the panel uses the combined table');
  assert.equal(THREAD_STANDARDS.length, 76);
});

test('the hole hints mention the NPT taper pipe names without new keys', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  assert.ok(
    en['hole.hint'].includes(
      'NPT taper pipe NPT1/8, NPT1/4, NPT3/8, NPT1/2, NPT3/4, NPT1, NPT1-1/4, NPT1-1/2, NPT2',
    ),
    'the English hint lists all nine NPT taper pipe names in table order',
  );
  assert.ok(
    zh['hole.hint'].includes(
      'NPT 锥管螺纹 NPT1/8、NPT1/4、NPT3/8、NPT1/2、NPT3/4、NPT1、NPT1-1/4、NPT1-1/2、NPT2',
    ),
    'the Chinese hint lists all nine NPT taper pipe names in table order',
  );
  assert.equal(Object.keys(zh).length, 11106, 'the key count stays 11106');
  assert.equal(Object.keys(en).length, 11106, 'the key count stays 11106');
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
});
