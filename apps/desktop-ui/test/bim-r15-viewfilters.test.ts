// Round-15 BIM view filters: `cad_status.viewFilters` is optional and projects
// the document's stored view-filter names (`tables/view-filters.json` rows, in
// table order). An older host omits the key; a malformed value is refused,
// never coerced.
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

test('cad_status.viewFilters is optional and accepts only an array of strings', () => {
  // Older hosts omit the key; the panel then has no filter list to show.
  assert.equal(parseCadStatus(STATUS_BASE).viewFilters, undefined);
  assert.deepEqual(
    parseCadStatus({ ...STATUS_BASE, viewFilters: ['Alpha', 'Zeta'] }).viewFilters,
    ['Alpha', 'Zeta'],
  );
  // An explicitly empty list is still a legal string array.
  assert.deepEqual(parseCadStatus({ ...STATUS_BASE, viewFilters: [] }).viewFilters, []);
  for (const bad of [null, 'Alpha', 42, true, {}, ['Alpha', 1], [{}]]) {
    assert.throws(
      () => parseCadStatus({ ...STATUS_BASE, viewFilters: bad }),
      /CAD_STATUS_INVALID/,
      `viewFilters ${JSON.stringify(bad)} must be refused`,
    );
  }
});
