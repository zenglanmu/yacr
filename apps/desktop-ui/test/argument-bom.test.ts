// The mechanical typed-argument admission round 210: the BOM row/column/template
// editors and the drawing/feature/datum/weldment lines the command line used to
// refuse locally because `ARGUMENT_COMMANDS` had no row for them. Each predicate
// mirrors the Rust session parser (`cad-ui-core::session::drawing_arguments/*`,
// `session/point_style/argument_command.rs`); the host stays authoritative for
// every semantic refusal (`drawing.*` / `drawing.bom_*` / `weldment.*`).
//
// The HOST_NAMES mirror predates BOMINSERT/BOMCOPY/BOMMOVEUP/BOMMOVEDOWN/
// BOMSORT/DRAFTCHECK/DATUMAXIS, so the catalog below adds exactly the names the
// Rust command table (`command_table/base.rs`) already advertises.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES } from './helpers.ts';
import {
  admitCommandText, setCommandCatalog,
} from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';

const EXTRA_HOST_NAMES = [
  'BOMINSERT', 'BOMCOPY', 'BOMMOVEUP', 'BOMMOVEDOWN', 'BOMSORT',
  'DRAFTCHECK', 'DATUMAXIS',
];
setCommandCatalog([...HOST_NAMES, ...EXTRA_HOST_NAMES]);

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
  // DRAFTCHECK needs one selected exact body; every other new selector is
  // name-only, so this one count satisfies every row.
  selection: { count: 2 },
};

const UNSUPPORTED_KEY = 'command.unsupported';

/**
 * Every new selector with accepted/rejected arguments for its local grammar.
 * A line in `accepted` may still be refused by the host by name; a line in
 * `refused` is outside the token shape and stops at the chrome.
 */
const CASES = [
  {
    selector: 'BOMSET',
    accepted: [
      '1 QTY 5', '2 qty 7', '3 PART BRACKET', '4 MATERIAL AL', '5 material Al',
      '6 DESC_1 text', '7 A1 12.5', '8 MATERIAL stainless steel',
      '9 MATERIAL', '10 material', '11 ITEM x', '12 1A x', '13 _X y',
      '14 ABCDEFGHIJKLMNOP z', '18 Material ', '+1 QTY 5',
    ],
    refused: [
      '', '1', '1 QTY', '1 PART', '0 QTY 5', 'abc QTY 5', '-1 QTY 5',
      '1 QTY x', '1 QTY -1', '1 QTY 5 extra', '1 BAD-KEY', '1 A.B',
      '1 \u6750\u6599', '1 ABCDEFGHIJKLMNOPQ', '1 BAD-KEY 1', '1 A.B 1', '1 \u6750\u6599 x',
      '1 ABCDEFGHIJKLMNOPQ 1', '1  MATERIAL x', '4294967296 QTY 5',
      '1 QTY 18446744073709551616', '17 PART ',
    ],
  },
  {
    selector: 'BOMDELETE',
    accepted: ['1', '4', '+5', '4294967295'],
    refused: ['', '0', '-1', '1 2', 'abc', '1.5', '4294967296', '"1"'],
  },
  {
    selector: 'BOMINSERT',
    accepted: [
      'PART_A', '"PART A"', 'PART_A 5', 'PART_A 0', '"PART A" 12',
      '123', 'A +5', 'A 18446744073709551615',
    ],
    refused: [
      '', '   ', '"unclosed', 'A B', 'A -1', 'A 1.5', 'A 18446744073709551616',
      'A B C', '""', '"" 5', 'A\u0007', 'A'.repeat(129),
    ],
  },
  {
    selector: 'BOMCOPY',
    accepted: ['1', '2 5', '1 0', '"3" 4', '1 +2'],
    refused: ['', '0', '-1', '1 2 3', '1 x', '1 -2', 'abc', '4294967296', '1 18446744073709551616'],
  },
  {
    selector: 'BOMMOVEUP',
    accepted: ['1', '+2', '4294967295', '"3"'],
    refused: ['', '0', '1 2', '-1', 'abc', '1.5', '4294967296', '"1 2"'],
  },
  {
    selector: 'BOMMOVEDOWN',
    accepted: ['1', '+2', '4294967295', '"3"'],
    refused: ['', '0', '1 2', '-1', 'abc', '1.5', '4294967296', '"1 2"'],
  },
  {
    selector: 'BOMSORT',
    accepted: ['PART', 'QTY', 'part', 'qty', '"PART"'],
    refused: ['', 'PART QTY', 'ITEM', 'PART 1', 'P A R T'],
  },
  {
    selector: 'BOMTEMPLATE',
    accepted: [
      'HEADER ITEM Part', 'header item Part Number', 'WIDTH PART 50',
      'width qty 25.5', 'HEIGHT 3.5', 'height 3', 'RESET', 'reset',
      // The session parser joins/stores the tail and the host parses the value.
      'WIDTH ITEM 50 extra', 'HEIGHT 3 EXTRA',
    ],
    refused: [
      '', 'HEADER', 'HEADER ITEM', 'HEADER BOGUS x', 'WIDTH ITEM',
      'WIDTH BOGUS 5', 'HEIGHT', 'RESET extra', 'BOGUS', 'ITEM 1 2',
    ],
  },
  {
    selector: 'BOMCOLUMN',
    accepted: [
      'ADD MATERIAL', 'add material Aluminium', 'ADD A1', 'ADD _X',
      'ADD DESCRIPTION Description text', 'DELETE MATERIAL', 'delete a1',
    ],
    refused: [
      '', 'ADD', 'DELETE', 'DELETE A B', 'ADD BAD-KEY', 'ADD A.B',
      'ADD ABCDEFGHIJKLMNOPQ', 'DELETE BAD-KEY', 'REMOVE X', 'ADD \u6750\u6599',
    ],
  },
  {
    selector: 'BOMDERIVED',
    accepted: [
      'ADD TOTAL Total Qty WEIGHT', 'add total Total Qty weight',
      'ADD A1 Header B2', 'DELETE TOTAL', 'delete A1',
    ],
    refused: [
      '', 'ADD', 'ADD TOTAL', 'ADD TOTAL Header', 'ADD BAD-KEY Header WEIGHT',
      'ADD TOTAL Header BAD-KEY', 'DELETE', 'DELETE A B', 'DELETE BAD-KEY',
      'REMOVE X',
    ],
  },
  {
    selector: 'BOMTEMPLATESAVE',
    accepted: ['MyTemplate', 'my-template_2.0', 'A'],
    refused: ['', '   ', 'Two Words', '"My Template"', 'bad\u0007name', 'X\u0001'],
  },
  {
    selector: 'BOMTEMPLATEAPPLY',
    accepted: ['MyTemplate', 'my-template_2.0', 'A'],
    refused: ['', '   ', 'Two Words', '"My Template"', 'bad\u0007name', 'X\u0001'],
  },
  {
    selector: 'BOMTEMPLATEDELETE',
    accepted: ['MyTemplate', 'my-template_2.0', 'A'],
    refused: ['', '   ', 'Two Words', '"My Template"', 'bad\u0007name', 'X\u0001'],
  },
  {
    selector: 'DRAWTITLE',
    accepted: ['title My Drawing', 'TITLE A', 'sheet 2/3', 'scale 1:2', 'title'],
    refused: [
      '', '   ', 'bogus text', 'title\u0007 X', `title ${'x'.repeat(257)}`,
      `title ${'\u65e5'.repeat(86)}`,
    ],
  },
  {
    selector: 'DRAWDIM',
    accepted: ['0 0 10 0', '-1.5 2 3 4', '1 1 1 2', '0 0 1e3 1'],
    refused: ['', '0 0 1', '0 0 1 1 2', '0 0 0 0', 'a 0 1 1', '0 0 1 NaN', '0 0 1 1e999'],
  },
  {
    selector: 'DRAWVIEW',
    accepted: [
      'FRONT', 'front', 'STANDARD', 'FRONT SCALE 2', 'right scale 0.5',
      'BOTTOM SCALE 1000', 'ISO', 'iso', 'ISO SCALE 2', 'iso scale 0.5',
      'DIMETRIC', 'dimetric', 'DIMETRIC SCALE 2', 'dimetric scale 0.5',
      'TRIMETRIC', 'trimetric', 'TRIMETRIC SCALE 2', 'trimetric scale 0.5',
      'FRONT ROTATE 90', 'front rotate 90', 'FRONT SCALE 2 ROTATE 45',
      'FRONT ROTATE 45 SCALE 2', 'right rotate -30 scale 0.5',
      'ISO ROTATE 0', 'DIMETRIC ROTATE 12.5 SCALE 1000',
      'TRIMETRIC ROTATE -0', 'STANDARD ROTATE 30', 'STANDARD SCALE 2 ROTATE 45',
    ],
    refused: [
      '', 'TOP', 'ISOMETRIC', 'FRONT SCALE', 'FRONT SCALE 0', 'FRONT SCALE -1',
      'FRONT SCALE 1001', 'FRONT SCALE x', 'FRONT EXTRA 2',
      'FRONT SCALE 2 EXTRA', 'LEFT SCALE 1 SCALE 2',
      'ISO SCALE 0', 'ISO SCALE x', 'ISO EXTRA 2',
      'DIMETRIC SCALE 0', 'DIMETRIC SCALE x', 'DIMETRIC EXTRA 2',
      'TRIMETRIC SCALE 0', 'TRIMETRIC SCALE', 'TRIMETRIC EXTRA 2',
      'FRONT ROTATE', 'FRONT ROTATE abc', 'FRONT ROTATE NaN', 'FRONT ROTATE inf',
      'FRONT ROTATE 1e999', 'FRONT ROTATE 1 ROTATE 2', 'FRONT ROTATE 90 SCALE',
      'FRONT ROTATE 90 EXTRA', 'FRONT SCALE 2 ROTATE 3 ROTATE 4',
      'FRONT ROTATE 90 SCALE 2 EXTRA',
    ],
  },
  {
    selector: 'SECTIONVIEW',
    accepted: [
      '0 0 10 10', '0 0 10 0 ANGLE 45', '1 1 2 2 scale 2',
      '1 1 2 2 VIEWSCALE 1000', '1 1 2 2 ANGLE -30 SCALE 0.5 VIEWSCALE 2',
      '0 0 10 10 PATTERN ANSI31', '0 0 10 10 pattern ansi32',
      '0 0 10 10 ANGLE 30 PATTERN ANSI37 SCALE 2 VIEWSCALE 0.5',
    ],
    refused: [
      '', '1 2 3', '1 2 3 4 5', 'a 0 1 1', '0 0 1 1 ANGLE',
      '0 0 1 1 ANGLE 45 ANGLE 30', '0 0 1 1 SCALE 0', '0 0 1 1 SCALE 1001',
      '0 0 1 1 VIEWSCALE -1', '0 0 1 1 BOGUS 1', '0 0 1 1 ANGLE NaN',
      '0 0 1 1 PATTERN', '0 0 1 1 PATTERN ANSI33',
      '0 0 1 1 PATTERN ANSI31 PATTERN ANSI32',
      '0 0 1 1 PATTERN ANSI31 ANGLE', '0 0 1 1 ANGLE 30 PATTERN',
    ],
  },
  {
    selector: 'DETAILVIEW',
    accepted: [
      '0 0 5', '0 0 5 SCALE 2', 'RECT 0 0 10 10',
      'rect 0 0 10 10 scale 0.5', 'POLY 0 0 10 0 10 10 0 10',
      'poly 0 0 10 0 10 10 scale 2', 'ELLIPSE 0 0 5 3',
      'ellipse 0 0 5 3 30', 'ELLIPSE 0 0 5 3 SCALE 1.5',
      'ELLIPSE 0 0 5 3 45 SCALE 2',
    ],
    refused: [
      '', '0 0', '0 0 5 SCALE', '0 0 5 SCALE 0', '0 0 5 SCALE 1001',
      '0 0 5 SCALE x', 'RECT 0 0 10', 'RECT 0 0 10 10 20',
      'POLY 0 0 10 0 10', 'POLY 0 0 10 0', 'ELLIPSE 0 0 5',
      'ELLIPSE 0 0 0 3', 'ELLIPSE 0 0 5 -3', 'ELLIPSE 0 0 5 3 x',
      'ELLIPSE 0 0 5 3 45 1', 'SCALE 2', '0 0 5 SCALE 2 EXTRA',
      '0 0 5 SCALE 2 SCALE 3',
    ],
  },
  {
    selector: 'DRAWNOTE',
    accepted: [
      '10 20 Note', '10 20 leader 1 2 Note', '10 -20.5 Hello World',
      '0 0 leader 1 2 text', '0 0 LEADER 1 2 A B',
      'BORDER 10 20 Note', 'border 10 20 Note',
      'BORDER 10 20 leader 1 2 Note', 'border 10 20 LEADER 1 2 A B',
      'BORDER BOX 10 20 Note', 'BORDER circle 10 20 Note',
      'border Triangle 10 20 Note', 'BORDER HEXAGON 10 20 LEADER 1 2 Note',
      'BORDER DIAMOND 10 20 HEIGHT 5 ANGLE 30 JUSTIFY CENTER PADDING 2 TEXT HEIGHT 5',
      'BORDER PENTAGON 10 20 PADDING 0 Note',
      '10 20 BORDER',
      '10 20 HEIGHT 5 Note', '10 20 height 5.5 Hello World',
      '10 20 LEADER 1 2 HEIGHT 5 Note',
      'BORDER 10 20 HEIGHT 5 Note',
      'BORDER 10 20 LEADER 1 2 HEIGHT 1000 Note',
      '10 20 NOTE HEIGHT 5',
      '10 20 ANGLE 30 Note', '10 20 angle -45 Note', '10 20 ANGLE 0 Note',
      '10 20 ANGLE 1e2 Note', '10 20 HEIGHT 5 ANGLE -45 Note',
      'BORDER 10 20 ANGLE 90 Note',
      '10 20 LEADER 1 2 ANGLE 30 Note',
      'BORDER 10 20 LEADER 1 2 HEIGHT 5 ANGLE 30 Note',
      '10 20 NOTE ANGLE 30', '10 20 HEIGHT 5 NOTE ANGLE 30',
      '10 20 JUSTIFY LEFT Note', '10 20 justify center Note',
      '10 20 Justify Right Note', '10 20 JUSTIFY CENTER TEXT JUSTIFY LEFT',
      '10 20 TEXT JUSTIFY CENTER',
      '10 20 HEIGHT 5 JUSTIFY RIGHT ANGLE 30 Note',
      'BORDER 10 20 LEADER 1 2 JUSTIFY CENTER HEIGHT 5 ANGLE 30 Note',
    ],
    refused: [
      '', '10', '10 20', 'x 20 Note', '10 y Note', '10 20 LEADER',
      '10 20 LEADER 1', '10 20 LEADER 1 2', '10 20 LEADER x 2 Note',
      '10 20 LEADER 1 2   ',
      'BORDER', 'BORDER 10', 'BORDER 10 20', 'BORDER x 20 Note',
      'BORDER CIRCLE', 'BORDER CIRCLE 10', 'BORDER CIRCLE 10 20',
      'BORDER CIRCLE 10 20 LEADER 1 2', 'BORDER FOO 10 20 Note',
      'BORDER SQUARE 10 20 Note', 'CIRCLE 10 20 Note',
      'BORDER 10 20 LEADER', 'BORDER 10 20 LEADER 1',
      'BORDER 10 20 LEADER 1 2', 'BORDER 10 20 LEADER x 2 Note',
      '10 20 HEIGHT', '10 20 HEIGHT 5', '10 20 HEIGHT x Note',
      '10 20 HEIGHT 0 Note', '10 20 HEIGHT -1 Note',
      '10 20 HEIGHT 1000.1 Note', '10 20 HEIGHT NaN Note',
      '10 20 LEADER 1 2 HEIGHT', '10 20 LEADER 1 2 HEIGHT 0 Note',
      'BORDER 10 20 HEIGHT 5',
      '10 20 ANGLE', '10 20 ANGLE x Note', '10 20 ANGLE NaN Note',
      '10 20 ANGLE Infinity Note', '10 20 ANGLE 1e999 Note',
      '10 20 ANGLE 30', '10 20 HEIGHT 5 ANGLE 30',
      '10 20 HEIGHT 5 ANGLE', '10 20 HEIGHT 5 ANGLE x Note',
      'BORDER 10 20 ANGLE', '10 20 LEADER 1 2 ANGLE',
      '10 20 LEADER 1 2 ANGLE x Note',
      '10 20 JUSTIFY', '10 20 JUSTIFY LEFT', '10 20 JUSTIFY MIDDLE Note',
      '10 20 JUSTIFY x Note', '10 20 JUSTIFY CENTERX Note',
      '10 20 JUSTIFY LEFT JUSTIFY RIGHT Note',
      '10 20 HEIGHT 5 JUSTIFY', '10 20 JUSTIFY CENTER TEXT',
      'BORDER 10 20 JUSTIFY',
    ],
  },
  {
    selector: 'DATUMPLANE',
    accepted: ['X 0', 'y -5', 'Z 1000000', 'x -1000000 My Plane', 'X 1.5 name with spaces'],
    refused: ['', 'X', 'W 0', 'X abc', 'X 1000001', 'X -1000001', 'X 1e999', 'X NaN'],
  },
  {
    selector: 'DATUMAXIS',
    accepted: ['X 0', 'y -5', 'Z 1000000', 'x -1000000 My Plane', 'X 1.5 name with spaces'],
    refused: ['', 'X', 'W 0', 'X abc', 'X 1000001', 'X -1000001', 'X 1e999', 'X NaN'],
  },
  {
    selector: 'DRAFTCHECK',
    accepted: ['X', 'Y 0', 'Z 90', 'x 45.5'],
    refused: ['', 'X 91', 'X -1', 'X abc', 'X 45 1', 'W 10', 'X NaN'],
  },
  {
    selector: 'THICKEN',
    accepted: ['5', '2.5', '+3', '1000000'],
    refused: ['', '0', '-1', '1000001', 'abc', '1 2', 'NaN', '1e999'],
  },
  {
    selector: 'FEATUREEDIT',
    accepted: [
      '0 1', '1 5', '2 -3.5', '3 0.25',
      '0 LOFT CLOSED', '1 loft open', '2 Loft Closed', ' 3  LOFT\topen ',
      '0 SWEEP TWIST 90 LAW 1', '1 sweep twist -3600 law 0',
      '2 SWEEP TWIST 3600 LAW 2', '3 Sweep Twist 0 Law 1',
    ],
    refused: [
      '', '1', '1 2 3', 'a 1', '1 x', '1 0', '1 -0', '1 NaN', '-1 2', '4294967296 1',
      '1 LOFT', '1 LOFT MAYBE', '1 LOFT CLOSED X', '1 LOFT CLOSED 2',
      'x LOFT CLOSED', '4294967296 LOFT OPEN',
      '1 SWEEP', '1 SWEEP TWIST 90', '1 SWEEP TWIST 90 LAW',
      '1 SWEEP TWIST 90 LAW 1 2', '1 SWEEP LAW 1 TWIST 90',
      '1 SWEEP TWIST 90 BOGUS 1',
      '1 SWEEP TWIST 90 LAW 3', '1 SWEEP TWIST 90 LAW -1',
      '1 SWEEP TWIST 90 LAW x', '1 SWEEP TWIST NaN LAW 1',
      '1 SWEEP TWIST inf LAW 1', '1 SWEEP TWIST 3600.1 LAW 1',
      '1 SWEEP TWIST -3600.1 LAW 2', 'x SWEEP TWIST 90 LAW 1',
      '4294967296 SWEEP TWIST 90 LAW 1',
    ],
  },
  {
    selector: 'FEATURESUPPRESS',
    accepted: ['0', '1', '4294967295', '+2'],
    refused: ['', 'a', '-1', '1 2', '1.5', '4294967296'],
  },
  {
    selector: 'FEATUREUNSUPPRESS',
    accepted: ['0', '1', '4294967295', '+2'],
    refused: ['', 'a', '-1', '1 2', '1.5', '4294967296'],
  },
  {
    selector: 'ROLLBACK',
    accepted: ['0', '5', '+2'],
    refused: ['', 'a', '-1', '1 2', '1.5', '4294967296'],
  },
  {
    selector: 'STRUCTURALMEMBER',
    accepted: ['5', '2.5', '+3', '0.001', '1e3'],
    refused: ['', '0', '-1', 'abc', '1 2', 'NaN', '1e999'],
  },
  {
    selector: 'ENDCAP',
    accepted: ['5', '2.5', '+3', '0.001', '1e3'],
    refused: ['', '0', '-1', 'abc', '1 2', 'NaN', '1e999'],
  },
  {
    selector: 'ENDTRIM',
    accepted: ['5', '2.5', '+3', '0.001', '1e3'],
    refused: ['', '0', '-1', 'abc', '1 2', 'NaN', '1e999'],
  },
  {
    selector: 'GUSSET',
    accepted: ['10 5', '2.5 1.5', '10 5 extra'],
    refused: ['', '10', '0 5', '10 0', '-1 5', 'a b', '10 NaN'],
  },
  {
    selector: 'WELDBEAD',
    accepted: ['10 5', '2.5 1.5', '10 5 extra'],
    refused: ['', '10', '0 5', '10 0', '-1 5', 'a b', '10 NaN'],
  },
  {
    selector: 'WELDPROFILE',
    accepted: [
      'ADD PLATE RECT 100 10', 'add tube TUBE 50 3', 'RENAME OLD NEW',
      'DELETE PLATE', 'ADD P RECT 1 2 EXTRA',
    ],
    refused: [
      '', 'ADD', 'ADD PLATE RECT 100', 'ADD PLATE CIRCLE 1 2',
      'ADD PLATE RECT x 2', 'RENAME A', 'RENAME A B C', 'DELETE',
      'DELETE A B', 'REMOVE X',
    ],
  },
  {
    selector: 'WELDSYMBOL',
    accepted: [
      'FILLET 10 45', 'fillet 0 0', 'FILLET 10 45 leader 1 2',
      'GROOVE 5.5 30 LEADER -2 3',
    ],
    refused: [
      '', 'FILLET', 'FILLET 10', 'FILLET 10 45 LEADER 1',
      'FILLET 10 45 LEADER 1 2 3', 'FILLET 10 45 BOGUS 1 2',
      'FILLET x 45', 'FILLET 10 y', 'FILLET 10 45 LEADER x 2',
    ],
  },
];

test('every new mechanical selector has its typed-argument row', () => {
  for (const { selector } of CASES) {
    const spec = ARGUMENT_COMMANDS[selector];
    assert.ok(spec, `${selector} missing from ARGUMENT_COMMANDS`);
    assert.equal(typeof spec.parse, 'function', selector);
  }
  // Two rows sharing one predicate is deliberate: the host dispatch is shared.
  assert.equal(ARGUMENT_COMMANDS.BOMMOVEUP.parse, ARGUMENT_COMMANDS.BOMMOVEDOWN.parse);
  assert.equal(ARGUMENT_COMMANDS.FEATURESUPPRESS.parse, ARGUMENT_COMMANDS.FEATUREUNSUPPRESS.parse);
  assert.equal(ARGUMENT_COMMANDS.BOMTEMPLATESAVE.parse, ARGUMENT_COMMANDS.BOMTEMPLATEAPPLY.parse);
  assert.equal(ARGUMENT_COMMANDS.BOMTEMPLATESAVE.parse, ARGUMENT_COMMANDS.BOMTEMPLATEDELETE.parse);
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

const ADMITTED = [
  ['BOMSET 1 QTY 5', 'BOMSET 1 QTY 5'],
  ['BOMSET 1 MATERIAL', 'BOMSET 1 MATERIAL'],
  ['bomset 2 material Al', 'BOMSET 2 material Al'],
  ['BOMDELETE 2', 'BOMDELETE 2'],
  ['BOMINSERT PART_A 3', 'BOMINSERT PART_A 3'],
  ['BOMINSERT "PART A" 2', 'BOMINSERT "PART A" 2'],
  ['BOMCOPY 2', 'BOMCOPY 2'],
  ['BOMCOPY 2 5', 'BOMCOPY 2 5'],
  ['BOMMOVEUP 1', 'BOMMOVEUP 1'],
  ['BOMMOVEDOWN 2', 'BOMMOVEDOWN 2'],
  ['BOMSORT PART', 'BOMSORT PART'],
  ['bomsort qty', 'BOMSORT QTY'],
  ['BOMCOLUMN ADD MATERIAL', 'BOMCOLUMN ADD MATERIAL'],
  ['BOMCOLUMN DELETE MATERIAL', 'BOMCOLUMN DELETE MATERIAL'],
  ['BOMDERIVED ADD TOTAL MASS WEIGHT', 'BOMDERIVED ADD TOTAL MASS WEIGHT'],
  ['BOMDERIVED DELETE TOTAL', 'BOMDERIVED DELETE TOTAL'],
  ['BOMTEMPLATE HEADER PART PART NUMBER', 'BOMTEMPLATE HEADER PART PART NUMBER'],
  ['BOMTEMPLATE WIDTH ITEM 50', 'BOMTEMPLATE WIDTH ITEM 50'],
  ['BOMTEMPLATE HEIGHT 4.5', 'BOMTEMPLATE HEIGHT 4.5'],
  ['BOMTEMPLATE RESET', 'BOMTEMPLATE RESET'],
  ['bomtemplatesave Template_A', 'BOMTEMPLATESAVE Template_A'],
  ['BOMTEMPLATEAPPLY TEMPLATE_A', 'BOMTEMPLATEAPPLY TEMPLATE_A'],
  ['BOMTEMPLATEDELETE TEMPLATE_A', 'BOMTEMPLATEDELETE TEMPLATE_A'],
  ['DRAWTITLE TITLE MAIN', 'DRAWTITLE TITLE MAIN'],
  ['DRAWDIM 0 0 10 0', 'DRAWDIM 0 0 10 0'],
  ['DRAWVIEW FRONT', 'DRAWVIEW FRONT'],
  ['DRAWVIEW FRONT SCALE 2', 'DRAWVIEW FRONT SCALE 2'],
  ['DRAWVIEW ISO', 'DRAWVIEW ISO'],
  ['DRAWVIEW ISO SCALE 2', 'DRAWVIEW ISO SCALE 2'],
  ['DRAWVIEW DIMETRIC', 'DRAWVIEW DIMETRIC'],
  ['DRAWVIEW DIMETRIC SCALE 2', 'DRAWVIEW DIMETRIC SCALE 2'],
  ['DRAWVIEW TRIMETRIC', 'DRAWVIEW TRIMETRIC'],
  ['DRAWVIEW TRIMETRIC SCALE 2', 'DRAWVIEW TRIMETRIC SCALE 2'],
  ['DRAWVIEW FRONT ROTATE 90', 'DRAWVIEW FRONT ROTATE 90'],
  ['DRAWVIEW ISO SCALE 2 ROTATE 45', 'DRAWVIEW ISO SCALE 2 ROTATE 45'],
  ['DRAWVIEW RIGHT ROTATE -30 SCALE 0.5', 'DRAWVIEW RIGHT ROTATE -30 SCALE 0.5'],
  ['DRAWVIEW STANDARD ROTATE 30', 'DRAWVIEW STANDARD ROTATE 30'],
  ['DRAWVIEW FRONT HIDDEN', 'DRAWVIEW FRONT HIDDEN'],
  ['DRAWVIEW FRONT SCALE 2 HIDDEN', 'DRAWVIEW FRONT SCALE 2 HIDDEN'],
  ['DRAWVIEW RIGHT HIDDEN SCALE 0.5', 'DRAWVIEW RIGHT HIDDEN SCALE 0.5'],
  ['DRAWVIEW ISO HIDDEN', 'DRAWVIEW ISO HIDDEN'],
  ['DRAWVIEW DIMETRIC SCALE 2 HIDDEN', 'DRAWVIEW DIMETRIC SCALE 2 HIDDEN'],
  ['DRAWVIEW TRIMETRIC HIDDEN ROTATE 45', 'DRAWVIEW TRIMETRIC HIDDEN ROTATE 45'],
  ['DRAWVIEW STANDARD HIDDEN', 'DRAWVIEW STANDARD HIDDEN'],
  ['DRAWVIEW FRONT HIDDEN ROTATE 90', 'DRAWVIEW FRONT HIDDEN ROTATE 90'],
  ['SECTIONVIEW 0 0 10 10 ANGLE 45 SCALE 2', 'SECTIONVIEW 0 0 10 10 ANGLE 45 SCALE 2'],
  ['sectionview 0 0 10 10 pattern ansi32', 'SECTIONVIEW 0 0 10 10 PATTERN ANSI32'],
  ['DETAILVIEW RECT 0 0 10 10 SCALE 2', 'DETAILVIEW RECT 0 0 10 10 SCALE 2'],
  ['DRAWNOTE 10 20 Note', 'DRAWNOTE 10 20 Note'],
  ['DRAWNOTE 10 20 LEADER 1 2 Note', 'DRAWNOTE 10 20 LEADER 1 2 Note'],
  ['DRAWNOTE BORDER 10 20 Note', 'DRAWNOTE BORDER 10 20 Note'],
  ['DRAWNOTE BORDER CIRCLE 10 20 Note', 'DRAWNOTE BORDER CIRCLE 10 20 Note'],
  ['drawnote border hexagon 10 20 Note', 'DRAWNOTE border hexagon 10 20 Note'],
  ['DRAWNOTE BORDER 10 20 LEADER 1 2 Note', 'DRAWNOTE BORDER 10 20 LEADER 1 2 Note'],
  ['DRAWNOTE 10 20 BORDER', 'DRAWNOTE 10 20 BORDER'],
  ['DRAWNOTE 10 20 HEIGHT 5 Note', 'DRAWNOTE 10 20 HEIGHT 5 Note'],
  ['DRAWNOTE 10 20 LEADER 1 2 HEIGHT 5 Note', 'DRAWNOTE 10 20 LEADER 1 2 HEIGHT 5 Note'],
  ['DRAWNOTE BORDER 10 20 LEADER 1 2 HEIGHT 5 Note', 'DRAWNOTE BORDER 10 20 LEADER 1 2 HEIGHT 5 Note'],
  ['DRAWNOTE 10 20 ANGLE 30 Note', 'DRAWNOTE 10 20 ANGLE 30 Note'],
  ['DRAWNOTE BORDER 10 20 HEIGHT 5 ANGLE -45 Note', 'DRAWNOTE BORDER 10 20 HEIGHT 5 ANGLE -45 Note'],
  ['DRAWNOTE 10 20 ANGLE 30 HEIGHT 5 Note', 'DRAWNOTE 10 20 ANGLE 30 HEIGHT 5 Note'],
  ['DRAWNOTE 10 20 HEIGHT 5 ANGLE -45 Note', 'DRAWNOTE 10 20 HEIGHT 5 ANGLE -45 Note'],
  ['DRAWNOTE 10 20 angle 30 height 5 Note', 'DRAWNOTE 10 20 angle 30 height 5 Note'],
  ['DRAWNOTE 10 20 Height 5 Angle -45 Note', 'DRAWNOTE 10 20 Height 5 Angle -45 Note'],
  ['DRAWNOTE BORDER 10 20 LEADER 1 2 ANGLE 30 HEIGHT 5 Note', 'DRAWNOTE BORDER 10 20 LEADER 1 2 ANGLE 30 HEIGHT 5 Note'],
  ['DRAWNOTE 10 20 ANGLE 30 HEIGHT 1000 Note', 'DRAWNOTE 10 20 ANGLE 30 HEIGHT 1000 Note'],
  ['DRAWNOTE 10 20 ANGLE 30 Note HEIGHT 5', 'DRAWNOTE 10 20 ANGLE 30 Note HEIGHT 5'],
  ['drawnote border 10 20 Legend', 'DRAWNOTE border 10 20 Legend'],
  ['DRAWNOTE 10 20 TEXT HEIGHT 5', 'DRAWNOTE 10 20 TEXT HEIGHT 5'],
  ['DRAWNOTE 10 20 HEIGHT 5 ANGLE 30 TEXT ANGLE 2', 'DRAWNOTE 10 20 HEIGHT 5 ANGLE 30 TEXT ANGLE 2'],
  ['DRAWNOTE 10 20 TEXT TEXT foo', 'DRAWNOTE 10 20 TEXT TEXT foo'],
  ['DRAWNOTE 10 20 text HEIGHT 5', 'DRAWNOTE 10 20 text HEIGHT 5'],
  ['DRAWNOTE BORDER 10 20 LEADER 1 2 TEXT HEIGHT 5', 'DRAWNOTE BORDER 10 20 LEADER 1 2 TEXT HEIGHT 5'],
  ['DRAWNOTE 10 20 PADDING 0 Note', 'DRAWNOTE 10 20 PADDING 0 Note'],
  ['DRAWNOTE 10 20 PADDING 2 Note', 'DRAWNOTE 10 20 PADDING 2 Note'],
  ['DRAWNOTE 10 20 PADDING 1000 Note', 'DRAWNOTE 10 20 PADDING 1000 Note'],
  ['DRAWNOTE 10 20 padding 2.5 Note', 'DRAWNOTE 10 20 padding 2.5 Note'],
  ['DRAWNOTE 10 20 HEIGHT 5 PADDING 2 JUSTIFY LEFT Note', 'DRAWNOTE 10 20 HEIGHT 5 PADDING 2 JUSTIFY LEFT Note'],
  ['DRAWNOTE BORDER 10 20 LEADER 1 2 HEIGHT 5 ANGLE 30 JUSTIFY CENTER PADDING 2 TEXT HEIGHT 5', 'DRAWNOTE BORDER 10 20 LEADER 1 2 HEIGHT 5 ANGLE 30 JUSTIFY CENTER PADDING 2 TEXT HEIGHT 5'],
  ['DRAWNOTE 10 20 PADDING 2 TEXT PADDING 3', 'DRAWNOTE 10 20 PADDING 2 TEXT PADDING 3'],
  ['FEATUREEDIT 1 5', 'FEATUREEDIT 1 5'],
  ['FEATUREEDIT 1 LOFT CLOSED', 'FEATUREEDIT 1 LOFT CLOSED'],
  ['featureedit 0 sweep twist 90 law 1', 'FEATUREEDIT 0 SWEEP TWIST 90 LAW 1'],
  ['FEATURESUPPRESS 1', 'FEATURESUPPRESS 1'],
  ['FEATUREUNSUPPRESS 1', 'FEATUREUNSUPPRESS 1'],
  ['ROLLBACK 1', 'ROLLBACK 1'],
  ['DATUMPLANE X 0', 'DATUMPLANE X 0'],
  ['DATUMAXIS X 0', 'DATUMAXIS X 0'],
  ['DRAFTCHECK X 45', 'DRAFTCHECK X 45'],
  ['THICKEN 10', 'THICKEN 10'],
  ['STRUCTURALMEMBER 10', 'STRUCTURALMEMBER 10'],
  ['ENDCAP 2', 'ENDCAP 2'],
  ['GUSSET 10 5', 'GUSSET 10 5'],
  ['WELDBEAD 5 100', 'WELDBEAD 5 100'],
  ['WELDPROFILE ADD PLATE RECT 100 10', 'WELDPROFILE ADD PLATE RECT 100 10'],
  ['ENDTRIM 45', 'ENDTRIM 45'],
  ['WELDSYMBOL FILLET 10 45', 'WELDSYMBOL FILLET 10 45'],
];

const REFUSED = [
  'BOMSET 1 QTY', 'BOMSET 1 BAD-KEY', 'BOMDELETE 0', 'BOMINSERT PART A',
  'BOMSORT SIZE', 'BOMCOLUMN ADD bad-key', 'BOMTEMPLATE HEADER BOGUS x',
  'BOMTEMPLATESAVE "Two Words"', 'DRAWTITLE OWNER X', 'DRAWVIEW TOP',
  'DRAWVIEW ISOMETRIC', 'DRAWVIEW ISO SCALE 0',
  'DRAWVIEW DIMETRIC SCALE 0', 'DRAWVIEW TRIMETRIC SCALE 0',
  'DRAWVIEW FRONT ROTATE', 'DRAWVIEW FRONT ROTATE abc',
  'DRAWVIEW FRONT ROTATE 1 ROTATE 2',
  'DRAWVIEW FRONT HIDDEN HIDDEN', 'DRAWVIEW FRONT HIDDEN 2',
  'DRAWVIEW FRONT HIDDEN SCALE', 'DRAWVIEW HIDDEN',
  'SECTIONVIEW 0 0 10 10 SCALE 0', 'DETAILVIEW ELLIPSE 0 0 0 5',
  'DRAWNOTE 10 20', 'DRAWNOTE BORDER 10 20', 'DRAWNOTE BORDER 10 20 LEADER 1 2',
  'DRAWNOTE 10 20 HEIGHT 5', 'DRAWNOTE 10 20 HEIGHT 0 Note',
  'DRAWNOTE 10 20 ANGLE 30', 'DRAWNOTE 10 20 ANGLE NaN Note',
  'DRAWNOTE 10 20 HEIGHT 5 HEIGHT 6 Note',
  'DRAWNOTE 10 20 ANGLE 30 ANGLE 40 Note',
  'DRAWNOTE 10 20 ANGLE 30 HEIGHT 5 ANGLE 40 Note',
  'DRAWNOTE 10 20 HEIGHT 5 ANGLE 30 HEIGHT 7 Note',
  'DRAWNOTE 10 20 ANGLE 30 HEIGHT Note',
  'DRAWNOTE 10 20 HEIGHT 5 ANGLE Note',
  'DRAWNOTE 10 20 ANGLE 30 HEIGHT 0 Note',
  'DRAWNOTE 10 20 ANGLE 30 HEIGHT 1000.1 Note',
  'DRAWNOTE 10 20 ANGLE inf HEIGHT 5 Note',
  'DRAWNOTE 10 20 ANGLE 30 HEIGHT 5',
  'DRAWNOTE 10 20 HEIGHT HEIGHT Note',
  'DRAWNOTE 10 20 ANGLE ANGLE Note',
  'DRAWNOTE 10 20 TEXT',
  'DRAWNOTE 10 20 HEIGHT 5 TEXT',
  'DRAWNOTE 10 20 ANGLE 30 TEXT',
  'DRAWNOTE BORDER 10 20 LEADER 1 2 TEXT',
  'DRAWNOTE 10 20 TEXT ',
  'DRAWNOTE 10 20 PADDING',
  'DRAWNOTE 10 20 PADDING 2',
  'DRAWNOTE 10 20 PADDING -1 Note',
  'DRAWNOTE 10 20 PADDING 1000.1 Note',
  'DRAWNOTE 10 20 PADDING NaN Note',
  'DRAWNOTE 10 20 PADDING x Note',
  'DRAWNOTE 10 20 PADDING 2 PADDING 3 Note',
  'DRAWNOTE 10 20 PADDING 2 TEXT',
  'DRAWNOTE 10 20 PADDING -1',
  'FEATUREEDIT 1 0', 'FEATUREEDIT 1 LOFT', 'FEATUREEDIT 1 SWEEP TWIST 90',
  'DRAFTCHECK X 91',
  'THICKEN 0', 'WELDSYMBOL FILLET 10', 'ENDTRIM 0', 'DATUMAXIS W 0',
];

test('the command line admits the mechanical BOM/drawing/weldment lines', () => {
  for (const [typed, expected] of ADMITTED) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.reasonKey, null, typed);
    assert.equal(admission.command, expected, typed);
  }
});

test('a malformed mechanical argument stays unsupported before IPC', () => {
  for (const typed of REFUSED) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'unsupported', typed);
    assert.equal(admission.reasonKey, UNSUPPORTED_KEY, typed);
  }
});

test('a BOM command is still mechanical-domain-owned', () => {
  const refusal = admitCommandText('BOMSET 1 QTY 5', { status: loaded, domain: 'cad2d' });
  assert.equal(refusal.kind, 'unsupported');
  assert.equal(refusal.reasonKey, 'command.domain');
  const bim = admitCommandText('DRAWVIEW FRONT', { status: loaded, domain: 'bim' });
  assert.equal(bim.kind, 'unsupported');
  assert.equal(bim.reasonKey, 'command.domain');
});
