// HPASSOC / HATCHEDIT ASSOCIATE|DISASSOCIATE frontend contracts:
// the modelled sysvar metadata, the typed SETVAR/SYSVDLG/HATCHEDIT admission,
// and the bilingual copy (no reference-product wording, no stale "not wired").
import test from 'node:test';
import assert from 'node:assert/strict';
import { HOST_NAMES, readCatalog } from './helpers.ts';
import { admitCommandText, setCommandCatalog } from '../src/commands/commands.ts';
import { systemVariableMetadata } from '../src/cad/system-variables.ts';
import { CONTEXTUAL_HATCH_TAB } from '../src/ribbon/contextual-hatch.ts';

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

test('HPASSOC is a modelled registry-scoped system variable with default 1', () => {
  const metadata = systemVariableMetadata('hpassoc');
  assert.equal(metadata?.name, 'HPASSOC');
  assert.equal(metadata?.initial, '1');
  assert.equal(metadata?.savedIn, 'session');
  assert.equal(metadata?.referenceSavedIn, 'registry');
  assert.equal(metadata?.descriptionKey, 'system_variables.desc.hpassoc');
  for (const catalog of [zh, en]) {
    const copy = catalog[metadata!.descriptionKey];
    assert.equal(typeof copy, 'string');
    assert.ok(copy.trim().length > 0);
    assert.equal(PRODUCT.test(copy), false, 'no reference-product wording');
  }
  assert.equal(CJK.test(en[metadata!.descriptionKey]), false);
  assert.match(zh[metadata!.descriptionKey], /HPASSOC/);
  assert.match(zh[metadata!.descriptionKey], /SETVAR HPASSOC/);
  assert.match(en[metadata!.descriptionKey], /SETVAR HPASSOC/);
});

test('SETVAR and SYSVDLG admit HPASSOC reads and 0/1 writes', () => {
  for (const line of [
    'SETVAR HPASSOC',
    'SETVAR HPASSOC 0',
    'SETVAR HPASSOC 1',
    'SYSVDLG HPASSOC',
    'SYSVDLG HPASSOC 0',
    'SYSVDLG HPASSOC 1',
  ]) {
    const admission = admitCommandText(line, { status: loaded });
    assert.equal(admission.kind, 'admitted', `${line}: ${admission.reasonKey ?? ''}`);
    assert.equal(admission.command, line);
  }
});

test('HATCHEDIT admits the two association edits and the ribbon exposes them as live rows', () => {
  for (const line of ['HATCHEDIT ASSOCIATE', 'HATCHEDIT DISASSOCIATE']) {
    const admission = admitCommandText(line, { status: loaded });
    assert.equal(admission.kind, 'admitted', line);
    assert.equal(admission.command, line);
  }
  const items = CONTEXTUAL_HATCH_TAB.panels.flatMap(panel => panel.items);
  for (const [id, command] of [
    ['HATCHEDITASSOCIATE', 'HATCHEDIT ASSOCIATE'],
    ['HATCHEDITDISASSOCIATE', 'HATCHEDIT DISASSOCIATE'],
  ] as const) {
    const item = items.find(candidate => candidate.id === id);
    assert.ok(item, `${id} row exists`);
    assert.equal(item?.pendingKey, undefined, `${id} is live`);
    assert.equal(item?.command, command);
    assert.ok(en[item!.labelKey] && zh[item!.labelKey], `${id} label is bilingual`);
    assert.ok(item!.hintKey && en[item!.hintKey] && zh[item!.hintKey], `${id} hint is bilingual`);
  }
  // The creation-tab pending reason must no longer claim association editing is
  // unwired: it now names the HPASSOC system variable and the S5 limit.
  const pendingReasonKey = 'ribbon.hatch.pending.associative';
  for (const catalog of [zh, en]) {
    assert.equal(/未接线|not wired/i.test(catalog[pendingReasonKey]), false);
    assert.match(catalog[pendingReasonKey], /HPASSOC/);
  }
});
