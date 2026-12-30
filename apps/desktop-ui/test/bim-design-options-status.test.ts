// The design-options status projection (`cad_status.activeDesignOption` and
// `cad_status.designOptions`).
//
// Both values are additive host projections of the document's
// `tables/design-options.json` record: older hosts omit them, absence is
// tolerated, and a malformed non-string / non-string-array value is refused
// rather than rendered as guessed state.
import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';

const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('cad_status.activeDesignOption is optional and accepts a string or null', () => {
  // An older host omits the key entirely; the payload still parses unchanged.
  assert.equal(parseCadStatus(base), base);
  assert.equal(parseCadStatus(base).activeDesignOption, undefined);
  assert.equal(parseCadStatus({ ...base, activeDesignOption: 'Option A' }).activeDesignOption, 'Option A');
  assert.equal(parseCadStatus({ ...base, activeDesignOption: null }).activeDesignOption, null);
  // The host validates names before storing them; the status parser only
  // carries the string.
  assert.equal(parseCadStatus({ ...base, activeDesignOption: '' }).activeDesignOption, '');
  for (const bad of [42, true, {}, []]) {
    assert.throws(
      () => parseCadStatus({ ...base, activeDesignOption: bad }),
      /CAD_STATUS_INVALID/,
      `activeDesignOption ${JSON.stringify(bad)} must be refused`,
    );
  }
});

test('cad_status.designOptions is optional and accepts an array of strings', () => {
  // Older hosts omit the key.
  assert.equal(parseCadStatus(base).designOptions, undefined);
  assert.deepEqual(
    parseCadStatus({ ...base, designOptions: ['Main Model', 'Option A'] }).designOptions,
    ['Main Model', 'Option A'],
  );
  // An explicitly empty list is still a legal string array.
  assert.deepEqual(parseCadStatus({ ...base, designOptions: [] }).designOptions, []);
  for (const bad of [null, 'Main Model', 42, true, {}, ['Main Model', 1], [{}]]) {
    assert.throws(
      () => parseCadStatus({ ...base, designOptions: bad }),
      /CAD_STATUS_INVALID/,
      `designOptions ${JSON.stringify(bad)} must be refused`,
    );
  }
});
