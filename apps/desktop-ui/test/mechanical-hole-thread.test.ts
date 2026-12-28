// Hole standard-thread table mirror contracts.
//
// The panel's metric and unified inch tables (plus the BSPP/BSPT/NPT pipe
// slices) match the Rust host tables, and `holeCommand` fills each standard's
// tap-drill diameter; the thread tables themselves stay exported flat.
import test from 'node:test';
import assert from 'node:assert/strict';
import {
  BSPT_THREADS,
  holeCommand,
  INCH_THREADS,
  METRIC_THREADS,
  metricThread,
  NPT_THREADS,
  PIPE_THREADS,
  THREAD_STANDARDS,
  threadStandard,
} from '../src/domains/mechanical/hole.ts';

test('the standard metric thread table mirrors the host and fills the tap-drill diameter', () => {
  assert.deepEqual(
    METRIC_THREADS.map(thread => [thread.name, thread.nominal, thread.tapDrill]),
    [
      ['M3', 3, 2.5],
      ['M3x0.35', 3, 2.7],
      ['M4', 4, 3.3],
      ['M4x0.5', 4, 3.5],
      ['M5', 5, 4.2],
      ['M5x0.5', 5, 4.5],
      ['M6', 6, 5],
      ['M6x0.75', 6, 5.2],
      ['M8', 8, 6.8],
      ['M8x1', 8, 7],
      ['M10', 10, 8.5],
      ['M10x1.25', 10, 8.8],
      ['M12', 12, 10.2],
      ['M12x1.25', 12, 10.8],
      ['M14x1.5', 14, 12.5],
      ['M16', 16, 14],
      ['M16x1.5', 16, 14.5],
      ['M18x1.5', 18, 16.5],
      ['M20', 20, 17.5],
      ['M20x1.5', 20, 18.5],
      ['M24', 24, 21],
      ['M24x2', 24, 22],
      ['M30', 30, 26.5],
      ['M30x2', 30, 28],
      ['M36', 36, 32],
      ['M36x3', 36, 33],
    ],
    'the panel mirror matches the Rust host table',
  );
  assert.equal(metricThread('m6')?.name, 'M6', 'the lookup is case-insensitive');
  assert.equal(metricThread(' M20 ')?.tapDrill, 17.5);
  assert.equal(metricThread('m6x0.75')?.name, 'M6x0.75', 'a lowercase fine designation is canonicalised');
  assert.equal(metricThread('M8X1')?.name, 'M8x1', 'an uppercase X separator becomes lowercase x');
  assert.equal(metricThread(' m10x1.25 ')?.tapDrill, 8.8);
  assert.equal(metricThread('M20x1.5')?.nominal, 20);
  assert.equal(metricThread('m3x0.35')?.name, 'M3x0.35', 'a lowercase new fine designation is canonicalised');
  assert.equal(metricThread('M4X0.5')?.name, 'M4x0.5', 'the uppercase X separator on a new fine name becomes lowercase x');
  assert.equal(metricThread(' M5x0.5 ')?.tapDrill, 4.5);
  assert.equal(metricThread('M14x1.5')?.nominal, 14);
  assert.equal(metricThread('m18x1.5')?.tapDrill, 16.5);
  assert.equal(metricThread('M8x1.5'), null, 'an unlisted fine pitch is not a table entry');
  assert.equal(metricThread('M7x1'), null, 'an unknown fine designation is not a table entry');
  assert.equal(metricThread('M8x'), null, 'a missing pitch is not a table entry');
  assert.equal(metricThread('M7'), null, 'an unknown standard is not a table entry');
  assert.equal(metricThread('m24')?.name, 'M24', 'a lowercase new coarse name is canonicalised');
  assert.equal(metricThread('M30X2')?.name, 'M30x2', 'an uppercase X on a new fine name becomes lowercase x');
  assert.equal(metricThread(' m36x3 ')?.tapDrill, 33);
  assert.equal(metricThread('M24')?.nominal, 24);
  assert.equal(metricThread('M36')?.tapDrill, 32);
  assert.equal(metricThread('M22'), null, 'M22 is not in the table');
  assert.equal(metricThread('M24x1.5'), null, 'an unlisted metric pitch is not a table entry');

  assert.equal(
    holeCommand(0, 0, 5, 5, false, null, null, false, false, 'M6'),
    'HOLE 0 0 5 5 THREAD M6',
    'a standard name is written uppercase',
  );
  assert.equal(
    holeCommand(0, 0, 5, 5, false, null, null, false, false, ' m6 '),
    'HOLE 0 0 5 5 THREAD M6',
    'a lowercase standard name is canonicalised',
  );
  assert.equal(
    holeCommand(0, 0, 6.8, 5, false, null, null, false, false, 'M8'),
    'HOLE 0 0 6.8 5 THREAD M8',
  );
  assert.equal(
    holeCommand(0, 0, 17.5, 5, false, null, null, false, false, 'M20'),
    'HOLE 0 0 17.5 5 THREAD M20',
    'the largest standard is accepted with its tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 7, 5, false, null, null, false, false, 'm8x1'),
    'HOLE 0 0 7 5 THREAD M8x1',
    'a fine standard name is canonicalised and written',
  );
  assert.equal(
    holeCommand(0, 0, 7, 5, false, null, null, false, false, 'M8X1'),
    'HOLE 0 0 7 5 THREAD M8x1',
    'the uppercase X separator is canonicalised to x',
  );
  assert.equal(
    holeCommand(0, 0, 18.5, 6, false, null, null, false, false, 'M20x1.5'),
    'HOLE 0 0 18.5 6 THREAD M20x1.5',
    'M20x1.5 is accepted with its tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 21, 6, false, null, null, false, false, 'M24'),
    'HOLE 0 0 21 6 THREAD M24',
    'the new coarse standard is accepted with its tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 33, 6, false, null, null, false, false, 'm36x3'),
    'HOLE 0 0 33 6 THREAD M36x3',
    'the largest new fine standard is canonicalised and written',
  );
  assert.equal(
    holeCommand(0, 0, 32, 6, false, null, null, false, false, 'M36X3'),
    null,
    'a new fine standard requires its own tap-drill diameter',
  );
  assert.equal(
    holeCommand(0, 0, 6.8, 5, false, null, null, false, false, 'M8x1'),
    null,
    'a fine standard requires its own tap-drill diameter, not the coarse one',
  );
  assert.equal(
    holeCommand(0, 0, 2.7, 5, false, null, null, false, false, 'm3x0.35'),
    'HOLE 0 0 2.7 5 THREAD M3x0.35',
    'the small new fine standard is canonicalised and written',
  );
  assert.equal(
    holeCommand(0, 0, 3.5, 6, false, null, null, false, false, 'M4X0.5'),
    'HOLE 0 0 3.5 6 THREAD M4x0.5',
    'the uppercase X separator on a new fine name is canonicalised and written',
  );
  assert.equal(
    holeCommand(0, 0, 4.5, 6, false, null, null, false, false, 'M5x0.5'),
    'HOLE 0 0 4.5 6 THREAD M5x0.5',
  );
  assert.equal(
    holeCommand(0, 0, 12.5, 6, false, null, null, false, false, 'M14x1.5'),
    'HOLE 0 0 12.5 6 THREAD M14x1.5',
  );
  assert.equal(
    holeCommand(0, 0, 16.5, 6, false, null, null, false, false, 'M18x1.5'),
    'HOLE 0 0 16.5 6 THREAD M18x1.5',
  );
  assert.equal(
    holeCommand(0, 0, 3.3, 5, false, null, null, false, false, 'M3x0.35'),
    null,
    'a new fine standard requires its own tap-drill diameter',
  );
  assert.equal(
    holeCommand(0, 0, 8, 5, false, null, null, false, false, 'M8x1.5'),
    null,
    'a custom thread still requires its major-minus-pitch tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 4.5, 5, false, null, null, false, false, 'M6'),
    null,
    'a standard thread requires its tap-drill diameter',
  );
  assert.equal(
    holeCommand(0, 0, 8, 5, false, null, null, false, false, 'M8'),
    null,
    'the nominal diameter alone is not the tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 5, 5, false, { diameter: 8, depth: 2 }, null, false, false, 'M6'),
    'HOLE 0 0 5 5 CBORE 8 2 THREAD M6',
    'a counterbore does not replace the main hole tap-drill check',
  );
  assert.equal(
    holeCommand(0, 0, 5, 4, false, null, { diameter: 8, angle: 90 }, false, false, 'M6'),
    'HOLE 0 0 5 4 CSINK 8 90 THREAD M6',
  );
  assert.equal(
    holeCommand(0, 0, 5, '', true, null, null, true, false, 'M6'),
    'HOLE POINT 5 THROUGH THREAD M6',
  );
  assert.equal(
    holeCommand(0, 0, 5, 4, false, null, null, false, true, 'M6'),
    'HOLE FACE 5 4 THREAD M6',
  );
  assert.equal(
    holeCommand(0, 0, 5, 5, false, null, null, false, false, 'M7'),
    null,
    'an unknown standard name is refused locally',
  );
  assert.equal(
    holeCommand(0, 0, 5, 5, false, null, null, false, false, 'M6x1'),
    'HOLE 0 0 5 5 THREAD M6x1',
    'a custom metric thread is written canonically with its tap drill',
  );
  assert.equal(
    holeCommand(0, 0, 5, 5, false, null, null, false, false, '6'),
    'HOLE 0 0 5 5 THREAD 6',
    'the numeric thread path is unchanged (no tap-drill check)',
  );
  assert.equal(
    holeCommand(0, 0, 5, 5, false, null, null, false, false, ' 5 '),
    null,
    'a numeric nominal not larger than the main hole is still refused',
  );
});

test('the unified inch thread table mirrors the host and the builder fills its tap drill', () => {
  assert.deepEqual(
    INCH_THREADS.map(thread => [thread.name, thread.nominal, thread.tapDrill]),
    [
      ['#4-40', 2.8448, 2.2606],
      ['#6-32', 3.5052, 2.7051],
      ['#8-32', 4.1656, 3.4544],
      ['#10-24', 4.826, 3.7973],
      ['#10-32', 4.826, 4.0386],
      ['1/4-20', 6.35, 5.1054],
      ['1/4-28', 6.35, 5.4102],
      ['5/16-18', 7.9375, 6.5278],
      ['5/16-24', 7.9375, 6.9088],
      ['3/8-16', 9.525, 7.9375],
      ['3/8-24', 9.525, 8.4328],
      ['7/16-14', 11.1125, 9.921875],
      ['1/2-13', 12.7, 10.715625],
      ['1/2-20', 12.7, 11.509375],
      ['5/8-11', 15.875, 13.49375],
      ['3/4-10', 19.05, 16.66875],
      ['3/4-16', 19.05, 17.859375],
      ['7/8-9', 22.225, 19.446875],
      ['7/8-14', 22.225, 20.6375],
      ['1-8', 25.4, 22.225],
      ['1-12', 25.4, 23.415625],
      ['1-1/4-7', 31.75, 28.178125],
      ['1-1/4-12', 31.75, 29.765625],
    ],
    'the inch panel mirror matches the Rust host table',
  );
  assert.equal(THREAD_STANDARDS.length, 76, '26 metric plus 23 unified inch plus 9 BSPP plus 9 BSPT plus 9 NPT pipe');
  assert.deepEqual(
    THREAD_STANDARDS.map(thread => thread.name),
    [
      ...METRIC_THREADS.map(thread => thread.name),
      ...INCH_THREADS.map(thread => thread.name),
      ...PIPE_THREADS.map(thread => thread.name),
      ...BSPT_THREADS.map(thread => thread.name),
      ...NPT_THREADS.map(thread => thread.name),
    ],
    'metric names stay first in table order, then inch, BSPP, BSPT and NPT pipe names',
  );
  assert.equal(metricThread('1/4-20'), null, 'the metric lookup ignores inch names');
  assert.equal(threadStandard(' 1/4-20 ')?.name, '1/4-20');
  assert.equal(threadStandard('1/4-20')?.nominal, 6.35);
  assert.equal(threadStandard('1/4-20')?.tapDrill, 5.1054);
  assert.equal(threadStandard('5/8-11')?.tapDrill, 13.49375);
  assert.equal(threadStandard(' 1-1/4-12 ')?.name, '1-1/4-12');
  assert.equal(threadStandard('1-1/4-12')?.nominal, 31.75);
  assert.equal(threadStandard('1-1/4-12')?.tapDrill, 29.765625);
  assert.equal(threadStandard('1-1/4-7')?.tapDrill, 28.178125);
  assert.equal(threadStandard('3/4-10')?.tapDrill, 16.66875);
  assert.equal(threadStandard('7/8-14')?.tapDrill, 20.6375);
  assert.equal(threadStandard('1-1/2-6'), null, 'an unlisted large inch size is not a table entry');
  assert.equal(threadStandard('1/4-32'), null, 'an unlisted inch pitch is not a table entry');
  assert.equal(threadStandard('1/4-20UNC'), null, 'a suffix is not a table entry');
  assert.equal(threadStandard('#12-24'), null, 'a numbered size outside the table is refused');
  assert.equal(threadStandard('M6')?.name, 'M6', 'the unified lookup still resolves metric names');

  for (const [name, tapDrill] of INCH_THREADS.map(
    thread => [thread.name, thread.tapDrill] as const,
  )) {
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
    holeCommand(0, 0, 5.1054, 5, false, null, null, false, false, '1/4-20'),
    'HOLE 0 0 5.1054 5 THREAD 1/4-20',
  );
  assert.equal(
    holeCommand(0, 0, 5.1054, 5, false, null, null, true, false, '1/4-20'),
    'HOLE POINT 5.1054 5 THREAD 1/4-20',
    'the inch name works on the point form',
  );
  assert.equal(
    holeCommand(0, 0, 5.1054, 5, false, null, null, false, true, '1/4-20'),
    'HOLE FACE 5.1054 5 THREAD 1/4-20',
    'the inch name works on the face form',
  );
  assert.equal(
    holeCommand(0, 0, 5.1054, 5, false, { diameter: 9, depth: 2 }, null, false, false, '1/4-20'),
    'HOLE 0 0 5.1054 5 CBORE 9 2 THREAD 1/4-20',
  );
  assert.equal(
    holeCommand(0, 0, 5.0, 5, false, null, null, false, false, '1/4-20'),
    null,
    'an inch standard requires its own tap-drill diameter',
  );
  assert.equal(
    holeCommand(0, 0, 5.0, 5, false, null, null, false, false, '1/4-32'),
    null,
    'an unlisted inch designation is refused locally',
  );
  assert.equal(
    holeCommand(0, 0, 9.525, 5, false, null, null, false, false, '3/8-24'),
    null,
    'the coarse 3/8-16 tap drill does not satisfy the fine 3/8-24',
  );
});
