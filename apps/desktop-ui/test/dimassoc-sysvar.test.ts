// DIMASSOC system-variable frontend contracts: the modelled sysvar metadata,
// the typed SETVAR/SYSVDLG admission and the bilingual copy (no reference-
// product wording or stale "not wired" text).
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { systemVariableMetadata } from '../src/cad/system-variables.ts';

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
  selection: { count: 1 },
};

test('DIMASSOC is a modelled registry-scoped system variable with default 2', () => {
  const metadata = systemVariableMetadata('dimassoc');
  assert.equal(metadata?.name, 'DIMASSOC');
  assert.equal(metadata?.initial, '2');
  assert.equal(metadata?.savedIn, 'session');
  assert.equal(metadata?.referenceSavedIn, 'registry');
  assert.equal(metadata?.descriptionKey, 'system_variables.desc.dimassoc');
  for (const catalog of [zh, en]) {
    const copy = catalog[metadata!.descriptionKey];
    assert.equal(typeof copy, 'string');
    assert.ok(copy.trim().length > 0);
    assert.equal(PRODUCT.test(copy), false, 'no reference-product wording');
  }
  assert.equal(CJK.test(en[metadata!.descriptionKey]), false);
  assert.match(zh[metadata!.descriptionKey], /DIMASSOC/);
  assert.match(zh[metadata!.descriptionKey], /SETVAR DIMASSOC/);
  assert.match(en[metadata!.descriptionKey], /SETVAR DIMASSOC/);
});

test('SETVAR and SYSVDLG admit DIMASSOC reads and 0/1/2 writes', () => {
  for (const line of [
    'SETVAR DIMASSOC',
    'SETVAR DIMASSOC 0',
    'SETVAR DIMASSOC 1',
    'SETVAR DIMASSOC 2',
    'SYSVDLG DIMASSOC',
    'SYSVDLG DIMASSOC 0',
    'SYSVDLG DIMASSOC 1',
    'SYSVDLG DIMASSOC 2',
  ]) {
    const admission = admitCommandText(line, { status: loaded });
    assert.equal(admission.kind, 'admitted', `${line}: ${admission.reasonKey ?? ''}`);
    assert.equal(admission.command, line);
  }
});
