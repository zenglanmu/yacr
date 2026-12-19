// The `DIMTEDIT`/`DIMEDIT` typed-argument grammar.
//
// The host is the authority (`cad-ui-core/src/session/dim_arguments.rs`:
// `parse_dimtedit_argument` / `parse_dimedit_argument` and
// `crates/cad-app/src/command_id/dimension_edit.rs` for the semantics). This
// suite pins the React admission mirror in
// `src/commands/argument-command-predicates.ts` against that contract:
//
//   * `DIMTEDIT` — `MOVE <x> <y>`, `LEFT`, `RIGHT`, `CENTER`, `HOME`,
//     `ANGLE <degrees>`, `OBLIQUE <degrees>`. No `ROTATE`, no `RESET`.
//   * `DIMEDIT` — `TEXT <override>`, `RESET`, `HOME`, `ROTATE <degrees>`,
//     `OBLIQUE <degrees>`.
//
// `OBLIQUE` is admitted so the host can refuse it by name (no glyph-level slant
// and no extension-line oblique are stored); a local refusal would hide that
// sentence and claim the option word itself was malformed.
import test from 'node:test';
import assert from 'node:assert/strict';
import { ARGUMENT_COMMANDS } from '../src/commands/argument-commands.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const ADMITTED = [
  // DIMTEDIT: the value forms use the one signed plain-decimal grammar.
  'MOVE 3 4',
  'MOVE -1.5 +2',
  'MOVE 0 0',
  // The four payload-free justification/position options, case-insensitively.
  'LEFT',
  'right',
  'Center',
  'HOME',
  'home',
  // The rotation and the named-refusal options take one angle.
  'ANGLE 30',
  'ANGLE -12.5',
  'angle +0',
  'OBLIQUE 15',
];

const REFUSED = [
  '',
  '   ',
  // `ROTATE`/`RESET` belong to DIMEDIT, not DIMTEDIT.
  'ROTATE 30',
  'RESET',
  'rotate 0',
  // A payload-free option never carries an extra token.
  'LEFT 1',
  'HOME 2',
  'CENTER 0 0',
  // Malformed value forms: wrong arity, non-decimals, exponents, bare dot.
  'MOVE 3',
  'MOVE 1 2 3',
  'MOVE a b',
  'MOVE 1e3 4',
  'MOVE .5 4',
  'ANGLE',
  'ANGLE 1e3',
  'ANGLE .5',
  'ANGLE 5.',
  'ANGLE 30 40',
  'OBLIQUE',
  'OBLIQUE x',
  // Unknown option words.
  'FOO',
  'LEF',
];

const DIMEDIT_ADMITTED = [
  // The override is the whole trimmed remainder, spaces included.
  'TEXT hello',
  'TEXT a b c',
  'TEXT <>',
  'text 3.00',
  // The payload-free rows.
  'RESET',
  'reset',
  'HOME',
  // The rotation and the named-refusal options take one angle.
  'ROTATE 30',
  'ROTATE -0.5',
  'rotate +90',
  'OBLIQUE 15',
];

const DIMEDIT_REFUSED = [
  '',
  '   ',
  // `TEXT` without text is cleared with RESET, never with an empty argument.
  'TEXT',
  'TEXT    ',
  // No second token on the payload-free rows.
  'RESET 1',
  'HOME 2',
  // Bad angle shapes, and DIMTEDIT's own option words.
  'ROTATE',
  'ROTATE a',
  'ROTATE 1 2',
  'OBLIQUE',
  'OBLIQUE 1 2',
  'LEFT',
  'MOVE 1 2',
  'ANGLE 30',
  // Unknown option words.
  'FOO',
];

test('DIMTEDIT admits exactly the host option set', () => {
  const parse = ARGUMENT_COMMANDS.DIMTEDIT.parse;
  for (const argument of ADMITTED) assert.equal(parse(argument), true, argument);
  for (const argument of REFUSED) assert.equal(parse(argument), false, JSON.stringify(argument));
});

test('DIMEDIT admits exactly the host option set', () => {
  const parse = ARGUMENT_COMMANDS.DIMEDIT.parse;
  for (const argument of DIMEDIT_ADMITTED) assert.equal(parse(argument), true, argument);
  for (const argument of DIMEDIT_REFUSED) assert.equal(parse(argument), false, JSON.stringify(argument));
});

test('the two grammars keep the rotation and the reset on their own command', () => {
  // The former front-end grammar had these swapped: DIMTEDIT answered
  // ROTATE/RESET (which the host has no option for) and refused the
  // justification/position options it does have.
  assert.equal(ARGUMENT_COMMANDS.DIMTEDIT.parse('ROTATE 30'), false);
  assert.equal(ARGUMENT_COMMANDS.DIMTEDIT.parse('RESET'), false);
  assert.equal(ARGUMENT_COMMANDS.DIMEDIT.parse('ROTATE 30'), true);
  assert.equal(ARGUMENT_COMMANDS.DIMEDIT.parse('RESET'), true);
  assert.equal(ARGUMENT_COMMANDS.DIMEDIT.parse('LEFT'), false);
});

// A drawing with exactly one dimension selected: the state DIMTEDIT requires
// and the minimum DIMEDIT needs.
const dimensionSelected = {
  documentLabel: 'fixture.dwg',
  entityCount: 4,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 1 },
};

test('the payload-free options are admitted lines on a dimension selection', () => {
  for (const line of [
    'DIMTEDIT LEFT', 'DIMTEDIT RIGHT', 'DIMTEDIT CENTER', 'DIMTEDIT HOME',
    'DIMEDIT RESET', 'DIMEDIT HOME',
  ]) {
    const admission = admitCommandText(line, { status: dimensionSelected });
    assert.equal(admission.kind, 'admitted', line);
    // The line travels with its argument: the host parses the same text.
    assert.equal(admission.command, line);
  }
});

test('the value forms are admitted too — the command line is their channel', () => {
  for (const line of [
    'DIMTEDIT MOVE 3 4', 'DIMTEDIT ANGLE 30', 'DIMTEDIT OBLIQUE 15',
    'DIMEDIT TEXT <>', 'DIMEDIT ROTATE 30', 'DIMEDIT OBLIQUE 15',
  ]) {
    assert.equal(admitCommandText(line, { status: dimensionSelected }).kind, 'admitted', line);
  }
});

test('an argument outside the grammar is refused locally, before any IPC', () => {
  for (const line of [
    // The old (wrong) DIMTEDIT spellings stay refused locally.
    'DIMTEDIT ROTATE 30', 'DIMTEDIT RESET',
    // DIMTEDIT's options are not DIMEDIT's, and vice versa.
    'DIMEDIT LEFT', 'DIMEDIT MOVE 1 2',
    // Malformed values never reach the host.
    'DIMTEDIT LEFT 1', 'DIMTEDIT ANGLE', 'DIMEDIT TEXT', 'DIMEDIT ROTATE a',
  ]) {
    const admission = admitCommandText(line, { status: dimensionSelected });
    assert.equal(admission.kind, 'unsupported', line);
    assert.equal(admission.reasonKey, 'command.unsupported', line);
  }
});

test('both commands need a selected dimension, and say which hint', () => {
  for (const [line, hint] of [
    ['DIMTEDIT LEFT', 'draw.kind.dimtedit.hint'],
    ['DIMEDIT HOME', 'draw.kind.dimedit.hint'],
  ]) {
    const admission = admitCommandText(line, {
      status: { ...dimensionSelected, selection: { count: 0 } },
    });
    assert.equal(admission.kind, 'unavailable', line);
    assert.equal(admission.reasonKey, hint, line);
  }
  // No drawing open is answered first, with the shared no-document sentence.
  const noDocument = admitCommandText('DIMEDIT RESET', {
    status: { ...dimensionSelected, documentLabel: null },
  });
  assert.equal(noDocument.kind, 'unavailable');
  assert.equal(noDocument.reasonKey, 'plot.no_document');
});

test('the selection hints spell the host option set, not the retired one', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  for (const catalog of [zh, en]) {
    const dimtedit = catalog['draw.kind.dimtedit.hint'];
    const dimedit = catalog['draw.kind.dimedit.hint'];
    for (const value of [dimtedit, dimedit]) {
      assert.equal(typeof value, 'string');
      assert.equal(/autocad|2024/i.test(value), false, value);
      // The hint is the only place the option list reaches the user as a
      // sentence: it must not promise a form the grammar refuses.
      assert.equal(/DIMTEDIT/.test(value), false, 'the hint is already scoped to its command');
    }
    // DIMTEDIT has no ROTATE/RESET: ROTATE belongs to DIMEDIT and the position
    // reset is HOME.
    assert.equal(/ROTATE|RESET/.test(dimtedit), false, dimtedit);
    for (const word of ['LEFT', 'RIGHT', 'CENTER', 'HOME', 'ANGLE']) {
      assert.ok(dimtedit.includes(word), `${word} is missing from the DIMTEDIT hint`);
    }
    for (const word of ['TEXT', 'RESET', 'HOME', 'ROTATE']) {
      assert.ok(dimedit.includes(word), `${word} is missing from the DIMEDIT hint`);
    }
  }
});
