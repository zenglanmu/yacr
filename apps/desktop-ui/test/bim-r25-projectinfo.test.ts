// Round-25 BIM project information: `cad_status.projectInfo` is optional and
// projects the document's stored project information
// (`tables/project-info.json` record: name, number, client, address, status,
// issueDate, author). An older host omits the key; `null` reads as no project
// information; a malformed object or non-string field is refused, never coerced.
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

test('cad_status.projectInfo is optional and accepts only string fields', () => {
  // Older hosts omit the key; the properties panel then has no project info.
  assert.equal(parseCadStatus(STATUS_BASE).projectInfo, undefined);
  // An explicit null is the declared "no project information" answer.
  assert.equal(parseCadStatus({ ...STATUS_BASE, projectInfo: null }).projectInfo, null);
  const info = {
    name: 'Tower',
    number: 'A-100',
    client: 'Acme',
    address: '1 Main St',
    status: 'Construction',
    issueDate: '2026-12-30',
    author: 'Jane Doe',
  };
  assert.deepEqual(
    parseCadStatus({ ...STATUS_BASE, projectInfo: info }).projectInfo,
    info,
  );
  // Unset fields are omitted, not null or empty on the wire.
  assert.deepEqual(
    parseCadStatus({ ...STATUS_BASE, projectInfo: { name: 'Tower' } }).projectInfo,
    { name: 'Tower' },
  );
  for (const bad of [
    'Tower',
    42,
    true,
    [],
    [{ name: 'Tower' }],
    { name: 1 },
    { number: null },
    { client: {} },
    { address: [] },
    { status: true },
    { issueDate: 20261230 },
    { author: null },
  ]) {
    assert.throws(
      () => parseCadStatus({ ...STATUS_BASE, projectInfo: bad }),
      /CAD_STATUS_INVALID/,
      `projectInfo ${JSON.stringify(bad)} must be refused`,
    );
  }
});
