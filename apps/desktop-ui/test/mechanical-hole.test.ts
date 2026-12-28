// The mechanical simple vertical Hole surface contract.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
// CSINK <diameter> <angle>]` (or `HOLE POINT ...` when the centre comes from
// the selected sketch point, or `HOLE FACE ...` when it comes from the selected
// planar face) is the already-typed host command. The builder
// only refuses inputs the grammar cannot carry (non-finite centre in the
// explicit form, non-positive diameter/depth, non-positive counterbore values,
// a non-positive countersink diameter or an angle outside (0, 180), and CBORE
// + CSINK together); the tray row and ribbon entry are chrome-local and open
// the panel, which owns the typed values and sends the line through the one
// `cad_command` funnel. This is the simple vertical hole slice, not a full
// Hole Wizard.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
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
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { commandAllowedInDomain, commandOwnerDomains } from '../src/commands/command-domains.ts';

const items = MECHANICAL_RIBBON_TABS.flatMap(tab => tab.panels).flatMap(panel => [...panel.items]);

function physicalLines(text: string): number {
  return text.endsWith('\n') ? text.slice(0, -1).split('\n').length : text.split('\n').length;
}

test('the hole line is the exact four-value typed form with depth or THROUGH and optional CBORE', () => {
  assert.equal(holeCommand(0, 0, 10, 5, false), 'HOLE 0 0 10 5');
  assert.equal(holeCommand('1.5', '-2', '3.5', '0.25', false), 'HOLE 1.5 -2 3.5 0.25');
  assert.equal(holeCommand(0, 0, 10, '', true), 'HOLE 0 0 10 THROUGH');
  assert.equal(holeCommand('0', '0', '4', 'ignored', true), 'HOLE 0 0 4 THROUGH');
  assert.equal(holeCommand(0, 0, 10, 5, false, null), 'HOLE 0 0 10 5');
  assert.equal(holeCommand(0, 0, 10, 5, false, undefined), 'HOLE 0 0 10 5');
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }),
    'HOLE 0 0 10 5 CBORE 16 2',
  );
  assert.equal(
    holeCommand('1.5', '-2', '3.5', '0.25', false, { diameter: '6', depth: '0.1' }),
    'HOLE 1.5 -2 3.5 0.25 CBORE 6 0.1',
  );
  assert.equal(
    holeCommand(0, 0, 10, '', true, { diameter: 16, depth: 2 }),
    'HOLE 0 0 10 THROUGH CBORE 16 2',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, { diameter: 16, angle: 90 }),
    'HOLE 0 0 10 5 CSINK 16 90',
  );
  assert.equal(
    holeCommand('1.5', '-2', '3.5', '0.25', false, undefined, { diameter: '6', angle: '118.5' }),
    'HOLE 1.5 -2 3.5 0.25 CSINK 6 118.5',
  );
  assert.equal(
    holeCommand(0, 0, 10, '', true, null, { diameter: 16, angle: 90 }),
    'HOLE 0 0 10 THROUGH CSINK 16 90',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, { diameter: 20, angle: 90 }),
    null,
    'CBORE and CSINK are mutually exclusive',
  );
});

test('the hole builder refuses non-finite input and non-positive sizes', () => {
  for (const [x, y, diameter, depth, through] of [
    [NaN, 0, 10, 5, false],
    [0, Infinity, 10, 5, false],
    ['x', 0, 10, 5, false],
    [0, '', 10, 5, false],
    [0, 0, 0, 5, false],
    [0, 0, -1, 5, false],
    [0, 0, 'x', 5, false],
    [0, 0, NaN, 5, false],
    [0, 0, 10, 0, false],
    [0, 0, 10, -2, false],
    [0, 0, 10, '', false],
    [0, 0, 10, 'x', false],
    [0, 0, 10, NaN, false],
  ]) {
    assert.equal(
      holeCommand(x, y, diameter, depth, through),
      null,
      `${String(x)},${String(y)} d=${String(diameter)} z=${String(depth)} through=${String(through)}`,
    );
  }
});

test('the hole builder refuses non-finite and non-positive counterbore values', () => {
  for (const counterbore of [
    { diameter: 0, depth: 2 },
    { diameter: -1, depth: 2 },
    { diameter: NaN, depth: 2 },
    { diameter: Infinity, depth: 2 },
    { diameter: '', depth: 2 },
    { diameter: 'x', depth: 2 },
    { diameter: 16, depth: 0 },
    { diameter: 16, depth: -2 },
    { diameter: 16, depth: NaN },
    { diameter: 16, depth: Infinity },
    { diameter: 16, depth: '' },
    { diameter: 16, depth: 'x' },
  ]) {
    assert.equal(
      holeCommand(0, 0, 10, 5, false, counterbore),
      null,
      `${String(counterbore.diameter)},${String(counterbore.depth)}`,
    );
  }
});

test('the hole builder refuses non-positive countersink values and angles outside (0, 180)', () => {
  for (const countersink of [
    { diameter: 0, angle: 90 },
    { diameter: -1, angle: 90 },
    { diameter: NaN, angle: 90 },
    { diameter: Infinity, angle: 90 },
    { diameter: '', angle: 90 },
    { diameter: 'x', angle: 90 },
    { diameter: 16, angle: 0 },
    { diameter: 16, angle: -10 },
    { diameter: 16, angle: 180 },
    { diameter: 16, angle: 200 },
    { diameter: 16, angle: NaN },
    { diameter: 16, angle: Infinity },
    { diameter: 16, angle: '' },
    { diameter: 16, angle: 'x' },
  ]) {
    assert.equal(
      holeCommand(0, 0, 10, 5, false, null, countersink),
      null,
      `${String(countersink.diameter)},${String(countersink.angle)}`,
    );
  }
});

test('the hole builder appends an optional THREAD nominal after the base options', () => {
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, null, false, false, 12),
    'HOLE 0 0 10 5 THREAD 12',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, null, false, false, ''),
    'HOLE 0 0 10 5',
    'an empty thread input writes no THREAD',
  );
  assert.equal(holeCommand(0, 0, 10, 5, false, null, null, false, false, null), 'HOLE 0 0 10 5');
  assert.equal(holeCommand(0, 0, 10, 5, false, null, null, false, false, undefined), 'HOLE 0 0 10 5');
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, null, false, false, 12),
    'HOLE 0 0 10 5 CBORE 16 2 THREAD 12',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, { diameter: 16, angle: 90 }, false, false, 12),
    'HOLE 0 0 10 5 CSINK 16 90 THREAD 12',
  );
  assert.equal(
    holeCommand(0, 0, 8, '', true, null, null, true, false, 10),
    'HOLE POINT 8 THROUGH THREAD 10',
  );
  assert.equal(
    holeCommand(0, 0, 8, 6, false, { diameter: 14, depth: 2 }, null, true, false, 10),
    'HOLE POINT 8 6 CBORE 14 2 THREAD 10',
  );
  assert.equal(
    holeCommand(0, 0, 8, 6, false, null, { diameter: 14, angle: 90 }, false, true, 10),
    'HOLE FACE 8 6 CSINK 14 90 THREAD 10',
  );
  assert.equal(
    holeCommand(0, 0, 8, 5, false, null, null, false, false, 8),
    null,
    'a nominal equal to the main hole diameter is refused',
  );
  for (const bad of [0, -1, 8, 5, NaN, Infinity, 'x']) {
    assert.equal(
      holeCommand(0, 0, 8, 5, false, null, null, false, false, bad),
      null,
      `thread ${String(bad)}`,
    );
  }
});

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

test('the hole builder uses the selected sketch point form without reading x/y', () => {
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, null, true),
    'HOLE POINT 10 5',
  );
  assert.equal(
    holeCommand('x', 'y', 8, '6', false, null, null, true),
    'HOLE POINT 8 6',
    'invalid X/Y must not block a point-mode command',
  );
  assert.equal(
    holeCommand(NaN, Infinity, 8, '', true, null, null, true),
    'HOLE POINT 8 THROUGH',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, null, true),
    'HOLE POINT 10 5 CBORE 16 2',
  );
  assert.equal(
    holeCommand('bad', 'bad', 10, '', true, null, { diameter: 14, angle: 90 }, true),
    'HOLE POINT 10 THROUGH CSINK 14 90',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, { diameter: 20, angle: 90 }, true),
    null,
    'CBORE and CSINK stay mutually exclusive in point mode',
  );
  assert.equal(holeCommand(0, 0, 0, 5, false, null, null, true), null, 'diameter is still checked');
  assert.equal(holeCommand(0, 0, 10, 0, false, null, null, true), null, 'depth is still checked');
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 0, depth: 2 }, null, true),
    null,
    'counterbore values are still checked',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, { diameter: 14, angle: 180 }, true),
    null,
    'countersink values are still checked',
  );
});

test('the hole builder uses the selected face normal form and keeps CBORE/CSINK', () => {
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, null, false, true),
    'HOLE FACE 10 5',
  );
  assert.equal(
    holeCommand('x', 'y', 8, '6', false, null, null, false, true),
    'HOLE FACE 8 6',
    'invalid X/Y must not block a face-mode command',
  );
  assert.equal(
    holeCommand(NaN, Infinity, 8, '', true, null, null, false, true),
    'HOLE FACE 8 THROUGH',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, null, false, true),
    'HOLE FACE 10 5 CBORE 16 2',
    'CBORE is appended in face mode',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, { diameter: 14, angle: 90 }, false, true),
    'HOLE FACE 10 5 CSINK 14 90',
    'CSINK is appended in face mode',
  );
  assert.equal(
    holeCommand('bad', 'bad', 10, '', true, null, { diameter: 14, angle: 90 }, false, true),
    'HOLE FACE 10 THROUGH CSINK 14 90',
    'invalid X/Y must not block a face-mode THROUGH CSINK',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, { diameter: 20, angle: 90 }, false, true),
    null,
    'CBORE and CSINK stay mutually exclusive in face mode',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 0, depth: 2 }, null, false, true),
    null,
    'counterbore values are checked in face mode',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, { diameter: 14, angle: 180 }, false, true),
    null,
    'countersink values are checked in face mode',
  );
  assert.equal(holeCommand(0, 0, 0, 5, false, null, null, false, true), null, 'diameter is still checked');
  assert.equal(holeCommand(0, 0, 10, 0, false, null, null, false, true), null, 'depth is still checked');
  assert.equal(
    holeCommand(0, 0, 10, 5, false, null, null, true, true),
    'HOLE POINT 10 5',
    'the point form wins when both flags are set',
  );
  assert.equal(
    holeCommand(0, 0, 10, 5, false, { diameter: 16, depth: 2 }, null, true, true),
    'HOLE POINT 10 5 CBORE 16 2',
    'the point form keeps its CBORE path',
  );
});

test('the command line admits HOLE with four or seven tokens and the POINT and FACE forms', () => {
  const parse = ARGUMENT_COMMANDS.HOLE.parse;
  for (const admitted of [
    '1 2 10 5',
    '-1.5 2.25 0.5 THROUGH',
    '0 0 4 through',
    '0.5 0.5 2 0.25',
    '1 2 10 5 CBORE 16 2',
    '0 0 4 through cbore 8 1.5',
    '-1.5 2.25 0.5 THROUGH CbOrE 2 0.25',
    '1 2 10 5 CSINK 16 60',
    '0 0 4 through csink 8 90',
    '-1.5 2.25 0.5 THROUGH CsInK 2 120',
    '1 2 10 5 CSINK 16 200',
    'POINT 8 6',
    'point 8 through',
    'POINT 8 6 CBORE 14 2',
    'POINT 8 THROUGH CSINK 14 90',
    'pOiNt 8 THROUGH cbore 14 2',
    'FACE 8 6',
    'face 8 through',
    'FaCe 0.5 THROUGH',
    'FACE 8 6 CBORE 14 2',
    'FACE 8 THROUGH CSINK 14 90',
    'FaCe 0.5 THROUGH CbOrE 2 0.25',
    'FACE 8 6 CSINK 14 200',
    '1 2 10 5 THREAD 12',
    '0 0 4 through thread 6',
    '1 2 20 5 CBORE 24 2 THREAD 12',
    '1 2 20 5 CSINK 24 60 THREAD 12',
    'POINT 8 6 THREAD 10',
    'POINT 8 THROUGH CBORE 14 2 THREAD 10',
    'FACE 8 6 THREAD 10',
    'FACE 8 THROUGH CSINK 14 90 THREAD 10',
    '1 2 5 5 THREAD M6',
    '0 0 4 through thread m6',
    '1 2 6.8 5 THREAD m8',
    '1 2 5 5 CBORE 8 2 THREAD M6',
    'POINT 5 6 THREAD M8',
    'FACE 5 THROUGH CSINK 8 90 THREAD M20',
    '1 2 7 5 THREAD M8x1',
    '0 0 7 through thread m8x1',
    '1 2 7 5 CBORE 12 2 THREAD M8X1',
    '1 2 5.2 5 THREAD M6x0.75',
    'POINT 8.8 6 THREAD M10x1.25',
    'FACE 10.8 THROUGH CSINK 14 90 THREAD M12x1.25',
    'FACE 14.5 THROUGH THREAD M16x1.5',
    '1 2 18.5 5 THREAD M20x1.5',
    '1 2 2.7 5 THREAD M3x0.35',
    '0 0 3.5 through thread m4x0.5',
    '1 2 4.5 5 CBORE 8 2 THREAD M5X0.5',
    'POINT 12.5 6 THREAD M14x1.5',
    'FACE 16.5 THROUGH CSINK 20 90 THREAD m18x1.5',
    '1 2 5.1054 5 THREAD 1/4-20',
    '0 0 5.4102 through thread 1/4-28',
    '1 2 6.5278 5 CBORE 8 2 THREAD 5/16-18',
    'POINT 6.9088 6 THREAD 5/16-24',
    'FACE 7.9375 THROUGH CSINK 10 90 THREAD 3/8-16',
    '1 2 8.4328 5 THREAD 3/8-24',
    '1 2 9.921875 5 THREAD 7/16-14',
    '1 2 10.715625 5 THREAD 1/2-13',
    '1 2 11.509375 5 THREAD 1/2-20',
    'FACE 13.49375 THROUGH THREAD 5/8-11',
    '1 2 21 5 THREAD M24',
    '0 0 22 through thread m24x2',
    '1 2 26.5 5 CBORE 30 2 THREAD M30',
    'POINT 28 6 THREAD M30x2',
    'FACE 32 THROUGH CSINK 40 90 THREAD M36',
    '1 2 33 5 THREAD M36x3',
    '1 2 16.66875 5 THREAD 3/4-10',
    '0 0 17.859375 through thread 3/4-16',
    '1 2 19.446875 5 CBORE 24 2 THREAD 7/8-9',
    'POINT 20.6375 6 THREAD 7/8-14',
    'FACE 22.225 THROUGH CSINK 30 90 THREAD 1-8',
    '1 2 23.415625 5 THREAD 1-12',
    '1 2 28.178125 5 THREAD 1-1/4-7',
    'FACE 29.765625 THROUGH THREAD 1-1/4-12',
    '1 2 2.2606 5 THREAD #4-40',
    'FACE 4.0386 THROUGH THREAD #10-32',
  ]) {
    assert.equal(parse(admitted), true, admitted);
  }
  for (const refused of [
    '',
    '1 2 10',
    '1 2 10 5 6',
    'x 2 10 5',
    '1 y 10 5',
    '1 2 0 5',
    '1 2 -2 5',
    '1 2 10 0',
    '1 2 10 -3',
    '1 2 10 UP',
    '1 2 10 5 CBORE',
    '1 2 10 5 CBORE 16',
    '1 2 10 5 CBORE 16 2 3',
    '1 2 10 5 CSINK',
    '1 2 10 5 CSINK 16',
    '1 2 10 5 CSINK 16 2 3',
    '1 2 10 5 CBORE 16 2 CSINK 20 1',
    '1 2 10 5 CSINK 16 2 CBORE 20 1',
    '1 2 10 5 CBORE x 2',
    '1 2 10 5 CBORE 16 y',
    '1 2 10 5 CBORE 0 2',
    '1 2 10 5 CBORE 16 0',
    '1 2 10 5 CBORE 16 -2',
    '1 2 10 5 CSINK x 60',
    '1 2 10 5 CSINK 16 y',
    '1 2 10 5 CSINK 0 60',
    '1 2 10 5 CSINK 16 0',
    '1 2 10 5 CSINK 16 -5',
    'POINT',
    'POINT 8',
    'POINT 8 6 7',
    'POINT x 6',
    'POINT 8 y',
    'POINT 0 6',
    'POINT 8 0',
    'POINT 8 6 CBORE',
    'POINT 8 6 CBORE 14',
    'POINT 8 6 CBORE 14 2 3',
    'POINT 8 6 CSINK',
    'POINT 8 6 CSINK 14',
    'POINT 8 6 CSINK 14 90 1',
    'POINT 8 6 CBORE 14 2 CSINK 16 90',
    'FACE',
    'FACE 8',
    'FACE 8 6 7',
    'FACE 8 6 CBORE',
    'FACE 8 6 CBORE 14',
    'FACE 8 6 CBORE 14 2 3',
    'FACE 8 6 CSINK',
    'FACE 8 6 CSINK 14',
    'FACE 8 6 CSINK 14 90 1',
    'FACE 8 6 CBORE 14 2 CSINK 16 90',
    'FACE 8 6 CSINK 14 90 CBORE 16 2',
    'FACE 8 6 CBORE 0 2',
    'FACE 8 6 CBORE 14 0',
    'FACE 8 6 CSINK 0 90',
    'FACE 8 6 CSINK 14 0',
    'FACE x 6',
    'FACE 8 y',
    'FACE 0 6',
    'FACE 8 0',
    'POINT 8 6 FACE 14 2',
    'FACE POINT 8 6',
    '1 2 10 5 THREAD',
    '1 2 10 5 THREAD 12 13',
    '1 2 10 5 THREAD 0',
    '1 2 10 5 THREAD -2',
    '1 2 10 5 THREAD x',
    '1 2 10 5 CBORE 16 2 THREAD',
    '1 2 10 5 THREAD 12 CBORE 16 2',
    '1 2 10 5 CBORE 16 2 CSINK 20 1 THREAD 12',
    'POINT 8 6 THREAD',
    'POINT 8 6 THREAD 0',
    'FACE 8 6 THREAD x',
    'FACE 8 6 THREAD 0',
    'FACE 8 6 THREAD 10 CBORE 14 2',
    '1 2 5 5 THREAD M7',
    '1 2 5 5 THREAD M8x',
    '1 2 5 5 THREAD M0',
    '1 2 5 5 THREAD M6 7',
    'POINT 5 6 THREAD M7',
    'FACE 5 6 THREAD xyz',
    'FACE 5 6 THREAD M8x',
    '1 2 5 5 THREAD 1/4-32',
    '1 2 5 5 THREAD 1/4-20UNC',
    '1 2 5 5 THREAD #12-24',
    'POINT 5 6 THREAD 1/4-32',
    'FACE 5 THROUGH THREAD 5/8-10',
    '1 2 5 5 THREAD M22',
    'POINT 5 6 THREAD M22',
    '1 2 5 5 THREAD 1-1/2-6',
    '1 2 5 5 THREAD 1-1/4-8',
    'POINT 5 6 THREAD 1-1/2-6',
  ]) {
    assert.equal(parse(refused), false, refused);
  }
});

test('the hole tray panel is a real hole body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'feature.hole');
  assert.ok(panel, 'the hole panel is in the mechanical tray');
  assert.equal(panel.kind, 'hole');
  assert.equal(panel.titleKey, 'mechanical.panel.hole');
  assert.equal(panel.pendingKey, undefined, 'the panel is a real body, not a pending row');
});

test('the hole ribbon row opens the tray panel through the shell action', () => {
  const item = items.find(entry => entry.id === 'mechanical.hole');
  assert.ok(item, 'the Hole row exists');
  assert.equal(item.action, SHELL_ACTIONS.hole);
  assert.equal(item.labelKey, 'draw.kind.hole');
  assert.equal(item.icon, 'circle');
  assert.equal(item.hintKey, 'draw.kind.hole.hint');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
});

test('the tray, action table and body dispatcher register the hole panel', async () => {
  const actions = await readModule('chrome/panel-actions.ts');
  assert.match(actions, /hole: \(\) => focusTrayPanel\('feature\.hole'\)/);
  const body = await readModule('domains/ui/tray-body.tsx');
  assert.match(body, /case 'hole': return <HolePanel \/>;/);
  const registry = await readModule('domains/ui/registry.ts');
  assert.match(registry, /'sketchSlot', 'hole', 'extrudeCut', 'transform3d'/);
});

test('the panel builds the typed line through holeCommand and shows host refusals verbatim', async () => {
  const source = await readModule('domains/mechanical/HolePanel.tsx');
  assert.match(
    source,
    /const command = holeCommand\(\s*x, y, diameter, depth, through,\s*counterbore\s*\?\s*\{ diameter: counterboreDiameter, depth: counterboreDepth \}\s*:\s*null,\s*countersink\s*\?\s*\{ diameter: countersinkDiameter, angle: countersinkAngle \}\s*:\s*null,\s*useSelectedPoint,\s*useSelectedFace,\s*thread,\s*\);/,
    'the panel passes each optional feature pair when ticked in every mode',
  );
  assert.match(
    source,
    /const baseCommand = holeCommand\(\s*x, y, diameter, depth, through, null, null, useSelectedPoint, useSelectedFace,\s*\);/,
  );
  assert.match(source, /const \[useSelectedPoint, setUseSelectedPoint\] = useState\(false\);/, 'point mode is off by default');
  assert.match(source, /const \[useSelectedFace, setUseSelectedFace\] = useState\(false\);/, 'face mode is off by default');
  assert.match(source, /t\('hole\.use_point'\)/, 'the point-mode checkbox label is translated');
  assert.match(source, /t\('hole\.point_hint'\)/, 'the point-mode selection hint is translated');
  assert.match(source, /t\('hole\.use_face'\)/, 'the face-mode checkbox label is translated');
  assert.match(source, /t\('hole\.face_hint'\)/, 'the face-mode selection hint is translated');
  assert.match(source, /if \(checked\) setUseSelectedFace\(false\);/, 'ticking the point mode clears the face mode');
  assert.match(source, /setUseSelectedPoint\(false\);/, 'ticking the face mode clears the point mode');
  assert.equal(
    (source.match(/disabled=\{useSelectedFace\}/g) ?? []).length,
    0,
    'the CBORE and CSINK checkboxes stay enabled in face mode',
  );
  assert.match(
    source,
    /disabled=\{useSelectedPoint \|\| useSelectedFace \? key === 'x' \|\| key === 'y' : false\}/,
    'X/Y are disabled while the selected sketch point or face supplies the centre',
  );
  assert.match(source, /const \[counterbore, setCounterbore\] = useState\(false\);/, 'counterbore is off by default');
  assert.match(source, /const \[counterboreDiameter, setCounterboreDiameter\] = useState\(''\);/, 'no fabricated counterbore diameter');
  assert.match(source, /const \[counterboreDepth, setCounterboreDepth\] = useState\(''\);/, 'no fabricated counterbore depth');
  assert.match(source, /const \[countersink, setCountersink\] = useState\(false\);/, 'countersink is off by default');
  assert.match(source, /const \[countersinkDiameter, setCountersinkDiameter\] = useState\(''\);/, 'no fabricated countersink diameter');
  assert.match(source, /const \[countersinkAngle, setCountersinkAngle\] = useState\(''\);/, 'no fabricated countersink angle');
  assert.match(source, /const \[thread, setThread\] = useState\(''\);/, 'no thread by default');
  assert.match(source, /const \[standardThread, setStandardThread\] = useState\(''\);/, 'custom thread by default');
  assert.match(source, /t\('hole\.thread_label'\)/, 'the thread nominal label is translated');
  assert.match(source, /t\('hole\.standard_thread_label'\)/, 'the standard thread label is translated');
  assert.match(source, /t\('hole\.standard_thread_custom'\)/, 'the custom option is translated');
  assert.match(source, /<select/, 'the standard thread selector is a select');
  assert.match(source, /THREAD_GROUPS\.map\(group =>/, 'the five optgroups come from the 76-name group table');
  assert.doesNotMatch(source, /METRIC_THREADS/, 'the panel uses the combined metric and inch table');
  assert.match(source, /<option key=\{entry\.name\} value=\{entry\.name\}>\{entry\.name\}<\/option>/);
  assert.match(source, /setStandardThread\(value\);/, 'the selector writes its own state');
  assert.match(source, /setThread\(standard\.name\);/, 'choosing a standard fills the thread field');
  assert.match(source, /setDiameter\(String\(standard\.tapDrill\)\);/, 'choosing a standard fills the tap-drill diameter');
  assert.match(source, /if \(value === ''\) \{\s*setThread\(''\);/, 'clearing the selector clears the thread field');
  assert.match(source, /threadStandard\(thread\) !== null/, 'a standard-name failure picks the standard invalid hint');
  assert.match(source, /'hole\.thread_standard_invalid'/, 'the standard thread invalid hint is local');
  assert.match(source, /type="text"/, 'the thread field accepts a standard designation as well as a number');
  assert.match(source, /value=\{thread\}/, 'the thread input is bound to its state');
  assert.match(source, /onChange=\{event => setThread\(event\.currentTarget\.value\)\}/, 'the thread input writes its state');
  assert.match(source, /disabled=\{!counterbore\}/, 'the counterbore inputs are enabled only when ticked');
  assert.match(source, /disabled=\{!countersink\}/, 'the countersink inputs are enabled only when ticked');
  assert.match(source, /if \(checked\) setCountersink\(false\);/, 'ticking CBORE clears CSINK');
  assert.match(source, /if \(checked\) setCounterbore\(false\);/, 'ticking CSINK clears CBORE');
  assert.match(source, /t\('hole\.counterbore'\)/);
  assert.match(source, /t\('hole\.counterbore_diameter'\)/);
  assert.match(source, /t\('hole\.counterbore_depth'\)/);
  assert.match(source, /t\('hole\.countersink'\)/);
  assert.match(source, /t\('hole\.countersink_diameter'\)/);
  assert.match(source, /t\('hole\.countersink_angle'\)/);
  assert.equal((source.match(/invoke\(/g) ?? []).length, 1, 'one cad_command IPC');
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.match(source, /\.accepted !== true/);
  assert.match(source, /throw new Error\(refusalText\(answer, command\)\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /'hole\.invalid'/, 'the base unusable input hint is refused locally');
  assert.match(source, /'hole\.invalid\.cbore'/, 'the counterbore unusable input hint is local');
  assert.match(source, /'hole\.invalid\.csink'/, 'the countersink unusable input hint is local');
  assert.match(
    source,
    /const invalidKey = baseCommand === null\s*\? 'hole\.invalid'\s*: counterbore\s*\? 'hole\.invalid\.cbore'\s*: countersink\s*\? 'hole\.invalid\.csink'\s*: thread\.trim\(\) !== ''\s*\? threadStandard\(thread\) !== null\s*\? 'hole\.thread_standard_invalid'\s*: 'hole\.thread_invalid'\s*: 'hole\.invalid';/,
  );
  assert.match(source, /t\(invalidKey\)/);
  assert.match(source, /disabled=\{blank \|\| busy\}/, 'the submit is gated on local validity');
  assert.doesNotMatch(source, /localStorage|sessionStorage/);
  assert.doesNotMatch(source, /<style/);
  assert.doesNotMatch(source, /\.css['"]/, 'no new CSS scoping is introduced');
  assert.match(source, /className="drawing-fields"/, 'the panel reuses the shared drawing fields');
});

test('HOLE belongs to the mechanical application domain', () => {
  assert.deepEqual([...commandOwnerDomains('HOLE')], ['mechanical']);
  assert.equal(commandAllowedInDomain('HOLE', 'mechanical'), true);
  assert.equal(commandAllowedInDomain('HOLE', 'bim'), false);
  assert.equal(commandAllowedInDomain('HOLE', 'concept'), false);
  assert.equal(commandAllowedInDomain('HOLE', 'cad2d'), false);
});

test('the HOLE keys exist in both i18n catalogs and the key sets stay equal', async () => {
  const zh = await readCatalog('zh-CN') as Record<string, string>;
  const en = await readCatalog('en') as Record<string, string>;
  const keys = [
    'draw.kind.hole',
    'draw.kind.hole.hint',
    'mechanical.panel.hole',
    'hole.hint',
    'hole.x',
    'hole.y',
    'hole.use_point',
    'hole.point_hint',
    'hole.use_face',
    'hole.face_hint',
    'hole.diameter',
    'hole.depth',
    'hole.through',
    'hole.counterbore',
    'hole.counterbore_diameter',
    'hole.counterbore_depth',
    'hole.countersink',
    'hole.countersink_diameter',
    'hole.countersink_angle',
    'hole.thread_label',
    'hole.thread_invalid',
    'hole.standard_thread_label',
    'hole.standard_thread_custom',
    'hole.thread_standard_invalid',
    'hole.invalid',
    'hole.invalid.cbore',
    'hole.invalid.csink',
    'hole.apply',
  ];
  for (const key of keys) {
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is non-empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is non-empty`);
  }
  assert.match(en['hole.face_hint'], /CBORE/, 'the English face hint mentions CBORE');
  assert.match(en['hole.face_hint'], /CSINK/, 'the English face hint mentions CSINK');
  assert.match(zh['hole.face_hint'], /CBORE/, 'the Chinese face hint mentions CBORE');
  assert.match(zh['hole.face_hint'], /CSINK/, 'the Chinese face hint mentions CSINK');
  assert.match(en['hole.hint'], /THREAD/, 'the English hint mentions THREAD');
  assert.match(zh['hole.hint'], /THREAD/, 'the Chinese hint mentions THREAD');
  assert.match(en['hole.face_hint'], /THREAD/, 'the English face hint mentions THREAD');
  assert.match(zh['hole.face_hint'], /THREAD/, 'the Chinese face hint mentions THREAD');
  assert.match(en['hole.hint'], /M20/, 'the English hint lists the standard threads');
  assert.match(zh['hole.hint'], /M20/, 'the Chinese hint lists the standard threads');
  assert.match(en['hole.hint'], /custom metric/, 'the English hint mentions a custom metric thread');
  assert.match(zh['hole.hint'], /自定义公制/, 'the Chinese hint mentions a custom metric thread');
  assert.match(en['hole.hint'], /M8x1/, 'the English hint lists the fine threads');
  assert.match(zh['hole.hint'], /M8x1/, 'the Chinese hint lists the fine threads');
  assert.match(en['hole.hint'], /M20x1\.5/, 'the English hint ends with the largest fine thread');
  assert.match(zh['hole.hint'], /M20x1\.5/, 'the Chinese hint ends with the largest fine thread');
  assert.match(en['hole.hint'], /M3x0\.35/, 'the English hint lists the new small fine thread');
  assert.match(zh['hole.hint'], /M3x0\.35/, 'the Chinese hint lists the new small fine thread');
  assert.match(en['hole.hint'], /M14x1\.5/, 'the English hint lists the new M14 fine thread');
  assert.match(zh['hole.hint'], /M14x1\.5/, 'the Chinese hint lists the new M14 fine thread');
  assert.match(en['hole.hint'], /M18x1\.5/, 'the English hint lists the new M18 fine thread');
  assert.match(zh['hole.hint'], /M18x1\.5/, 'the Chinese hint lists the new M18 fine thread');
  assert.match(en['hole.hint'], /1\/4-20/, 'the English hint lists the unified inch threads');
  assert.match(zh['hole.hint'], /1\/4-20/, 'the Chinese hint lists the unified inch threads');
  assert.match(en['hole.hint'], /5\/8-11/, 'the English hint ends with the largest inch thread');
  assert.match(zh['hole.hint'], /5\/8-11/, 'the Chinese hint ends with the largest inch thread');
  assert.match(en['hole.hint'], /M36x3/, 'the English hint lists the new largest metric thread');
  assert.match(zh['hole.hint'], /M36x3/, 'the Chinese hint lists the new largest metric thread');
  assert.match(en['hole.hint'], /1-1\/4-12/, 'the English hint lists the new largest inch thread');
  assert.match(zh['hole.hint'], /1-1\/4-12/, 'the Chinese hint lists the new largest inch thread');
  assert.ok(
    en['hole.hint'].includes(
      'M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, M10x1.25, '
      + 'M12, M12x1.25, M14x1.5, M16, M16x1.5, M18x1.5, M20, M20x1.5, M24, M24x2, M30, '
      + 'M30x2, M36, M36x3; unified inch UNC/UNF #4-40, #6-32, #8-32, #10-24, #10-32, '
      + '1/4-20, 1/4-28, 5/16-18, 5/16-24, '
      + '3/8-16, 3/8-24, 7/16-14, 1/2-13, 1/2-20, 5/8-11, 3/4-10, 3/4-16, 7/8-9, '
      + '7/8-14, 1-8, 1-12, 1-1/4-7, 1-1/4-12',
    ),
    'the English hint lists the metric and inch standards in table order',
  );
  assert.ok(
    zh['hole.hint'].includes(
      'M3、M3x0.35、M4、M4x0.5、M5、M5x0.5、M6、M6x0.75、M8、M8x1、M10、M10x1.25、'
      + 'M12、M12x1.25、M14x1.5、M16、M16x1.5、M18x1.5、M20、M20x1.5、M24、M24x2、M30、'
      + 'M30x2、M36、M36x3；统一英制 UNC/UNF #4-40、#6-32、#8-32、#10-24、#10-32、'
      + '1/4-20、1/4-28、5/16-18、5/16-24、'
      + '3/8-16、3/8-24、7/16-14、1/2-13、1/2-20、5/8-11、3/4-10、3/4-16、7/8-9、'
      + '7/8-14、1-8、1-12、1-1/4-7、1-1/4-12',
    ),
    'the Chinese hint lists the metric and inch standards in table order',
  );
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort());
});

test('the new hole files stay under the 1000-line code ceiling', async () => {
  for (const [label, text] of [
    ['hole.ts', await readModule('domains/mechanical/hole.ts')],
    ['HolePanel.tsx', await readModule('domains/mechanical/HolePanel.tsx')],
    ['app_hole.rs', await readFile(new URL('../../../crates/cad-app/src/app_hole.rs', import.meta.url), 'utf8')],
    ['hole.rs', await readFile(new URL('../../../crates/cad-app/src/tests/drawing/hole.rs', import.meta.url), 'utf8')],
  ] as const) {
    assert.ok(physicalLines(text) <= 1000, `${label} is ${physicalLines(text)} lines`);
  }
});
