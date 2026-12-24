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

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function snapshot(overrides = {}) {
  return Object.freeze({
    plotFormat: 'svg',
    dxfVersion: '2010',
    acisVersion: '7.0',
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

test('the three export-default rows reuse the Options token lists, keys and labels unchanged', () => {
  assert.deepEqual(PLOT_FORMATS, ['svg', 'pdf']);
  assert.deepEqual(DXF_VERSIONS, ['2010', '2013', '2018']);
  assert.deepEqual(ACIS_VERSIONS, ['7.0', '21.0']);
  assert.equal(PLOT_FORMAT_SETTING, 'plotFormat');
  assert.equal(DXF_VERSION_SETTING, 'dxfVersion');
  assert.equal(ACIS_VERSION_SETTING, 'acisVersion');

  assert.deepEqual(PLOT_FORMAT_CHOICES, PLOT_FORMATS);
  assert.deepEqual(DXF_VERSION_CHOICES, DXF_VERSIONS);
  assert.deepEqual(ACIS_VERSION_CHOICES, ACIS_VERSIONS);

  const plotRows = OPTIONS_FIELDS.filter(field => field.id === 'plotFormat');
  assert.equal(plotRows.length, 1);
  assert.equal(plotRows[0].kind, 'select');
  assert.equal(plotRows[0].wire, 'plotFormat');
  assert.equal(plotRows[0].key, 'plotFormat');
  assert.deepEqual(plotRows[0].choices, PLOT_FORMATS);
  assert.equal(plotRows[0].labelKey, 'options.field.plotFormat');
  assert.equal(plotRows[0].helpKey, 'options.help.plotFormat');

  const dxfRows = OPTIONS_FIELDS.filter(field => field.id === 'dxfVersion');
  assert.equal(dxfRows.length, 1);
  assert.equal(dxfRows[0].kind, 'select');
  assert.equal(dxfRows[0].wire, 'dxfVersion');
  assert.equal(dxfRows[0].key, 'dxfVersion');
  assert.deepEqual(dxfRows[0].choices, DXF_VERSIONS);
  assert.equal(dxfRows[0].labelKey, 'options.setting.dxf_version.label');
  assert.equal(dxfRows[0].helpKey, 'options.setting.dxf_version.help');

  const acisRows = OPTIONS_FIELDS.filter(field => field.id === 'acisVersion');
  assert.equal(acisRows.length, 1);
  assert.equal(acisRows[0].kind, 'select');
  assert.equal(acisRows[0].wire, 'acisVersion');
  assert.equal(acisRows[0].key, 'acisVersion');
  assert.deepEqual(acisRows[0].choices, ACIS_VERSIONS);
  assert.equal(acisRows[0].labelKey, 'options.setting.acis_version.label');
  assert.equal(acisRows[0].helpKey, 'options.setting.acis_version.help');
});

test('the snapshot read is strict for all three closed token sets and never guesses', () => {
  for (const token of PLOT_FORMAT_CHOICES) {
    assert.equal(isPlotFormat(token), true);
    assert.equal(settingsOf({ plotFormat: token }).plotFormat, token);
    assert.equal(typeof settingsOf({ plotFormat: token }).plotFormat, 'string');
  }
  for (const token of DXF_VERSION_CHOICES) {
    assert.equal(isDxfVersion(token), true);
    assert.equal(settingsOf({ dxfVersion: token }).dxfVersion, token);
  }
  for (const token of ACIS_VERSION_CHOICES) {
    assert.equal(isAcisVersion(token), true);
    assert.equal(settingsOf({ acisVersion: token }).acisVersion, token);
  }

  for (const invalid of [
    'SVG', 'Svg', 'pdf ', ' pdf', 'pdf\n', 'SVG\n', '', 'dxf', '2010', '7.0',
    0, 1, true, false, null, undefined, {}, [], ['pdf'],
  ]) {
    assert.equal(isPlotFormat(invalid), false, `${String(invalid)} is not a plot-format token`);
    assert.equal(
      settingsOf({ plotFormat: invalid }).plotFormat,
      null,
      `${String(invalid)} stays unavailable rather than a guessed default`,
    );
  }
  for (const invalid of [
    '2010 ', ' 2010', '2010\n', '2019', '2012', 'r2018', 'svg', '7.0',
    2010, 2013, true, false, null, undefined, {}, [], ['2018'],
  ]) {
    assert.equal(isDxfVersion(invalid), false, `${String(invalid)} is not a DXF-version token`);
    assert.equal(
      settingsOf({ dxfVersion: invalid }).dxfVersion,
      null,
      `${String(invalid)} stays unavailable rather than a guessed default`,
    );
  }
  for (const invalid of [
    '7.0 ', ' 7.0', '7.0\n', '21.0 ', '21', '7', '22.0', 'svg', '2010',
    7, 21, true, false, null, undefined, {}, [], ['21.0'],
  ]) {
    assert.equal(isAcisVersion(invalid), false, `${String(invalid)} is not an ACIS-version token`);
    assert.equal(
      settingsOf({ acisVersion: invalid }).acisVersion,
      null,
      `${String(invalid)} stays unavailable rather than a guessed default`,
    );
  }

  const missing = conceptPreferencesSettingsFrom({});
  assert.equal(missing.plotFormat, null);
  assert.equal(missing.dxfVersion, null);
  assert.equal(missing.acisVersion, null);
  assert.equal(conceptPreferencesSettingsFrom(null).plotFormat, null);
  assert.equal(conceptPreferencesSettingsFrom(null).dxfVersion, null);
  assert.equal(conceptPreferencesSettingsFrom(null).acisVersion, null);
  assert.equal(conceptPreferencesSettingsFrom(undefined).plotFormat, null);

  const snake = conceptPreferencesSettingsFrom({
    plot_format: 'pdf',
    dxf_version: '2018',
    acis_version: '21.0',
  });
  assert.equal(snake.plotFormat, null);
  assert.equal(snake.dxfVersion, null);
  assert.equal(snake.acisVersion, null);
  const nested = conceptPreferencesSettingsFrom({
    uiConfig: { plotFormat: 'pdf', dxfVersion: '2018', acisVersion: '21.0' },
  });
  assert.equal(nested.plotFormat, null);
  assert.equal(nested.dxfVersion, null);
  assert.equal(nested.acisVersion, null);

  // Missing keys on an older host stay unavailable, never the host default.
  const olderHost = conceptPreferencesSettingsFrom({
    supportFileSearchPaths: ['/opt/a'],
    refPathType: 'relative',
    fontsDir: '/opt/fonts',
    fontsDirMissing: false,
  });
  assert.equal(olderHost.plotFormat, null);
  assert.equal(olderHost.dxfVersion, null);
  assert.equal(olderHost.acisVersion, null);
  assert.deepEqual(olderHost.supportPaths, ['/opt/a']);
  assert.equal(olderHost.refPathType, 'relative');
});

test('the draft seeds the real tokens and writes only changed string tokens', () => {
  const baseline = settingsOf();
  const draft = draftOf();
  assert.equal(draft.plotFormat, 'svg');
  assert.equal(draft.dxfVersion, '2010');
  assert.equal(draft.acisVersion, '7.0');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const plot = withConceptPreferencesPlotFormat(draft, 'pdf');
  assert.notEqual(plot, draft);
  assert.equal(plot.plotFormat, 'pdf');
  assert.equal(draft.plotFormat, 'svg', 'staging never mutates the previous draft');
  assert.deepEqual(conceptPreferencesWrites(plot, baseline), {
    writes: [{ field: 'plotFormat', key: 'plotFormat', value: 'pdf' }],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(plot, baseline, TOOLBAR), true);

  const dxf = withConceptPreferencesDxfVersion(draft, '2018');
  assert.deepEqual(conceptPreferencesWrites(dxf, baseline), {
    writes: [{ field: 'dxfVersion', key: 'dxfVersion', value: '2018' }],
    error: null,
  });
  const acis = withConceptPreferencesAcisVersion(draft, '21.0');
  assert.deepEqual(conceptPreferencesWrites(acis, baseline), {
    writes: [{ field: 'acisVersion', key: 'acisVersion', value: '21.0' }],
    error: null,
  });

  const all = withConceptPreferencesAcisVersion(
    withConceptPreferencesDxfVersion(
      withConceptPreferencesPlotFormat(draft, 'pdf'),
      '2018',
    ),
    '21.0',
  );
  assert.deepEqual(conceptPreferencesWrites(all, baseline), {
    writes: [
      { field: 'plotFormat', key: 'plotFormat', value: 'pdf' },
      { field: 'dxfVersion', key: 'dxfVersion', value: '2018' },
      { field: 'acisVersion', key: 'acisVersion', value: '21.0' },
    ],
    error: null,
  });
  for (const write of conceptPreferencesWrites(all, baseline).writes) {
    assert.equal(typeof write.value, 'string');
    assert.equal(typeof write.key, 'string');
    assert.equal(write.key, write.field);
  }

  assert.equal(withConceptPreferencesPlotFormat(draft, 'svg'), draft, 'an identical token keeps the draft');
  assert.equal(withConceptPreferencesDxfVersion(draft, '2010'), draft);
  assert.equal(withConceptPreferencesAcisVersion(draft, '7.0'), draft);
  assert.equal(withConceptPreferencesPlotFormat(plot, 'pdf'), plot);
  for (const invalid of ['PDF', 'svg ', 'svg\n', '', '2010', 0, 1, true, null]) {
    assert.equal(withConceptPreferencesPlotFormat(draft, invalid), draft, `${String(invalid)} is not staged`);
  }
  for (const invalid of ['2010 ', '2019', '', '7.0', 2010, true, null]) {
    assert.equal(withConceptPreferencesDxfVersion(draft, invalid), draft, `${String(invalid)} is not staged`);
  }
  for (const invalid of ['21', '7.0 ', '', '2010', 7, true, null]) {
    assert.equal(withConceptPreferencesAcisVersion(draft, invalid), draft, `${String(invalid)} is not staged`);
  }

  const missing = conceptPreferencesSettingsFrom({});
  const unavailable = conceptPreferencesDraftFrom(missing, TOOLBAR);
  assert.equal(unavailable.plotFormat, null);
  assert.equal(unavailable.dxfVersion, null);
  assert.equal(unavailable.acisVersion, null);
  assert.equal(withConceptPreferencesPlotFormat(unavailable, 'pdf'), unavailable);
  assert.equal(withConceptPreferencesDxfVersion(unavailable, '2018'), unavailable);
  assert.equal(withConceptPreferencesAcisVersion(unavailable, '21.0'), unavailable);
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

  const adopted = withConceptPreferencesSettings(plot, baseline);
  assert.equal(adopted.plotFormat, 'svg');
  assert.equal(withConceptPreferencesSettings(draft, baseline), draft);
  const fresh = withConceptPreferencesSettings(draft, settingsOf({ plotFormat: 'pdf', dxfVersion: '2018', acisVersion: '21.0' }));
  assert.equal(fresh.plotFormat, 'pdf');
  assert.equal(fresh.dxfVersion, '2018');
  assert.equal(fresh.acisVersion, '21.0');
  assert.equal(withConceptPreferencesSettings(draft, missing).plotFormat, null);
});

test('the writes reach cad_set_setting with the exact token keys and strict read-back', async () => {
  const baseline = settingsOf();
  const draft = draftOf();
  const plan = conceptPreferencesWrites(
    withConceptPreferencesAcisVersion(
      withConceptPreferencesDxfVersion(
        withConceptPreferencesPlotFormat(draft, 'pdf'),
        '2018',
      ),
      '21.0',
    ),
    baseline,
  );
  assert.equal(plan.error, null);
  assert.equal(plan.writes.length, 3);

  const calls = [];
  for (const write of plan.writes) {
    const result = await writeSetting(async (command, args) => {
      calls.push({ command, args });
      return { accepted: true };
    }, write.key, write.value);
    assert.deepEqual(result, { kind: 'accepted' });
  }
  assert.deepEqual(calls, [
    { command: 'cad_set_setting', args: { key: 'plotFormat', value: 'pdf' } },
    { command: 'cad_set_setting', args: { key: 'dxfVersion', value: '2018' } },
    { command: 'cad_set_setting', args: { key: 'acisVersion', value: '21.0' } },
  ]);

  const [plotWrite, dxfWrite, acisWrite] = plan.writes;
  assert.equal(conceptPreferenceWriteVisible({ plotFormat: 'pdf' }, plotWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ dxfVersion: '2018' }, dxfWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ acisVersion: '21.0' }, acisWrite), true);

  for (const bad of [
    { plotFormat: 'PDF' }, { plotFormat: 'pdf ' }, { plotFormat: ' pdf' },
    { plotFormat: 'pdf\n' }, { plotFormat: 'svg' }, { plotFormat: 7 },
    { plotFormat: true }, { plotFormat: null }, { plotFormat: undefined },
    { plot_format: 'pdf' }, { uiConfig: { plotFormat: 'pdf' } }, {}, null,
  ]) {
    assert.equal(conceptPreferenceWriteVisible(bad, plotWrite), false, `${JSON.stringify(bad)} is not pdf`);
  }
  for (const bad of [
    { dxfVersion: '2018 ' }, { dxfVersion: ' 2018' }, { dxfVersion: '2018\n' },
    { dxfVersion: '2010' }, { dxfVersion: 2018 }, { dxfVersion: true },
    { dxfVersion: null }, { dxf_version: '2018' }, { uiConfig: { dxfVersion: '2018' } }, {},
  ]) {
    assert.equal(conceptPreferenceWriteVisible(bad, dxfWrite), false, `${JSON.stringify(bad)} is not 2018`);
  }
  for (const bad of [
    { acisVersion: '21.0 ' }, { acisVersion: ' 21.0' }, { acisVersion: '21.0\n' },
    { acisVersion: '7.0' }, { acisVersion: 21 }, { acisVersion: true },
    { acisVersion: null }, { acis_version: '21.0' }, { uiConfig: { acisVersion: '21.0' } }, {},
  ]) {
    assert.equal(conceptPreferenceWriteVisible(bad, acisWrite), false, `${JSON.stringify(bad)} is not 21.0`);
  }
  assert.equal(
    conceptPreferenceWriteVisible(
      { plotFormat: 'pdf', dxfVersion: '2018', acisVersion: '21.0' },
      plotWrite,
    ),
    true,
    'another key does not invalidate the written token',
  );
});

test('settle waits through the real read, then reports ok, stale or failed without guessing', async () => {
  const baseline = settingsOf();
  const writes = conceptPreferencesWrites(
    withConceptPreferencesAcisVersion(
      withConceptPreferencesDxfVersion(
        withConceptPreferencesPlotFormat(draftOf(), 'pdf'),
        '2018',
      ),
      '21.0',
    ),
    baseline,
  ).writes;
  assert.equal(writes.length, 3);

  let reads = 0;
  const invoke = async command => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return reads === 2
      ? snapshot()
      : snapshot({ plotFormat: 'pdf', dxfVersion: '2018', acisVersion: '21.0' });
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.plotFormat, 'pdf');
  assert.equal(settled.settings.dxfVersion, '2018');
  assert.equal(settled.settings.acisVersion, '21.0');

  const stale = await settleConceptPreferencesSettings(
    async () => snapshot({ plotFormat: 'pdf', dxfVersion: '2018', acisVersion: '7.0' }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');
  assert.equal(stale.settings.acisVersion, '7.0');

  const missing = await settleConceptPreferencesSettings(
    async () => ({}),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(missing.kind, 'stale');
  assert.equal(missing.settings.plotFormat, undefined);

  const malformed = await settleConceptPreferencesSettings(
    async () => ({ plotFormat: 'PDF', dxfVersion: '2018', acisVersion: '21.0' }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(malformed.kind, 'stale');

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('a failed or refused confirm keeps the staged tokens; Cancel and X discard them', async () => {
  const baseline = settingsOf();
  const draft = draftOf();
  const staged = withConceptPreferencesPlotFormat(draft, 'pdf');
  assert.equal(staged.plotFormat, 'pdf');
  assert.equal(conceptPreferencesWrites(staged, baseline).writes.length, 1);

  const refused = await writeSetting(async () => ({ accepted: false }), 'plotFormat', 'pdf');
  assert.equal(refused.kind, 'failed');
  assert.equal(staged.plotFormat, 'pdf', 'a refused write never clears the staged value');

  const reopened = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(reopened.plotFormat, 'svg', 'a fresh draft reads the unchanged baseline');
  assert.equal(reopened.dxfVersion, '2010');
  assert.equal(reopened.acisVersion, '7.0');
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

test('Reset Workspace keeps the staged export defaults and a fresh Reset clears them', () => {
  const kept = resetConceptWorkspace({
    plotFormat: 'pdf',
    dxfVersion: '2018',
    acisVersion: '21.0',
  });
  assert.equal(kept.plotFormat, 'pdf');
  assert.equal(kept.dxfVersion, '2018');
  assert.equal(kept.acisVersion, '21.0');
  assert.equal(resetConceptWorkspace({ plotFormat: 'pdf' }).dxfVersion, null);
  assert.equal(resetConceptWorkspace({}).plotFormat, null);
  assert.equal(resetConceptWorkspace().dxfVersion, null);
  assert.equal(resetConceptWorkspace().acisVersion, null);

  const baseline = settingsOf({ plotFormat: 'pdf', dxfVersion: '2018', acisVersion: '21.0' });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(withConceptPreferencesSettings(draft, baseline), draft);
});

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
