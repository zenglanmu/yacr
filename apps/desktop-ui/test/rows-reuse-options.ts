// Split out of `concept-preferences-gpu.test.ts` (piece 2) to keep both files within the 500-line gate.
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
      conceptPreferencesDraftFrom(baseline, TOOLBAR),
      '65',
    ),
    baseline,
  ).writes;
  assert.equal(writes.length, 1);

  let reads = 0;
  const invoke = async command => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return reads === 2
      ? { gpuStorageDisabled: false, gpuBudgetPercent: 50 }
      : { gpuStorageDisabled: false, gpuBudgetPercent: 65 };
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 3);
  assert.equal(settled.settings.gpuStorageDisabled, false);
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
export { BANNED, TOOLBAR, draftOf, settingsOf, snapshot, withoutComments };
