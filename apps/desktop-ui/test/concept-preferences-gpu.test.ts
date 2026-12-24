// Preferences > Graphics: the real GPU storage and memory-budget rows.
//
// `gpuStorageDisabled` (boolean) and `gpuBudgetPercent` (whole percent 10..80)
// are real root settings shared with the Options table: the same camelCase
// name is the `cad_settings` snapshot field and the `cad_set_setting` write
// key. The snapshot read is strict and never guesses; the write plan writes
// only changed keys, hides the budget row (and stops validating or writing it)
// while GPU storage is disabled, and the fresh read-back confirms exact values.
// The pure helpers are exercised directly and the React wiring is
// source-checked because these suites run plain Node without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  GPU_BUDGET_PERCENT_MAX,
  GPU_BUDGET_PERCENT_MIN,
  GPU_BUDGET_PERCENT_SETTING,
  GPU_STORAGE_DISABLED_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  gpuBudgetRowVisible,
  parseGpuBudgetPercent,
  resetConceptWorkspace,
  withConceptPreferencesGpuBudgetPercentText,
  withConceptPreferencesGpuStorageDisabled,
  withConceptPreferencesMsaaMode,
  withConceptPreferencesSettings,
  withConceptPreferencesWgpuBackend,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';
import { GPU_FIELDS, fieldVisible } from '../src/options/gpu-fields.ts';
import { OPTIONS_FIELDS } from '../src/options/options-tables.ts';
import { writeSetting } from '../src/options/options.ts';

const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function withoutComments(source) {
  return source
    .replace(/\/\*[\s\S]*?\*\//g, '')
    .replace(/(^|[^:])\/\/[^\n]*/g, '$1');
}

function snapshot(overrides = {}) {
  return Object.freeze({
    wgpu_backend: 'auto',
    msaaMode: '4x',
    gpuStorageDisabled: false,
    gpuBudgetPercent: 50,
    ...overrides,
  });
}

function settingsOf(overrides = {}) {
  return conceptPreferencesSettingsFrom(snapshot(overrides));
}

function draftOf(overrides = {}) {
  return conceptPreferencesDraftFrom(settingsOf(overrides), TOOLBAR);
}

test('the GPU rows reuse the Options keys, range and percent unit unchanged', () => {
  assert.equal(GPU_STORAGE_DISABLED_SETTING, 'gpuStorageDisabled');
  assert.equal(GPU_BUDGET_PERCENT_SETTING, 'gpuBudgetPercent');

  const storageRow = OPTIONS_FIELDS.filter(field => field.id === 'gpuStorageDisabled');
  assert.equal(storageRow.length, 1, 'the Options table keeps its one GPU storage row');
  assert.equal(storageRow[0].kind, 'bool');
  assert.equal(storageRow[0].wire, 'gpuStorageDisabled');
  assert.equal(storageRow[0].key, 'gpuStorageDisabled');
  assert.equal(storageRow[0].labelKey, 'options.field.gpuStorageDisabled');
  assert.equal(storageRow[0].helpKey, 'options.help.gpuStorageDisabled');

  const budgetRow = OPTIONS_FIELDS.filter(field => field.id === 'gpuBudgetPercent');
  assert.equal(budgetRow.length, 1, 'the Options table keeps its one GPU budget row');
  assert.equal(budgetRow[0].kind, 'number');
  assert.equal(budgetRow[0].wire, 'gpuBudgetPercent');
  assert.equal(budgetRow[0].key, 'gpuBudgetPercent');
  assert.equal(budgetRow[0].min, 10);
  assert.equal(budgetRow[0].max, 80);
  assert.equal(budgetRow[0].unitKey, 'options.unit.percent');
  assert.equal(budgetRow[0].labelKey, 'options.field.gpuBudgetPercent');
  assert.equal(budgetRow[0].helpKey, 'options.help.gpuBudgetPercent');
  assert.deepEqual(GPU_FIELDS, [storageRow[0], budgetRow[0]]);

  assert.equal(GPU_BUDGET_PERCENT_MIN, budgetRow[0].min, 'the draft range comes from the Options row');
  assert.equal(GPU_BUDGET_PERCENT_MAX, budgetRow[0].max, 'the draft range comes from the Options row');
  assert.equal(OPTIONS_FIELDS.some(field => field.id === 'gpuBudgetPercent'), true);
});

test('the GPU storage snapshot read is strict and never guesses a boolean', () => {
  assert.equal(conceptPreferencesSettingsFrom({ gpuStorageDisabled: true }).gpuStorageDisabled, true);
  assert.equal(conceptPreferencesSettingsFrom({ gpuStorageDisabled: false }).gpuStorageDisabled, false);
  for (const invalid of [
    0, 1, 'true', 'false', 'true ', '', null, undefined, {}, [], [true],
  ]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ gpuStorageDisabled: invalid }).gpuStorageDisabled,
      null,
      `${String(invalid)} is not a reported boolean`,
    );
  }
  assert.equal(
    conceptPreferencesSettingsFrom({}).gpuStorageDisabled,
    null,
    'a missing key is unavailable, never the host default',
  );
  assert.equal(conceptPreferencesSettingsFrom(null).gpuStorageDisabled, null);
  assert.equal(
    conceptPreferencesSettingsFrom({ uiConfig: { gpuStorageDisabled: true } }).gpuStorageDisabled,
    null,
    'only the root cad_settings field is read',
  );
});

test('the GPU memory budget snapshot read is a strict integer in the Options 10..80 range', () => {
  for (const value of [10, 11, 50, 79, 80]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ gpuBudgetPercent: value }).gpuBudgetPercent,
      value,
      `${value} is a reported budget`,
    );
  }
  for (const invalid of [
    9, 81, -1, 0, 10.5, 50.25, '50', '50 ', true, false, null, undefined, {}, [], NaN, Infinity,
  ]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ gpuBudgetPercent: invalid }).gpuBudgetPercent,
      null,
      `${String(invalid)} is not a reported whole-percent budget`,
    );
  }
  assert.equal(
    conceptPreferencesSettingsFrom({}).gpuBudgetPercent,
    null,
    'a missing key is unavailable, never 50 or 80',
  );
  assert.equal(conceptPreferencesSettingsFrom(null).gpuBudgetPercent, null);
  assert.equal(
    conceptPreferencesSettingsFrom({ uiConfig: { gpuBudgetPercent: 50 } }).gpuBudgetPercent,
    null,
    'only the root cad_settings field is read',
  );
});

test('the budget text parser accepts trimmed whole percents 10..80 only', () => {
  assert.equal(parseGpuBudgetPercent('10'), 10);
  assert.equal(parseGpuBudgetPercent('80'), 80);
  assert.equal(parseGpuBudgetPercent('50'), 50);
  assert.equal(parseGpuBudgetPercent(' 50 '), 50);
  assert.equal(parseGpuBudgetPercent('050'), 50);
  for (const invalid of [
    '', ' ', '9', '81', '0', '-1', '10.5', '50.0', '+50', '1e2', 'abc', 'NaN', 'Infinity', '50%', '0x32',
  ]) {
    assert.equal(
      parseGpuBudgetPercent(invalid),
      null,
      `${JSON.stringify(invalid)} is refused`,
    );
  }
});

test('the draft seeds the real GPU values and writes only changed keys with real types', () => {
  const baseline = settingsOf({ gpuStorageDisabled: false, gpuBudgetPercent: 50 });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.gpuStorageDisabled, false);
  assert.equal(draft.gpuBudgetPercentText, '50');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const stored = withConceptPreferencesGpuStorageDisabled(draft, true);
  assert.notEqual(stored, draft);
  assert.equal(draft.gpuStorageDisabled, false, 'staging never mutates the previous draft');
  assert.equal(stored.gpuStorageDisabled, true);
  assert.deepEqual(conceptPreferencesWrites(stored, baseline), {
    writes: [{ field: 'gpuStorageDisabled', key: 'gpuStorageDisabled', value: true }],
    error: null,
  });
  assert.equal(typeof conceptPreferencesWrites(stored, baseline).writes[0].value, 'boolean');
  assert.equal(conceptPreferencesDraftDirty(stored, baseline, TOOLBAR), true);

  const budgeted = withConceptPreferencesGpuBudgetPercentText(draft, '65');
  assert.notEqual(budgeted, draft);
  assert.equal(draft.gpuBudgetPercentText, '50');
  assert.equal(budgeted.gpuBudgetPercentText, '65');
  assert.deepEqual(conceptPreferencesWrites(budgeted, baseline), {
    writes: [{ field: 'gpuBudgetPercent', key: 'gpuBudgetPercent', value: 65 }],
    error: null,
  });
  assert.equal(typeof conceptPreferencesWrites(budgeted, baseline).writes[0].value, 'number');
  assert.equal(Number.isInteger(conceptPreferencesWrites(budgeted, baseline).writes[0].value), true);
  assert.equal(conceptPreferencesDraftDirty(budgeted, baseline, TOOLBAR), true);

  assert.equal(withConceptPreferencesGpuStorageDisabled(draft, false), draft, 'an identical boolean keeps the draft');
  assert.equal(withConceptPreferencesGpuBudgetPercentText(draft, '50'), draft, 'an identical text keeps the draft');
  assert.equal(withConceptPreferencesGpuBudgetPercentText(draft, ' 50 ').gpuBudgetPercentText, ' 50 ');
  assert.deepEqual(
    conceptPreferencesWrites(withConceptPreferencesGpuBudgetPercentText(draft, ' 50 '), baseline),
    { writes: [], error: null },
    'a value equal after the shared integer parse is not written',
  );
  assert.deepEqual(
    conceptPreferencesWrites(withConceptPreferencesGpuBudgetPercentText(draft, '50'), baseline),
    { writes: [], error: null },
  );
});

test('an invalid budget text reports a neutral local error, writes nothing and keeps the draft dirty', () => {
  const baseline = settingsOf({ gpuStorageDisabled: false, gpuBudgetPercent: 50 });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  for (const invalid of ['', ' ', '9', '81', '10.5', '-1', '1e2', 'abc', 'NaN', 'Infinity', '50%']) {
    const staged = withConceptPreferencesGpuBudgetPercentText(draft, invalid);
    assert.equal(staged.gpuBudgetPercentText, invalid, 'the typed text stays in the draft for correction');
    assert.deepEqual(
      conceptPreferencesWrites(staged, baseline),
      { writes: [], error: 'invalid_gpu_budget_percent' },
      `${JSON.stringify(invalid)} sends no write`,
    );
    assert.equal(conceptPreferencesDraftDirty(staged, baseline, TOOLBAR), true);
  }
});

test('a missing or invalid snapshot value stays unavailable and is never edited or written', () => {
  const baseline = settingsOf({ gpuStorageDisabled: undefined, gpuBudgetPercent: undefined });
  assert.equal(baseline.gpuStorageDisabled, null);
  assert.equal(baseline.gpuBudgetPercent, null);
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.gpuStorageDisabled, null);
  assert.equal(draft.gpuBudgetPercentText, null);
  assert.equal(withConceptPreferencesGpuStorageDisabled(draft, true), draft);
  assert.equal(withConceptPreferencesGpuBudgetPercentText(draft, '65'), draft);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const knownBaseline = settingsOf();
  assert.deepEqual(
    conceptPreferencesWrites(draft, knownBaseline),
    { writes: [], error: null },
    'a known baseline never turns an unavailable draft into a write',
  );
  assert.deepEqual(
    conceptPreferencesWrites(draftOf(), baseline),
    { writes: [], error: null },
    'an unavailable baseline never turns a known draft into a write',
  );
});

test('the budget row visibility stays the Options fieldVisible rule', () => {
  const row = GPU_FIELDS.find(field => field.id === 'gpuBudgetPercent');
  assert.ok(row);
  for (const disabled of [true, false, null, undefined]) {
    const draft = { gpuStorageDisabled: disabled };
    assert.equal(gpuBudgetRowVisible(draft), fieldVisible(row, draft), `${String(disabled)} follows fieldVisible`);
  }
  assert.equal(gpuBudgetRowVisible({ gpuStorageDisabled: true }), false);
  assert.equal(gpuBudgetRowVisible({ gpuStorageDisabled: false }), true);
  assert.equal(gpuBudgetRowVisible({ gpuStorageDisabled: null }), true);
  assert.equal(gpuBudgetRowVisible({}), true);
  assert.equal(gpuBudgetRowVisible(null), true);
  assert.equal(fieldVisible(row, { gpuStorageDisabled: true }), false, 'the Options rule itself is unchanged');
});

test('disabling GPU storage hides the budget row, so its text is neither validated nor written', () => {
  const baseline = settingsOf({ gpuStorageDisabled: false, gpuBudgetPercent: 50 });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const hidden = withConceptPreferencesGpuStorageDisabled(
    withConceptPreferencesGpuBudgetPercentText(draft, '65'),
    true,
  );
  assert.deepEqual(
    conceptPreferencesWrites(hidden, baseline),
    {
      writes: [{ field: 'gpuStorageDisabled', key: 'gpuStorageDisabled', value: true }],
      error: null,
    },
    'the visible switch is written; the hidden budget is not',
  );

  const invalidHidden = withConceptPreferencesGpuStorageDisabled(
    withConceptPreferencesGpuBudgetPercentText(draft, 'abc'),
    true,
  );
  assert.deepEqual(
    conceptPreferencesWrites(invalidHidden, baseline),
    {
      writes: [{ field: 'gpuStorageDisabled', key: 'gpuStorageDisabled', value: true }],
      error: null,
    },
    'the hidden invalid budget text is not validated',
  );

  const alreadyDisabled = settingsOf({ gpuStorageDisabled: true, gpuBudgetPercent: 50 });
  const disabledDraft = conceptPreferencesDraftFrom(alreadyDisabled, TOOLBAR);
  const hiddenEdit = withConceptPreferencesGpuBudgetPercentText(disabledDraft, '70');
  assert.deepEqual(conceptPreferencesWrites(hiddenEdit, alreadyDisabled), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(hiddenEdit, alreadyDisabled, TOOLBAR), false);
});

test('re-enabling GPU storage writes the switch before a changed budget', () => {
  const baseline = settingsOf({ gpuStorageDisabled: true, gpuBudgetPercent: 50 });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const staged = withConceptPreferencesGpuBudgetPercentText(
    withConceptPreferencesGpuStorageDisabled(draft, false),
    '65',
  );
  assert.deepEqual(conceptPreferencesWrites(staged, baseline), {
    writes: [
      { field: 'gpuStorageDisabled', key: 'gpuStorageDisabled', value: false },
      { field: 'gpuBudgetPercent', key: 'gpuBudgetPercent', value: 65 },
    ],
    error: null,
  });
});

test('the write reaches cad_set_setting with the real bool/int values and confirms exact read-back', async () => {
  const baseline = settingsOf({ gpuStorageDisabled: false, gpuBudgetPercent: 50 });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const storagePlan = conceptPreferencesWrites(
    withConceptPreferencesGpuStorageDisabled(draft, true),
    baseline,
  );
  assert.equal(storagePlan.error, null);
  assert.equal(storagePlan.writes.length, 1);
  const storageWrite = storagePlan.writes[0];
  assert.equal(storageWrite.field, 'gpuStorageDisabled');
  assert.equal(storageWrite.key, 'gpuStorageDisabled');
  assert.equal(storageWrite.value, true);
  assert.equal(typeof storageWrite.value, 'boolean');

  const calls = [];
  const result = await writeSetting(async (command, args) => {
    calls.push({ command, args });
    return { accepted: true };
  }, storageWrite.key, storageWrite.value);
  assert.deepEqual(result, { kind: 'accepted' });
  assert.deepEqual(calls, [
    { command: 'cad_set_setting', args: { key: 'gpuStorageDisabled', value: true } },
  ]);

  assert.equal(conceptPreferenceWriteVisible({ gpuStorageDisabled: true }, storageWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ gpuStorageDisabled: false }, storageWrite), false);
  for (const bad of [
    { gpuStorageDisabled: 1 },
    { gpuStorageDisabled: 0 },
    { gpuStorageDisabled: 'true' },
    { gpuStorageDisabled: null },
    { gpuStorageDisabled: undefined },
    { gpu_storage_disabled: true },
    { uiConfig: { gpuStorageDisabled: true } },
    {},
    null,
  ]) {
    assert.equal(
      conceptPreferenceWriteVisible(bad, storageWrite),
      false,
      `${JSON.stringify(bad)} is not the written boolean`,
    );
  }
  assert.equal(
    conceptPreferenceWriteVisible({ gpuStorageDisabled: true, gpuBudgetPercent: 50 }, storageWrite),
    true,
    'another key does not invalidate the written boolean',
  );

  const budgetPlan = conceptPreferencesWrites(
    withConceptPreferencesGpuBudgetPercentText(draft, '65'),
    baseline,
  );
  assert.equal(budgetPlan.error, null);
  assert.equal(budgetPlan.writes.length, 1);
  const budgetWrite = budgetPlan.writes[0];
  assert.equal(budgetWrite.field, 'gpuBudgetPercent');
  assert.equal(budgetWrite.key, 'gpuBudgetPercent');
  assert.equal(budgetWrite.value, 65);
  assert.equal(typeof budgetWrite.value, 'number');

  assert.equal(conceptPreferenceWriteVisible({ gpuBudgetPercent: 65 }, budgetWrite), true);
  for (const bad of [
    { gpuBudgetPercent: 50 },
    { gpuBudgetPercent: 64 },
    { gpuBudgetPercent: 66 },
    { gpuBudgetPercent: 65.5 },
    { gpuBudgetPercent: '65' },
    { gpuBudgetPercent: ' 65 ' },
    { gpuBudgetPercent: true },
    { gpuBudgetPercent: null },
    { gpuBudgetPercent: undefined },
    { gpu_budget_percent: 65 },
    { uiConfig: { gpuBudgetPercent: 65 } },
    {},
    null,
  ]) {
    assert.equal(
      conceptPreferenceWriteVisible(bad, budgetWrite),
      false,
      `${JSON.stringify(bad)} is not the written integer`,
    );
  }
});

test('settle waits through the real read, then reports ok, stale or failed without guessing', async () => {
  const baseline = settingsOf({ gpuStorageDisabled: false, gpuBudgetPercent: 50 });
  const writes = conceptPreferencesWrites(
    withConceptPreferencesGpuBudgetPercentText(
      withConceptPreferencesGpuStorageDisabled(
        conceptPreferencesDraftFrom(baseline, TOOLBAR),
        true,
      ),
      '65',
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
      ? { gpuStorageDisabled: true, gpuBudgetPercent: 50 }
      : { gpuStorageDisabled: true, gpuBudgetPercent: 65 };
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.gpuStorageDisabled, true);
  assert.equal(settled.settings.gpuBudgetPercent, 65);

  const stale = await settleConceptPreferencesSettings(
    async () => ({ gpuStorageDisabled: true, gpuBudgetPercent: 50 }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');
  assert.equal(stale.settings.gpuBudgetPercent, 50);

  const missing = await settleConceptPreferencesSettings(
    async () => ({}),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(missing.kind, 'stale');
  assert.equal(missing.settings.gpuStorageDisabled, undefined);

  const malformed = await settleConceptPreferencesSettings(
    async () => ({ gpuStorageDisabled: 'true', gpuBudgetPercent: '65' }),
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

test('the GPU writes coexist with the unchanged graphics backend and MSAA writes', () => {
  const baseline = settingsOf({
    wgpu_backend: 'auto',
    msaaMode: '4x',
    gpuStorageDisabled: true,
    gpuBudgetPercent: 50,
  });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const staged = withConceptPreferencesGpuBudgetPercentText(
    withConceptPreferencesGpuStorageDisabled(
      withConceptPreferencesMsaaMode(
        withConceptPreferencesWgpuBackend(draft, 'vulkan'),
        'off',
      ),
      false,
    ),
    '65',
  );
  assert.deepEqual(conceptPreferencesWrites(staged, baseline), {
    writes: [
      { field: 'wgpu_backend', key: 'wgpu_backend', value: 'vulkan' },
      { field: 'msaaMode', key: 'msaaMode', value: 'off' },
      { field: 'gpuStorageDisabled', key: 'gpuStorageDisabled', value: false },
      { field: 'gpuBudgetPercent', key: 'gpuBudgetPercent', value: 65 },
    ],
    error: null,
  });
});

test('a failed or refused confirm keeps the staged GPU values; Cancel and X discard them', async () => {
  const baseline = settingsOf({ gpuStorageDisabled: false, gpuBudgetPercent: 50 });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const staged = withConceptPreferencesGpuBudgetPercentText(
    withConceptPreferencesGpuStorageDisabled(draft, true),
    '65',
  );
  assert.equal(staged.gpuStorageDisabled, true);
  assert.equal(staged.gpuBudgetPercentText, '65');
  assert.equal(conceptPreferencesWrites(staged, baseline).writes.length, 2);

  const refused = await writeSetting(async () => ({ accepted: false }), 'gpuBudgetPercent', 65);
  assert.equal(refused.kind, 'failed');
  assert.equal(staged.gpuBudgetPercentText, '65', 'a refused write never clears the staged value');

  const reopened = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(reopened.gpuStorageDisabled, false);
  assert.equal(reopened.gpuBudgetPercentText, '50', 'a fresh draft reads the unchanged baseline');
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

test('Reset Workspace keeps the staged GPU fields and read-back adoption follows them', () => {
  assert.equal(resetConceptWorkspace({ gpuStorageDisabled: true }).gpuStorageDisabled, true);
  assert.equal(resetConceptWorkspace({ gpuBudgetPercentText: '65' }).gpuBudgetPercentText, '65');
  const both = resetConceptWorkspace({ gpuStorageDisabled: true, gpuBudgetPercentText: '65' });
  assert.equal(both.gpuStorageDisabled, true);
  assert.equal(both.gpuBudgetPercentText, '65');
  assert.equal(resetConceptWorkspace({}).gpuStorageDisabled, null);
  assert.equal(resetConceptWorkspace({}).gpuBudgetPercentText, null);

  const baseline = settingsOf({ gpuStorageDisabled: false, gpuBudgetPercent: 50 });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(withConceptPreferencesSettings(draft, baseline), draft);
  const adopted = withConceptPreferencesSettings(
    draft,
    settingsOf({ gpuStorageDisabled: true, gpuBudgetPercent: 65 }),
  );
  assert.notEqual(adopted, draft);
  assert.equal(adopted.gpuStorageDisabled, true);
  assert.equal(adopted.gpuBudgetPercentText, '65');
  const unavailable = withConceptPreferencesSettings(draft, conceptPreferencesSettingsFrom({}));
  assert.equal(unavailable.gpuStorageDisabled, null);
  assert.equal(unavailable.gpuBudgetPercentText, null);
});

test('the Graphics page renders the real GPU rows after MSAA and before the disabled reference controls', async () => {
  const page = await readModule('domains/concept/ConceptPreferencesGraphicsPage.tsx');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const defaults = await readModule('domains/concept/preferences-draft-defaults.ts');
  const gpuSource = await readModule('domains/concept/preferences-draft-gpu.ts');
  const transitions = await readModule('domains/concept/preferences-draft-transitions.ts');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');

  assert.match(page, /import \{\s*GPU_BUDGET_PERCENT_MAX,\s*GPU_BUDGET_PERCENT_MIN,\s*MSAA_MODE_CHOICES,\s*WGPU_BACKEND_CHOICES,\s*gpuBudgetRowVisible,\s*\} from '\.\/preferences-draft\.ts';/);
  assert.match(page, /t\('options\.tab\.display'\)/);
  assert.match(page, /const gpuStorageAvailable = settingsReady && draft\.gpuStorageDisabled !== null;/);
  assert.match(
    page,
    /const gpuStorageTitle = gpuStorageAvailable\s*\n\s*\? t\('options\.help\.gpuStorageDisabled'\)\s*\n\s*: unavailable\(t\);/,
  );
  assert.match(page, /const gpuBudgetVisible = gpuBudgetRowVisible\(draft\);/);
  assert.match(page, /const gpuBudgetAvailable = settingsReady && draft\.gpuBudgetPercentText !== null;/);
  assert.match(
    page,
    /const gpuBudgetTitle = gpuBudgetAvailable\s*\n\s*\? t\('options\.help\.gpuBudgetPercent'\)\s*\n\s*: unavailable\(t\);/,
  );

  assert.match(page, /id="concept-preferences-gpu-storage-disabled"/);
  assert.match(page, /htmlFor="concept-preferences-gpu-storage-disabled"/);
  assert.match(page, /checked=\{draft\.gpuStorageDisabled === true\}/);
  assert.match(page, /disabled=\{!gpuStorageAvailable \|\| busy\}/);
  assert.match(page, /title=\{gpuStorageTitle\}/);
  assert.match(page, /onChange=\{event => onGpuStorageDisabled\(event\.target\.checked\)\}/);
  assert.match(page, /\{t\('options\.field\.gpuStorageDisabled'\)\}/);
  assert.match(page, /\{gpuStorageAvailable && \(\s*\n\s*<p className="concept-preferences__hint">\{t\('options\.help\.gpuStorageDisabled'\)\}<\/p>/);

  assert.match(page, /\{gpuBudgetVisible && \(/);
  assert.match(page, /id="concept-preferences-gpu-budget-percent"/);
  assert.match(page, /htmlFor="concept-preferences-gpu-budget-percent"/);
  assert.match(page, /aria-label=\{t\('options\.field\.gpuBudgetPercent'\)\}/);
  assert.match(page, /min=\{GPU_BUDGET_PERCENT_MIN\}/);
  assert.match(page, /max=\{GPU_BUDGET_PERCENT_MAX\}/);
  assert.match(page, /step=\{1\}/);
  assert.match(page, /value=\{draft\.gpuBudgetPercentText \?\? ''\}/);
  assert.match(page, /disabled=\{!gpuBudgetAvailable \|\| busy\}/);
  assert.match(page, /title=\{gpuBudgetTitle\}/);
  assert.match(page, /onChange=\{event => onGpuBudgetPercentText\(event\.target\.value\)\}/);
  assert.match(page, /<span className="concept-preferences__unit">\{t\('options\.unit\.percent'\)\}<\/span>/);
  assert.match(page, /\{gpuBudgetVisible && gpuBudgetAvailable && \(\s*\n\s*<p className="concept-preferences__hint">\{t\('options\.help\.gpuBudgetPercent'\)\}<\/p>/);
  assert.match(page, /readonly onGpuStorageDisabled: \(value: boolean\) => void;/);
  assert.match(page, /readonly onGpuBudgetPercentText: \(value: string\) => void;/);

  const msaaAt = page.indexOf('id="concept-preferences-graphics-msaa"');
  const storageAt = page.indexOf('id="concept-preferences-gpu-storage-disabled"');
  const budgetAt = page.indexOf('id="concept-preferences-gpu-budget-percent"');
  const fastAt = page.indexOf('id="concept-preferences-fast-feedback"');
  const selectionAt = page.indexOf('concept.preferences.graphics.gpu_selection');
  assert.ok(
    msaaAt > 0 && storageAt > msaaAt && budgetAt > storageAt && fastAt > budgetAt && selectionAt > fastAt,
    'the GPU rows sit after MSAA and before the disabled reference controls',
  );

  // The other real graphics controls and disabled reference rows stay.
  assert.match(page, /id="concept-preferences-graphics-backend"/);
  assert.match(page, /id="concept-preferences-graphics-msaa"/);
  assert.match(page, /id="concept-preferences-max-texture" labelKey="concept\.preferences\.graphics\.max_texture"/);
  assert.match(page, /id="concept-preferences-engine-new" labelKey="concept\.preferences\.graphics\.engine_new"/);
  assert.match(page, /id="concept-preferences-metalness" labelKey="concept\.preferences\.graphics\.metalness"/);
  assert.match(page, /role="listbox"/);
  assert.ok(!page.includes('onFastFeedback') && !page.includes('onMaxTexture'));
  assert.ok(!page.includes('onEngine') && !page.includes('onGpuSelection') && !page.includes('onGpuEngine'));
  const pageCode = withoutComments(page);
  assert.ok(!pageCode.includes('invoke('), 'the page never calls the host directly');
  assert.ok(!pageCode.includes('writeSetting'), 'writes go through the window');
  assert.ok(!pageCode.includes('cad_set_setting') && !pageCode.includes('cad_settings'));
  assert.ok(!pageCode.includes('localStorage') && !pageCode.includes('sessionStorage'));

  // Page content forwards the two callbacks; the hook stages them in the draft.
  assert.match(pageContent, /readonly onGpuStorageDisabled: \(value: boolean\) => void;/);
  assert.match(pageContent, /readonly onGpuBudgetPercentText: \(value: string\) => void;/);
  assert.match(pageContent, /onGpuStorageDisabled=\{controls\.onGpuStorageDisabled\}/);
  assert.match(pageContent, /onGpuBudgetPercentText=\{controls\.onGpuBudgetPercentText\}/);
  assert.match(hook, /withConceptPreferencesGpuStorageDisabled,/);
  assert.match(hook, /withConceptPreferencesGpuBudgetPercentText,/);
  assert.match(
    hook,
    /onGpuStorageDisabled: value =>\s*\n\s*setDraft\(current => withConceptPreferencesGpuStorageDisabled\(current, value\)\)/,
  );
  assert.match(
    hook,
    /onGpuBudgetPercentText: value =>\s*\n\s*setDraft\(current => withConceptPreferencesGpuBudgetPercentText\(current, value\)\)/,
  );
  assert.match(hook, /EMPTY_SETTINGS[\s\S]*?gpuStorageDisabled: null,/);
  assert.match(hook, /EMPTY_SETTINGS[\s\S]*?gpuBudgetPercent: null,/);
  assert.match(hook, /invalid_gpu_budget_percent: 'options\.error\.settings\.invalid_value'/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(?!settings|set_setting)/, 'no new IPC command');
  assert.doesNotMatch(hook, /localStorage|sessionStorage|indexedDB/);

  // Vocabulary, write plan and strict read-back use the real camelCase names.
  assert.match(defaults, /export const GPU_STORAGE_DISABLED_SETTING = 'gpuStorageDisabled';/);
  assert.match(defaults, /export const GPU_BUDGET_PERCENT_SETTING = 'gpuBudgetPercent';/);
  assert.match(defaults, /import \{ GPU_FIELDS \} from '\.\.\/\.\.\/options\/gpu-fields\.ts';/);
  assert.match(defaults, /GPU_FIELDS\.find\(candidate => candidate\.id === GPU_BUDGET_PERCENT_SETTING\)/);
  assert.match(defaults, /export function parseGpuBudgetPercent\(/);
  assert.match(defaults, /parseIntegerText\(text\)/);
  assert.match(gpuSource, /import \{ GPU_FIELDS, fieldVisible \} from '\.\.\/\.\.\/options\/gpu-fields\.ts';/);
  assert.match(gpuSource, /return fieldVisible\(GPU_BUDGET_FIELD, \{ gpuStorageDisabled: draft\?\.gpuStorageDisabled \}\);/);
  assert.match(gpuSource, /snapshot\?\.\[GPU_STORAGE_DISABLED_SETTING\]/);
  assert.match(gpuSource, /typeof disabled === 'boolean' \? disabled : null/);
  assert.match(gpuSource, /settingsBoundedInteger\(/);
  assert.match(gpuSource, /export function gpuPreferenceWrites\(/);
  assert.match(gpuSource, /parseGpuBudgetPercent\(draft\.gpuBudgetPercentText\)/);
  assert.match(transitions, /import \{ gpuPreferenceWrites \} from '\.\/preferences-draft-gpu\.ts';/);
  assert.match(transitions, /const gpuPlan = gpuPreferenceWrites\(draft, baseline\);/);
  assert.match(transitions, /if \(gpuPlan\.error !== null\) return \{ writes: \[\], error: gpuPlan\.error \};/);
  assert.match(settingsSource, /case GPU_STORAGE_DISABLED_SETTING:/);
  assert.match(settingsSource, /case GPU_BUDGET_PERCENT_SETTING:/);
  assert.match(settingsSource, /typeof value === 'boolean' && value === write\.value/);
  assert.match(settingsSource, /typeof value === 'number' && Number\.isInteger\(value\) && value === write\.value/);
});

test('the GPU copy reuses existing Options keys and adds no Preferences catalog key', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'options.field.gpuStorageDisabled',
    'options.help.gpuStorageDisabled',
    'options.field.gpuBudgetPercent',
    'options.help.gpuBudgetPercent',
    'options.unit.percent',
    'options.tab.display',
    'options.error.settings.invalid_value',
    'concept.preferences.unavailable',
  ];
  for (const key of keys) {
    assert.ok(zh[key] && zh[key].trim().length > 0, `zh-CN ${key} exists`);
    assert.ok(en[key] && en[key].trim().length > 0, `en ${key} exists`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} has no forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} has no forbidden wording`);
    const zhSlots = [...zh[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    const enSlots = [...en[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhSlots, enSlots, `${key} uses the same placeholders`);
  }
  assert.equal(zh['options.field.gpuStorageDisabled'], '禁用 GPU 存储');
  assert.equal(en['options.field.gpuStorageDisabled'], 'Disable GPU storage');
  assert.equal(zh['options.field.gpuBudgetPercent'], 'GPU 内存预算');
  assert.equal(en['options.field.gpuBudgetPercent'], 'GPU memory budget');
  assert.equal(zh['options.unit.percent'], '%');
  assert.equal(en['options.unit.percent'], '%');
  assert.equal(zh['options.tab.display'], '显示');
  assert.equal(en['options.tab.display'], 'Display');
  assert.match(zh['options.help.gpuStorageDisabled'], /下次打开窗口时生效/);
  assert.match(en['options.help.gpuStorageDisabled'], /next time a window opens/i);
  assert.match(zh['options.help.gpuBudgetPercent'], /10–80/);
  assert.match(en['options.help.gpuBudgetPercent'], /10–80/);

  for (const [name, catalog] of [['zh-CN', zh], ['en', en]]) {
    for (const key of Object.keys(catalog)) {
      if (key.startsWith('concept.preferences.') && /gpuStorage|gpuBudget|gpu_storage|gpu_budget/i.test(key)) {
        assert.fail(`${name} adds a new Preferences key ${key}`);
      }
    }
  }
  assert.ok(zh['concept.preferences.unavailable']);
  assert.ok(en['concept.preferences.unavailable']);
});

test('the GPU modules contain no brand or development wording and stay under the line ceiling', async () => {
  const files = [
    'domains/concept/preferences-draft-defaults.ts',
    'domains/concept/preferences-draft-gpu.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/ConceptPreferencesGraphicsPage.tsx',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
  ];
  for (const file of files) {
    const source = await readModule(file);
    assert.doesNotMatch(withoutComments(source), BANNED, `${file} carries no brand or development wording`);
    assert.ok(source.split('\n').length < 1000, `${file} stays below the code-file ceiling`);
  }
  const draft = await readModule('domains/concept/preferences-draft.ts');
  assert.ok(draft.split('\n').length < 700, 'the draft stays below its split target');

  for (const [name, source] of [
    ['preferences-draft-gpu.ts', await readModule('domains/concept/preferences-draft-gpu.ts')],
    ['preferences-draft-defaults.ts', await readModule('domains/concept/preferences-draft-defaults.ts')],
    ['preferences-draft-transitions.ts', await readModule('domains/concept/preferences-draft-transitions.ts')],
  ]) {
    const code = withoutComments(source);
    assert.doesNotMatch(code, /invoke\(|writeSetting|readSettings|localStorage|sessionStorage|indexedDB|fetch\(/, `no side channel in ${name}`);
    assert.doesNotMatch(code, /cad_command|cad_status|cad_set_setting|cad_settings|submitCommand/, `no new IPC in ${name}`);
  }
});
