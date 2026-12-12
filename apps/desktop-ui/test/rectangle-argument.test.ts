// `RECTANG <width>,<height>` (or `<width> <height>`): the typed rectangle
// extents. The official SketchUp Measurements box accepts `20,40`; this line is
// the command-line form of the same two values and fills the same two session
// parameters the box uses. A negative extent is the documented
// opposite-direction form.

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

test('RECTANG admits two finite extents in comma or space form', () => {
  for (const line of [
    'RECTANG 20,40',
    'RECTANG 20 40',
    'RECTANG -20,40',
    'rectang 20 , 40',
  ]) {
    const answer = admitCommandText(line, { status: LOADED });
    assert.equal(answer.kind, 'admitted', `${line}: ${answer.reasonKey}`);
  }
});

test('RECTANG refuses a missing, non-finite or extra extent locally', () => {
  for (const line of ['RECTANG 20', 'RECTANG a,40', 'RECTANG 20,40,60', 'RECTANG NaN,40']) {
    const answer = admitCommandText(line, { status: LOADED });
    assert.equal(answer.kind, 'unsupported', line);
    assert.equal(answer.reasonKey, 'command.unsupported', line);
  }
});
