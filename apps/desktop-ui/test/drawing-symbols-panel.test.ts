// Drawing-symbols panel contracts: the six typed write lines (five paper
// symbols plus the weld symbol over the selected weld bead), the tray row, the
// Drawing ribbon entry and the copy boundaries.
//
// The builders are the only thing the panel adds; the commands already exist on
// the host. These cases pin the exact spelling the host grammar accepts and the
// `null` (report-before-IPC) set for unusable inputs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog, readModule } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { MECHANICAL_RIBBON_TABS } from '../src/domains/mechanical/ribbon.ts';
import { MECHANICAL_TRAY } from '../src/domains/mechanical/tray.ts';
import { PANEL_ACTIONS } from '../src/chrome/panel-actions.ts';
import { domainStoreSnapshot, resetDomainStore } from '../src/domains/store.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';
import {
  BALLOON_SHAPES,
  WELD_SYMBOL_KINDS,
  balloonCommand,
  datumFeatureCommand,
  geomTolCommand,
  holeCalloutCommand,
  surfaceFinishCommand,
  weldSymbolCommand,
} from '../src/domains/drawing/symbols.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('a balloon line names a positive item and finite paper coordinates', () => {
  assert.equal(balloonCommand(1, 35, 200), 'BALLOON 1 35 200');
  assert.equal(balloonCommand('7', '10.5', '-2'), 'BALLOON 7 10.5 -2');
  assert.equal(balloonCommand(' 12 ', 0, 0), 'BALLOON 12 0 0');
});

test('a balloon item must be a positive integer', () => {
  for (const item of [0, -1, 1.5, '0', '-1', '1.5', 'x', ''] as const) {
    assert.equal(balloonCommand(item, 35, 200), null, `item ${String(item)}`);
  }
});

test('a balloon line can name one of fourteen static paper shapes', () => {
  assert.equal(balloonCommand(1, 35, 200, '', '', 'CIRCLE'), 'BALLOON 1 35 200');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'SQUARE'), 'BALLOON 1 35 200 SHAPE SQUARE');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'TRIANGLE'), 'BALLOON 1 35 200 SHAPE TRIANGLE');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'HEXAGON'), 'BALLOON 1 35 200 SHAPE HEXAGON');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'DIAMOND'), 'BALLOON 1 35 200 SHAPE DIAMOND');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'FLAG'), 'BALLOON 1 35 200 SHAPE FLAG');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'PENTAGON'), 'BALLOON 1 35 200 SHAPE PENTAGON');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'FLAG_TRIANGLE'), 'BALLOON 1 35 200 SHAPE FLAG_TRIANGLE');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'CIRCULAR_SPLIT_LINE'), 'BALLOON 1 35 200 SHAPE CIRCULAR_SPLIT_LINE');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'BOX'), 'BALLOON 1 35 200 SHAPE BOX');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'SQUARE_SPLIT_LINE'), 'BALLOON 1 35 200 SHAPE SQUARE_SPLIT_LINE');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'square'), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE SQUARE');
  assert.equal(balloonCommand(7, 35, 200, 80, 220, 'TRIANGLE'), 'BALLOON 7 35 200 LEADER 80 220 SHAPE TRIANGLE');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'flag'), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE FLAG');
  assert.equal(balloonCommand(7, 35, 200, 80, 220, 'DIAMOND'), 'BALLOON 7 35 200 LEADER 80 220 SHAPE DIAMOND');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'pentagon'), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE PENTAGON');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'flag_triangle'), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE FLAG_TRIANGLE');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'circular_split_line'), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE CIRCULAR_SPLIT_LINE');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'box'), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE BOX');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'square_split_line'), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE SQUARE_SPLIT_LINE');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'NONE'), 'BALLOON 1 35 200 SHAPE NONE');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'UNDERLINE'), 'BALLOON 1 35 200 SHAPE UNDERLINE');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'none'), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE NONE');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'underline'), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE UNDERLINE');
  assert.equal(balloonCommand(1, 35, 200, '', '', 'SQUARE_CIRCLE_INSPECTION'), 'BALLOON 1 35 200 SHAPE SQUARE_CIRCLE_INSPECTION');
  assert.equal(balloonCommand('7', '35', '200', ' 80.5 ', '-12.25', 'square_circle_inspection'), 'BALLOON 7 35 200 LEADER 80.5 -12.25 SHAPE SQUARE_CIRCLE_INSPECTION');
  for (const shape of ['', 'OCTAGON', 'CIRCLE SQUARE', 'SHAPE', 'DIAMONDS', 'FLAGGY', 'FLAG_TRIANGLES', 'CIRCULAR_SPLIT_LINES', 'BOXS', 'BOXES', 'SQUARE_SPLIT_LINES', 'SQUARE_SPLITS', 'NONES', 'UNDERLINES', 'SQUARE_CIRCLE_INSPECTIONS', 'SQUARECIRCLEINSPECTION'] as const) {
    assert.equal(balloonCommand(1, 35, 200, '', '', shape), null, `shape ${shape}`);
  }
});

test('a balloon line carries an optional leader target only when both are finite', () => {
  assert.equal(balloonCommand(7, 35, 200), 'BALLOON 7 35 200');
  assert.equal(balloonCommand(7, 35, 200, '', ''), 'BALLOON 7 35 200');
  assert.equal(balloonCommand('7', '35', '200', '   ', '  '), 'BALLOON 7 35 200');
  assert.equal(balloonCommand(7, 35, 200, 80, 220), 'BALLOON 7 35 200 LEADER 80 220');
  assert.equal(
    balloonCommand('7', '35', '200', ' 80.5 ', '-12.25'),
    'BALLOON 7 35 200 LEADER 80.5 -12.25',
  );
  assert.equal(balloonCommand(7, 35, 200, 0, 0), 'BALLOON 7 35 200 LEADER 0 0');
  for (const [leaderX, leaderY] of [
    ['80', ''],
    ['', '220'],
    ['80', '   '],
    ['x', '220'],
    ['80', 'y'],
    [Infinity, 220],
    [80, -Infinity],
    [NaN, 220],
    [80, NaN],
  ] as const) {
    assert.equal(
      balloonCommand(7, 35, 200, leaderX, leaderY),
      null,
      `leader ${String(leaderX)}/${String(leaderY)}`,
    );
  }
});

test('a datum-feature line trims a 1-2 character uppercase label', () => {
  assert.equal(datumFeatureCommand('A', 35, 200), 'DATUMFEATURE A 35 200');
  assert.equal(datumFeatureCommand(' Z9 ', '12', '34.5'), 'DATUMFEATURE Z9 12 34.5');
  assert.equal(datumFeatureCommand('12', 0, 0), 'DATUMFEATURE 12 0 0');
});

test('a datum label rejects lowercase, overlong, non-ASCII and empty letters', () => {
  for (const letter of ['', '  ', 'a', 'ab', 'abc', 'A-', 'A1B', 'Ä'] as const) {
    assert.equal(datumFeatureCommand(letter, 35, 200), null, `letter ${JSON.stringify(letter)}`);
  }
});

test('a datum-feature line carries an optional leader target only when both are finite', () => {
  assert.equal(datumFeatureCommand('A', 35, 200), 'DATUMFEATURE A 35 200');
  assert.equal(datumFeatureCommand('A', 35, 200, '', ''), 'DATUMFEATURE A 35 200');
  assert.equal(datumFeatureCommand('A', 35, 200, '   ', '  '), 'DATUMFEATURE A 35 200');
  assert.equal(datumFeatureCommand('A', 35, 200, 80, 220), 'DATUMFEATURE A 35 200 LEADER 80 220');
  assert.equal(
    datumFeatureCommand(' Z9 ', '35', '200', ' 80.5 ', '-12.25'),
    'DATUMFEATURE Z9 35 200 LEADER 80.5 -12.25',
  );
  assert.equal(datumFeatureCommand('12', 0, 0, 0, 0), 'DATUMFEATURE 12 0 0 LEADER 0 0');
  for (const [leaderX, leaderY] of [
    ['80', ''],
    ['', '220'],
    ['80', '   '],
    ['x', '220'],
    ['80', 'y'],
    [Infinity, 220],
    [80, -Infinity],
    [NaN, 220],
    [80, NaN],
  ] as const) {
    assert.equal(
      datumFeatureCommand('A', 35, 200, leaderX, leaderY),
      null,
      `leader ${String(leaderX)}/${String(leaderY)}`,
    );
  }
});

test('a tolerance line carries trimmed free text after finite coordinates', () => {
  assert.equal(geomTolCommand(35, 200, 'Flatness 0.05'), 'GEOMTOL 35 200 Flatness 0.05');
  assert.equal(geomTolCommand('35', '200', '  Profile 0.1  '), 'GEOMTOL 35 200 Profile 0.1');
  assert.equal(geomTolCommand(0, 0, 'a'.repeat(128)), `GEOMTOL 0 0 ${'a'.repeat(128)}`);
  assert.equal(geomTolCommand(0, 0, 'é'.repeat(64)), `GEOMTOL 0 0 ${'é'.repeat(64)}`);
});

test('a tolerance text rejects empty, control and over-budget text', () => {
  for (const text of ['', '   ', 'a\nb', 'a\tb', 'a\u007fb'] as const) {
    assert.equal(geomTolCommand(35, 200, text), null, `text ${JSON.stringify(text)}`);
  }
  assert.equal(geomTolCommand(35, 200, 'a'.repeat(129)), null, 'over 128 ASCII bytes');
  assert.equal(geomTolCommand(35, 200, 'é'.repeat(65)), null, 'over 128 encoded bytes');
});

test('a tolerance line carries an optional leader target before the free text', () => {
  assert.equal(geomTolCommand(35, 200, '0.05'), 'GEOMTOL 35 200 0.05');
  assert.equal(geomTolCommand(35, 200, '0.05', '', ''), 'GEOMTOL 35 200 0.05');
  assert.equal(geomTolCommand(35, 200, '0.05', '  ', ' '), 'GEOMTOL 35 200 0.05');
  assert.equal(
    geomTolCommand(35, 200, 'Flatness 0.05', 80, 220),
    'GEOMTOL 35 200 LEADER 80 220 Flatness 0.05',
  );
  assert.equal(
    geomTolCommand('35', '200', '  Profile 0.1  ', ' 80.5 ', '-12.25'),
    'GEOMTOL 35 200 LEADER 80.5 -12.25 Profile 0.1',
  );
  assert.equal(
    geomTolCommand(0, 0, '0.05', 0, 0),
    'GEOMTOL 0 0 LEADER 0 0 0.05',
  );
  assert.equal(
    geomTolCommand(35, 200, 'LEADER text', 80, 220),
    'GEOMTOL 35 200 LEADER 80 220 LEADER text',
  );
  for (const [leaderX, leaderY] of [
    ['80', ''],
    ['', '220'],
    ['80', '   '],
    ['x', '220'],
    ['80', 'y'],
    [Infinity, 220],
    [80, -Infinity],
    [NaN, 220],
    [80, NaN],
  ] as const) {
    assert.equal(
      geomTolCommand(35, 200, '0.05', leaderX, leaderY),
      null,
      `leader ${String(leaderX)}/${String(leaderY)}`,
    );
  }
});

test('a surface-finish line carries a ≤64-byte text after finite paper coordinates', () => {
  assert.equal(surfaceFinishCommand(35, 200, 'Ra 3.2'), 'SURFACEFINISH 35 200 Ra 3.2');
  assert.equal(surfaceFinishCommand('35', '200.5', '  Profile 0.1  '), 'SURFACEFINISH 35 200.5 Profile 0.1');
  assert.equal(surfaceFinishCommand(0, 0, 'a'.repeat(64)), `SURFACEFINISH 0 0 ${'a'.repeat(64)}`);
  assert.equal(surfaceFinishCommand(0, 0, 'é'.repeat(32)), `SURFACEFINISH 0 0 ${'é'.repeat(32)}`);
});

test('a surface-finish text rejects empty, control and over-64-byte text', () => {
  for (const text of ['', '   ', 'a\nb', 'a\tb', 'a\u007fb'] as const) {
    assert.equal(surfaceFinishCommand(35, 200, text), null, `text ${JSON.stringify(text)}`);
  }
  assert.equal(surfaceFinishCommand(35, 200, 'a'.repeat(65)), null, 'over 64 ASCII bytes');
  assert.equal(surfaceFinishCommand(35, 200, 'é'.repeat(33)), null, 'over 64 encoded bytes');
});

test('a surface-finish line carries an optional leader target before the free text', () => {
  assert.equal(surfaceFinishCommand(35, 200, 'Ra 3.2'), 'SURFACEFINISH 35 200 Ra 3.2');
  assert.equal(surfaceFinishCommand(35, 200, 'Ra 3.2', '', ''), 'SURFACEFINISH 35 200 Ra 3.2');
  assert.equal(surfaceFinishCommand(35, 200, 'Ra 3.2', '  ', ' '), 'SURFACEFINISH 35 200 Ra 3.2');
  assert.equal(
    surfaceFinishCommand(35, 200, 'Ra 3.2', 80, 220),
    'SURFACEFINISH 35 200 LEADER 80 220 Ra 3.2',
  );
  assert.equal(
    surfaceFinishCommand('35', '200', '  Profile 0.1  ', ' 80.5 ', '-12.25'),
    'SURFACEFINISH 35 200 LEADER 80.5 -12.25 Profile 0.1',
  );
  assert.equal(
    surfaceFinishCommand(0, 0, 'Ra 3.2', 0, 0),
    'SURFACEFINISH 0 0 LEADER 0 0 Ra 3.2',
  );
  assert.equal(
    surfaceFinishCommand(35, 200, 'LEADER text', 80, 220),
    'SURFACEFINISH 35 200 LEADER 80 220 LEADER text',
  );
  for (const [leaderX, leaderY] of [
    ['80', ''],
    ['', '220'],
    ['80', '   '],
    ['x', '220'],
    ['80', 'y'],
    [Infinity, 220],
    [80, -Infinity],
    [NaN, 220],
    [80, NaN],
  ] as const) {
    assert.equal(
      surfaceFinishCommand(35, 200, 'Ra 3.2', leaderX, leaderY),
      null,
      `leader ${String(leaderX)}/${String(leaderY)}`,
    );
  }
});

test('a hole-callout line carries a ≤128-byte text after finite paper coordinates', () => {
  assert.equal(holeCalloutCommand(35, 200, 'M6 x 1 - 6H'), 'HOLECALLOUT 35 200 M6 x 1 - 6H');
  assert.equal(holeCalloutCommand('35', '200', '  4x Ø8 THRU  '), 'HOLECALLOUT 35 200 4x Ø8 THRU');
  assert.equal(holeCalloutCommand(0, 0, 'a'.repeat(128)), `HOLECALLOUT 0 0 ${'a'.repeat(128)}`);
  assert.equal(holeCalloutCommand(0, 0, 'é'.repeat(64)), `HOLECALLOUT 0 0 ${'é'.repeat(64)}`);
});

test('a hole-callout text rejects empty, control and over-128-byte text', () => {
  for (const text of ['', '   ', 'a\nb', 'a\tb', 'a\u007fb'] as const) {
    assert.equal(holeCalloutCommand(35, 200, text), null, `text ${JSON.stringify(text)}`);
  }
  assert.equal(holeCalloutCommand(35, 200, 'a'.repeat(129)), null, 'over 128 ASCII bytes');
  assert.equal(holeCalloutCommand(35, 200, 'é'.repeat(65)), null, 'over 128 encoded bytes');
});

test('a hole-callout line carries an optional leader target before the free text', () => {
  assert.equal(holeCalloutCommand(35, 200, 'M6 x 1 - 6H'), 'HOLECALLOUT 35 200 M6 x 1 - 6H');
  assert.equal(holeCalloutCommand(35, 200, 'M6 x 1 - 6H', '', ''), 'HOLECALLOUT 35 200 M6 x 1 - 6H');
  assert.equal(holeCalloutCommand(35, 200, 'M6 x 1 - 6H', '  ', ' '), 'HOLECALLOUT 35 200 M6 x 1 - 6H');
  assert.equal(
    holeCalloutCommand(35, 200, 'M6 x 1 - 6H', 80, 220),
    'HOLECALLOUT 35 200 LEADER 80 220 M6 x 1 - 6H',
  );
  assert.equal(
    holeCalloutCommand('35', '200', '  4x Ø8 THRU  ', ' 80.5 ', '-12.25'),
    'HOLECALLOUT 35 200 LEADER 80.5 -12.25 4x Ø8 THRU',
  );
  assert.equal(
    holeCalloutCommand(0, 0, 'M8x1.25', 0, 0),
    'HOLECALLOUT 0 0 LEADER 0 0 M8x1.25',
  );
  assert.equal(
    holeCalloutCommand(35, 200, 'LEADER text', 80, 220),
    'HOLECALLOUT 35 200 LEADER 80 220 LEADER text',
  );
  for (const [leaderX, leaderY] of [
    ['80', ''],
    ['', '220'],
    ['80', '   '],
    ['x', '220'],
    ['80', 'y'],
    [Infinity, 220],
    [80, -Infinity],
    [NaN, 220],
    [80, NaN],
  ] as const) {
    assert.equal(
      holeCalloutCommand(35, 200, 'M6 x 1 - 6H', leaderX, leaderY),
      null,
      `leader ${String(leaderX)}/${String(leaderY)}`,
    );
  }
});

test('the weld-symbol kinds mirror the host WeldSymbol::KINDS order', () => {
  assert.deepEqual([...WELD_SYMBOL_KINDS], ['FILLET', 'SQUARE', 'V', 'BEVEL', 'U', 'J']);
});

test('a weld-symbol line normalises one of the six kinds and bounded length/angle', () => {
  assert.equal(weldSymbolCommand('FILLET', 40, 45), 'WELDSYMBOL FILLET 40 45');
  assert.equal(weldSymbolCommand('fillet', '40', '45'), 'WELDSYMBOL FILLET 40 45');
  assert.equal(weldSymbolCommand(' v ', ' 010.50 ', ' 045 '), 'WELDSYMBOL V 10.5 45');
  assert.equal(weldSymbolCommand('SQUARE', '1000', '90'), 'WELDSYMBOL SQUARE 1000 90');
  assert.equal(weldSymbolCommand('J', '.5', '0'), 'WELDSYMBOL J 0.5 0');
  for (const kind of WELD_SYMBOL_KINDS) {
    assert.equal(weldSymbolCommand(kind, 1, 0), `WELDSYMBOL ${kind} 1 0`, kind);
  }
});

test('a weld-symbol line keeps the old form when both leader targets are empty', () => {
  assert.equal(weldSymbolCommand('FILLET', 40, 45, '', ''), 'WELDSYMBOL FILLET 40 45');
  assert.equal(weldSymbolCommand('FILLET', 40, 45, '   ', '  '), 'WELDSYMBOL FILLET 40 45');
});

test('a weld-symbol line appends LEADER x y when both leader targets are finite decimals', () => {
  assert.equal(
    weldSymbolCommand('FILLET', 40, 45, 80, 220),
    'WELDSYMBOL FILLET 40 45 LEADER 80 220',
  );
  assert.equal(
    weldSymbolCommand('fillet', '40', '45', '80', '220'),
    'WELDSYMBOL FILLET 40 45 LEADER 80 220',
  );
  assert.equal(
    weldSymbolCommand(' v ', ' 010.50 ', ' 045 ', ' 80.50 ', ' -12.25 '),
    'WELDSYMBOL V 10.5 45 LEADER 80.5 -12.25',
  );
  assert.equal(
    weldSymbolCommand('J', '.5', '0', 0, -0),
    'WELDSYMBOL J 0.5 0 LEADER 0 0',
  );
});

test('a weld-symbol line refuses half-filled or non-finite leader targets', () => {
  for (const [leaderX, leaderY] of [
    ['80', ''],
    ['', '220'],
    ['80', '   '],
    ['x', '220'],
    ['80', 'y'],
    ['80', 'NaN'],
    ['Infinity', '220'],
    [NaN, 220],
    [80, Infinity],
    ['1e2', '2.5'],
    ['0x10', '2.5'],
  ] as const) {
    assert.equal(
      weldSymbolCommand('FILLET', 40, 45, leaderX, leaderY),
      null,
      `${String(leaderX)} / ${String(leaderY)}`,
    );
  }
  assert.equal(
    weldSymbolCommand('FILLET', 40, 45, '80', '220') === null,
    false,
    'a valid leader does not change the old validation',
  );
});

test('a weld-symbol line rejects a non-kind, bad length and bad angle', () => {
  for (const kind of ['', '  ', 'BAD', 'FILLETX', 'V-FILLET', '0'] as const) {
    assert.equal(weldSymbolCommand(kind, 40, 45), null, `kind ${JSON.stringify(kind)}`);
  }
  for (const length of [0, -1, 1000.5, '0', '-1', '1001', 'x', '', '1e3', '0x10', Infinity, NaN] as const) {
    assert.equal(weldSymbolCommand('FILLET', length, 45), null, `length ${String(length)}`);
  }
  for (const angle of [-0.1, 90.1, '-1', '91', 'x', '', '1e2', Infinity, NaN] as const) {
    assert.equal(weldSymbolCommand('FILLET', 40, angle), null, `angle ${String(angle)}`);
  }
  assert.equal(weldSymbolCommand('FILLET', 1000.0001, 45), null, 'length over 1000');
  assert.equal(weldSymbolCommand('FILLET', 40, 90.0001), null, 'angle over 90');
});

test('the shared argument grammar recognizes both callout tails', () => {
  for (const id of ['SURFACEFINISH', 'HOLECALLOUT'] as const) {
    const parse = ARGUMENT_COMMANDS[id].parse;
    assert.equal(parse('35 200 Ra 3.2'), true, id);
    assert.equal(parse('35 200.5 M6 x 1 - 6H'), true, id);
    for (const text of ['', '35', '35 200', 'x 200 text', '35 y text']) {
      assert.equal(parse(text), false, `${id} ${JSON.stringify(text)}`);
    }
  }
  assert.equal(
    ARGUMENT_COMMANDS.SURFACEFINISH.parse('35 200 LEADER 80 220 Ra 3.2'),
    true,
    'surfacefinish accepts a numeric leader prefix',
  );
  assert.equal(
    ARGUMENT_COMMANDS.SURFACEFINISH.parse('35 200 LEADER NaN 220'),
    true,
    'a LEADER-prefixed non-numeric tail stays old free text',
  );
  assert.equal(
    ARGUMENT_COMMANDS.HOLECALLOUT.parse('35 200 LEADER 80 220 M6 x 1 - 6H'),
    true,
    'holecallout accepts a numeric leader prefix',
  );
  assert.equal(
    ARGUMENT_COMMANDS.HOLECALLOUT.parse('35 200 LEADER NaN 220'),
    true,
    'a LEADER-prefixed non-numeric hole-callout tail stays old free text',
  );
});

test('every symbol builder refuses non-finite coordinates', () => {
  for (const [x, y] of [[Infinity, 0], [0, -Infinity], [NaN, 0], [0, NaN], ['x', 'y']] as const) {
    assert.equal(balloonCommand(1, x, y), null, `balloon ${String(x)}/${String(y)}`);
    assert.equal(datumFeatureCommand('A', x, y), null, `datum ${String(x)}/${String(y)}`);
    assert.equal(geomTolCommand(x, y, 'ok'), null, `geomtol ${String(x)}/${String(y)}`);
    assert.equal(surfaceFinishCommand(x, y, 'ok'), null, `surfacefinish ${String(x)}/${String(y)}`);
    assert.equal(holeCalloutCommand(x, y, 'ok'), null, `holecallout ${String(x)}/${String(y)}`);
  }
});

test('SURFACEFINISH and HOLECALLOUT are mechanical-owned and admitted there', () => {
  for (const line of [
    surfaceFinishCommand(35, 200, 'Ra 3.2'),
    holeCalloutCommand(35, 200, 'M6 x 1 - 6H'),
  ]) {
    assert.ok(line);
    assert.equal(admitCommandText(line, { status: LOADED, domain: 'mechanical' }).kind, 'admitted', line);
    for (const domain of ['cad2d', 'concept', 'bim']) {
      const admission = admitCommandText(line, { status: LOADED, domain });
      assert.equal(admission.kind, 'unsupported', `${line} must not run in ${domain}`);
      assert.equal(admission.reasonKey, 'command.domain', `${line} in ${domain}`);
    }
  }
});

test('the Symbols panel exposes all six typed writers, stays paper-only and shows host refusals', async () => {
  const source = await readModule('domains/drawing/SymbolsPanel.tsx');
  for (const builder of [
    'balloonCommand(',
    'datumFeatureCommand(',
    'geomTolCommand(',
    'surfaceFinishCommand(',
    'holeCalloutCommand(',
    'weldSymbolCommand(',
  ]) {
    assert.ok(source.includes(builder), `the panel dispatches ${builder}`);
  }
  for (const key of [
    'drawing.symbols.item',
    'drawing.symbols.letter',
    'drawing.symbols.text',
    'drawing.symbols.surface_text',
    'drawing.symbols.hole_text',
    'drawing.symbols.holecallout_leader_x',
    'drawing.symbols.holecallout_leader_y',
    'drawing.symbols.balloon',
    'drawing.symbols.balloon_leader_x',
    'drawing.symbols.balloon_leader_y',
    'drawing.symbols.balloon_size',
    'drawing.balloon.shape',
    'drawing.balloon.shape.circle',
    'drawing.balloon.shape.square',
    'drawing.balloon.shape.triangle',
    'drawing.balloon.shape.hexagon',
    'drawing.balloon.shape.diamond',
    'drawing.balloon.shape.flag',
    'drawing.balloon.shape.pentagon',
    'drawing.balloon.shape.flag_triangle',
    'drawing.balloon.shape.circular_split_line',
    'drawing.balloon.shape.box',
    'drawing.balloon.shape.square_split_line',
    'drawing.balloon.shape.none',
    'drawing.balloon.shape.underline',
    'drawing.balloon.shape.square_circle_inspection',
    'drawing.symbols.datum',
    'drawing.symbols.datum_leader_x',
    'drawing.symbols.datum_leader_y',
    'drawing.symbols.geomtol',
    'drawing.symbols.geomtol_leader_x',
    'drawing.symbols.geomtol_leader_y',
    'drawing.symbols.surface',
    'drawing.symbols.surfacefinish_leader_x',
    'drawing.symbols.surfacefinish_leader_y',
    'drawing.symbols.hole',
    'drawing.symbols.weld_title',
    'drawing.symbols.weld_hint',
    'drawing.symbols.weld_kind',
    'drawing.symbols.weld_length',
    'drawing.symbols.weld_angle',
    'drawing.symbols.weld_leader_x',
    'drawing.symbols.weld_leader_y',
    'drawing.symbols.weld',
    'drawing.symbols.weld_invalid',
  ]) {
    assert.ok(source.includes(`t('${key}')`) || source.includes(`'${key}'`), `the panel renders ${key}`);
  }
  assert.match(source, /activeSpaceOf\(shell\.status\)\.kind === 'paper'/);
  assert.match(source, /disabled=\{!canInsert\}/);
  assert.match(source, /invoke\('cad_command', \{ command \}\)/);
  assert.equal(
    (source.match(/invoke\('cad_command'/g) ?? []).length,
    1,
    'the weld section reuses the single cad_command funnel',
  );
  assert.match(source, /refusalText\(answer, command\)/);
  assert.match(source, /role="alert"/);
  assert.match(source, /drawing\.symbols\.invalid/);
  assert.ok(source.includes("WELD_SYMBOL_KINDS.map("), 'the kind options are driven by the six-kind list');
  assert.ok(source.includes('<select'), 'the kind is a real select over the six kinds');
  assert.match(source, /const \[weldKind, setWeldKind\] = useState<string>\(WELD_SYMBOL_KINDS\[0\]\)/);
  assert.match(source, /const \[weldLength, setWeldLength\] = useState\('40'\)/);
  assert.match(source, /const \[weldAngle, setWeldAngle\] = useState\('45'\)/);
  assert.match(source, /const \[weldLeaderX, setWeldLeaderX\] = useState\(''\);/);
  assert.match(source, /const \[weldLeaderY, setWeldLeaderY\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{weldLeaderX\}/);
  assert.match(source, /type="number" step="any" value=\{weldLeaderY\}/);
  assert.match(source, /const \[balloonLeaderX, setBalloonLeaderX\] = useState\(''\);/);
  assert.match(source, /const \[balloonLeaderY, setBalloonLeaderY\] = useState\(''\);/);
  assert.match(source, /const \[balloonShape, setBalloonShape\] = useState<BalloonShape>\('CIRCLE'\);/);
  assert.match(source, /const \[balloonSize, setBalloonSize\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{balloonLeaderX\}/);
  assert.match(source, /type="number" step="any" value=\{balloonLeaderY\}/);
  assert.match(source, /type="text"\s+value=\{balloonSize\}/);
  assert.match(source, /value=\{balloonShape\}/);
  assert.match(source, /BALLOON_SHAPE_OPTIONS\.map\(option =>/);
  assert.match(
    source,
    /balloonCommand\(item, x, y, balloonLeaderX, balloonLeaderY, balloonShape, balloonSize\)/,
    'the balloon section forwards both optional leader targets, the outline shape and the optional size',
  );
  assert.match(source, /const \[datumGuideX, setDatumGuideX\] = useState\(''\);/);
  assert.match(source, /const \[datumGuideY, setDatumGuideY\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{datumGuideX\}/);
  assert.match(source, /type="number" step="any" value=\{datumGuideY\}/);
  assert.match(
    source,
    /datumFeatureCommand\(letter, x, y, datumGuideX, datumGuideY\)/,
    'the datum section forwards both optional leader targets',
  );
  assert.match(source, /const \[geoTolGuideX, setGeoTolGuideX\] = useState\(''\);/);
  assert.match(source, /const \[geoTolGuideY, setGeoTolGuideY\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{geoTolGuideX\}/);
  assert.match(source, /type="number" step="any" value=\{geoTolGuideY\}/);
  assert.match(
    source,
    /geomTolCommand\(x, y, text, geoTolGuideX, geoTolGuideY\)/,
    'the tolerance section forwards both optional leader targets',
  );
  assert.match(source, /const \[surfaceGuideX, setSurfaceGuideX\] = useState\(''\);/);
  assert.match(source, /const \[surfaceGuideY, setSurfaceGuideY\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{surfaceGuideX\}/);
  assert.match(source, /type="number" step="any" value=\{surfaceGuideY\}/);
  assert.match(
    source,
    /surfaceFinishCommand\(x, y, finishText, surfaceGuideX, surfaceGuideY\)/,
    'the surface-finish section forwards both optional leader targets',
  );
  assert.match(source, /const \[holeGuideX, setHoleGuideX\] = useState\(''\);/);
  assert.match(source, /const \[holeGuideY, setHoleGuideY\] = useState\(''\);/);
  assert.match(source, /type="number" step="any" value=\{holeGuideX\}/);
  assert.match(source, /type="number" step="any" value=\{holeGuideY\}/);
  assert.match(
    source,
    /holeCalloutCommand\(x, y, holeText, holeGuideX, holeGuideY\)/,
    'the hole-callout section forwards both optional leader targets',
  );
  assert.match(
    source,
    /weldSymbolCommand\(weldKind, weldLength, weldAngle, weldLeaderX, weldLeaderY\),\s*'drawing\.symbols\.weld_invalid'/,
    'the weld section reports its own invalid key instead of the paper-coordinate one',
  );
  assert.doesNotMatch(source, /localStorage/);
  assert.doesNotMatch(source, /@tauri-apps/);
});

test('the drawing symbols tray panel is a live drawingSymbols body', () => {
  const panel = MECHANICAL_TRAY.find(entry => entry.id === 'drawing.symbols');
  assert.ok(panel, 'the symbols panel is in the mechanical tray');
  assert.equal(panel.kind, 'drawingSymbols');
  assert.equal(panel.titleKey, 'drawing.panel.symbols');
  assert.equal(panel.pendingKey, undefined);
});

test('the Drawing annotate row opens the Symbols panel through the shell action', () => {
  const item = MECHANICAL_RIBBON_TABS
    .flatMap(tab => tab.panels)
    .flatMap(entry => [...entry.items])
    .find(entry => entry.id === 'mechanical.drawing_symbols');
  assert.ok(item, 'the Drawing Symbols row exists');
  assert.equal(
    MECHANICAL_RIBBON_TABS
      .flatMap(tab => tab.panels)
      .flatMap(entry => [...entry.items])
      .filter(entry => entry.id === 'mechanical.drawing_symbols').length,
    1,
    'the weld section adds no ribbon row',
  );
  assert.equal(item.action, SHELL_ACTIONS.drawingSymbols);
  assert.equal(item.labelKey, 'drawing.panel.symbols');
  assert.equal(item.command, undefined, 'the panel owns the typed command');
  assert.equal(item.pendingKey, undefined);
  assert.equal(typeof PANEL_ACTIONS.drawingSymbols, 'function');
  resetDomainStore();
  PANEL_ACTIONS.drawingSymbols();
  assert.equal(domainStoreSnapshot().focusedPanel, 'drawing.symbols');
  assert.equal(domainStoreSnapshot().trayHidden, false);
  resetDomainStore();
});

test('the symbols copy is bilingual and describes the real static underline and leader', async () => {
  const keys = [
    'drawing.symbols.hint',
    'drawing.symbols.surface_text',
    'drawing.symbols.hole_text',
    'drawing.symbols.holecallout_leader_x',
    'drawing.symbols.holecallout_leader_y',
    'drawing.symbols.surface',
    'drawing.symbols.hole',
    'drawing.symbols.invalid',
    'drawing.symbols.balloon_leader_x',
    'drawing.symbols.balloon_leader_y',
    'drawing.symbols.balloon_size',
    'drawing.symbols.datum_leader_x',
    'drawing.symbols.datum_leader_y',
    'drawing.symbols.geomtol_leader_x',
    'drawing.symbols.geomtol_leader_y',
    'drawing.symbols.surfacefinish_leader_x',
    'drawing.symbols.surfacefinish_leader_y',
    'drawing.symbols.weld_title',
    'drawing.symbols.weld_hint',
    'drawing.symbols.weld_kind',
    'drawing.symbols.weld_length',
    'drawing.symbols.weld_angle',
    'drawing.symbols.weld_leader_x',
    'drawing.symbols.weld_leader_y',
    'drawing.symbols.weld',
    'drawing.symbols.weld_invalid',
  ];
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const key of keys) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} ${key} is empty`);
      assert.doesNotMatch(catalog[key], /AutoCAD|2024|SolidWorks|SketchUp|Revit/i, `${locale} ${key} names a product`);
    }
  }
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.match(en['drawing.symbols.hint'], /SURFACEFINISH adds an 8 mm underline/);
  assert.match(en['drawing.symbols.hint'], /HOLECALLOUT adds one short 12 x 8 mm leader/);
  assert.doesNotMatch(en['drawing.symbols.hint'], /no leader/i);
  assert.match(en['drawing.symbols.hint'], /Weld symbols offer six kinds \(FILLET\/SQUARE\/V\/BEVEL\/U\/J\)/);
  assert.match(en['drawing.symbols.hint'], /optional paper leader target X\/Y/);
  assert.doesNotMatch(en['drawing.symbols.hint'], /have no symbol library/);
  assert.match(zh['drawing.symbols.hint'], /SURFACEFINISH 带 8 mm 下划线/);
  assert.match(zh['drawing.symbols.hint'], /HOLECALLOUT 带一条 12 x 8 mm 短引线/);
  assert.doesNotMatch(zh['drawing.symbols.hint'], /没有引线/);
  assert.match(zh['drawing.symbols.hint'], /焊缝符号提供六种类型（FILLET\/SQUARE\/V\/BEVEL\/U\/J）/);
  assert.match(zh['drawing.symbols.hint'], /可选的 paper 引线目标 X\/Y/);
  assert.doesNotMatch(zh['drawing.symbols.hint'], /也没有符号库/);
  assert.match(en['drawing.symbols.weld_hint'], /single currently selected weld bead/);
  assert.match(en['drawing.symbols.weld_hint'], /no paper coordinates/);
  assert.match(en['drawing.symbols.weld_hint'], /optional leader target X\/Y adds a leader line and V arrowhead/);
  assert.match(zh['drawing.symbols.weld_hint'], /当前选中的一条焊缝/);
  assert.match(zh['drawing.symbols.weld_hint'], /不需要 paper 坐标/);
  assert.match(zh['drawing.symbols.weld_hint'], /可选填引线目标 X\/Y/);
});

test('both catalogs carry the same drawing.symbols key set including the weld keys', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('drawing.symbols.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('drawing.symbols.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'the drawing.symbols keys stay paired');
  assert.deepEqual(zhKeys, [
    'drawing.symbols.balloon',
    'drawing.symbols.balloon_leader_x',
    'drawing.symbols.balloon_leader_y',
    'drawing.symbols.balloon_size',
    'drawing.symbols.datum',
    'drawing.symbols.datum_leader_x',
    'drawing.symbols.datum_leader_y',
    'drawing.symbols.geomtol',
    'drawing.symbols.geomtol_leader_x',
    'drawing.symbols.geomtol_leader_y',
    'drawing.symbols.hint',
    'drawing.symbols.hole',
    'drawing.symbols.hole_text',
    'drawing.symbols.holecallout_leader_x',
    'drawing.symbols.holecallout_leader_y',
    'drawing.symbols.invalid',
    'drawing.symbols.item',
    'drawing.symbols.letter',
    'drawing.symbols.no_sheet',
    'drawing.symbols.surface',
    'drawing.symbols.surface_text',
    'drawing.symbols.surfacefinish_leader_x',
    'drawing.symbols.surfacefinish_leader_y',
    'drawing.symbols.text',
    'drawing.symbols.weld',
    'drawing.symbols.weld_angle',
    'drawing.symbols.weld_hint',
    'drawing.symbols.weld_invalid',
    'drawing.symbols.weld_kind',
    'drawing.symbols.weld_leader_x',
    'drawing.symbols.weld_leader_y',
    'drawing.symbols.weld_length',
    'drawing.symbols.weld_title',
  ]);
});

test('the balloon shape copy is bilingual and the options come from the shared shape list', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const expected: Record<string, [string, string]> = {
    'drawing.balloon.shape': ['形状', 'Shape'],
    'drawing.balloon.shape.circle': ['圆形', 'Circle'],
    'drawing.balloon.shape.square': ['方形', 'Square'],
    'drawing.balloon.shape.triangle': ['三角形', 'Triangle'],
    'drawing.balloon.shape.hexagon': ['六边形', 'Hexagon'],
    'drawing.balloon.shape.diamond': ['菱形', 'Diamond'],
    'drawing.balloon.shape.flag': ['旗形', 'Flag'],
    'drawing.balloon.shape.pentagon': ['五边形', 'Pentagon'],
    'drawing.balloon.shape.flag_triangle': ['三角旗形', 'Flag - Triangle'],
    'drawing.balloon.shape.circular_split_line': ['圆形分线', 'Circular Split Line'],
    'drawing.balloon.shape.box': ['方框', 'Box'],
    'drawing.balloon.shape.square_split_line': ['方形分线', 'Square Split Line'],
    'drawing.balloon.shape.none': ['无', 'None'],
    'drawing.balloon.shape.underline': ['下划线', 'Underline'],
    'drawing.balloon.shape.square_circle_inspection': ['方形圆检验', 'Square Circle Inspection'],
  };
  for (const [key, [zhValue, enValue]] of Object.entries(expected)) {
    assert.equal(zh[key], zhValue, `zh ${key}`);
    assert.equal(en[key], enValue, `en ${key}`);
  }
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('drawing.balloon.shape')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('drawing.balloon.shape')).sort();
  assert.deepEqual(zhKeys, enKeys);
  assert.equal(zhKeys.length, 15);
  assert.deepEqual(
    [...BALLOON_SHAPES],
    ['CIRCLE', 'SQUARE', 'TRIANGLE', 'HEXAGON', 'DIAMOND', 'FLAG', 'PENTAGON', 'FLAG_TRIANGLE', 'CIRCULAR_SPLIT_LINE', 'BOX', 'SQUARE_SPLIT_LINE', 'NONE', 'UNDERLINE', 'SQUARE_CIRCLE_INSPECTION'],
    'the shared shape list carries all fourteen styles in SHAPE token order',
  );
});

test('the weld symbols panel and builder stay within the 1000-line budget', async () => {
  for (const path of ['domains/drawing/SymbolsPanel.tsx', 'domains/drawing/symbols.ts']) {
    const source = await readModule(path);
    const lines = source.endsWith('\n')
      ? source.slice(0, -1).split('\n').length
      : source.split('\n').length;
    assert.ok(lines <= 1000, `${path} has ${lines} lines`);
  }
});
