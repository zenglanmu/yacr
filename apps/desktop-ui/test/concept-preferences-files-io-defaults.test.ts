// Preferences > Files: the real PDF layer-info checkbox and import edge budget.
//
// `pdfIncludeLayers` (boolean) and `importMaxMeshEdges` (whole segments) are
// real root settings shared with the Options table and the host snapshot. The
// snapshot read is strict: a missing or invalid value is unavailable (`null`),
// never a guessed default. The Files page stages both in the window draft; OK
// writes only changed values and confirms them through the fresh read-back,
// while Cancel/X discard the draft and Reset Workspace keeps the staged values.
// The pure helpers are exercised directly and the React wiring is source-checked
// because these suites run plain Node without a DOM.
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

test('the Files page renders the PDF checkbox and the import budget group', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const exportGroup = await readModule('domains/concept/FilesExportDefaultsGroup.tsx');
  const importGroup = await readModule('domains/concept/FilesImportDefaultsGroup.tsx');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  const defaultsSource = await readModule('domains/concept/preferences-draft-defaults.ts');
  const helperSource = await readModule('domains/concept/preferences-draft-io-defaults.ts');
  const transitionsSource = await readModule('domains/concept/preferences-draft-transitions.ts');
  const draftSource = await readModule('domains/concept/preferences-draft.ts');
  const draftSettingsSource = await readModule('domains/concept/preferences-draft-settings.ts');
  const draftAll = [draftSource, defaultsSource, helperSource, transitionsSource, draftSettingsSource].join('\n');

  assert.match(
    source,
    /import \{\s*REF_PATH_TYPE_CHOICES,\s*\} from '\.\/preferences-draft\.ts';/,
    'the page keeps only the reference path choices import',
  );
  assert.match(
    exportGroup,
    /import \{\s*ACIS_VERSION_CHOICES,\s*DXF_VERSION_CHOICES,\s*PLOT_FORMAT_CHOICES,\s*\} from '\.\/preferences-draft\.ts';/,
    'the export group owns the export-default choices import',
  );
  assert.match(
    importGroup,
    /import \{\s*IMPORT_MAX_MESH_EDGES_MAX,\s*IMPORT_MAX_MESH_EDGES_MIN,\s*\} from '\.\/preferences-draft-io-defaults\.ts';/,
  );
  assert.match(source, /import \{ FilesExportDefaultsGroup \} from '\.\/FilesExportDefaultsGroup\.tsx';/);
  assert.match(source, /import \{ FilesImportDefaultsGroup \} from '\.\/FilesImportDefaultsGroup\.tsx';/);
  assert.doesNotMatch(source, /IMPORT_MAX_MESH_EDGES|PLOT_FORMAT_CHOICES|DXF_VERSION_CHOICES|ACIS_VERSION_CHOICES/);
  assert.match(exportGroup, /concept\.preferences\.files\.export_defaults/);
  assert.match(importGroup, /concept\.preferences\.files\.import_defaults/);

  // The PDF layer checkbox lives in the Export defaults group.
  assert.match(exportGroup, /const pdfLayersAvailable = settingsReady && draft\.pdfIncludeLayers !== null;/);
  assert.match(
    exportGroup,
    /const pdfLayersTitle = pdfLayersAvailable\s*\n\s*\? t\('pdf_options\.reason\.layers_setting'\)\s*\n\s*: unavailable\(t\);/,
  );
  for (const needle of [
    'id="concept-preferences-pdf-include-layers"',
    'htmlFor="concept-preferences-pdf-include-layers"',
    "aria-label={t('pdf_options.option.include_layer_information')}",
    'checked={draft.pdfIncludeLayers === true}',
    'disabled={!pdfLayersAvailable || busy}',
    'onChange={event => onPdfIncludeLayers(event.target.checked)}',
    "{t('pdf_options.option.include_layer_information')}",
    "{t('pdf_options.reason.layers_setting')}",
    "{pdfLayersAvailable && (",
  ]) {
    assert.ok(exportGroup.includes(needle), `the PDF layer control keeps ${needle}`);
  }
  assert.match(source, /readonly onPdfIncludeLayers: \(value: boolean\) => void;/);
  assert.match(exportGroup, /readonly onPdfIncludeLayers: \(value: boolean\) => void;/);

  // The import budget lives in its own Import defaults group after it.
  assert.match(importGroup, /const importMaxMeshEdgesAvailable = settingsReady && draft\.importMaxMeshEdgesText !== null;/);
  assert.match(
    importGroup,
    /const importMaxMeshEdgesTitle = importMaxMeshEdgesAvailable\s*\n\s*\? t\('options\.help\.importMaxMeshEdges'\)\s*\n\s*: unavailable\(t\);/,
  );
  for (const needle of [
    'id="concept-preferences-import-max-mesh-edges"',
    'htmlFor="concept-preferences-import-max-mesh-edges"',
    'type="number"',
    'inputMode="numeric"',
    "aria-label={t('options.field.importMaxMeshEdges')}",
    'min={IMPORT_MAX_MESH_EDGES_MIN}',
    'max={IMPORT_MAX_MESH_EDGES_MAX}',
    'step={1}',
    "value={draft.importMaxMeshEdgesText ?? ''}",
    'disabled={!importMaxMeshEdgesAvailable || busy}',
    "title={importMaxMeshEdgesTitle}",
    'onChange={event => onImportMaxMeshEdgesText(event.target.value)}',
    "{t('options.unit.segments')}",
    "{t('options.field.importMaxMeshEdges')}",
    "{t('options.help.importMaxMeshEdges')}",
    "{importMaxMeshEdgesAvailable && (",
  ]) {
    assert.ok(importGroup.includes(needle), `the import budget control keeps ${needle}`);
  }
  assert.match(source, /readonly onImportMaxMeshEdgesText: \(value: string\) => void;/);
  assert.match(importGroup, /readonly onImportMaxMeshEdgesText: \(value: string\) => void;/);

  const exportMountAt = source.indexOf('<FilesExportDefaultsGroup');
  const importMountAt = source.indexOf('<FilesImportDefaultsGroup');
  const exportAt = exportGroup.indexOf('concept.preferences.files.export_defaults');
  const plotAt = exportGroup.indexOf('id="concept-preferences-plot-format"');
  const dxfAt = exportGroup.indexOf('id="concept-preferences-dxf-version"');
  const acisAt = exportGroup.indexOf('id="concept-preferences-acis-version"');
  const pdfAt = exportGroup.indexOf('id="concept-preferences-pdf-include-layers"');
  const importGroupAt = importGroup.indexOf('concept.preferences.files.import_defaults');
  const importAt = importGroup.indexOf('id="concept-preferences-import-max-mesh-edges"');
  assert.ok(
    exportMountAt > 0 && importMountAt > exportMountAt
      && exportAt > 0 && plotAt > exportAt && dxfAt > plotAt && acisAt > dxfAt && pdfAt > acisAt
      && importGroupAt > 0 && importAt > importGroupAt,
    'the PDF checkbox follows the export selects and the Import defaults group follows it',
  );

  // Existing Files controls and export defaults stay intact.
  assert.match(source, /id="concept-preferences-support-path-input"/);
  assert.match(source, /addConceptSupportPath\(paths, input\)/);
  assert.match(source, /moveSupportPathUp\(paths, index\)/);
  assert.match(source, /moveSupportPathDown\(paths, index\)/);
  assert.match(source, /removeSupportPath\(paths, index\)/);
  assert.match(source, /id="concept-preferences-fonts-dir"/);
  assert.match(source, /const picked = await pickDirectory\(invoke\);/);
  assert.match(source, /onFontsDirOverride\(picked\);/);
  assert.match(source, /FILE_ROWS/);
  assert.match(source, /readOnly[\s\S]{0,40}disabled/);
  assert.match(source, /id="concept-preferences-ref-path-type"/);
  assert.match(exportGroup, /id="concept-preferences-dxf-version"/);
  assert.doesNotMatch(source, /invoke\(\s*['"]cad_|writeSetting\(|cad_set_setting|localStorage|sessionStorage|fetch\(/);
  assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/);
  for (const [name, group] of [['export group', exportGroup], ['import group', importGroup]]) {
    assert.doesNotMatch(
      group,
      /invoke\(|writeSetting\(|cad_set_setting|localStorage|sessionStorage|fetch\(/,
      `${name} has no side channel`,
    );
    assert.doesNotMatch(group, /[\u3400-\u4dbf\u4e00-\u9fff]/);
  }

  assert.match(pageContent, /readonly onPdfIncludeLayers: \(value: boolean\) => void;/);
  assert.match(pageContent, /readonly onImportMaxMeshEdgesText: \(value: string\) => void;/);
  assert.match(pageContent, /onPdfIncludeLayers=\{controls\.onPdfIncludeLayers\}/);
  assert.match(pageContent, /onImportMaxMeshEdgesText=\{controls\.onImportMaxMeshEdgesText\}/);
  assert.match(pageContent, /onPlotFormat=\{controls\.onPlotFormat\}/);
  assert.match(pageContent, /onDxfVersion=\{controls\.onDxfVersion\}/);
  assert.match(pageContent, /onAcisVersion=\{controls\.onAcisVersion\}/);

  assert.match(
    hook,
    /import \{\s*withConceptPreferencesImportMaxMeshEdgesText,\s*withConceptPreferencesPdfIncludeLayers,\s*\} from '\.\/preferences-draft-io-defaults\.ts';/,
  );
  assert.match(hook, /onPdfIncludeLayers: value => setDraft\(current => withConceptPreferencesPdfIncludeLayers\(current, value\)\)/);
  assert.match(hook, /onImportMaxMeshEdgesText: value =>\s*\n\s*setDraft\(current => withConceptPreferencesImportMaxMeshEdgesText\(current, value\)\)/);
  assert.match(hook, /pdfIncludeLayers: null,\s*\n\s*importMaxMeshEdges: null,/);
  assert.match(hook, /invalid_import_max_mesh_edges: 'options\.error\.settings\.invalid_value'/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(?!settings|set_setting)/, 'no new IPC command');
  assert.doesNotMatch(hook, /localStorage|sessionStorage|indexedDB/);

  assert.match(defaultsSource, /export const PDF_INCLUDE_LAYERS_SETTING = 'pdfIncludeLayers';/);
  assert.match(defaultsSource, /export const IMPORT_MAX_MESH_EDGES_SETTING = 'importMaxMeshEdges';/);
  assert.match(helperSource, /snapshot\?\.\[PDF_INCLUDE_LAYERS_SETTING\]/);
  assert.match(helperSource, /snapshot\?\.\[IMPORT_MAX_MESH_EDGES_SETTING\]/);
  assert.match(helperSource, /typeof pdfIncludeLayers === 'boolean' \? pdfIncludeLayers : null/);
  assert.match(helperSource, /IMPORT_FIELDS\.find\(candidate => candidate\.id === IMPORT_MAX_MESH_EDGES_SETTING\)/);
  assert.match(helperSource, /parseIntegerText\(text\)/);
  assert.match(helperSource, /field: PDF_INCLUDE_LAYERS_SETTING,\s*\n\s*key: PDF_INCLUDE_LAYERS_SETTING,\s*\n\s*value: draft\.pdfIncludeLayers,/);
  assert.match(helperSource, /field: IMPORT_MAX_MESH_EDGES_SETTING,\s*\n\s*key: IMPORT_MAX_MESH_EDGES_SETTING,\s*\n\s*value: edges,/);
  assert.match(transitionsSource, /const io = ioPreferenceWrites\(draft, baseline\);/);
  assert.match(transitionsSource, /if \(io\.error !== null\) return \{ writes: \[\], error: io\.error \};/);
  assert.match(transitionsSource, /writes\.push\(\.\.\.io\.writes\);/);
  assert.match(draftAll, /sameIoDefaultsDraftFields\(draft, ioDefaults\)/);
  assert.match(draftAll, /\.\.\.ioDefaults/);
  assert.match(draftAll, /\.\.\.ioDefaultsKeepFields\(keep\)/);
  assert.doesNotMatch(draftAll, /'pdf_include_layers'|'import_max_mesh_edges'/);

  assert.match(settingsSource, /case PDF_INCLUDE_LAYERS_SETTING:/);
  assert.match(settingsSource, /case IMPORT_MAX_MESH_EDGES_SETTING:/);
  assert.match(
    settingsSource,
    /case PDF_INCLUDE_LAYERS_SETTING:\s*\{\s*const value = settings\?\.\[PDF_INCLUDE_LAYERS_SETTING\];\s*return typeof value === 'boolean' && value === write\.value;\s*\}/,
  );
  assert.match(
    settingsSource,
    /case IMPORT_MAX_MESH_EDGES_SETTING:\s*\{\s*const value = settings\?\.\[IMPORT_MAX_MESH_EDGES_SETTING\];\s*return typeof value === 'number' && Number\.isInteger\(value\) && value === write\.value;\s*\}/,
  );
});

test('the old Files settings and export defaults still plan in their documented order beside the new fields', () => {
  const baseline = settingsOf({
    supportFileSearchPaths: ['/opt/a'],
    fontsDir: '/opt/fonts',
    fontsDirOverride: '',
    fontsDirMissing: false,
    refPathType: 'relative',
    plotFormat: 'svg',
    dxfVersion: '2010',
    acisVersion: '7.0',
    pdfIncludeLayers: false,
    importMaxMeshEdges: 16_000_000,
  });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const staged = withConceptPreferencesImportMaxMeshEdgesText(
    withConceptPreferencesPdfIncludeLayers(
      withConceptPreferencesAcisVersion(
        withConceptPreferencesDxfVersion(
          withConceptPreferencesPlotFormat(
            withConceptPreferencesRefPathType(
              withConceptPreferencesFontsDirOverride(
                addConceptPreferencesSupportPath(draft, '/opt/b').draft,
                '/opt/picked',
              ),
              'full',
            ),
            'pdf',
          ),
          '2018',
        ),
        '21.0',
      ),
      true,
    ),
    '200000',
  );
  assert.deepEqual(conceptPreferencesWrites(staged, baseline), {
    writes: [
      { field: 'supportFileSearchPaths', key: 'supportFileSearchPaths', value: ['/opt/a', '/opt/b'] },
      { field: 'fontsDir', key: 'fontsDir', value: '/opt/picked' },
      { field: 'refPathType', key: 'refPathType', value: 'full' },
      { field: 'plotFormat', key: 'plotFormat', value: 'pdf' },
      { field: 'dxfVersion', key: 'dxfVersion', value: '2018' },
      { field: 'acisVersion', key: 'acisVersion', value: '21.0' },
      { field: 'pdfIncludeLayers', key: 'pdfIncludeLayers', value: true },
      { field: 'importMaxMeshEdges', key: 'importMaxMeshEdges', value: 200_000 },
    ],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(staged, baseline, TOOLBAR), true);
});

test('the new copy reuses existing keys and adds only the Import defaults group title', async () => {
  assert.equal(zh['concept.preferences.files.import_defaults'], '导入默认值');
  assert.equal(en['concept.preferences.files.import_defaults'], 'Import defaults');
  for (const key of [
    'pdf_options.option.include_layer_information',
    'pdf_options.reason.layers_setting',
    'options.field.importMaxMeshEdges',
    'options.help.importMaxMeshEdges',
    'options.unit.segments',
    'options.error.settings.invalid_value',
    'concept.preferences.files.import_defaults',
    'concept.preferences.files.export_defaults',
    'concept.preferences.unavailable',
  ]) {
    assert.ok(zh[key] && zh[key].trim().length > 0, `zh-CN ${key} exists`);
    assert.ok(en[key] && en[key].trim().length > 0, `en ${key} exists`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
    const zhSlots = [...zh[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    const enSlots = [...en[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhSlots, enSlots, `${key} uses the same placeholders`);
  }
  assert.deepEqual(Object.keys(zh).sort(), Object.keys(en).sort(), 'catalog key sets match');

  for (const [name, catalog] of [['zh-CN', zh], ['en', en]]) {
    const filesKeys = Object.keys(catalog).filter(
      key => key.startsWith('concept.preferences.files.')
        && /import|pdf|include_layer/i.test(key),
    );
    assert.deepEqual(filesKeys, ['concept.preferences.files.import_defaults'], `${name} adds only the group title`);
    for (const key of Object.keys(catalog)) {
      if (!key.startsWith('concept.preferences.')) continue;
      if (/pdfIncludeLayers|importMaxMeshEdges|pdf_include|import_max|include_layer/i.test(key)) {
        assert.fail(`${name} adds a new Preferences key ${key}`);
      }
    }
  }

  const page = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const exportGroup = await readModule('domains/concept/FilesExportDefaultsGroup.tsx');
  const importGroup = await readModule('domains/concept/FilesImportDefaultsGroup.tsx');
  for (const key of [
    'pdf_options.option.include_layer_information',
    'pdf_options.reason.layers_setting',
  ]) {
    assert.ok(exportGroup.includes(`t('${key}')`), `the export group reuses ${key}`);
  }
  for (const key of [
    'options.field.importMaxMeshEdges',
    'options.help.importMaxMeshEdges',
    'options.unit.segments',
    'concept.preferences.files.import_defaults',
  ]) {
    assert.ok(importGroup.includes(`t('${key}')`), `the import group reuses ${key}`);
  }
  assert.ok(page.includes("t('concept.preferences.unavailable')"), 'the page keeps the neutral unavailable helper');
  assert.match(exportGroup, /import \{ unavailable \} from '\.\/ConceptPreferencesStaticPages\.tsx';/);
  assert.match(importGroup, /import \{ unavailable \} from '\.\/ConceptPreferencesStaticPages\.tsx';/);
});

test('the file I/O modules stay unbranded, pure, one-way, CSS-free and under the ceilings', async () => {
  const helper = await readModule('domains/concept/preferences-draft-io-defaults.ts');
  const defaults = await readModule('domains/concept/preferences-draft-defaults.ts');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const settings = await readModule('domains/concept/preferences-draft-settings.ts');
  const readback = await readModule('domains/concept/preferences-settings.ts');
  const draft = await readModule('domains/concept/preferences-draft.ts');
  const page = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const exportGroup = await readModule('domains/concept/FilesExportDefaultsGroup.tsx');
  const importGroup = await readModule('domains/concept/FilesImportDefaultsGroup.tsx');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const css = await readModule('domains/concept/concept-preferences.css');

  const helperImports = [...helper.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(helperImports)].sort(),
    [
      '../../options/import-fields.ts',
      '../../options/options.ts',
      './preferences-draft-defaults.ts',
    ],
    'the file I/O helper imports only the snapshot type, Options import row and vocabulary',
  );
  assert.ok(!helperImports.includes('./preferences-draft.ts'), 'the helper never reaches back into the draft');

  const helperCode = withoutComments(helper);
  for (const forbidden of [
    'invoke(',
    'writeSetting',
    'readSettings',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'fetch(',
    'cad_set_setting',
    'cad_settings',
    'cad_command',
    'submitCommand',
    'options-tables',
    'react',
  ]) {
    assert.ok(!helperCode.includes(forbidden), `the file I/O helper must not use ${forbidden}`);
  }
  for (const [name, source] of [
    ['defaults', defaults],
    ['transitions', transitions],
    ['draft settings', settings],
  ]) {
    assert.doesNotMatch(
      withoutComments(source),
      /invoke\(|writeSetting|readSettings|localStorage|sessionStorage|indexedDB|fetch\(/,
      `no side channel in ${name}`,
    );
  }
  assert.match(readback, /readSettings\(invoke\)/, 'the read-back helper reads through cad_settings');
  assert.doesNotMatch(
    withoutComments(readback),
    /invoke\(|writeSetting|localStorage|sessionStorage|indexedDB|fetch\(/,
    'the read-back helper has no side channel other than the host read',
  );
  assert.doesNotMatch(css, /pdf-include|import-max|pdfIncludeLayers|importMaxMeshEdges|import_defaults/);

  for (const [name, source] of [
    ['preferences-draft-defaults.ts', defaults],
    ['preferences-draft-io-defaults.ts', helper],
    ['preferences-draft-settings.ts', settings],
    ['preferences-draft-transitions.ts', transitions],
    ['preferences-draft.ts', draft],
    ['preferences-settings.ts', readback],
    ['ConceptPreferencesFilesPage.tsx', page],
    ['FilesExportDefaultsGroup.tsx', exportGroup],
    ['FilesImportDefaultsGroup.tsx', importGroup],
    ['ConceptPreferencesPageContent.tsx', pageContent],
    ['useConceptPreferencesDialog.ts', hook],
  ]) {
    assert.doesNotMatch(withoutComments(source), BANNED, `${name} carries no brand or development wording`);
    assert.ok(source.split('\n').length < 1000, `${name} stays below the code-file ceiling`);
  }
  assert.ok(draft.split('\n').length < 700, 'the draft stays below its split target');
  assert.ok(helper.split('\n').length >= 80, 'the file I/O helper keeps its real responsibilities');

  const settingsTest = await readFile(
    new URL('./concept-preferences-settings.test.ts', import.meta.url),
    'utf8',
  );
  assert.ok(settingsTest.split('\n').length <= 1000, 'the settings suite stays under the code-file ceiling');
});
