// `GEOGRAPHICLOCATION [REPORT|RESET|CLEAR|SET ...]` typed grammar. Local
// admission mirrors the host tokenizer (`split_quoted_tokens`) and option
// arity only; field domains, the Viewer refusal and the whole-slot write stay
// on the host (`cad-ui-core::session::geographiclocation` + `cad-app::
// app_geographiclocation`). The tail keeps the typed spelling because it
// carries a CRS name / unit name, so `admitCommandText` uppercases only the
// selector.
import test from 'node:test';
import assert from 'node:assert/strict';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { ARGUMENT_COMMANDS } from '../src/commands/gating.ts';
import { COMMAND_CATALOG } from '../src/commands/catalog.ts';
import { REFUSAL_COMMAND_CATALOG } from '../src/commands/catalog-refusals.ts';
import { HOST_NAMES, readCatalog } from './helpers.ts';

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

const FULL = 'SET "S-JTSK / Krovak East North" EPSG 5514 KIND PROJECTED UNIT m AXES EAST NORTH NORTH 90 DESIGN 1 2 3 REFERENCE -742900 -1043000 0 SCALE 2.5';

const ACCEPTED = [
  ['GEOGRAPHICLOCATION REPORT', 'GEOGRAPHICLOCATION REPORT'],
  ['geographiclocation report', 'GEOGRAPHICLOCATION report'],
  ['GEOGRAPHICLOCATION RESET', 'GEOGRAPHICLOCATION RESET'],
  ['geographiclocation clear', 'GEOGRAPHICLOCATION clear'],
  ['GEOGRAPHICLOCATION SET crs', 'GEOGRAPHICLOCATION SET crs'],
  [`GEOGRAPHICLOCATION ${FULL}`, `GEOGRAPHICLOCATION ${FULL}`],
  [`geographiclocation set "S-JTSK / Krovak East North" epsg 5514`, 'GEOGRAPHICLOCATION set "S-JTSK / Krovak East North" epsg 5514'],
  // Value-domain errors stay on the host and name their field.
  ['GEOGRAPHICLOCATION SET crs KIND FOO', 'GEOGRAPHICLOCATION SET crs KIND FOO'],
  ['GEOGRAPHICLOCATION SET crs EPSG 0', 'GEOGRAPHICLOCATION SET crs EPSG 0'],
  ['GEOGRAPHICLOCATION SET crs SCALE -1', 'GEOGRAPHICLOCATION SET crs SCALE -1'],
  ['GEOGRAPHICLOCATION SET ""', 'GEOGRAPHICLOCATION SET ""'],
];

const REFUSED = [
  'GEOGRAPHICLOCATION SET',
  'GEOGRAPHICLOCATION SET crs EPSG',
  'GEOGRAPHICLOCATION SET crs EPSG abc',
  'GEOGRAPHICLOCATION SET crs EPSG -1',
  'GEOGRAPHICLOCATION SET crs EPSG 1 EPSG 2',
  'GEOGRAPHICLOCATION SET crs KIND',
  'GEOGRAPHICLOCATION SET crs KIND PROJECTED KIND GEOGRAPHIC',
  'GEOGRAPHICLOCATION SET crs UNIT',
  'GEOGRAPHICLOCATION SET crs AXES EAST',
  'GEOGRAPHICLOCATION SET crs AXES EAST NORTH WEST',
  'GEOGRAPHICLOCATION SET crs NORTH',
  'GEOGRAPHICLOCATION SET crs NORTH x',
  'GEOGRAPHICLOCATION SET crs UP 1 2',
  'GEOGRAPHICLOCATION SET crs DESIGN 1 2',
  'GEOGRAPHICLOCATION SET crs DESIGN 1 2 3 4',
  'GEOGRAPHICLOCATION SET crs REFERENCE 1 2',
  'GEOGRAPHICLOCATION SET crs SCALE',
  'GEOGRAPHICLOCATION SET crs SCALE abc',
  'GEOGRAPHICLOCATION SET crs UNKNOWN 1',
  'GEOGRAPHICLOCATION SET crs "unterminated',
  'GEOGRAPHICLOCATION REPORT x',
  'GEOGRAPHICLOCATION RESET 1',
  'GEOGRAPHICLOCATION CLEAR x',
  'GEOGRAPHICLOCATION BOGUS',
];

test('GEOGRAPHICLOCATION typed forms are admitted by their option grammar', () => {
  assert.equal(typeof ARGUMENT_COMMANDS.GEOGRAPHICLOCATION.parse, 'function');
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

test('bare GEOGRAPHICLOCATION stays an admitted document-scoped selector', () => {
  const admission = admitCommandText('GEOGRAPHICLOCATION', { status: loaded });
  assert.equal(admission.kind, 'admitted');
  assert.equal(admission.command, 'GEOGRAPHICLOCATION');
  const noDocument = admitCommandText('GEOGRAPHICLOCATION', {
    status: { ...loaded, documentLabel: null },
  });
  assert.equal(noDocument.kind, 'unavailable');
  assert.equal(noDocument.reasonKey, 'plot.no_document');
  const typedNoDocument = admitCommandText('GEOGRAPHICLOCATION SET crs', {
    status: { ...loaded, documentLabel: null },
  });
  assert.equal(typedNoDocument.kind, 'unavailable');
  assert.equal(typedNoDocument.reasonKey, 'plot.no_document');
});

test('the catalog advertises GEOGRAPHICLOCATION once and no longer as a refusal', () => {
  const rows = COMMAND_CATALOG.filter(row => row.id === 'GEOGRAPHICLOCATION');
  assert.equal(rows.length, 1);
  assert.deepEqual(
    { ...rows[0] },
    { id: 'GEOGRAPHICLOCATION', labelKey: 'draw.kind.geographiclocation', icon: 'settings', group: 'modify' },
  );
  assert.equal(REFUSAL_COMMAND_CATALOG.some(row => row.id === 'GEOGRAPHICLOCATION'), false);
  assert.equal(HOST_NAMES.includes('GEOGRAPHICLOCATION'), true);
});

test('both catalogs describe the stored-georeference forms in the existing hint key', async () => {
  const en = await readCatalog('en');
  const zh = await readCatalog('zh-CN');
  assert.match(en['draw.kind.geographiclocation.hint'], /GEOGRAPHICLOCATION SET <crs_name>/);
  assert.match(en['draw.kind.geographiclocation.hint'], /\[AXES <a1> <a2>\]/);
  assert.match(en['draw.kind.geographiclocation.hint'], /GEOGRAPHICLOCATION RESET\|CLEAR/);
  assert.match(en['draw.kind.geographiclocation.hint'], /no projection or map lookup/);
  assert.doesNotMatch(en['draw.kind.geographiclocation.hint'], /not available in this version/);
  assert.match(zh['draw.kind.geographiclocation.hint'], /GEOGRAPHICLOCATION SET <CRS 名>/);
  assert.match(zh['draw.kind.geographiclocation.hint'], /GEOGRAPHICLOCATION RESET\|CLEAR/);
  assert.match(zh['draw.kind.geographiclocation.hint'], /不做投影或地图查询/);
  assert.doesNotMatch(zh['draw.kind.geographiclocation.hint'], /不可用/);
});
