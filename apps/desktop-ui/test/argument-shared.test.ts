// Shared-base typed arguments round 214: the 44 selectors the r210 audit found
// in Rust `ARGUMENT_SELECTORS` without a React `ARGUMENT_COMMANDS` row. Each
// predicate mirrors the Rust session parser token for token (the module lists
// the source files); the host stays authoritative for semantic refusals.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  gridEnabled: true,
  snapGridEnabled: false,
  snapSpacing: 10,
  orthoEnabled: false,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 2 },
};

const UNSUPPORTED_KEY = 'command.unsupported';

// These five base selectors are concept-owned in `command-domains.ts` (WALK is
// also BIM-owned); every other selector here is shared base and runs in both
// `mechanical` and `cad2d`.
const CONCEPT_OWNED = new Set(['FLIP', 'LOOKAROUND', 'PROTRACTOR', 'TEXT3D', 'WALK']);

// Round 215: these selectors forward the typed tail byte for byte (a path, a
// block name or stored text), so their first accepted shape keeps its mixed
// case while every other selector still uses the shared upper-case form.
const CASE_PRESERVING_FIRST = new Map([
  ['ACADINFO', 'ACADINFO /tmp/acadinfo.json'],
  ['MLEADER', 'MLEADER 0 0 10 2 Note'],
  ['TEXT3D', 'TEXT3D 0 0 0 5 2 - Hello'],
]);

/** Per selector: shapes the Rust parser admits and malformed ones it refuses. */
const CASES = [
  {
    selector: '-ARRAY',
    accepted: ['RECT 3 2 10 -5', 'POLAR 4 90 1.5 -2', 'rect 1 1 0.5 2.25'],
    refused: ['', 'RECT 0 2 10 5', 'DIAGONAL 1 2 3 4', 'POLAR 4 400 0 0'],
  },
  {
    selector: 'ARRAY',
    accepted: ['RECT 2 3 10 5', 'POLAR 6 -180 0 0'],
    refused: ['', 'RECT 3 2 10', 'RECT 100000 2 1 1', 'POLAR 0 90 0 0'],
  },
  {
    selector: 'ARRAYCLASSIC',
    accepted: ['RECT 2 2 10 5', 'POLAR 3 120 5 5'],
    refused: ['', 'RECT 3 2 0 5', 'R 2 2 10 5', 'POLAR 4 360.5 0 0'],
  },
  {
    selector: '-HATCH',
    accepted: ['PATTERN ANSI31', 'patternfile /tmp/acad.pat ladder'],
    refused: ['', 'PATTERN NOPE', 'PATTERN a b', 'SOLID', 'PATTERNFILE a.pat dir/name'],
  },
  {
    selector: 'HATCH',
    accepted: ['pattern ansi31', 'PATTERNFILE C:/data/acadiso.pat ladder'],
    refused: ['', 'PATTERNFILE', 'PATTERNFILE a.pat b c', 'GRADIENT ON', 'PAT ANSI31'],
  },
  {
    selector: 'ACADINFO',
    accepted: ['/tmp/acadinfo.json', 'C:\\Work\\Plan.JSON', 'a b/c.json'],
    refused: ['', 'in.txt', '.json', 'dir/.json', 'a\u0000.json'],
  },
  {
    selector: 'ALIGNSPACE',
    accepted: ['0 0 1 1 2 2 3 3', '1e2 -2.5 0 0 3 4 .5 5.'],
    refused: ['', '0 0 1 1 2 2 3', '0 0 1 1 2 2 3 NaN', '0 0 1 1 2 2 3 3 4'],
  },
  {
    selector: 'AUDIT',
    accepted: ['YES', 'no', 'log', 'Y', 'N'],
    refused: ['', 'YES NO', 'maybe', 'LOG 1'],
  },
  {
    selector: 'BASE',
    accepted: ['12.5 -3', '12.5,-3,2', '  1   2   3  '],
    refused: ['', '1', '1 2 3 4', '1,,2', '1, 2', '1e3 2'],
  },
  {
    selector: 'LIMITS',
    accepted: ['0 0 420 297', '-5,-5,10,10'],
    refused: ['', '0 0 420', '0 0 420 297 1', 'ON', '0 0 x 1'],
  },
  {
    selector: 'CAMERA',
    accepted: ['TWO-POINT', 'two-point-perspective', '2point', 'WALK'],
    refused: ['', 'TWO POINT', 'ORBIT', 'TWO-POINT 1'],
  },
  {
    selector: 'CENTERMARK',
    accepted: [
      '5', 'ARM 5', '0.1x', '2X',
      'SLOT CENTER', 'SLOT ENDS', 'slot center ARM 5', 'SLOT ENDS 2x', 'SLOT CENTER 0.1x',
    ],
    refused: [
      '', '0', '-1', '0x', 'ARM', 'ARM 5 6',
      'SLOT', 'SLOT FOO', 'SLOT CENTER SLOT ENDS', 'SLOT CENTER ARM',
      'SLOT CENTER 0', 'SLOT ENDS 0x', 'SLOT CENTER ARM 5 6',
    ],
  },
  {
    selector: 'CENTERLINE',
    accepted: ['EXTENSION 2 GAP 0.5', 'GAP 1', 'extension 0 gap 0'],
    refused: ['', 'EXTENSION', 'EXTENSION -1', 'GAP 1 GAP 2', 'OFFSET 1'],
  },
  {
    selector: 'CHAMFER',
    accepted: ['D 5', 'DISTANCE 5 2.5', 'A 5 45', 'TRIM', 'METHOD DISTANCE', 'P'],
    refused: ['', 'D', 'D 1 2 3', 'ANGLE 5', 'METHOD FOO', 'N extra'],
  },
  {
    selector: 'FILLET',
    accepted: ['R 2.5', 'radius -1.5', 'T', 'NOTRIM', 'POLYLINE'],
    refused: ['', 'R', 'R x', 'TRIM 1', 'P extra'],
  },
  {
    selector: 'JOIN',
    accepted: ['CLOSE', 'MULTIPLE', 'M C', 'multiple close'],
    refused: ['', 'CLOSE CLOSE', 'BOGUS', 'CLOSE EXTRA'],
  },
  {
    selector: 'OFFSET',
    accepted: ['2.5', 'DISTANCE 3', 'THROUGH', 'LAYER CURRENT', 'M', 'U'],
    refused: ['', '0', '-1', 'LAYER', 'LAYER BOGUS', 'DISTANCE x'],
  },
  {
    selector: 'MIRROR',
    accepted: ['TEXT 0', 'MIRRTEXT 1', 'ERASE YES', 'erase no'],
    refused: ['', 'TEXT 2', 'ERASE MAYBE', 'TEXT 0 extra'],
  },
  {
    selector: 'EXPLODE',
    accepted: ['MODE 0', 'EXPLMODE 1', 'EXPMODE ON', 'mode off'],
    refused: ['', 'MODE 2', 'MODE ON extra', 'FLIP 1'],
  },
  {
    selector: 'CVPORT',
    accepted: ['1', ' 42 ', '+2', '4294967295'],
    refused: ['', '0', '-1', '1.0', '1 2', '4294967296'],
  },
  {
    selector: 'ELEV',
    accepted: ['2.5', '-3', '0'],
    refused: ['', 'abc', '1 2', 'NaN', '1e3'],
  },
  {
    selector: 'FSMODE',
    accepted: ['ON', 'off', '1', '0'],
    refused: ['', 'MAYBE', 'ON OFF', 'yes', '2'],
  },
  {
    selector: 'MSTRETCH',
    accepted: ['0 0 0 5 -1 -1 1 1', '0 0 0 5 -1 -1 1 1 9 -1 11 1'],
    refused: ['', '0 0 0', '0 0 0 5', '0 0 0 5 -1 -1 1', '0 0 0 5 a 1 2 2'],
  },
  {
    selector: 'VPSYNC',
    accepted: ['0', '2', '4294967295'],
    refused: ['', '-1', '+1', '1 2', '4294967296'],
  },
  {
    selector: 'LAYFRZ',
    accepted: ['VP', 'VP 0,1', 'VP [0,1]', 'viewports [ 2 ]'],
    refused: ['', 'LAYER', 'VP []', 'VP 0,,1', 'VP [x]'],
  },
  {
    selector: 'VPLAYER',
    accepted: ['?', 'FREEZE WALLS,DIMS', 'thaw WALLS,DIMS [2]', 'REMOVEOVERRIDES ALL'],
    refused: ['', 'BOGUS WALLS', 'FREEZE', 'FREEZE [2]', 'FREEZE WALLS [x]',
      'REMOVEOVERRIDES WALLS', 'REMOVEOVERRIDES 1 2'],
  },
  {
    selector: 'DIMSPACE',
    accepted: ['0', '5', '2.5', '0.0'],
    refused: ['', '-5', '+5', '1e3', '5.', '.5', '5 6', 'NaN'],
  },
  {
    selector: 'QDIM',
    accepted: ['CONTINUOUS', 'C', 'STAGGERED INCREMENT 2.5',
      'BASELINE DATUM 1 2 EDIT 0 2 SETTINGS INTERSECTIONS'],
    refused: ['', 'CONSECUTIVE', 'BASELINE DATUM 1', 'BASELINE SETTINGS MIDPOINTS',
      'STAGGERED INCREMENT 0', 'CONTINUOUS EDIT', 'CONTINUOUS EDIT x', 'CONTINUOUS EXTRA'],
  },
  {
    selector: 'DIST',
    accepted: ['GUIDE', ' guide '],
    refused: ['', 'GUIDES', 'GUIDE 1'],
  },
  {
    selector: 'PROTRACTOR',
    accepted: ['GUIDE', 'guide'],
    refused: ['', 'GUIDES', 'GUIDE 1'],
  },
  {
    selector: 'FLIP',
    accepted: ['X', 'RED', 'y', 'blue'],
    refused: ['', 'XY', 'X 1', 'FLIP'],
  },
  {
    selector: 'JULIAN',
    accepted: ['2026-01-01', '2026/01/01 12:34:56', '20260101', '2024-02-29T23:59:59'],
    refused: ['', '2026-02-30', '2026-1-1', '0000-01-01', '2026-01-01T',
      '2026-01-01 24:00', '2026-02-29'],
  },
  {
    selector: 'MINSERT',
    accepted: ['B 2 3 10 -5 1 2', 'BLOCK 1 1 0 0 0 0'],
    refused: ['', 'B 2 3 10 -5 1', 'B 0 3 10 -5 1 2', 'B 2 3 x -5 1 2', 'B 2 3 10 -5 1 2 3'],
  },
  {
    selector: 'SHAPE',
    accepted: ['65 10 20', 'ARROW 0 0 5 45', 'ARROW -2.5 3 1 -30'],
    refused: ['', '65', '65 10', '65 10 20 0', '0 10 20', '65 1e1 20', '65 10 20 5 45 extra'],
  },
  {
    selector: 'MLEADER',
    accepted: ['0 0 10 2 Note', 'attach 1 4 DOGLEGANGLE 90 dogleg 2.5 -3 1 7 2 label',
      'TEXTANGLE PARALLEL 0 0 10 2 Note', 'CONTENT BLOCK Door 0 0 10 2', 'STYLE Callout 0 0 10 2',
      'PATHTYPE SPLINE 0 0 10 2 Note', 'pathtype line -3 1 7 2 label',
      'PATH 2 0 0 10 2 Note', 'PATHTYPE SPLINE PATH 4 0 0 3 4 6 4 10 2 Curve',
      'PATH 3 -3 1 0 0 7 2 42 label', 'STYLE Callout DOGLEG 2.5 PATH 4 0 0 1 1 2 0 10 2'],
    refused: ['', '0 0 10', 'TEXTANGLE 90 0 0 10 2 Note', 'STYLE A STYLE B 0 0 10 2 Note',
      'TEXTANGLE PARALLEL ANGLE HORIZONTAL 0 0 10 2 Note', 'CONTENT BLOCK 0 0 10 2',
      'PATHTYPE INVISIBLE 0 0 10 2 Note', 'PATHTYPE 0 0 10 2 Note',
      'PATHTYPE SPLINE PATHTYPE LINE 0 0 10 2 Note',
      'PATH', 'PATH 0 0 0', 'PATH 1 0 0', 'PATH 65 0 0 10 2', 'PATH 3 0 0 1 1',
      'PATH 2 0 0 10 x', 'PATH 2 0 x 10 2', 'PATH x 0 0 10 2'],
  },
  {
    selector: 'OVERKILL',
    accepted: ['TOLERANCE 2.5', 'TOLERANCE 0', 'IGNORE COLOR LAYER',
      'NOOPTIMIZE NOBREAK', 'IGNORE COLOR IGNORE LAYER', 'IGNORE COLOR OPTIMIZE'],
    refused: ['', 'TOLERANCE -1', 'TOLERANCE NaN', 'TOLERANCE', 'IGNORE',
      'IGNORE THICKNESS', 'IGNORE COLOR BOGUS', 'BOGUS'],
  },
  {
    selector: 'WIPEOUT',
    accepted: ['FRAMES ON', 'frame display', 'POLYLINE', 'POLYLINE ERASE YES', 'polyline erase no'],
    refused: ['', 'FRAMES', 'FRAMES 1', 'POLYLINE ERASE MAYBE', 'POLYLINE 1'],
  },
  {
    selector: 'TEXTMASK',
    accepted: ['OFFSET 2.5', 'offset 0', 'MASK WIPEOUT', 'mask solid', 'MASK 3DFACE'],
    refused: ['', 'OFFSET', 'OFFSET -1', 'MASK 3D', 'BOGUS'],
  },
  {
    selector: 'TXT2MTXT',
    accepted: ['COMBINE', 'ORDER TOPDOWN', 'UNIFORM 1.5', 'WRAP'],
    refused: ['', 'COMBINE 1', 'ORDER', 'ORDER RANDOM', 'UNIFORM x', 'UNIFORM'],
  },
  {
    selector: 'WALK',
    accepted: ['1', '-2.5', '1e3', '.5', '+3'],
    refused: ['', 'abc', '1 2', 'NaN', 'inf'],
  },
  {
    selector: 'LOOKAROUND',
    accepted: ['10 20', '-5.5 2.5', '+1 .5'],
    refused: ['', '10', '10 20 30', 'x 20', '10 NaN'],
  },
  {
    selector: 'TEXT3D',
    accepted: ['0 0 0 5 2 - Hello', '1 2 3 4 5 Arial Hello World', '0 0 0 1 1 - x'],
    refused: ['', '0 0 0 5 2 -', '0 0 0 5 2 -   ', '0 0 0 5 x - Hello', '0 0 0 5 2'],
  },
  {
    selector: 'REFSET',
    accepted: ['ADD', 'remove', ' Add '],
    refused: ['', 'ADDS', 'ADD EXTRA', 'REMOVE 1'],
  },
  {
    selector: 'REFCLOSE',
    accepted: ['SAVE', 'discard', ' Save '],
    refused: ['', 'CANCEL', 'SAVE EXTRA', 'DISCARD 1'],
  },
];

test('every shared selector has its typed-argument row', () => {
  for (const { selector } of CASES) {
    const spec = ARGUMENT_COMMANDS[selector];
    assert.ok(spec, `${selector} missing from ARGUMENT_COMMANDS`);
    assert.equal(typeof spec.parse, 'function', selector);
    assert.equal(spec.requiresArgument, undefined, selector);
  }
  // The dash spellings share the host's one parser.
  assert.equal(ARGUMENT_COMMANDS['-ARRAY'].parse, ARGUMENT_COMMANDS.ARRAY.parse);
  assert.equal(ARGUMENT_COMMANDS.ARRAYCLASSIC.parse, ARGUMENT_COMMANDS.ARRAY.parse);
  assert.equal(ARGUMENT_COMMANDS['-HATCH'].parse, ARGUMENT_COMMANDS.HATCH.parse);
});

for (const { selector, accepted, refused } of CASES) {
  test(`${selector} admits the documented shapes and refuses malformed ones`, () => {
    const parse = ARGUMENT_COMMANDS[selector].parse;
    for (const argument of accepted) {
      assert.equal(parse(argument), true, `${selector} should admit ${JSON.stringify(argument)}`);
    }
    for (const argument of refused) {
      assert.equal(parse(argument), false, `${selector} should refuse ${JSON.stringify(argument)}`);
    }
  });
}

test('the shared lines are admitted in mechanical and cad2d (concept-owned in concept)', () => {
  for (const { selector, accepted } of CASES) {
    const typed = `${selector} ${accepted[0]}`;
    const expected = CASE_PRESERVING_FIRST.get(selector)
      ?? `${selector} ${accepted[0].trim().toUpperCase()}`;
    const domains = CONCEPT_OWNED.has(selector) ? ['concept'] : ['mechanical', 'cad2d'];
    for (const domain of domains) {
      const admission = admitCommandText(typed, { status: loaded, domain });
      assert.equal(admission.kind, 'admitted', `${typed} in ${domain}`);
      assert.equal(admission.reasonKey, null, `${typed} in ${domain}`);
      assert.equal(admission.command, expected, `${typed} in ${domain}`);
    }
  }
});

test('a malformed shared argument stays unsupported before IPC', () => {
  for (const { selector, refused } of CASES) {
    const malformed = refused.find(argument => argument.trim().length > 0);
    const typed = `${selector} ${malformed}`;
    const domain = CONCEPT_OWNED.has(selector) ? 'concept' : 'cad2d';
    const admission = admitCommandText(typed, { status: loaded, domain });
    assert.equal(admission.kind, 'unsupported', `${typed} (${JSON.stringify(malformed)})`);
    assert.equal(admission.reasonKey, UNSUPPORTED_KEY, typed);
  }
});
