// Preferences > Files: the real plot-format, DXF-version and ACIS-version
// choices in the Export defaults group.
//
// `plotFormat`, `dxfVersion` and `acisVersion` are closed token sets shared by
// the Options table, the `cad_settings` snapshot field and the
// `cad_set_setting` write key (the same camelCase name in all three). The
// snapshot read is strict: a missing or invalid token is unavailable (`null`),
// never a guessed default. The Files page stages the three selects in the
// window draft; OK writes only a changed token and confirms it through the
// fresh read-back, while Cancel/X discard the draft and Reset Workspace keeps
// the staged tokens. The pure helpers are exercised directly and the React
// wiring is source-checked because these suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  ACIS_VERSION_CHOICES,
  DXF_VERSION_CHOICES,
  PLOT_FORMAT_CHOICES,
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
  ACIS_VERSION_SETTING,
  DXF_VERSION_SETTING,
  PLOT_FORMAT_SETTING,
  isAcisVersion,
  isDxfVersion,
  isPlotFormat,
} from '../src/domains/concept/preferences-draft-defaults.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { writeSetting } from '../src/options/options.ts';
import {
  ACIS_VERSIONS,
  DXF_VERSIONS,
  OPTIONS_FIELDS,
  PLOT_FORMATS,
} from '../src/options/options-tables.ts';
import { BANNED, TOOLBAR, draftOf, en, settingsOf, snapshot, withoutComments, zh } from "./rows-reuse.ts";

test('the Files page renders the three real selects in the Export defaults group', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const group = await readModule('domains/concept/FilesExportDefaultsGroup.tsx');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');
  const defaultsSource = await readModule('domains/concept/preferences-draft-defaults.ts');
  const helperSource = await readModule('domains/concept/preferences-draft-export-defaults.ts');
  const transitionsSource = await readModule('domains/concept/preferences-draft-transitions.ts');
  const draftSource = await readModule('domains/concept/preferences-draft.ts');
  const draftAll = [draftSource, defaultsSource, helperSource, transitionsSource].join('\n');

  assert.match(
    source,
    /import \{\s*REF_PATH_TYPE_CHOICES,\s*\} from '\.\/preferences-draft\.ts';/,
    'the page keeps only the reference path choices import',
  );
  assert.match(source, /import \{ FilesExportDefaultsGroup \} from '\.\/FilesExportDefaultsGroup\.tsx';/);
  assert.match(source, /<FilesExportDefaultsGroup/);
  assert.doesNotMatch(
    source,
    /PLOT_FORMAT_CHOICES|DXF_VERSION_CHOICES|ACIS_VERSION_CHOICES/,
    'the export-default choices moved to the group',
  );
  assert.match(
    group,
    /import \{\s*ACIS_VERSION_CHOICES,\s*DXF_VERSION_CHOICES,\s*PLOT_FORMAT_CHOICES,\s*\} from '\.\/preferences-draft\.ts';/,
    'the export group owns the export-default choices import',
  );
  assert.match(group, /concept\.preferences\.files\.export_defaults/);
  assert.match(group, /const plotFormatAvailable = settingsReady && draft\.plotFormat !== null;/);
  assert.match(group, /const dxfAvailable = settingsReady && draft\.dxfVersion !== null;/);
  assert.match(group, /const acisAvailable = settingsReady && draft\.acisVersion !== null;/);
  assert.match(group, /const plotFormatTitle = plotFormatAvailable\s*\n\s*\? t\('options\.help\.plotFormat'\)\s*\n\s*: unavailable\(t\);/);
  assert.match(group, /const dxfTitle = dxfAvailable\s*\n\s*\? t\('options\.setting\.dxf_version\.help'\)\s*\n\s*: unavailable\(t\);/);
  assert.match(group, /const acisTitle = acisAvailable\s*\n\s*\? t\('options\.setting\.acis_version\.help'\)\s*\n\s*: unavailable\(t\);/);

  for (const [id, field, labelKey, helpKey, choices] of [
    [
      'concept-preferences-plot-format', 'plotFormat',
      'options.field.plotFormat', 'options.help.plotFormat', 'PLOT_FORMAT_CHOICES',
    ],
    [
      'concept-preferences-dxf-version', 'dxfVersion',
      'options.setting.dxf_version.label', 'options.setting.dxf_version.help', 'DXF_VERSION_CHOICES',
    ],
    [
      'concept-preferences-acis-version', 'acisVersion',
      'options.setting.acis_version.label', 'options.setting.acis_version.help', 'ACIS_VERSION_CHOICES',
    ],
  ]) {
    assert.match(group, new RegExp(`id="${id}"`));
    assert.match(group, new RegExp(`htmlFor="${id}"`));
    assert.match(group, new RegExp(`aria-label=\\{t\\('${labelKey.replace(/\./g, '\\.')}'\\)\\}`));
    assert.match(group, new RegExp(`value=\\{draft\\.${field} \\?\\? ''\\}`));
    assert.match(group, new RegExp(`title=\\{${field === 'plotFormat' ? 'plotFormatTitle' : field === 'dxfVersion' ? 'dxfTitle' : 'acisTitle'}\\}`));
    assert.match(group, new RegExp(`onChange=\\{event => on${field[0].toUpperCase()}${field.slice(1)}\\(event\\.target\\.value\\)\\}`));
    assert.match(group, new RegExp(`\\{draft\\.${field} === null && \\(`));
    assert.match(group, new RegExp(`\\{${choices}\\.map\\(choice =>`));
    assert.match(group, new RegExp(`t\\('${helpKey.replace(/\./g, '\\.')}'\\)`));
  }
  assert.match(group, /<option key=\{choice\} value=\{choice\}>\{choice\.toUpperCase\(\)\}<\/option>/);
  assert.match(group, /<option value="" disabled>\{t\('concept\.preferences\.unavailable'\)\}<\/option>/);
  assert.match(group, /disabled=\{!plotFormatAvailable \|\| busy\}/);
  assert.match(group, /disabled=\{!dxfAvailable \|\| busy\}/);
  assert.match(group, /disabled=\{!acisAvailable \|\| busy\}/);
  for (const prop of ['onPlotFormat', 'onDxfVersion', 'onAcisVersion']) {
    assert.match(source, new RegExp(`readonly ${prop}: \\(value: string\\) => void;`));
    assert.match(group, new RegExp(`readonly ${prop}: \\(value: string\\) => void;`));
  }

  const refPathAt = source.indexOf('id="concept-preferences-ref-path-type"');
  const exportMountAt = source.indexOf('<FilesExportDefaultsGroup');
  const exportAt = group.indexOf('concept.preferences.files.export_defaults');
  const plotAt = group.indexOf('id="concept-preferences-plot-format"');
  const dxfAt = group.indexOf('id="concept-preferences-dxf-version"');
  const acisAt = group.indexOf('id="concept-preferences-acis-version"');
  assert.ok(
    refPathAt > 0 && exportMountAt > refPathAt && exportAt > 0
      && plotAt > exportAt && dxfAt > plotAt && acisAt > dxfAt,
    'the Export defaults group follows the reference path type group and orders plot, DXF then ACIS',
  );

  // Existing Files controls and their regression coverage stay intact.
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
  assert.doesNotMatch(source, /invoke\(\s*['"]cad_|writeSetting\(|cad_set_setting|localStorage|sessionStorage|fetch\(/);
  assert.doesNotMatch(source, /[\u3400-\u4dbf\u4e00-\u9fff]/);

  assert.match(pageContent, /readonly onPlotFormat: \(value: string\) => void;/);
  assert.match(pageContent, /readonly onDxfVersion: \(value: string\) => void;/);
  assert.match(pageContent, /readonly onAcisVersion: \(value: string\) => void;/);
  assert.match(pageContent, /onPlotFormat=\{controls\.onPlotFormat\}/);
  assert.match(pageContent, /onDxfVersion=\{controls\.onDxfVersion\}/);
  assert.match(pageContent, /onAcisVersion=\{controls\.onAcisVersion\}/);
  assert.match(hook, /withConceptPreferencesAcisVersion,/);
  assert.match(hook, /withConceptPreferencesDxfVersion,/);
  assert.match(hook, /withConceptPreferencesPlotFormat,/);
  assert.match(hook, /onPlotFormat: value => setDraft\(current => withConceptPreferencesPlotFormat\(current, value\)\)/);
  assert.match(hook, /onDxfVersion: value => setDraft\(current => withConceptPreferencesDxfVersion\(current, value\)\)/);
  assert.match(hook, /onAcisVersion: value => setDraft\(current => withConceptPreferencesAcisVersion\(current, value\)\)/);
  assert.match(hook, /refPathType: null,\s*\n\s*plotFormat: null,\s*\n\s*dxfVersion: null,\s*\n\s*acisVersion: null,/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(?!settings|set_setting)/, 'no new IPC command');
  assert.doesNotMatch(hook, /localStorage|sessionStorage|indexedDB/);

  assert.match(defaultsSource, /export const PLOT_FORMAT_SETTING = 'plotFormat';/);
  assert.match(defaultsSource, /export const DXF_VERSION_SETTING = 'dxfVersion';/);
  assert.match(defaultsSource, /export const ACIS_VERSION_SETTING = 'acisVersion';/);
  assert.match(defaultsSource, /export type ConceptPlotFormat = 'svg' \| 'pdf';/);
  assert.match(defaultsSource, /export type ConceptDxfVersion = '2010' \| '2013' \| '2018';/);
  assert.match(defaultsSource, /export type ConceptAcisVersion = '7\.0' \| '21\.0';/);
  assert.match(defaultsSource, /import \{ ACIS_VERSIONS, DXF_VERSIONS, PLOT_FORMATS \} from '\.\.\/\.\.\/options\/options-tables\.ts';/);
  assert.match(defaultsSource, /PLOT_FORMATS\.filter\(isPlotFormat\)/);
  assert.match(defaultsSource, /DXF_VERSIONS\.filter\(isDxfVersion\)/);
  assert.match(defaultsSource, /ACIS_VERSIONS\.filter\(isAcisVersion\)/);
  assert.match(helperSource, /snapshot\?\.\[PLOT_FORMAT_SETTING\]/);
  assert.match(helperSource, /snapshot\?\.\[DXF_VERSION_SETTING\]/);
  assert.match(helperSource, /snapshot\?\.\[ACIS_VERSION_SETTING\]/);
  assert.match(helperSource, /isPlotFormat\(plotFormat\) \? plotFormat : null/);
  assert.match(helperSource, /isDxfVersion\(dxfVersion\) \? dxfVersion : null/);
  assert.match(helperSource, /isAcisVersion\(acisVersion\) \? acisVersion : null/);
  assert.match(helperSource, /plotFormat: settings\.plotFormat \?\? null,/);
  assert.match(helperSource, /dxfVersion: settings\.dxfVersion \?\? null,/);
  assert.match(helperSource, /acisVersion: settings\.acisVersion \?\? null,/);
  assert.match(helperSource, /plotFormat: keep\.plotFormat \?\? null,/);
  assert.match(helperSource, /dxfVersion: keep\.dxfVersion \?\? null,/);
  assert.match(helperSource, /acisVersion: keep\.acisVersion \?\? null,/);
  assert.match(helperSource, /&& draft\.dxfVersion === fields\.dxfVersion/);
  assert.match(helperSource, /&& draft\.acisVersion === fields\.acisVersion/);
  assert.match(
    helperSource,
    /field: PLOT_FORMAT_SETTING,\s*\n\s*key: PLOT_FORMAT_SETTING,\s*\n\s*value: draft\.plotFormat,/,
  );
  assert.match(
    helperSource,
    /field: DXF_VERSION_SETTING,\s*\n\s*key: DXF_VERSION_SETTING,\s*\n\s*value: draft\.dxfVersion,/,
  );
  assert.match(
    helperSource,
    /field: ACIS_VERSION_SETTING,\s*\n\s*key: ACIS_VERSION_SETTING,\s*\n\s*value: draft\.acisVersion,/,
  );
  assert.match(
    transitionsSource,
    /exportDefaultsPreferenceWrites\(draft, baseline\)\.writes/,
  );
  assert.match(helperSource, /draft\.plotFormat === fields\.plotFormat/);
  assert.match(
    draftAll,
    /sameExportDefaultsDraftFields\(draft, exportDefaults\)/,
  );
  assert.match(draftAll, /\.\.\.exportDefaultsKeepFields\(keep\),/);
  assert.doesNotMatch(draftAll, /'plot_format'|'dxf_version'|'acis_version'/);

  assert.match(settingsSource, /case PLOT_FORMAT_SETTING:/);
  assert.match(settingsSource, /case DXF_VERSION_SETTING:/);
  assert.match(settingsSource, /case ACIS_VERSION_SETTING:/);
  assert.match(settingsSource, /settings\?\.\[PLOT_FORMAT_SETTING\]/);
  assert.match(settingsSource, /settings\?\.\[DXF_VERSION_SETTING\]/);
  assert.match(settingsSource, /settings\?\.\[ACIS_VERSION_SETTING\]/);
  assert.match(settingsSource, /typeof value === 'string' && value === write\.value/);
});

test('the old Files settings still plan in their documented order beside the export defaults', () => {
  const baseline = settingsOf({
    supportFileSearchPaths: ['/opt/a'],
    fontsDir: '/opt/fonts',
    fontsDirOverride: '',
    fontsDirMissing: false,
    refPathType: 'relative',
  });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const staged = withConceptPreferencesPlotFormat(
    withConceptPreferencesRefPathType(
      withConceptPreferencesFontsDirOverride(
        addConceptPreferencesSupportPath(draft, '/opt/b').draft,
        '/opt/picked',
      ),
      'full',
    ),
    'pdf',
  );
  assert.deepEqual(conceptPreferencesWrites(staged, baseline), {
    writes: [
      { field: 'supportFileSearchPaths', key: 'supportFileSearchPaths', value: ['/opt/a', '/opt/b'] },
      { field: 'fontsDir', key: 'fontsDir', value: '/opt/picked' },
      { field: 'refPathType', key: 'refPathType', value: 'full' },
      { field: 'plotFormat', key: 'plotFormat', value: 'pdf' },
    ],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(staged, baseline, TOOLBAR), true);
});

test('the export-default copy reuses the Options keys and adds one group title key', async () => {
  assert.equal(zh['concept.preferences.files.export_defaults'], '导出默认值');
  assert.equal(en['concept.preferences.files.export_defaults'], 'Export defaults');
  for (const key of [
    'options.field.plotFormat',
    'options.help.plotFormat',
    'options.setting.dxf_version.label',
    'options.setting.dxf_version.help',
    'options.setting.acis_version.label',
    'options.setting.acis_version.help',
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
  for (const [name, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of Object.keys(catalog)) {
      if (!key.startsWith('concept.preferences.')) continue;
      if (/plotFormat|dxfVersion|acisVersion|dxf_version|acis_version/i.test(key)) {
        assert.fail(`${name} adds a new Preferences key ${key}`);
      }
    }
  }
  const source = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const group = await readModule('domains/concept/FilesExportDefaultsGroup.tsx');
  for (const key of [
    'options.field.plotFormat',
    'options.help.plotFormat',
    'options.setting.dxf_version.label',
    'options.setting.dxf_version.help',
    'options.setting.acis_version.label',
    'options.setting.acis_version.help',
    'concept.preferences.files.export_defaults',
  ]) {
    assert.ok(group.includes(`t('${key}')`), `the export group reuses ${key}`);
  }
  assert.ok(source.includes("t('concept.preferences.unavailable')"), 'the page keeps the neutral unavailable helper');
  assert.match(group, /import \{ unavailable \} from '\.\/ConceptPreferencesStaticPages\.tsx';/);
  assert.ok(group.includes('unavailable(t)'), 'the export group reuses the shared neutral helper');
});

test('the export-default modules stay unbranded, pure, one-way and under the ceilings', async () => {
  const helper = await readModule('domains/concept/preferences-draft-export-defaults.ts');
  const defaults = await readModule('domains/concept/preferences-draft-defaults.ts');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const settings = await readModule('domains/concept/preferences-draft-settings.ts');
  const readback = await readModule('domains/concept/preferences-settings.ts');
  const draft = await readModule('domains/concept/preferences-draft.ts');
  const page = await readModule('domains/concept/ConceptPreferencesFilesPage.tsx');
  const exportGroup = await readModule('domains/concept/FilesExportDefaultsGroup.tsx');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');

  const helperImports = [...helper.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(helperImports)].sort(),
    ['../../options/options.ts', './preferences-draft-defaults.ts'],
    'the export-default helper imports only the snapshot type and the vocabulary',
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
  ]) {
    assert.ok(!helperCode.includes(forbidden), `the export-default helper must not use ${forbidden}`);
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

  for (const [name, source] of [
    ['preferences-draft-defaults.ts', defaults],
    ['preferences-draft-export-defaults.ts', helper],
    ['preferences-draft-settings.ts', settings],
    ['preferences-draft-transitions.ts', transitions],
    ['preferences-draft.ts', draft],
    ['preferences-settings.ts', readback],
    ['ConceptPreferencesFilesPage.tsx', page],
    ['FilesExportDefaultsGroup.tsx', exportGroup],
    ['ConceptPreferencesPageContent.tsx', pageContent],
    ['useConceptPreferencesDialog.ts', hook],
  ]) {
    assert.doesNotMatch(withoutComments(source), BANNED, `${name} carries no brand or development wording`);
    assert.ok(source.split('\n').length < 1000, `${name} stays below the code-file ceiling`);
  }
  assert.ok(draft.split('\n').length < 700, 'the draft stays below its split target');
  assert.ok(helper.split('\n').length >= 100, 'the export-default helper keeps its real responsibilities');
});
