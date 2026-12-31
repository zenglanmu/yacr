// `DIMARC` / `DIMJOGGED` typed numeric forms: local admission mirrors the host
// parser's token shape only; radius/sweep/selection refusals stay on the host.
import test from 'node:test';
import assert from 'node:assert/strict';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const loaded = {
  documentLabel: 'fixture.dwg',
  entityCount: 1,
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
  selection: { count: 0 },
};

const ACCEPTED = [
  ['DIMARC 0 0 5 0 90', 'DIMARC 0 0 5 0 90'],
  ['dimarc 10.5 -2 3.25 -45 45', 'DIMARC 10.5 -2 3.25 -45 45'],
  ['DIMJOGGED 12 0 8 0', 'DIMJOGGED 12 0 8 0'],
  ['DIMJOGGED 12 0 8 0 30', 'DIMJOGGED 12 0 8 0 30'],
  ['DIMJOGGED 0 0 0 10 10 5 20 0', 'DIMJOGGED 0 0 0 10 10 5 20 0'],
  ['DIMJOGGED 0 0 0 10 10 5 20 0 45', 'DIMJOGGED 0 0 0 10 10 5 20 0 45'],
];

const REFUSED = [
  'DIMARC 0 0 5 0',
  'DIMARC 0 0 5 0 90 1',
  'DIMARC 0 0 five 0 90',
  'DIMARC 0 0 5 0 90x',
  'DIMJOGGED 12 0 8',
  'DIMJOGGED 12 0 8 0 30 1',
  'DIMJOGGED 0 0 0 10 10 5 20',
  'DIMJOGGED 0 0 0 10 10 5 20 0 45 1',
  'DIMJOGGED 0 0 0 10 10 5 20 nan',
];

test('DIMARC and DIMJOGGED typed forms are admitted by their numeric grammar', () => {
  assert.equal(typeof ARGUMENT_COMMANDS.DIMARC.parse, 'function');
  assert.equal(typeof ARGUMENT_COMMANDS.DIMJOGGED.parse, 'function');
  for (const [typed, expected] of ACCEPTED) {
    const admission = admitCommandText(typed, { status: loaded });
    assert.equal(admission.kind, 'admitted', typed);
    assert.equal(admission.command, expected, typed);
  }
  for (const typed of REFUSED) {
    const admission = admitCommandText(typed, { status: loaded });
    assert.equal(admission.kind, 'unsupported', typed);
    assert.equal(admission.reasonKey, 'command.unsupported', typed);
  }
});

test('bare DIMARC and DIMJOGGED stay admitted name-only selectors', () => {
  for (const bare of ['DIMARC', 'DIMJOGGED']) {
    const admission = admitCommandText(bare, { status: loaded });
    assert.equal(admission.kind, 'admitted', bare);
    assert.equal(admission.command, bare, bare);
  }
});
