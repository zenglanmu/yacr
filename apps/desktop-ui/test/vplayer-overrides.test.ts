// VPLAYEROVERRIDES / VPLAYEROVERRIDESMODE frontend contracts: metadata,
// bilingual copy (no reference-product wording), SETVAR/SYSVDLG admission and
// tolerance of an older host whose status omits the new rows.
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import {
  SYSTEM_VARIABLE_METADATA,
  filterSystemVariables,
  systemVariableMetadata,
  systemVariableRows,
} from '../src/cad/system-variables.ts';

setCommandCatalog([...HOST_NAMES]);

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const PRODUCT = /autocad|2024/i;
const CJK = /[\u3400-\u9fff]/;

const loaded = {
  documentLabel: 'fixture.dwg',
  entityCount: 3,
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

test('VPLAYEROVERRIDESMODE is a persisted session-mirror gate with default 1', () => {
  const metadata = systemVariableMetadata('vplayeroverridesmode');
  assert.equal(metadata?.name, 'VPLAYEROVERRIDESMODE');
  assert.equal(metadata?.initial, '1');
  assert.equal(metadata?.savedIn, 'session');
  assert.equal(metadata?.referenceSavedIn, 'registry');
  assert.equal(metadata?.readOnly, undefined);
  assert.equal(metadata?.descriptionKey, 'system_variables.desc.vplayeroverridesmode');
});

test('VPLAYEROVERRIDES is a read-only live query that defaults to 0', () => {
  const metadata = systemVariableMetadata('vplayeroverrides');
  assert.equal(metadata?.name, 'VPLAYEROVERRIDES');
  assert.equal(metadata?.initial, '0');
  assert.equal(metadata?.savedIn, 'session');
  assert.equal(metadata?.referenceSavedIn, null);
  assert.equal(metadata?.readOnly, true);
  assert.equal(metadata?.descriptionKey, 'system_variables.desc.vplayeroverrides');
});

test('the two new descriptions are bilingual and name no reference product', () => {
  for (const name of ['VPLAYEROVERRIDESMODE', 'VPLAYEROVERRIDES']) {
    const metadata = systemVariableMetadata(name);
    assert.ok(metadata, name);
    const zhCopy = zh[metadata!.descriptionKey];
    const enCopy = en[metadata!.descriptionKey];
    assert.equal(typeof zhCopy, 'string', name);
    assert.equal(typeof enCopy, 'string', name);
    assert.ok(zhCopy.trim().length > 0, name);
    assert.ok(enCopy.trim().length > 0, name);
    assert.equal(PRODUCT.test(zhCopy), false, `${name} zh has no reference-product wording`);
    assert.equal(PRODUCT.test(enCopy), false, `${name} en has no reference-product wording`);
    assert.equal(CJK.test(enCopy), false, `${name} en has no CJK`);
    assert.match(zhCopy, new RegExp(name), name);
    assert.match(enCopy, new RegExp(name), name);
  }
});

test('SETVAR and SYSVDLG admit reads and 0/1 writes for both variables', () => {
  for (const line of [
    'SETVAR VPLAYEROVERRIDESMODE',
    'SETVAR VPLAYEROVERRIDESMODE 0',
    'SETVAR VPLAYEROVERRIDESMODE 1',
    'SYSVDLG VPLAYEROVERRIDESMODE',
    'SYSVDLG VPLAYEROVERRIDESMODE 0',
    'SYSVDLG VPLAYEROVERRIDESMODE 1',
    'SETVAR VPLAYEROVERRIDES',
    'SYSVDLG VPLAYEROVERRIDES',
  ]) {
    const admission = admitCommandText(line, { status: loaded });
    assert.equal(admission.kind, 'admitted', `${line}: ${admission.reasonKey ?? ''}`);
    assert.equal(admission.command, line);
  }
  // The host refuses the write of the read-only query, but the command line
  // itself is syntactically admitted so the refusal is the host's own.
  const write = admitCommandText('SETVAR VPLAYEROVERRIDES 1', { status: loaded });
  assert.equal(write.kind, 'admitted');
});

test('metadata order follows the host closed set and older hosts still render', () => {
  assert.equal(SYSTEM_VARIABLE_METADATA.length, 63);
  assert.deepEqual(
    SYSTEM_VARIABLE_METADATA.slice(-20, -17).map(metadata => metadata.name),
    ['VPLAYEROVERRIDESMODE', 'VPLAYEROVERRIDES', 'ZOOMWHEEL'],
  );
  assert.deepEqual(
    SYSTEM_VARIABLE_METADATA.slice(-17, -10).map(metadata => metadata.name),
    [
      'LAYEREVAL', 'LAYERNOTIFY', 'VISRETAIN', 'XREFOVERRIDE',
      'LAYEREVALCTL', 'SHOWLAYERUSAGE', 'VISRETAINMODE',
    ],
  );
  // An older host's status array has no rows for the new variables: the
  // tolerant reader returns the rows it has and the filter never throws.
  const oldRows = systemVariableRows({
    documentLabel: 'old-host.dwg',
    systemVariables: [
      { name: 'PDMODE', value: '0', kind: 'integer', absent: null, watched: false },
    ],
  } as never);
  assert.equal(oldRows.length, 1);
  assert.deepEqual(
    filterSystemVariables(oldRows, 'VPLAYER', (key: string) => key).map(row => row.name),
    [],
  );
  assert.deepEqual(systemVariableRows({} as never), []);
  // The metadata table is still available for the new variables on an old host.
  assert.equal(systemVariableMetadata('VPLAYEROVERRIDESMODE')?.initial, '1');
});
