// `SCALE AXES <x> <y> <z>`: the per-axis scale of the current selection. The
// bare SCALE stays the interactive tool; only the `AXES` form is typed. All
// three factors must be positive and finite.

import test from 'node:test';
import assert from 'node:assert/strict';

import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { HOST_NAMES } from './helpers.ts';

setCommandCatalog(HOST_NAMES);

const LOADED = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
  loading: false,
  canOpen: true,
  canNew: true,
  canSave: true,
  canPlot: true,
  canFit: true,
  selection: { count: 3, empty: false, rows: [], mixedKeys: [] },
};

test('SCALE AXES admits three positive finite factors', () => {
  for (const line of ['SCALE AXES 2 1 1', 'scale axes 2.5 1 0.5', 'SCALE AXES 1 1 1']) {
    const answer = admitCommandText(line, { status: LOADED });
    assert.equal(answer.kind, 'admitted', `${line}: ${answer.reasonKey}`);
  }
});

test('SCALE AXES refuses a missing/extra axis, a non-positive factor or a bare SCALE tail', () => {
  for (const line of [
    'SCALE AXES 2 1',
    'SCALE AXES 2 1 1 1',
    'SCALE AXES 0 1 1',
    'SCALE AXES -1 1 1',
    'SCALE AXES a 1 1',
    'SCALE 2 1 1',
  ]) {
    const answer = admitCommandText(line, { status: LOADED });
    assert.equal(answer.kind, 'unsupported', line);
    assert.equal(answer.reasonKey, 'command.unsupported', line);
  }
});
