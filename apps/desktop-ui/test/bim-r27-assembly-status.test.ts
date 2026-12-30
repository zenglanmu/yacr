import test from 'node:test';
import assert from 'node:assert/strict';
import { parseCadStatus } from '../src/cad/cad-status.ts';

const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false,
  canFit: false, backend: null, adapter: null, camera: null, importCount: 0,
  frameCount: 0, cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('cad_status.assemblies is optional for an older host and reads as an empty list', () => {
  const older = { ...base };
  const parsed = parseCadStatus(older);
  assert.equal(parsed, older, 'an older host payload parses unchanged');
  assert.equal(parsed.assemblies, undefined);
  assert.deepEqual(parsed.assemblies ?? [], []);
});

test('cad_status.assemblies accepts an empty array and well-formed rows', () => {
  const empty = { ...base, assemblies: [] };
  assert.deepEqual(parseCadStatus(empty).assemblies, []);

  const rows = [
    { name: 'Tower A', memberCount: 3 },
    { name: 'Curtain Wall Assembly', memberCount: 0 },
    { name: 'Max Count', memberCount: Number.MAX_SAFE_INTEGER },
  ];
  const withRows = { ...base, assemblies: rows };
  assert.deepEqual(parseCadStatus(withRows).assemblies, rows);
});

test('cad_status.assemblies rejects a non-array or a malformed row', () => {
  for (const bad of [null, 'none', {}, { length: 1 }, 42] as unknown[]) {
    assert.throws(
      () => parseCadStatus({ ...base, assemblies: bad }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(bad),
    );
  }
  const badRows: unknown[] = [
    null,
    [],
    'row',
    {},
    { name: 'No Count' },
    { name: 'X', memberCount: -1 },
    { name: 'X', memberCount: 1.5 },
    { name: 'X', memberCount: '2' },
    { name: 'X', memberCount: Number.NaN },
    { name: 'X', memberCount: Number.POSITIVE_INFINITY },
    { name: 'X', memberCount: Number.MAX_SAFE_INTEGER + 1 },
    { name: '', memberCount: 0 },
    { name: 12, memberCount: 0 },
    { memberCount: 0 },
  ];
  for (const bad of badRows) {
    assert.throws(
      () => parseCadStatus({ ...base, assemblies: [bad] }),
      /CAD_STATUS_INVALID/,
      JSON.stringify(bad),
    );
  }
});
