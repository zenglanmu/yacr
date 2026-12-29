// Split out of `concept-preferences-export-defaults.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { BANNED, TOOLBAR, draftOf, en, settingsOf, snapshot, withoutComments, zh };
