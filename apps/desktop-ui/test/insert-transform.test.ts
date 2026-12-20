// `-INSERT <name> <x> <y> [SCALE <s>] [ROTATE <deg>]`: local grammar and
// command-line admission.
//
// The host parser and the insert command own the semantics; this suite pins the
// local token shape the chrome admits before IPC, the case-preserving block
// name, and the bilingual hint wording. Bare `INSERT` keeps the existing
// point-then-name capture and is intentionally not part of this typed form.
import test from 'node:test';
import assert from 'node:assert/strict';

import {
  DASH_INSERT_ARGUMENT_COMMANDS,
  isDashInsertArgument,
} from '../src/commands/argument-dash-insert-grammar.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import {
  admitCommandText,
  setCommandCatalog,
  splitCommandText,
} from '../src/commands/commands.ts';
import { HOST_NAMES, readCatalog } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
};

test('the -INSERT grammar admits the bounded placement form', () => {
  for (const line of [
    'Widget 1 2',
    'Widget 1.5 -2 SCALE 2.5 ROTATE 90',
    'b 0 0 ROTATE -45 SCALE 2',
    'Cabin  0  0  SCALE 0.5  ROTATE 180',
  ]) {
    assert.equal(isDashInsertArgument(line), true, line);
  }
  for (const line of [
    '',
    'Widget',
    'Widget 1',
    'Widget 1 nope',
    'Widget 1 2 EXTRA',
    'Widget 1 2 SCALE',
    'Widget 1 2 ROTATE',
    'Widget 1 2 SCALE 2 SCALE 3',
    'Widget 1 2 ROTATE 10 ROTATE 20',
    'Widget 1 2 SCALE 2 EXTRA',
    'My Block 1 2',
    'Widget 1\n2',
  ]) {
    assert.equal(isDashInsertArgument(line), false, line);
  }
  assert.equal(
    ARGUMENT_COMMANDS['-INSERT']?.parse,
    DASH_INSERT_ARGUMENT_COMMANDS['-INSERT'].parse,
    'the row is spread into the one argument table',
  );
});

test('a -INSERT line is admitted and preserves the block name spelling', () => {
  assert.deepEqual(
    splitCommandText('-INSERT Widget 1 2 SCALE 2 ROTATE 90'),
    {
      name: '-INSERT',
      argument: 'WIDGET 1 2 SCALE 2 ROTATE 90',
      text: '-INSERT WIDGET 1 2 SCALE 2 ROTATE 90',
    },
  );
  const answer = admitCommandText('-insert Widget 1 2 scale 2 rotate 90', { status: loaded });
  assert.equal(answer.kind, 'admitted');
  assert.equal(answer.reasonKey, null);
  assert.equal(answer.command, '-INSERT Widget 1 2 scale 2 rotate 90');
  for (const refused of [
    '-INSERT Widget 1',
    '-INSERT Widget 1 nope',
    '-INSERT My Block 1 2',
    '-INSERT Widget 1 2 SCALE',
  ]) {
    const answer = admitCommandText(refused, { status: loaded });
    assert.equal(answer.kind, 'unsupported', refused);
    assert.equal(answer.reasonKey, 'command.unsupported', refused);
  }
});

test('the -INSERT hint names the syntax in both languages', async () => {
  for (const [locale, catalog] of [
    ['zh-CN', await readCatalog('zh-CN')],
    ['en', await readCatalog('en')],
  ]) {
    const hint = catalog['draw.kind.dashinsert.hint'];
    assert.equal(typeof hint, 'string', `${locale}: missing hint`);
    assert.match(hint, /-INSERT/, locale);
    assert.match(hint, /SCALE/, locale);
    assert.match(hint, /ROTATE/, locale);
    assert.doesNotMatch(hint, /AutoCAD|2024/, locale);
  }
});
