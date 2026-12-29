// Split out of `concept-preferences-files-io-defaults.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  addConceptPreferencesSupportPath,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  resetConceptWorkspace,
  withConceptPreferencesAcisVersion,
  withConceptPreferencesDxfVersion,
  withConceptPreferencesFontsDirOverride,
  withConceptPreferencesPlotFormat,
  withConceptPreferencesRefPathType,
  withConceptPreferencesSettings,
} from '../src/domains/concept/preferences-draft.ts';
import {
  IMPORT_MAX_MESH_EDGES_MAX,
  IMPORT_MAX_MESH_EDGES_MIN,
  ioDefaultsDraftFields,
  ioDefaultsKeepFields,
  ioDefaultsSettingsFrom,
  ioPreferenceWrites,
  parseImportMaxMeshEdges,
  withConceptPreferencesImportMaxMeshEdgesText,
  withConceptPreferencesPdfIncludeLayers,
} from '../src/domains/concept/preferences-draft-io-defaults.ts';
import {
  IMPORT_MAX_MESH_EDGES_SETTING,
  PDF_INCLUDE_LAYERS_SETTING,
} from '../src/domains/concept/preferences-draft-defaults.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { writeSetting } from '../src/options/options.ts';
import { IMPORT_FIELDS } from '../src/options/import-fields.ts';
import { OPTIONS_FIELDS } from '../src/options/options-tables.ts';


const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function snapshot(overrides = {}) {
  return Object.freeze({
    pdfIncludeLayers: false,
    importMaxMeshEdges: 16_000_000,
    ...overrides,
  });
}

function settingsOf(overrides = {}) {
  return conceptPreferencesSettingsFrom(snapshot(overrides));
}

function draftOf(overrides = {}) {
  return conceptPreferencesDraftFrom(settingsOf(overrides), TOOLBAR);
}

function withoutComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

test('the import budget range comes from the Options row and the two keys stay unchanged', () => {
  assert.equal(PDF_INCLUDE_LAYERS_SETTING, 'pdfIncludeLayers');
  assert.equal(IMPORT_MAX_MESH_EDGES_SETTING, 'importMaxMeshEdges');

  const rows = IMPORT_FIELDS.filter(field => field.id === 'importMaxMeshEdges');
  assert.equal(rows.length, 1);
  assert.equal(rows[0].kind, 'number');
  assert.equal(rows[0].wire, 'importMaxMeshEdges');
  assert.equal(rows[0].key, 'importMaxMeshEdges');
  assert.equal(rows[0].min, 100_000);
  assert.equal(rows[0].max, 100_000_000);
  assert.equal(rows[0].unitKey, 'options.unit.segments');
  assert.equal(rows[0].labelKey, 'options.field.importMaxMeshEdges');
  assert.equal(rows[0].helpKey, 'options.help.importMaxMeshEdges');
  assert.equal(IMPORT_MAX_MESH_EDGES_MIN, 100_000);
  assert.equal(IMPORT_MAX_MESH_EDGES_MAX, 100_000_000);
  assert.equal(IMPORT_MAX_MESH_EDGES_MIN, rows[0].min);
  assert.equal(IMPORT_MAX_MESH_EDGES_MAX, rows[0].max);

  const tableRows = OPTIONS_FIELDS.filter(field => field.id === 'importMaxMeshEdges');
  assert.equal(tableRows.length, 1, 'the Options table still carries the single import row');
  assert.equal(tableRows[0].min, IMPORT_MAX_MESH_EDGES_MIN);
  assert.equal(tableRows[0].max, IMPORT_MAX_MESH_EDGES_MAX);
});

test('the snapshot read is strict for the PDF boolean and the import budget', () => {
  assert.equal(settingsOf({ pdfIncludeLayers: true }).pdfIncludeLayers, true);
  assert.equal(settingsOf({ pdfIncludeLayers: false }).pdfIncludeLayers, false);
  for (const invalid of [
    'true', 'false', '0', '1', 0, 1, null, undefined, {}, [], ['true'],
  ]) {
    assert.equal(
      settingsOf({ pdfIncludeLayers: invalid }).pdfIncludeLayers,
      null,
      `${String(invalid)} is not a reported boolean`,
    );
  }

  for (const value of [100_000, 16_000_000, 100_000_000]) {
    assert.equal(settingsOf({ importMaxMeshEdges: value }).importMaxMeshEdges, value);
  }
  for (const invalid of [
    0, -1, 99_999, 100_000.5, 100_000_001, 150_000_000, 1e12,
    '100000', '16000000', true, false, null, undefined, NaN, Infinity, -Infinity, {}, [], [100_000],
  ]) {
    assert.equal(
      settingsOf({ importMaxMeshEdges: invalid }).importMaxMeshEdges,
      null,
      `${String(invalid)} is not a whole budget in range`,
    );
  }

  const missing = conceptPreferencesSettingsFrom({});
  assert.equal(missing.pdfIncludeLayers, null);
  assert.equal(missing.importMaxMeshEdges, null);
  assert.equal(conceptPreferencesSettingsFrom(null).pdfIncludeLayers, null);
  assert.equal(conceptPreferencesSettingsFrom(null).importMaxMeshEdges, null);
  assert.equal(conceptPreferencesSettingsFrom(undefined).pdfIncludeLayers, null);
  assert.equal(conceptPreferencesSettingsFrom(undefined).importMaxMeshEdges, null);

  const snake = conceptPreferencesSettingsFrom({
    pdf_include_layers: true,
    import_max_mesh_edges: 200_000,
  });
  assert.equal(snake.pdfIncludeLayers, null);
  assert.equal(snake.importMaxMeshEdges, null);
  const nested = conceptPreferencesSettingsFrom({
    uiConfig: { pdfIncludeLayers: true, importMaxMeshEdges: 200_000 },
  });
  assert.equal(nested.pdfIncludeLayers, null);
  assert.equal(nested.importMaxMeshEdges, null);

  // Missing keys on an older host stay unavailable, never the host default.
  const olderHost = conceptPreferencesSettingsFrom({
    supportFileSearchPaths: ['/opt/a'],
    refPathType: 'relative',
    fontsDir: '/opt/fonts',
    fontsDirMissing: false,
  });
  assert.equal(olderHost.pdfIncludeLayers, null);
  assert.equal(olderHost.importMaxMeshEdges, null);
  assert.equal(olderHost.refPathType, 'relative');
  assert.deepEqual(ioDefaultsSettingsFrom({}), { pdfIncludeLayers: null, importMaxMeshEdges: null });
  assert.deepEqual(ioDefaultsSettingsFrom(null), { pdfIncludeLayers: null, importMaxMeshEdges: null });
});

test('parseImportMaxMeshEdges accepts only trimmed whole segments inside the range', () => {
  assert.equal(parseImportMaxMeshEdges('100000'), 100_000);
  assert.equal(parseImportMaxMeshEdges(' 16000000 '), 16_000_000);
  assert.equal(parseImportMaxMeshEdges('100000000'), 100_000_000);
  for (const invalid of [
    '', ' ', '0', '99999', '100000001', '150000.5', '-1', '+100000', '1e5',
    '100,000', 'abc', 'NaN', 'Infinity', '100000 segments', '0x186a0',
  ]) {
    assert.equal(parseImportMaxMeshEdges(invalid), null, JSON.stringify(invalid));
  }
});

test('the draft seeds both real values and writes only changed values with the right types', () => {
  const baseline = settingsOf();
  const draft = draftOf();
  assert.equal(draft.pdfIncludeLayers, false);
  assert.equal(draft.importMaxMeshEdgesText, '16000000');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const layers = withConceptPreferencesPdfIncludeLayers(draft, true);
  assert.notEqual(layers, draft);
  assert.equal(layers.pdfIncludeLayers, true);
  assert.equal(draft.pdfIncludeLayers, false, 'staging never mutates the previous draft');
  assert.deepEqual(conceptPreferencesWrites(layers, baseline), {
    writes: [{ field: 'pdfIncludeLayers', key: 'pdfIncludeLayers', value: true }],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(layers, baseline, TOOLBAR), true);

  const budget = withConceptPreferencesImportMaxMeshEdgesText(draft, '200000');
  assert.notEqual(budget, draft);
  assert.equal(budget.importMaxMeshEdgesText, '200000');
  assert.equal(draft.importMaxMeshEdgesText, '16000000');
  assert.deepEqual(conceptPreferencesWrites(budget, baseline), {
    writes: [{ field: 'importMaxMeshEdges', key: 'importMaxMeshEdges', value: 200_000 }],
    error: null,
  });

  const both = withConceptPreferencesImportMaxMeshEdgesText(
    withConceptPreferencesPdfIncludeLayers(draft, true),
    '100000000',
  );
  assert.deepEqual(conceptPreferencesWrites(both, baseline), {
    writes: [
      { field: 'pdfIncludeLayers', key: 'pdfIncludeLayers', value: true },
      { field: 'importMaxMeshEdges', key: 'importMaxMeshEdges', value: 100_000_000 },
    ],
    error: null,
  });
  for (const write of conceptPreferencesWrites(both, baseline).writes) {
    assert.equal(typeof write.key, 'string');
    assert.equal(write.key, write.field);
  }
  const [layersWrite, budgetWrite] = conceptPreferencesWrites(both, baseline).writes;
  assert.equal(typeof layersWrite.value, 'boolean');
  assert.equal(typeof budgetWrite.value, 'number');
  assert.equal(budgetWrite.value, 100_000_000);

  assert.equal(withConceptPreferencesPdfIncludeLayers(draft, false), draft, 'an identical checkbox keeps the draft');
  assert.equal(withConceptPreferencesImportMaxMeshEdgesText(draft, '16000000'), draft);
  assert.equal(withConceptPreferencesPdfIncludeLayers(layers, true), layers);
  for (const invalid of [1, 0, 'true', null, undefined]) {
    assert.equal(withConceptPreferencesPdfIncludeLayers(draft, invalid), draft, `${String(invalid)} is not staged`);
  }
  const trimmed = withConceptPreferencesImportMaxMeshEdgesText(draft, ' 16000000 ');
  assert.equal(conceptPreferencesWrites(trimmed, baseline).writes.length, 0, 'a trimmed equal budget is not written');

  const missing = conceptPreferencesSettingsFrom({});
  const unavailable = conceptPreferencesDraftFrom(missing, TOOLBAR);
  assert.equal(unavailable.pdfIncludeLayers, null);
  assert.equal(unavailable.importMaxMeshEdgesText, null);
  assert.equal(withConceptPreferencesPdfIncludeLayers(unavailable, true), unavailable);
  assert.equal(withConceptPreferencesImportMaxMeshEdgesText(unavailable, '200000'), unavailable);
  assert.deepEqual(conceptPreferencesWrites(unavailable, missing), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(unavailable, missing, TOOLBAR), false);
  assert.deepEqual(
    conceptPreferencesWrites(unavailable, baseline),
    { writes: [], error: null },
    'a known baseline never turns an unavailable draft into a write',
  );
  assert.deepEqual(
    conceptPreferencesWrites(draft, missing),
    { writes: [], error: null },
    'an unavailable baseline never turns a known draft into a write',
  );

  const adopted = withConceptPreferencesSettings(layers, baseline);
  assert.equal(adopted.pdfIncludeLayers, false);
  assert.equal(adopted.importMaxMeshEdgesText, '16000000');
  assert.equal(withConceptPreferencesSettings(draft, baseline), draft);
  const fresh = withConceptPreferencesSettings(
    draft,
    settingsOf({ pdfIncludeLayers: true, importMaxMeshEdges: 99_000_000 }),
  );
  assert.equal(fresh.pdfIncludeLayers, true);
  assert.equal(fresh.importMaxMeshEdgesText, '99000000');
  assert.equal(withConceptPreferencesSettings(draft, missing).pdfIncludeLayers, null);
  assert.equal(withConceptPreferencesSettings(draft, missing).importMaxMeshEdgesText, null);
});

test('an invalid budget text reports a neutral local error, writes nothing and keeps the draft dirty', () => {
  const baseline = settingsOf();
  const draft = draftOf();
  for (const invalid of [
    '', ' ', '99999', '100000001', '150000.5', '-1', '1e5', 'abc', 'NaN', 'Infinity', '100000 segments',
  ]) {
    const staged = withConceptPreferencesImportMaxMeshEdgesText(draft, invalid);
    assert.equal(staged.importMaxMeshEdgesText, invalid, 'the typed text stays in the draft for correction');
    assert.deepEqual(
      conceptPreferencesWrites(staged, baseline),
      { writes: [], error: 'invalid_import_max_mesh_edges' },
      `${JSON.stringify(invalid)} sends no write`,
    );
    assert.equal(conceptPreferencesDraftDirty(staged, baseline, TOOLBAR), true);
  }

  const mixed = withConceptPreferencesImportMaxMeshEdgesText(
    withConceptPreferencesPdfIncludeLayers(draft, true),
    '99999',
  );
  assert.deepEqual(
    conceptPreferencesWrites(mixed, baseline),
    { writes: [], error: 'invalid_import_max_mesh_edges' },
    'an invalid budget blocks the whole plan, including the staged checkbox',
  );
  assert.equal(ioPreferenceWrites(mixed, baseline).error, 'invalid_import_max_mesh_edges');
  assert.deepEqual(ioPreferenceWrites(draft, baseline), { writes: [], error: null });
});

test('the writes reach cad_set_setting with the exact keys and strict read-back', async () => {
  const baseline = settingsOf();
  const draft = draftOf();
  const plan = conceptPreferencesWrites(
    withConceptPreferencesImportMaxMeshEdgesText(
      withConceptPreferencesPdfIncludeLayers(draft, true),
      '200000',
    ),
    baseline,
  );
  assert.equal(plan.error, null);
  assert.equal(plan.writes.length, 2);

  const calls = [];
  for (const write of plan.writes) {
    const result = await writeSetting(async (command, args) => {
      calls.push({ command, args });
      return { accepted: true };
    }, write.key, write.value);
    assert.deepEqual(result, { kind: 'accepted' });
  }
  assert.deepEqual(calls, [
    { command: 'cad_set_setting', args: { key: 'pdfIncludeLayers', value: true } },
    { command: 'cad_set_setting', args: { key: 'importMaxMeshEdges', value: 200000 } },
  ]);
  assert.equal(typeof calls[0].args.value, 'boolean');
  assert.equal(typeof calls[1].args.value, 'number');

  const [layersWrite, budgetWrite] = plan.writes;
  assert.equal(conceptPreferenceWriteVisible({ pdfIncludeLayers: true }, layersWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ importMaxMeshEdges: 200000 }, budgetWrite), true);
  assert.equal(
    conceptPreferenceWriteVisible(
      { pdfIncludeLayers: true, importMaxMeshEdges: 200000 },
      layersWrite,
    ),
    true,
    'another key does not invalidate the written boolean',
  );

  for (const bad of [
    { pdfIncludeLayers: false }, { pdfIncludeLayers: 1 }, { pdfIncludeLayers: 'true' },
    { pdfIncludeLayers: null }, { pdfIncludeLayers: undefined }, { pdf_include_layers: true },
    { uiConfig: { pdfIncludeLayers: true } }, {}, null,
  ]) {
    assert.equal(conceptPreferenceWriteVisible(bad, layersWrite), false, `${JSON.stringify(bad)} is not true`);
  }
  for (const bad of [
    { importMaxMeshEdges: 200_001 }, { importMaxMeshEdges: 199_999 }, { importMaxMeshEdges: 200_000.5 },
    { importMaxMeshEdges: '200000' }, { importMaxMeshEdges: true }, { importMaxMeshEdges: null },
    { import_max_mesh_edges: 200000 }, { uiConfig: { importMaxMeshEdges: 200000 } }, {},
  ]) {
    assert.equal(conceptPreferenceWriteVisible(bad, budgetWrite), false, `${JSON.stringify(bad)} is not 200000`);
  }
});

test('settle waits through the real read, then reports ok, stale or failed without guessing', async () => {
  const baseline = settingsOf();
  const writes = conceptPreferencesWrites(
    withConceptPreferencesImportMaxMeshEdgesText(
      withConceptPreferencesPdfIncludeLayers(draftOf(), true),
      '200000',
    ),
    baseline,
  ).writes;
  assert.equal(writes.length, 2);

  let reads = 0;
  const invoke = async command => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return reads === 2
      ? snapshot()
      : snapshot({ pdfIncludeLayers: true, importMaxMeshEdges: 200_000 });
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.pdfIncludeLayers, true);
  assert.equal(settled.settings.importMaxMeshEdges, 200_000);

  for (const wrong of [
    snapshot({ pdfIncludeLayers: true, importMaxMeshEdges: 16_000_000 }),
    snapshot({ pdfIncludeLayers: false, importMaxMeshEdges: 200_000 }),
    snapshot({ pdfIncludeLayers: 'true', importMaxMeshEdges: 200_000 }),
    snapshot({ pdfIncludeLayers: true, importMaxMeshEdges: '200000' }),
    {},
  ]) {
    const stale = await settleConceptPreferencesSettings(
      async () => wrong,
      writes,
      { attempts: 2, delayMs: 0, sleep: async () => {} },
    );
    assert.equal(stale.kind, 'stale', `${JSON.stringify(wrong)} is not settled`);
  }

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('a failed or refused confirm keeps the staged values; Cancel and X discard them', async () => {
  const baseline = settingsOf();
  const draft = draftOf();
  const staged = withConceptPreferencesImportMaxMeshEdgesText(
    withConceptPreferencesPdfIncludeLayers(draft, true),
    '200000',
  );
  assert.equal(staged.pdfIncludeLayers, true);
  assert.equal(staged.importMaxMeshEdgesText, '200000');
  assert.equal(conceptPreferencesWrites(staged, baseline).writes.length, 2);

  const refused = await writeSetting(async () => ({ accepted: false }), 'pdfIncludeLayers', true);
  assert.equal(refused.kind, 'failed');
  assert.equal(staged.pdfIncludeLayers, true, 'a refused write never clears the staged checkbox');
  assert.equal(staged.importMaxMeshEdgesText, '200000', 'a refused write never clears the staged budget');

  const reopened = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(reopened.pdfIncludeLayers, false, 'a fresh draft reads the unchanged baseline');
  assert.equal(reopened.importMaxMeshEdgesText, '16000000');
  assert.deepEqual(conceptPreferencesWrites(reopened, baseline), { writes: [], error: null });

  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
  assert.match(
    confirm,
    /if \(result\.kind !== 'accepted'\)[\s\S]*?setError\([\s\S]*?\);[\s\S]*?return;/,
    'a refused write returns before closing and keeps the draft',
  );
  assert.match(
    confirm,
    /if \(settled\.kind !== 'ok'\)[\s\S]*?setError\([\s\S]*?\);[\s\S]*?return;/,
    'an unconfirmed or failed read-back returns before closing and keeps the draft',
  );
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/, 'Cancel discards the draft');
  assert.match(dialog, /onClose=\{closeConceptPreferencesDialog\}/, 'the title-bar X discards the draft');
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(chrome, /onClick=\{onClose\}/);
});

test('Reset Workspace keeps the staged file I/O defaults and a fresh Reset clears them', () => {
  const kept = resetConceptWorkspace({
    pdfIncludeLayers: true,
    importMaxMeshEdgesText: '200000',
  });
  assert.equal(kept.pdfIncludeLayers, true);
  assert.equal(kept.importMaxMeshEdgesText, '200000');
  assert.equal(resetConceptWorkspace({ pdfIncludeLayers: true }).importMaxMeshEdgesText, null);
  assert.equal(resetConceptWorkspace({}).pdfIncludeLayers, null);
  assert.equal(resetConceptWorkspace().importMaxMeshEdgesText, null);

  const baseline = settingsOf({ pdfIncludeLayers: true, importMaxMeshEdges: 200_000 });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(withConceptPreferencesSettings(draft, baseline), draft);

  const keep = ioDefaultsKeepFields({
    pdfIncludeLayers: true,
    importMaxMeshEdgesText: '100000000',
  });
  assert.deepEqual(keep, { pdfIncludeLayers: true, importMaxMeshEdgesText: '100000000' });
  assert.deepEqual(ioDefaultsDraftFields(baseline), {
    pdfIncludeLayers: true,
    importMaxMeshEdgesText: '200000',
  });
});
export { BANNED, TOOLBAR, draftOf, en, settingsOf, snapshot, withoutComments, zh };
