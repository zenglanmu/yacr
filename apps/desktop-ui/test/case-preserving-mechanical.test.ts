// Round 211: mechanical drawing/BOM/weldment command lines whose tail is user
// text must reach the host with the spelling the user typed. `splitCommandText`
// still produces the shared upper-cased normal form, while `commandTextForHost`
// forwards the tail byte for byte for the selectors listed in
// `CASE_PRESERVING_ARGUMENTS`; the selector itself stays upper-cased.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { commandTextForHost, splitCommandText } from '../src/commands/command-text.ts';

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
  selection: { count: 2 },
};

/** The exact line `commandTextForHost` would send for `typed`. */
function sent(typed) {
  return commandTextForHost(splitCommandText(typed), typed);
}

test('splitCommandText keeps the shared upper-case normal form', () => {
  assert.deepEqual(splitCommandText('bomset 1 part Bracket A'), {
    name: 'BOMSET',
    argument: '1 PART BRACKET A',
    text: 'BOMSET 1 PART BRACKET A',
  });
  assert.deepEqual(splitCommandText('weldprofile rename R40x60 C40x60'), {
    name: 'WELDPROFILE',
    argument: 'RENAME R40X60 C40X60',
    text: 'WELDPROFILE RENAME R40X60 C40X60',
  });
});

test('BOMSET preserves PART and extra-column values but normalizes QTY/clear', () => {
  assert.equal(sent('bomset 1 part Bracket A'), 'BOMSET 1 part Bracket A');
  assert.equal(sent('BOMSET 1 PART No. 12'), 'BOMSET 1 PART No. 12');
  assert.equal(sent('bomset 1 material Al 6061'), 'BOMSET 1 material Al 6061');
  assert.equal(sent('bomset 2 qty 5'), 'BOMSET 2 QTY 5');
  assert.equal(sent('bomset 1 material'), 'BOMSET 1 MATERIAL');
});

test('BOMINSERT preserves the quoted or bare part token', () => {
  assert.equal(sent('bominsert "Part A" 2'), 'BOMINSERT "Part A" 2');
  assert.equal(sent('bominsert "Part A"'), 'BOMINSERT "Part A"');
  assert.equal(sent('BOMINSERT bracket_left'), 'BOMINSERT bracket_left');
});

test('BOMCOLUMN preserves the header on ADD and normalizes DELETE', () => {
  assert.equal(sent('bomcolumn add color Surface finish'), 'BOMCOLUMN add color Surface finish');
  assert.equal(sent('bomcolumn delete color'), 'BOMCOLUMN DELETE COLOR');
});

test('BOMDERIVED preserves the header on ADD and normalizes DELETE', () => {
  assert.equal(
    sent('bomderived add total Total Mass weight'),
    'BOMDERIVED add total Total Mass weight',
  );
  assert.equal(sent('bomderived delete total'), 'BOMDERIVED DELETE TOTAL');
});

test('BOMTEMPLATE preserves HEADER text and normalizes numeric/keyword forms', () => {
  assert.equal(sent('bomtemplate header item My title'), 'BOMTEMPLATE header item My title');
  assert.equal(sent('bomtemplate width item 50'), 'BOMTEMPLATE WIDTH ITEM 50');
  assert.equal(sent('bomtemplate height 4.5'), 'BOMTEMPLATE HEIGHT 4.5');
  assert.equal(sent('bomtemplate reset'), 'BOMTEMPLATE RESET');
});

test('named BOM template selectors keep the case-sensitive template name', () => {
  assert.equal(sent('bomtemplatesave MyTemplate'), 'BOMTEMPLATESAVE MyTemplate');
  assert.equal(sent('bomtemplateapply MyTemplate'), 'BOMTEMPLATEAPPLY MyTemplate');
  assert.equal(sent('bomtemplatedelete MyTemplate'), 'BOMTEMPLATEDELETE MyTemplate');
});

test('DRAWTITLE preserves the title-block text and the field word', () => {
  assert.equal(sent('drawtitle title My Sheet'), 'DRAWTITLE title My Sheet');
  assert.equal(sent('drawtitle sheet A-101'), 'DRAWTITLE sheet A-101');
  assert.equal(sent('drawtitle scale 1:2'), 'DRAWTITLE scale 1:2');
  assert.equal(sent('drawtitle title'), 'DRAWTITLE title');
});

test('DRAWNOTE preserves the annotation text and its internal spacing', () => {
  assert.equal(sent('drawnote 10 20 Hello'), 'DRAWNOTE 10 20 Hello');
  assert.equal(
    sent('drawnote 10 20 leader 30 40 See Detail A'),
    'DRAWNOTE 10 20 leader 30 40 See Detail A',
  );
  assert.equal(sent('drawnote 10 20  Two  spaces'), 'DRAWNOTE 10 20  Two  spaces');
  assert.equal(sent('drawnote border 10 20 Hello'), 'DRAWNOTE border 10 20 Hello');
  assert.equal(sent('drawnote BORDER 10 20 Hello'), 'DRAWNOTE BORDER 10 20 Hello');
  assert.equal(
    sent('drawnote BORDER 10 20 leader 30 40 See Detail A'),
    'DRAWNOTE BORDER 10 20 leader 30 40 See Detail A',
  );
  assert.equal(
    sent('drawnote 10 20 height 5 See Detail A'),
    'DRAWNOTE 10 20 height 5 See Detail A',
  );
  assert.equal(
    sent('drawnote border 10 20 leader 30 40 HEIGHT 5 See Detail A'),
    'DRAWNOTE border 10 20 leader 30 40 HEIGHT 5 See Detail A',
  );
  assert.equal(sent('drawnote'), 'DRAWNOTE');
});

test('GEOMTOL, SURFACEFINISH and HOLECALLOUT preserve the annotation text', () => {
  assert.equal(sent('geomtol 10 20 0.1 a'), 'GEOMTOL 10 20 0.1 a');
  assert.equal(sent('geomtol 10 20 Flatness 0.05'), 'GEOMTOL 10 20 Flatness 0.05');
  assert.equal(
    sent('geomtol 10 20 leader 30 40 Flatness 0.05'),
    'GEOMTOL 10 20 leader 30 40 Flatness 0.05',
  );
  assert.equal(sent('surfacefinish 10 20 Ra 3.2'), 'SURFACEFINISH 10 20 Ra 3.2');
  assert.equal(
    sent('surfacefinish 10 20 leader 30 40 Ra 3.2'),
    'SURFACEFINISH 10 20 leader 30 40 Ra 3.2',
  );
  assert.equal(sent('holecallout 10 20 Ø10 h7'), 'HOLECALLOUT 10 20 Ø10 h7');
  assert.equal(sent('holecallout 10 20 4x Ø8 THRU'), 'HOLECALLOUT 10 20 4x Ø8 THRU');
});

test('DATUMPLANE and DATUMAXIS preserve the optional name only', () => {
  assert.equal(sent('datumplane x 10 base plane'), 'DATUMPLANE x 10 base plane');
  assert.equal(sent('datumplane x 10'), 'DATUMPLANE X 10');
  assert.equal(sent('datumaxis y 5 Axis A'), 'DATUMAXIS y 5 Axis A');
  assert.equal(sent('datumaxis y 5'), 'DATUMAXIS Y 5');
});

test('WELDPROFILE preserves the profile names', () => {
  assert.equal(sent('weldprofile add R40x60 RECT 40 60'), 'WELDPROFILE add R40x60 RECT 40 60');
  assert.equal(sent('weldprofile rename R40x60 C40x60'), 'WELDPROFILE rename R40x60 C40x60');
  assert.equal(sent('weldprofile delete R40x60'), 'WELDPROFILE delete R40x60');
});

test('commands without stored text keep the shared normal form', () => {
  assert.equal(sent('drawview front'), 'DRAWVIEW FRONT');
  assert.equal(sent('drawview front scale 2'), 'DRAWVIEW FRONT SCALE 2');
  assert.equal(sent('bomdelete 2'), 'BOMDELETE 2');
  assert.equal(sent('bomsort qty'), 'BOMSORT QTY');
  assert.equal(sent('featureedit 1 5'), 'FEATUREEDIT 1 5');
  assert.equal(sent('weldsymbol fillet 10 45'), 'WELDSYMBOL FILLET 10 45');
  assert.equal(sent('weldprofile'), 'WELDPROFILE');
});

test('the new case-preserving tails keep the local admission unchanged', () => {
  const lines = [
    ['bomset 2 material Al', 'BOMSET 2 material Al'],
    ['bominsert "Part A" 2', 'BOMINSERT "Part A" 2'],
    ['bomcolumn add color Surface finish', 'BOMCOLUMN add color Surface finish'],
    ['bomderived add total Total Mass weight', 'BOMDERIVED add total Total Mass weight'],
    ['bomtemplate header item My title', 'BOMTEMPLATE header item My title'],
    ['bomtemplatesave MyTemplate', 'BOMTEMPLATESAVE MyTemplate'],
    ['drawtitle title My Sheet', 'DRAWTITLE title My Sheet'],
    ['drawnote 10 20 Note', 'DRAWNOTE 10 20 Note'],
    ['drawnote border 10 20 Note', 'DRAWNOTE border 10 20 Note'],
    ['drawnote BORDER 10 20  Two  spaces', 'DRAWNOTE BORDER 10 20  Two  spaces'],
    ['geomtol 10 20 Flatness 0.05', 'GEOMTOL 10 20 Flatness 0.05'],
    ['surfacefinish 10 20 Ra 3.2', 'SURFACEFINISH 10 20 Ra 3.2'],
    ['holecallout 10 20 Ø10 h7', 'HOLECALLOUT 10 20 Ø10 h7'],
    ['datumplane x 10 base plane', 'DATUMPLANE x 10 base plane'],
    ['datumaxis y 5 Axis A', 'DATUMAXIS y 5 Axis A'],
    ['weldprofile add R40x60 RECT 40 60', 'WELDPROFILE add R40x60 RECT 40 60'],
  ];
  for (const [typed, expected] of lines) {
    const admission = admitCommandText(typed, { status: loaded, domain: 'mechanical' });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
});
