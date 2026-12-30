// Round-22 BIM view templates: `cad_status.activeViewFilters` is optional and
// projects the session's active view-filter names (sorted, unique). An older
// host omits the key; a malformed value is refused, never coerced.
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

test('cad_status.activeViewFilters is optional and accepts only an array of strings', () => {
  // Older hosts omit the key; the panel then has no active filter to highlight.
  assert.equal(parseCadStatus(STATUS_BASE).activeViewFilters, undefined);
  assert.deepEqual(
    parseCadStatus({ ...STATUS_BASE, activeViewFilters: ['Alpha', 'Zeta'] }).activeViewFilters,
    ['Alpha', 'Zeta'],
  );
  // An explicitly empty list is still a legal string array.
  assert.deepEqual(parseCadStatus({ ...STATUS_BASE, activeViewFilters: [] }).activeViewFilters, []);
  for (const bad of [null, 'Alpha', 42, true, {}, ['Alpha', 1], [{}]]) {
    assert.throws(
      () => parseCadStatus({ ...STATUS_BASE, activeViewFilters: bad }),
      /CAD_STATUS_INVALID/,
      `activeViewFilters ${JSON.stringify(bad)} must be refused`,
    );
  }
});
