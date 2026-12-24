// Preferences > Files export/import defaults split structure (round 207).
//
// ConceptPreferencesFilesPage keeps the named export, the props contract and
// the support-path, fonts, file-location and reference-path groups. The Export
// defaults group (plot format, DXF version, ACIS version and the PDF layer
// checkbox) and the Import defaults group (mesh-edge budget) live in two
// display-only modules. This suite pins the named exports, the props, the
// mount order, the exact import boundary, the no-cycle rule, state ownership,
// DOM markers and the line budgets so the groups cannot grow back into the
// page.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';

const PAGE = 'domains/concept/ConceptPreferencesFilesPage.tsx';
const EXPORT = 'domains/concept/FilesExportDefaultsGroup.tsx';
const IMPORT = 'domains/concept/FilesImportDefaultsGroup.tsx';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|\bpending\b|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;
const CODE_BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function physicalLines(source) {
  return source.endsWith('\n') ? source.slice(0, -1).split('\n').length : source.split('\n').length;
}

function importSet(source) {
  return [...new Set([...source.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]))].sort();
}

function withoutComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function assertOrder(source, needles, label) {
  let last = -1;
  for (const needle of needles) {
    const at = source.indexOf(needle);
    assert.ok(at > last, `${label}: ${needle} comes after the previous control`);
    last = at;
  }
}

function mountBlock(source, tag) {
  const start = source.indexOf(`<${tag}`);
  assert.ok(start >= 0, `${tag} is mounted`);
  const end = source.indexOf('/>', start);
  assert.ok(end > start, `${tag} mount is closed`);
  return source.slice(start, end);
}

const GROUPS = [
  {
    name: 'FilesExportDefaultsGroup',
    file: EXPORT,
    titleKey: 'concept.preferences.files.export_defaults',
    callbacks: [
      ['onPlotFormat', 'string'],
      ['onDxfVersion', 'string'],
      ['onAcisVersion', 'string'],
      ['onPdfIncludeLayers', 'boolean'],
    ],
  },
  {
    name: 'FilesImportDefaultsGroup',
    file: IMPORT,
    titleKey: 'concept.preferences.files.import_defaults',
    callbacks: [
      ['onImportMaxMeshEdgesText', 'string'],
    ],
  },
];

test('the Files page keeps its public entry, props contract and mounts both extracted groups', async () => {
  const page = await readModule(PAGE);
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const sources = {};
  for (const group of GROUPS) sources[group.file] = await readModule(group.file);

  assert.match(page, /export function ConceptPreferencesFilesPage\(/);
  assert.match(pageContent, /import \{ ConceptPreferencesFilesPage \} from '\.\/ConceptPreferencesFilesPage\.tsx';/);
  assert.match(pageContent, /<ConceptPreferencesFilesPage/);
  assert.ok(dialog.includes("<ConceptPreferencesPageContent"), 'the window mounts the page content switch');

  assert.ok(page.includes("import React, { useState } from 'react';"), 'the page keeps its local state import');
  for (const prop of [
    ['onSupportPaths', '(paths: readonly string[]) => void'],
    ['onFontsDirOverride', '(value: string) => void'],
    ['onRefPathType', '(value: string) => void'],
    ['canPick', 'boolean'],
  ]) {
    assert.ok(page.includes(`readonly ${prop[0]}: ${prop[1]};`), `${prop[0]} prop stays in the page`);
  }

  for (const group of GROUPS) {
    const source = sources[group.file];
    assert.ok(page.includes(`import { ${group.name} } from './${group.name}.tsx';`), `${group.name} import`);
    assert.match(source, new RegExp(`export function ${group.name}\\(`), `${group.name} named export`);
    assert.doesNotMatch(page, new RegExp(`export function ${group.name}\\(`), `${group.name} moved out of the page`);
    assert.equal(page.split(`<${group.name}`).length - 1, 1, `${group.name} has one render site`);
    assert.ok(source.includes(`{t('${group.titleKey}')}`), `${group.name} owns its group title`);
    assert.ok(!page.includes(group.titleKey), `${group.name} title moved out of the page`);

    const block = mountBlock(page, group.name);
    for (const [name, kind] of group.callbacks) {
      assert.ok(page.includes(`readonly ${name}: (value: ${kind}) => void;`), `${name} page prop signature`);
      assert.ok(source.includes(`readonly ${name}: (value: ${kind}) => void;`), `${name} group prop signature`);
      assert.match(source, new RegExp(`\\b${name},`), `${name} destructured in the group`);
      assert.ok(block.includes(`${name}={${name}}`), `${name} forwarded to ${group.name}`);
    }
    for (const needle of ['t={t}', 'draft={draft}', 'busy={busy}', 'settingsReady={settingsReady}']) {
      assert.ok(block.includes(needle), `${group.name} receives ${needle}`);
    }
  }

  assertOrder(page, [
    'id="concept-preferences-support-path-input"',
    'id="concept-preferences-fonts-dir"',
    'concept.preferences.files.locations',
    'id="concept-preferences-ref-path-type"',
    '<FilesExportDefaultsGroup',
    '<FilesImportDefaultsGroup',
  ], 'Files page group order');

  // The moved markup and vocabulary no longer live in the page.
  for (const needle of [
    'PLOT_FORMAT_CHOICES',
    'DXF_VERSION_CHOICES',
    'ACIS_VERSION_CHOICES',
    'IMPORT_MAX_MESH_EDGES_MIN',
    'IMPORT_MAX_MESH_EDGES_MAX',
    'concept.preferences.files.export_defaults',
    'concept.preferences.files.import_defaults',
    'id="concept-preferences-plot-format"',
    'id="concept-preferences-dxf-version"',
    'id="concept-preferences-acis-version"',
    'id="concept-preferences-pdf-include-layers"',
    'id="concept-preferences-import-max-mesh-edges"',
  ]) {
    assert.ok(!page.includes(needle), `the page no longer owns ${needle}`);
  }

  // The existing groups and controls stay in the page unchanged.
  for (const needle of [
    'id="concept-preferences-support-path-input"',
    'addConceptSupportPath(paths, input)',
    'moveSupportPathUp(paths, index)',
    'moveSupportPathDown(paths, index)',
    'removeSupportPath(paths, index)',
    'id="concept-preferences-fonts-dir"',
    'const picked = await pickDirectory(invoke);',
    'onFontsDirOverride(picked);',
    'FILE_ROWS',
    'id="concept-preferences-ref-path-type"',
    'REF_PATH_TYPE_CHOICES.map(choice =>',
    'onSupportPaths(result.paths)',
    'onRefPathType(event.target.value)',
  ]) {
    assert.ok(page.includes(needle), `the page keeps ${needle}`);
  }
});

test('the export group keeps its real selects, PDF checkbox and exact control order', async () => {
  const source = await readModule(EXPORT);
  assert.match(source, /export function FilesExportDefaultsGroup\(/);
  assert.match(source, /return \(\s*<section className="concept-preferences__group">/);
  assert.equal(source.split('className="concept-preferences__group"').length - 1, 1, 'one group section');
  assert.ok(source.includes("{t('concept.preferences.files.export_defaults')}"), 'group title');
  assert.doesNotMatch(source, /readOnly/, 'live controls stay editable');
  for (const needle of [
    'readonly t: Translator;',
    'readonly draft: ConceptPreferencesDraft;',
    'readonly busy: boolean;',
    'readonly settingsReady: boolean;',
  ]) {
    assert.ok(source.includes(needle), `the export group keeps ${needle}`);
  }

  const fields = [
    {
      id: 'concept-preferences-plot-format',
      field: 'plotFormat',
      available: 'plotFormatAvailable',
      title: 'plotFormatTitle',
      handler: 'onPlotFormat',
      labelKey: 'options.field.plotFormat',
      helpKey: 'options.help.plotFormat',
      choices: 'PLOT_FORMAT_CHOICES',
    },
    {
      id: 'concept-preferences-dxf-version',
      field: 'dxfVersion',
      available: 'dxfAvailable',
      title: 'dxfTitle',
      handler: 'onDxfVersion',
      labelKey: 'options.setting.dxf_version.label',
      helpKey: 'options.setting.dxf_version.help',
      choices: 'DXF_VERSION_CHOICES',
    },
    {
      id: 'concept-preferences-acis-version',
      field: 'acisVersion',
      available: 'acisAvailable',
      title: 'acisTitle',
      handler: 'onAcisVersion',
      labelKey: 'options.setting.acis_version.label',
      helpKey: 'options.setting.acis_version.help',
      choices: 'ACIS_VERSION_CHOICES',
    },
  ];
  for (const field of fields) {
    assert.ok(source.includes(`const ${field.available} = settingsReady && draft.${field.field} !== null;`), `${field.field} availability`);
    assert.ok(source.includes(`const ${field.title} = ${field.available}`), `${field.field} title`);
    assert.ok(source.includes(`id="${field.id}"`), `${field.field} id`);
    assert.ok(source.includes(`htmlFor="${field.id}"`), `${field.field} label association`);
    assert.ok(source.includes(`aria-label={t('${field.labelKey}')}`), `${field.field} aria label`);
    assert.ok(source.includes(`value={draft.${field.field} ?? ''}`), `${field.field} staged value`);
    assert.ok(source.includes(`disabled={!${field.available} || busy}`), `${field.field} busy disable`);
    assert.ok(source.includes(`title={${field.title}}`), `${field.field} neutral title`);
    assert.ok(
      source.includes(`onChange={event => ${field.handler}(event.target.value)}`),
      `${field.field} staged callback`,
    );
    assert.ok(source.includes(`{draft.${field.field} === null && (`), `${field.field} unavailable option`);
    assert.ok(source.includes(`{${field.choices}.map(choice =>`), `${field.field} choices`);
    assert.ok(source.includes(`t('${field.helpKey}')`), `${field.field} help`);
    assert.ok(
      source.includes(`concept-preferences__label\${${field.available} ? '' : ' concept-preferences__label--disabled'}`),
      `${field.field} disabled label class`,
    );
  }
  for (const needle of [
    '<option key={choice} value={choice}>{choice.toUpperCase()}</option>',
    '<option value="" disabled>{t(\'concept.preferences.unavailable\')}</option>',
  ]) {
    assert.ok(source.includes(needle), `the export selects keep ${needle}`);
  }

  for (const needle of [
    'id="concept-preferences-pdf-include-layers"',
    'htmlFor="concept-preferences-pdf-include-layers"',
    'type="checkbox"',
    "aria-label={t('pdf_options.option.include_layer_information')}",
    'checked={draft.pdfIncludeLayers === true}',
    'disabled={!pdfLayersAvailable || busy}',
    'title={pdfLayersTitle}',
    'onChange={event => onPdfIncludeLayers(event.target.checked)}',
    "{t('pdf_options.option.include_layer_information')}",
    "{t('pdf_options.reason.layers_setting')}",
    "{pdfLayersAvailable && (",
  ]) {
    assert.ok(source.includes(needle), `the PDF layer control keeps ${needle}`);
  }
  assert.ok(
    source.includes("concept-preferences__label${pdfLayersAvailable ? '' : ' concept-preferences__label--disabled'}"),
    'the PDF layer label keeps its disabled class',
  );
  assert.match(
    source,
    /const pdfLayersTitle = pdfLayersAvailable\s*\n\s*\? t\('pdf_options\.reason\.layers_setting'\)\s*\n\s*: unavailable\(t\);/,
  );

  assertOrder(source, [
    "t('concept.preferences.files.export_defaults')",
    'id="concept-preferences-plot-format"',
    'id="concept-preferences-dxf-version"',
    'id="concept-preferences-acis-version"',
    'id="concept-preferences-pdf-include-layers"',
    "t('pdf_options.option.include_layer_information')",
  ], 'Export defaults order');
});

test('the import group keeps its number control, range, unit and exact control order', async () => {
  const source = await readModule(IMPORT);
  assert.match(source, /export function FilesImportDefaultsGroup\(/);
  assert.match(source, /return \(\s*<section className="concept-preferences__group">/);
  assert.equal(source.split('className="concept-preferences__group"').length - 1, 1, 'one group section');
  assert.ok(source.includes("{t('concept.preferences.files.import_defaults')}"), 'group title');
  assert.doesNotMatch(source, /readOnly/, 'live controls stay editable');
  for (const needle of [
    'readonly t: Translator;',
    'readonly draft: ConceptPreferencesDraft;',
    'readonly busy: boolean;',
    'readonly settingsReady: boolean;',
    'readonly onImportMaxMeshEdgesText: (value: string) => void;',
  ]) {
    assert.ok(source.includes(needle), `the import group keeps ${needle}`);
  }
  assert.match(source, /const importMaxMeshEdgesAvailable = settingsReady && draft\.importMaxMeshEdgesText !== null;/);
  assert.match(
    source,
    /const importMaxMeshEdgesTitle = importMaxMeshEdgesAvailable\s*\n\s*\? t\('options\.help\.importMaxMeshEdges'\)\s*\n\s*: unavailable\(t\);/,
  );
  assert.ok(
    source.includes("concept-preferences__label${importMaxMeshEdgesAvailable ? '' : ' concept-preferences__label--disabled'}"),
    'the import label keeps its disabled class',
  );
  for (const needle of [
    'id="concept-preferences-import-max-mesh-edges"',
    'htmlFor="concept-preferences-import-max-mesh-edges"',
    'type="number"',
    'inputMode="numeric"',
    'className="concept-preferences__input concept-preferences__input--wide"',
    "aria-label={t('options.field.importMaxMeshEdges')}",
    'min={IMPORT_MAX_MESH_EDGES_MIN}',
    'max={IMPORT_MAX_MESH_EDGES_MAX}',
    'step={1}',
    "value={draft.importMaxMeshEdgesText ?? ''}",
    'disabled={!importMaxMeshEdgesAvailable || busy}',
    'title={importMaxMeshEdgesTitle}',
    'onChange={event => onImportMaxMeshEdgesText(event.target.value)}',
    "{t('options.field.importMaxMeshEdges')}",
    "{t('options.unit.segments')}",
    "{t('options.help.importMaxMeshEdges')}",
    "{importMaxMeshEdgesAvailable && (",
  ]) {
    assert.ok(source.includes(needle), `the import budget control keeps ${needle}`);
  }

  assertOrder(source, [
    "t('concept.preferences.files.import_defaults')",
    'htmlFor="concept-preferences-import-max-mesh-edges"',
    'concept-preferences__inline',
    'id="concept-preferences-import-max-mesh-edges"',
    'concept-preferences__unit',
    "{t('options.help.importMaxMeshEdges')}",
  ], 'Import defaults order');
});

test('the split modules import only their display boundary and have no cycle back', async () => {
  const page = await readModule(PAGE);
  const expected = {
    [EXPORT]: ['../../i18n.ts', './ConceptPreferencesStaticPages.tsx', './preferences-draft.ts', 'react'],
    [IMPORT]: [
      '../../i18n.ts',
      './ConceptPreferencesStaticPages.tsx',
      './preferences-draft-io-defaults.ts',
      './preferences-draft.ts',
      'react',
    ],
  };
  for (const [file, imports] of Object.entries(expected)) {
    const source = await readModule(file);
    assert.deepEqual(importSet(source), imports, `${file} exact import set`);
    for (const match of source.matchAll(/from ['"](\.[^'"]+)['"]/g)) {
      assert.match(match[1], /\.(ts|tsx)$/, `${file}: explicit ${match[1]}`);
    }
    assert.ok(source.includes("import type { Translator } from '../../i18n.ts';"), `${file}: translator type`);
    assert.ok(source.includes("import type { ConceptPreferencesDraft } from './preferences-draft.ts';"), `${file}: draft type`);
    assert.ok(source.includes("import { unavailable } from './ConceptPreferencesStaticPages.tsx';"), `${file}: shared helper`);
    assert.doesNotMatch(source, /^import ['"]/m, `${file}: no side-effect import`);
    assert.doesNotMatch(source, /from ['"][^'"]*ConceptPreferencesFilesPage[^'"]*['"]/, `${file}: no page import`);
    assert.doesNotMatch(source, /from ['"][^'"]*ConceptPreferencesDialog[^'"]*['"]/, `${file}: no dialog import`);
    assert.doesNotMatch(source, /from ['"][^'"]*Files(?:Export|Import)DefaultsGroup[^'"]*['"]/, `${file}: no sibling import`);
    assert.ok(!source.includes('invoke('), `${file}: no invoke`);
    assert.ok(!source.includes('preferences-dialog'), `${file}: no dialog helper`);
    assert.ok(!source.includes('preferences-draft-transitions'), `${file}: no write plan`);
    assert.ok(!source.includes('preferences-settings'), `${file}: no read-back helper`);
    assert.ok(!source.includes('../host/'), `${file}: no host adapter`);
    assert.ok(!source.includes('shell/'), `${file}: no shell store`);
  }

  for (const file of [
    'domains/concept/ConceptPreferencesStaticPages.tsx',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-io-defaults.ts',
    'i18n.ts',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, /Files(?:Export|Import)DefaultsGroup/, `${file}: no cycle`);
  }
  assert.match(page, /import \{ FilesExportDefaultsGroup \} from '\.\/FilesExportDefaultsGroup\.tsx';/);
  assert.match(page, /import \{ FilesImportDefaultsGroup \} from '\.\/FilesImportDefaultsGroup\.tsx';/);
});

test('the split groups are display-only and the page and views own no new state', async () => {
  const page = await readModule(PAGE);
  const exportGroup = await readModule(EXPORT);
  const importGroup = await readModule(IMPORT);
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const groupsCode = withoutComments([exportGroup, importGroup].join('\n'));
  const pageCode = withoutComments(page);

  assert.doesNotMatch(
    groupsCode,
    /\buse(?:State|Ref|Effect|Reducer|Callback|Memo|LayoutEffect|SyncExternalStore)\b/,
    'the display groups own no hooks',
  );
  for (const forbidden of [
    'useShell',
    'useI18n',
    'invoke(',
    'cad_command',
    'cad_status',
    'cad_set_',
    'writeSetting',
    'readSettings',
    'setDraft(',
    'withConceptPreferences',
    'submitCommand',
    'localStorage',
    'sessionStorage',
    'indexedDB',
    'createPortal',
    'addEventListener',
    'window.',
    'document.',
    'fetch(',
    'Blob',
    'FileReader',
    'navigator.',
    'concept-preferences.css',
    'preferences-dialog',
    'preferences-draft-transitions',
    'preferences-settings',
    '../host/',
    'shell/',
  ]) {
    assert.ok(!groupsCode.includes(forbidden), `the display groups must not contain ${forbidden}`);
  }

  assert.equal((page.match(/\buseState(?:<|\()/g) ?? []).length, 4, 'the page keeps four existing local state owners');
  assert.doesNotMatch(pageCode, /\buse(?:Effect|Ref|Reducer|SyncExternalStore)\b/);
  assert.doesNotMatch(page, /onPlotFormat\(|onDxfVersion\(|onAcisVersion\(|onPdfIncludeLayers\(|onImportMaxMeshEdgesText\(/);
  for (const forbidden of [
    'writeSetting',
    'cad_set_setting',
    'cad_command',
    'localStorage',
    'sessionStorage',
    'fetch(',
    'concept-preferences.css',
  ]) {
    assert.ok(!pageCode.includes(forbidden), `the page must not own ${forbidden}`);
  }

  for (const needle of [
    'const [draft, setDraft] = useState<ConceptPreferencesDraft>',
    'const [busy, setBusy] = useState(false);',
    'writeSetting(invoke, write.key, write.value)',
    'settleConceptPreferencesSettings(invoke, planned.writes)',
  ]) {
    assert.ok(hook.includes(needle), `the dialog state hook stays the owner of ${needle}`);
  }
});

test('the split files stay within the line budget and carry no brand or hardcoded copy', async () => {
  const page = await readModule(PAGE);
  const exportGroup = await readModule(EXPORT);
  const importGroup = await readModule(IMPORT);
  const sources = {
    [PAGE]: page,
    [EXPORT]: exportGroup,
    [IMPORT]: importGroup,
  };

  const pageLines = physicalLines(page);
  assert.ok(pageLines >= 300 && pageLines <= 380, `ConceptPreferencesFilesPage.tsx is ${pageLines} lines`);
  assert.ok(pageLines < 509, 'the page shrank from its pre-split 509 lines');
  const exportLines = physicalLines(exportGroup);
  assert.ok(exportLines >= 100 && exportLines <= 1000, `${EXPORT} is ${exportLines} lines`);
  const importLines = physicalLines(importGroup);
  assert.ok(importLines >= 40 && importLines <= 1000, `${IMPORT} is ${importLines} lines`);

  for (const [file, source] of Object.entries(sources)) {
    const name = file.split('/').pop();
    assert.ok(!/[\u4e00-\u9fff]/.test(source), `${name}: no hardcoded CJK copy`);
    assert.doesNotMatch(source, /SketchUp|Trimble|2026|2027/, `${name}: no brand or year`);
    assert.doesNotMatch(withoutComments(source), CODE_BANNED, `${name}: no brand or development wording`);
    assert.ok(!source.includes("invoke('cad_command'"), `${name}: no direct command invoke`);
    assert.ok(!source.includes('window.confirm'), `${name}: no browser confirm`);
    assert.ok(!source.includes('localStorage'), `${name}: no local persistence`);
    assert.ok(!source.includes('concept-preferences.css'), `${name}: no stylesheet import`);
  }

  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = new Set();
  for (const source of Object.values(sources)) {
    for (const match of source.matchAll(/\bt\('([^']+)'/g)) keys.add(match[1]);
  }
  assert.ok(keys.size > 20, 'the split files render the catalog copy');
  for (const key of keys) {
    assert.match(key, /^(concept\.preferences\.|options\.|pdf_options\.)/, key);
    assert.equal(typeof zh[key], 'string', `zh-CN ${key}`);
    assert.equal(typeof en[key], 'string', `en ${key}`);
    assert.ok(zh[key].trim().length > 0 && en[key].trim().length > 0, key);
  }
  for (const source of Object.values(sources)) {
    assert.doesNotMatch(source, BANNED, 'no development wording in the Files split modules');
  }
});
