// Round-16 BIM global parameters: `cad_status.globalParameters` is optional and
// projects the document's stored global parameters
// (`tables/global-parameters.json` rows, in table order, each `name = value`).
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

test('cad_status.globalParameters is optional and accepts only an array of strings', () => {
  // Older hosts omit the key; the panel then has no parameter list to show.
  assert.equal(parseCadStatus(STATUS_BASE).globalParameters, undefined);
  assert.deepEqual(
    parseCadStatus({ ...STATUS_BASE, globalParameters: ['Width = 5', 'Height = 10'] }).globalParameters,
    ['Width = 5', 'Height = 10'],
  );
  // An explicitly empty list is still a legal string array.
  assert.deepEqual(parseCadStatus({ ...STATUS_BASE, globalParameters: [] }).globalParameters, []);
  for (const bad of [null, 'Width = 5', 42, true, {}, ['Width = 5', 1], [{}]]) {
    assert.throws(
      () => parseCadStatus({ ...STATUS_BASE, globalParameters: bad }),
      /CAD_STATUS_INVALID/,
      `globalParameters ${JSON.stringify(bad)} must be refused`,
    );
  }
});
