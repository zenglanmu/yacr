// The numbered unified inch thread (`#4-40`, `#6-32`, `#8-32`, `#10-24`,
// `#10-32`) surface of the mechanical simple vertical Hole command (r201):
// host-mirrored table values, the local builder, the command-line syntax gate
// and the tray panel option source.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';
import {
  holeCommand,
  INCH_THREADS,
  THREAD_STANDARDS,
  threadStandard,
} from '../src/domains/mechanical/hole.ts';
import { isHoleArgument } from '../src/commands/argument-hole-grammar.ts';

test('the five numbered unified inch sizes mirror the host table', () => {
  assert.deepEqual(
    INCH_THREADS.slice(0, 5).map(thread => [thread.name, thread.nominal, thread.tapDrill]),
    [
      ['#4-40', 2.8448, 2.2606],
      ['#6-32', 3.5052, 2.7051],
      ['#8-32', 4.1656, 3.4544],
      ['#10-24', 4.826, 3.7973],
      ['#10-32', 4.826, 4.0386],
    ],
    'the numbered inch rows match the Rust host table',
  );
  assert.equal(THREAD_STANDARDS.length, 76, '26 metric plus 23 unified inch plus 9 BSPP plus 9 BSPT plus 9 NPT pipe');
  assert.equal(threadStandard('#4-40')?.name, '#4-40');
  assert.equal(threadStandard('#4-40')?.nominal, 2.8448);
  assert.equal(threadStandard('#4-40')?.tapDrill, 2.2606);
  assert.equal(threadStandard(' #10-32 ')?.name, '#10-32');
  assert.equal(threadStandard('#10-32')?.nominal, 4.826);
  assert.equal(threadStandard('#10-32')?.tapDrill, 4.0386);
  assert.equal(threadStandard('#10-24')?.nominal, 4.826);
  assert.equal(threadStandard('#10-24')?.tapDrill, 3.7973);
  assert.equal(threadStandard('#6-32')?.tapDrill, 2.7051);
  assert.equal(threadStandard('#8-32')?.tapDrill, 3.4544);
  assert.equal(threadStandard('#4-32'), null, 'an unlisted numbered pitch is not a table entry');
  assert.equal(threadStandard('#12-24'), null, 'an unlisted numbered size is not a table entry');
  assert.equal(threadStandard('#4-40x'), null, 'a suffix is not a table entry');
  assert.equal(threadStandard('4-40'), null, 'the number sign is part of the designation');
});

test('the hole builder writes numbered inch standards with their tap drill', () => {
  for (const [name, tapDrill] of [
    ['#4-40', 2.2606],
    ['#6-32', 2.7051],
    ['#8-32', 3.4544],
    ['#10-24', 3.7973],
    ['#10-32', 4.0386],
  ] as const) {
    assert.equal(
      holeCommand(0, 0, tapDrill, 5, false, null, null, false, false, name),
      `HOLE 0 0 ${tapDrill} 5 THREAD ${name}`,
      `${name} at its tap drill`,
    );
    assert.equal(
      holeCommand(0, 0, tapDrill, 5, false, null, null, false, false, ` ${name} `),
      `HOLE 0 0 ${tapDrill} 5 THREAD ${name}`,
      `${name} canonical name is written`,
    );
  }
  assert.equal(
    holeCommand(0, 0, 4.0386, 5, false, null, null, false, false, '#10-32'),
    'HOLE 0 0 4.0386 5 THREAD #10-32',
  );
  assert.equal(
    holeCommand(0, 0, 3.7973, 5, false, null, null, true, false, '#10-24'),
    'HOLE POINT 3.7973 5 THREAD #10-24',
    'the numbered name works on the point form',
  );
  assert.equal(
    holeCommand(0, 0, 3.7973, 5, false, null, null, false, true, '#10-24'),
    'HOLE FACE 3.7973 5 THREAD #10-24',
    'the numbered name works on the face form',
  );
  assert.equal(
    holeCommand(0, 0, 3.4544, 5, false, { diameter: 8, depth: 2 }, null, false, false, '#8-32'),
    'HOLE 0 0 3.4544 5 CBORE 8 2 THREAD #8-32',
  );
  assert.equal(
    holeCommand(0, 0, 4.0386, 5, false, null, null, false, false, '#10-24'),
    null,
    '#10-24 requires its own 3.7973 tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 3.7973, 5, false, null, null, false, false, '#10-32'),
    null,
    '#10-32 requires its own 4.0386 tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 2.2606, 5, false, null, null, false, false, '#12-24'),
    null,
    'an unlisted numbered designation is refused locally',
  );
});

test('the command line admits numbered size tokens in HOLE THREAD', () => {
  for (const admitted of [
    '1 2 2.2606 5 THREAD #4-40',
    '0 0 2.7051 5 CBORE 8 2 THREAD #6-32',
    'POINT 3.4544 6 THREAD #8-32',
    'FACE 4.0386 THROUGH CSINK 6 90 THREAD #10-32',
    '1 2 3.7973 THROUGH THREAD #10-24',
  ]) {
    assert.equal(isHoleArgument(admitted), true, admitted);
  }
  for (const refused of [
    '1 2 2.2606 5 THREAD #4-40x',
    '1 2 2.2606 5 THREAD #12-24',
    '1 2 2.2606 5 THREAD 4-40',
    '1 2 2.2606 5 THREAD #10-24 #10-32',
  ]) {
    assert.equal(isHoleArgument(refused), false, refused);
  }
});

test('the hole tray panel exposes the numbered sizes through the combined table', async () => {
  const source = await readModule('domains/mechanical/HolePanel.tsx');
  assert.match(source, /THREAD_STANDARDS\.map\(entry =>/, 'the options come from the combined table');
  assert.match(source, /<option key=\{entry\.name\} value=\{entry\.name\}>\{entry\.name\}<\/option>/);
});
