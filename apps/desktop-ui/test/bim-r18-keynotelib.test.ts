// Round-18 BIM keynote library: `cad_status.keynoteLibrary` is optional and
// projects the document's stored keynote library
// (`tables/keynote-library.json` rows, in table order, each `key = text`).
// An older host omits the key; a malformed value is refused, never coerced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';

const STATUS_BASE = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('cad_status.keynoteLibrary is optional and accepts only an array of strings', () => {
  // Older hosts omit the key; the panel then has no library list to show.
  assert.equal(parseCadStatus(STATUS_BASE).keynoteLibrary, undefined);
  assert.deepEqual(
    parseCadStatus({ ...STATUS_BASE, keynoteLibrary: ['A1 = Wall', 'A2 = Load Bearing Wall'] }).keynoteLibrary,
    ['A1 = Wall', 'A2 = Load Bearing Wall'],
  );
  // An explicitly empty list is still a legal string array.
  assert.deepEqual(parseCadStatus({ ...STATUS_BASE, keynoteLibrary: [] }).keynoteLibrary, []);
  for (const bad of [null, 'A1 = Wall', 42, true, {}, ['A1 = Wall', 1], [{}]]) {
    assert.throws(
      () => parseCadStatus({ ...STATUS_BASE, keynoteLibrary: bad }),
      /CAD_STATUS_INVALID/,
      `keynoteLibrary ${JSON.stringify(bad)} must be refused`,
    );
  }
});
