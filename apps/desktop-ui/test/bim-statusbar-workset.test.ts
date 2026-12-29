// The BIM status bar's active-workset readout (`cad_status.activeWorkset`).
//
// The readout is a live projection of the document's `tables/worksets.json`
// record, not a mirror: the host omits the additive key without a worksets
// record (or without a document), and the bar renders nothing unless a real
// non-empty name is present. The label reuses the existing `bim.item.worksets`
// catalog row, so no new i18n key is introduced.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import { BIM_STATUS_BAR } from '../src/domains/bim/statusbar.ts';
import { parseCadStatus } from '../src/cad/cad-status.ts';
import { registerDomainUi, resetDomainUi } from '../src/domains/ui/registry.ts';

const base = {
  documentLabel: null, entityCount: null, loading: false, importProgress: null,
  error: null, canOpen: true, canNew: true, gridEnabled: true, snapGridEnabled: false,
  snapSpacing: 10, orthoEnabled: false, iblEnabled: false, canSave: false, canPlot: false, canFit: false,
  backend: null, adapter: null, camera: null, importCount: 0, frameCount: 0,
  cursorWorld: null,
  selection: { count: 0, empty: true, rows: [], mixedKeys: [] },
};

test('the BIM status bar declares the workset readout and the registry accepts it', () => {
  const readouts = [...(BIM_STATUS_BAR.readouts ?? [])];
  assert.ok(readouts.includes('workset'), 'BIM_STATUS_BAR.readouts must include workset');
  assert.ok(
    readouts.indexOf('workset') > readouts.indexOf('space'),
    'the workset readout follows the active-space readout',
  );
  resetDomainUi();
  assert.doesNotThrow(() => registerDomainUi('bim', {
    statusBar: { id: 'test.workset', ariaLabelKey: 'bim.status.aria', readouts: ['workset'] },
  }));
  resetDomainUi();
});

test('cad_status.activeWorkset is optional and accepts a string or null', () => {
  // An older host omits the key entirely; the payload still parses unchanged
  // and the readout simply has no name to show.
  assert.equal(parseCadStatus(base), base);
  assert.equal(parseCadStatus({ ...base, activeWorkset: 'Main Model' }).activeWorkset, 'Main Model');
  assert.equal(parseCadStatus({ ...base, activeWorkset: null }).activeWorkset, null);
  // The host validates names before storing them; the status parser only
  // carries the string and the renderer hides an empty one.
  assert.equal(parseCadStatus({ ...base, activeWorkset: '' }).activeWorkset, '');
  for (const bad of [42, true, {}, []]) {
    assert.throws(
      () => parseCadStatus({ ...base, activeWorkset: bad }),
      /CAD_STATUS_INVALID/,
      `activeWorkset ${JSON.stringify(bad)} must be refused`,
    );
  }
});

test('the shared status bar renders the workset readout only when a name is present', async () => {
  const source = await readModule('components/DomainStatusBar.tsx');
  const start = source.indexOf("case 'workset'");
  assert.ok(start >= 0, "DomainStatusBar must handle the 'workset' readout");
  const end = source.indexOf('default:', start);
  assert.ok(end > start, 'the workset case sits in the readout switch');
  const block = source.slice(start, end);
  // The name comes from the host snapshot; absent/empty values render nothing.
  assert.ok(block.includes('shell.status?.activeWorkset'));
  assert.ok(block.includes('typeof name !== \'string\' || name.length === 0) return null;'));
  // The visible label is the catalog row, never a hardcoded CJK literal.
  assert.ok(block.includes("t('bim.item.worksets')"));
  assert.ok(block.includes(': ${name}'));
  assert.equal(/[\u4e00-\u9fff]/.test(block), false, 'no hardcoded CJK in the readout');
});

test('the workset readout reuses bim.item.worksets in both catalogs', async () => {
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    assert.equal(typeof catalog['bim.item.worksets'], 'string', `${locale} is missing bim.item.worksets`);
    assert.ok(catalog['bim.item.worksets'].trim().length > 0, `${locale} bim.item.worksets is empty`);
  }
});
