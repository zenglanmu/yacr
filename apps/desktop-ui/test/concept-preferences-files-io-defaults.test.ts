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
import { BANNED, TOOLBAR, draftOf, en, settingsOf, snapshot, withoutComments, zh } from "./import-budget.ts";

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
