// Options dialog contract: the control table, the client-side mirror of the
// host's setting rules, the staged diff, the two IPCs and every entry point.
//
// The tests are deliberately table-driven: the field table is the one place that
// says which controls exist, so a control that gains or loses its backend key
// (or changes its write key) fails here rather than in a window nobody opened.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createTranslator } from '../src/i18n.ts';
import { POPUP_KINDS, popupView } from '../src/popup/popup.ts';
import {
  ACIS_VERSIONS,
  DXF_VERSIONS,
  LOCALE_CHOICES,
  OPTIONS_FIELDS,
  OPTIONS_KEYS,
  OPTIONS_TABS,
  PLOT_FORMATS,
  SETTINGS_ERROR,
  SETTINGS_READ_COMMAND,
  SETTINGS_WAITING,
  SETTINGS_WRITE_COMMAND,
  UNIT_TOKENS,
  WGPU_BACKENDS,
  applyFailureView,
  applyPayload,
  dirtyFields,
  draftFromSettings,
  entryVisible,
  fieldById,
  fieldsForTab,
  isOptionsCommand,
  languageChanged,
  normalizeValue,
  optionsErrorView,
  optionsTabs,
  parseIntegerText,
  parseRealText,
  readSettings,
  settleSettings,
  settingErrorCode,
  tabById,
  validateDraft,
  validateField,
  writeAll,
  writeSetting,
} from '../src/options/options.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');

/** A complete, valid snapshot, in the exact shape `cad_settings` returns. */
function snapshot(overrides = {}) {
  return {
    backgroundModel: '#1b1d21',
    backgroundPaper: '#f4f2ed',
    crosshairPercent: 5,
    grid: true,
    axes: true,
    selectionHighlight: true,
    snapHints: true,
    snapEnabled: true,
    hoverPreview: true,
    // `SNAPUNIT`: a real, in drawing units (the host's default is 10.0).
    snapSpacing: 10,
    pickboxSize: 6,
    apertureSize: 12,
    // The 2D input scheme: left drag box-selects by default.
    leftDragPans: false,
    // The 3D drag rate as a percentage of the host's base rate (100 = base).
    orbitSensitivityPercent: 100,
    // The two-finger gesture policy from the same navigation projection.
    pinchPanDeadzonePx: 8,
    pinchZoomDeadzonePx: 8,
    pinchSwitchChannel: false,
    gpuStorageDisabled: true,
    gpuBudgetPercent: 80,
    importMaxMeshEdges: 16_000_000,
    plotFormat: 'svg',
    // The two Save-As export versions: the host always reports them (its own
    // defaults are `2010` and `7.0`).
    dxfVersion: '2010',
    acisVersion: '7.0',
    fontsDir: '/usr/share/fonts',
    fontsDirOverride: '/usr/share/fonts',
    // The WGPU backend is a shared wire key: snake_case in the snapshot too.
    wgpu_backend: 'auto',
    // The document units and the recovery interval (ADR-0037 D9/D12).
    drawingUnit: 'drawing',
    displayUnit: 'drawing',
    unitPrecision: 3,
    recoveryInterval: 60,
    ...overrides,
  };
}

/** Record every IPC the dialog makes, in order. */
function recordingInvoke(handler) {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push(args === undefined ? { command } : { command, args });
    const answer = typeof handler === 'function' ? handler(command, args, calls.length) : handler;
    if (answer instanceof Error) throw answer;
    return answer;
  };
  return { invoke, calls };
}

// --- the control table -----------------------------------------------------



test('validateDraft reports every bad value and skips what is not sent', () => {
  const draft = {
    crosshairSize: '101',
    pickboxSize: '6',
    backgroundModel: '#1b1d21',
    plotFormat: 'png',
    grid: null, // not reported by this host: nothing to validate
    fontsDir: '/usr/share/fonts', // read-only
    language: 'fr', // not a settings key, but still must be a real locale
  };
  assert.deepEqual(validateDraft(draft), {
    crosshairSize: SETTINGS_ERROR.invalidValue,
    plotFormat: SETTINGS_ERROR.invalidPlotFormat,
  });
  assert.deepEqual(validateDraft(null), {});
  // A clean draft has no errors at all.
  assert.deepEqual(validateDraft(draftFromSettings(snapshot(), 'en')), {});
});

// --- the staged draft ------------------------------------------------------

test('the draft is seeded from the host snapshot, never from local defaults', () => {
  const draft = draftFromSettings(snapshot(), 'zh-CN');
  assert.equal(draft.crosshairSize, '5');
  assert.equal(draft.pickboxSize, '6');
  assert.equal(draft.apertureSize, '12');
  assert.equal(draft.snapSpacing, '10');
  assert.equal(draft.pinchPanDeadzone, '8');
  assert.equal(draft.pinchZoomDeadzone, '8');
  assert.equal(draft.pinchSwitchChannel, false);
  assert.equal(draft.gpuStorageDisabled, true);
  assert.equal(draft.gpuBudgetPercent, '80');
  assert.equal(draft.grid, true);
  assert.equal(draft.plotFormat, 'svg');
  // The export versions are seeded from the host snapshot, never from the row's
  // own idea of a default.
  assert.equal(draft.dxfVersion, '2010');
  assert.equal(draft.acisVersion, '7.0');
  assert.equal(draft.fontsDir, '/usr/share/fonts');
  assert.equal(draft.language, 'zh-CN');
  assert.equal(draft.wgpuBackend, 'auto');
  // Colours are canonicalised to lower case for comparison and display.
  assert.equal(draftFromSettings(snapshot({ backgroundModel: '#AABBCC' })).backgroundModel, '#aabbcc');

  // An older/partial host reports less: those controls stay explicitly absent.
  const empty = draftFromSettings({}, null);
  assert.equal(empty.crosshairSize, null);
  assert.equal(empty.gpuStorageDisabled, null);
  assert.equal(empty.gpuBudgetPercent, null);
  assert.equal(empty.snapSpacing, null);
  assert.equal(empty.grid, null);
  assert.equal(empty.plotFormat, null);
  assert.equal(empty.dxfVersion, null);
  assert.equal(empty.acisVersion, null);
  assert.equal(empty.fontsDir, '');
  assert.equal(empty.language, null);
  // A host that does not report the backend shows the row as unreported (and
  // unwritable) rather than seeding the `auto` default on its behalf.
  assert.equal(empty.wgpuBackend, null);
  // A malformed value is not repaired into something it never was.
  const malformed = draftFromSettings({
    grid: 'yes', crosshairPercent: -3, backgroundModel: 'grey', plotFormat: 'dxf', fontsDir: 7,
    wgpu_backend: 'metal', snapSpacing: 0,
  });
  // A spacing the host's own rule refuses is reported as absent, never seeded as
  // a "valid" default; a legal real that merely exceeds this row's typo guard is
  // kept as reported and then refused by the validator.
  assert.equal(malformed.snapSpacing, null);
  assert.equal(draftFromSettings({ snapSpacing: 2_000_000 }).snapSpacing, '2000000');
  assert.equal(validateField('snapSpacing', '2000000'), SETTINGS_ERROR.invalidValue);
  assert.equal(malformed.grid, null);
  assert.equal(malformed.wgpuBackend, null);
  // A real number outside the range is kept as reported and refused by the
  // validator, not silently clamped into a "valid" value.
  assert.equal(malformed.crosshairSize, '-3');
  assert.equal(validateField('crosshairSize', malformed.crosshairSize), SETTINGS_ERROR.invalidValue);
  assert.equal(malformed.backgroundModel, null);
  assert.equal(malformed.plotFormat, null);
  assert.equal(malformed.fontsDir, '');
});

test('an unedited draft is clean in both value shapes the wire can use', () => {
  const wire = snapshot();
  assert.deepEqual(dirtyFields(draftFromSettings(wire, 'en'), wire, 'en'), []);
  // Integer-vs-text and colour case are canonicalised, not "changes".
  const draft = draftFromSettings(snapshot({ backgroundModel: '#AABBCC', pickboxSize: 6 }), 'en');
  assert.deepEqual(dirtyFields(draft, snapshot({ backgroundModel: '#aabbcc' }), 'en'), []);
  assert.deepEqual(applyPayload(draft, snapshot({ backgroundModel: '#aabbcc' })), []);
});

test('the dirty list is table-ordered and compares against the right baseline', () => {
  const wire = snapshot();
  const draft = { ...draftFromSettings(wire, 'en'), plotFormat: 'pdf', grid: false, pickboxSize: '8' };
  assert.deepEqual(dirtyFields(draft, wire, 'en'), ['grid', 'pickboxSize', 'plotFormat']);
  // The language is compared against the running locale, not the wire.
  assert.deepEqual(dirtyFields({ ...draft, language: 'zh-CN' }, wire, 'en'), [
    'grid', 'pickboxSize', 'plotFormat', 'language',
  ]);
  // A value that is still being typed (or unreported) is never "dirty".
  const typing = { ...draftFromSettings(wire, 'en'), crosshairSize: '', apertureSize: null };
  assert.deepEqual(dirtyFields(typing, wire, 'en'), []);
  assert.equal(languageChanged({ language: 'zh-CN' }, 'en'), true);
  assert.equal(languageChanged({ language: 'en' }, 'en'), false);
  assert.equal(languageChanged({ language: 'fr' }, 'en'), false);
});

test('the apply payload carries write keys, typed values and nothing else', () => {
  const wire = snapshot();
  const draft = {
    ...draftFromSettings(wire, 'en'),
    crosshairSize: '40',
    backgroundModel: '#AABBCC',
    grid: false,
    // The budget row is only rendered while GPU storage is enabled.
    gpuStorageDisabled: false,
    gpuBudgetPercent: '25',
    plotFormat: 'pdf',
    wgpuBackend: 'vulkan',
    comfort: 'ignored',
  };
  assert.deepEqual(applyPayload(draft, wire), [
    { field: 'backgroundModel', key: 'backgroundModel', value: '#aabbcc' },
    // The wire field is `crosshairPercent`; the write key is `crosshairSize`.
    { field: 'crosshairSize', key: 'crosshairSize', value: 40 },
    { field: 'grid', key: 'grid', value: false },
    // Enabling the accelerated GPU copy is a real write, ordered before the
    // budget it makes relevant.
    { field: 'gpuStorageDisabled', key: 'gpuStorageDisabled', value: false },
    // The GPU budget is the same key in the snapshot, the write and the config.
    { field: 'gpuBudgetPercent', key: 'gpuBudgetPercent', value: 25 },
    { field: 'plotFormat', key: 'plotFormat', value: 'pdf' },
    // The backend keeps the shared snake_case key in both directions.
    { field: 'wgpuBackend', key: 'wgpu_backend', value: 'vulkan' },
  ]);
  // The UI language is never written; the fonts override is a real write now.
  const onlyLocal = { ...draftFromSettings(wire, 'en'), fontsDir: '/tmp/fonts', language: 'zh-CN' };
  assert.deepEqual(applyPayload(onlyLocal, wire), [{ field: 'fontsDir', key: 'fontsDir', value: '/tmp/fonts' }]);
});

test('normalizeValue is the single canonical form used by diff and settle', () => {
  assert.equal(normalizeValue('crosshairSize', ' 7 '), 7);
  assert.equal(normalizeValue('grid', true), true);
  assert.equal(normalizeValue('grid', 'true'), null);
  assert.equal(normalizeValue('backgroundModel', '#AABBCC'), '#aabbcc');
  assert.equal(normalizeValue('plotFormat', 'pdf'), 'pdf');
  assert.equal(normalizeValue('plotFormat', 'png'), null);
  assert.equal(normalizeValue('wgpuBackend', 'dx12'), 'dx12');
  assert.equal(normalizeValue('wgpuBackend', 'DX12'), null);
  assert.equal(normalizeValue('language', 'en'), 'en');
  assert.equal(normalizeValue('fontsDir', '/x'), '/x');
  assert.equal(normalizeValue('nope', 'x'), null);
});

// --- the two IPCs ----------------------------------------------------------

test('reading the snapshot separates "no session yet" from a real failure', async () => {
  assert.equal(SETTINGS_READ_COMMAND, 'cad_settings');
  assert.equal(SETTINGS_WRITE_COMMAND, 'cad_set_setting');
  assert.equal(SETTINGS_WAITING, 'cad_waiting');

  const ok = recordingInvoke({ grid: true });
  assert.deepEqual(await readSettings(ok.invoke), { kind: 'ok', settings: { grid: true } });
  assert.deepEqual(ok.calls, [{ command: 'cad_settings' }]);

  // Tauri rejects with a plain string, which is what the model reads.
  const waiting = recordingInvoke(() => { throw 'cad_waiting: no session is open yet'; });
  assert.deepEqual(await readSettings(waiting.invoke), { kind: 'waiting' });

  const failed = recordingInvoke(() => { throw 'cad_unavailable: the session is closed'; });
  assert.deepEqual(await readSettings(failed.invoke), {
    kind: 'failed', error: 'cad_unavailable: the session is closed',
  });

  // A non-object answer is a failure, never an empty snapshot full of defaults.
  for (const payload of [null, undefined, [], 'nope', 7]) {
    const wrong = recordingInvoke(payload);
    assert.deepEqual(await readSettings(wrong.invoke), { kind: 'failed', error: 'SETTINGS_INVALID_PAYLOAD' });
  }
});

test('a write is only accepted when the host says so, and refusals keep their code', async () => {
  const accepted = recordingInvoke({ accepted: true });
  assert.deepEqual(await writeSetting(accepted.invoke, 'grid', false), { kind: 'accepted' });
  assert.deepEqual(accepted.calls, [{ command: 'cad_set_setting', args: { key: 'grid', value: false } }]);

  // Anything other than `accepted: true` is not a success.
  for (const response of [{}, { accepted: false }, { accepted: 'true' }, null, undefined]) {
    const wrong = recordingInvoke(response);
    assert.deepEqual(await writeSetting(wrong.invoke, 'grid', false), {
      kind: 'failed', code: SETTINGS_ERROR.invalidValue,
    });
  }

  const refused = recordingInvoke(() => { throw 'settings.invalid_value: grid expects a boolean'; });
  assert.deepEqual(await writeSetting(refused.invoke, 'grid', 'yes'), {
    kind: 'failed', code: 'settings.invalid_value',
  });
  assert.equal(settingErrorCode('settings.invalid_plot_format: expected svg or pdf'), 'settings.invalid_plot_format');
  assert.equal(settingErrorCode('settings.unknown_key: "comfort"'), 'settings.unknown_key');
  assert.equal(settingErrorCode('cad_unavailable: closed'), 'cad_unavailable: closed');
});

test('writeAll is sequential and stops at the first refusal, naming the field', async () => {
  const entries = [
    { field: 'crosshairSize', key: 'crosshairSize', value: 40 },
    { field: 'plotFormat', key: 'plotFormat', value: 'pdf' },
    { field: 'grid', key: 'grid', value: false },
  ];
  const grantAll = recordingInvoke({ accepted: true });
  assert.deepEqual(await writeAll(grantAll.invoke, entries), { kind: 'accepted' });
  assert.deepEqual(grantAll.calls.map(call => call.args.key), ['crosshairSize', 'plotFormat', 'grid']);

  const refuseSecond = recordingInvoke((command, args) => {
    if (args.key === 'plotFormat') throw 'settings.invalid_plot_format: no dxf';
    return { accepted: true };
  });
  assert.deepEqual(await writeAll(refuseSecond.invoke, entries), {
    kind: 'failed', field: 'plotFormat', key: 'plotFormat', code: 'settings.invalid_plot_format',
  });
  assert.deepEqual(refuseSecond.calls.map(call => call.args.key), ['crosshairSize', 'plotFormat'],
    'the queue stops at the refusal instead of pretending the rest landed');
});

test('settle waits for the queued writes to become visible, and never claims more', async () => {
  const draft = { ...draftFromSettings(snapshot(), 'en'), grid: false };
  const entries = applyPayload(draft, snapshot());
  assert.deepEqual(entries, [{ field: 'grid', key: 'grid', value: false }]);
  assert.equal(entryVisible(snapshot(), entries[0]), false, 'the old snapshot does not show it yet');
  assert.equal(entryVisible(snapshot({ grid: false }), entries[0]), true);

  // The first two reads are the previous tick's snapshot, the third shows it.
  let reads = 0;
  const late = recordingInvoke(() => {
    reads += 1;
    return snapshot({ grid: reads >= 3 ? false : true });
  });
  const slept = [];
  const settled = await settleSettings(late.invoke, entries, {
    attempts: 5, delayMs: 7, sleep: async ms => { slept.push(ms); },
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(settled.settings.grid, false);
  assert.equal(reads, 3);
  assert.deepEqual(slept, [7, 7]);

  // A snapshot that never shows the write is `stale` with the last read, not a
  // manufactured success.
  const never = recordingInvoke(() => snapshot());
  const stale = await settleSettings(never.invoke, entries, {
    attempts: 2, delayMs: 0, sleep: async () => {},
  });
  assert.equal(stale.kind, 'stale');
  assert.equal(stale.settings.grid, true);

  // `cad_waiting` keeps trying instead of failing the dialog.
  let rounds = 0;
  const booting = recordingInvoke(() => {
    rounds += 1;
    if (rounds < 2) throw new Error('cad_waiting: no session');
    return snapshot({ grid: false });
  });
  const waited = await settleSettings(booting.invoke, entries, {
    attempts: 4, delayMs: 0, sleep: async () => {},
  });
  assert.equal(waited.kind, 'ok');
  assert.equal(waited.settings.grid, false);

  // A broken read is reported as a failure, not as a stale snapshot.
  const broken = recordingInvoke(() => { throw 'cad_unavailable: closed'; });
  assert.deepEqual(await settleSettings(broken.invoke, entries, { attempts: 1, sleep: async () => {} }), {
    kind: 'failed', error: 'cad_unavailable: closed',
  });

  // Nothing to wait for: one read settles it.
  const empty = recordingInvoke(snapshot());
  assert.equal((await settleSettings(empty.invoke, [])).kind, 'ok');
});

// --- copy and entry points -------------------------------------------------

test('a refusal is shown as catalog copy, with the code kept for the tooltip', () => {
  const known = optionsErrorView('settings.invalid_value', tEn);
  assert.equal(known.code, 'settings.invalid_value');
  assert.equal(known.text, en['options.error.settings.invalid_value']);
  assert.ok(!known.text.includes('settings.'), 'the visible sentence must not be a machine code');
  assert.equal(optionsErrorView('settings.invalid_plot_format', tEn).text, en['options.error.settings.invalid_plot_format']);
  assert.equal(optionsErrorView('settings.unknown_key', tEn).text, en['options.error.settings.unknown_key']);
  // Anything the bundle does not know falls back to the generic sentence, and
  // the raw code is still reported.
  for (const code of ['cad_bug: exploded', 'settings.apply_not_visible', '']) {
    const view = optionsErrorView(code, tEn);
    assert.equal(view.code, code);
    assert.equal(view.text, en['options.error.generic']);
  }
});

test('a write that did not become visible reports the host refusal, never success', () => {
  // A durable-store refusal is rolled back by the host; the read-back keeps the
  // old value and the reason travels on `cad_status.error`.
  const refused = applyFailureView(
    'settings.not_persisted: no durable preference path; preference persistence is disabled',
    null,
    tEn,
  );
  assert.equal(refused.code, 'settings.not_persisted');
  assert.equal(refused.text, en['options.error.settings.not_persisted']);
  assert.ok(!refused.text.includes('settings.'), 'the visible sentence must not be a machine code');

  // A failed snapshot read keeps its own message, even if the host also has an
  // unrelated error.
  const readFailed = applyFailureView('cad_busy', 'ipc closed', tEn);
  assert.equal(readFailed.code, 'ipc closed');
  assert.equal(readFailed.text, en['options.error.load_failed']);

  // Nothing to attribute: the generic "not visible" copy, with its key as code.
  const invisible = applyFailureView(null, null, tEn);
  assert.equal(invisible.code, OPTIONS_KEYS.errorNotVisible);
  assert.equal(invisible.text, en['options.error.not_visible']);
  assert.deepEqual(applyFailureView('  ', undefined, tEn), invisible);
});

test('only the typed OPTIONS word opens the dialog; nothing else is intercepted', () => {
  assert.equal(isOptionsCommand('OPTIONS'), true);
  assert.equal(isOptionsCommand('  options '), true);
  assert.equal(isOptionsCommand('Options'), true);
  for (const text of ['PROPERTIES', 'OPTIONSX', 'OP', 'OPTIONS 1', '', null, undefined, 0]) {
    assert.equal(isOptionsCommand(text), false, `${JSON.stringify(text)} must reach the router`);
  }
});

test('every key the dialog asks for exists in both catalogs with real copy', () => {
  const keys = new Set([
    ...Object.values(OPTIONS_KEYS),
    ...OPTIONS_TABS.map(tab => tab.labelKey),
    ...OPTIONS_FIELDS.flatMap(field => [field.labelKey, field.helpKey, field.unitKey].filter(Boolean)),
    ...LOCALE_CHOICES.map(choice => `options.language.${choice}`),
    ...WGPU_BACKENDS.map(choice => `options.wgpuBackend.${choice}`),
    ...UNIT_TOKENS.map(choice => `options.unitToken.${choice}`),
    'options.error.generic',
    'options.error.load_failed',
    'options.error.not_visible',
    ...Object.values(SETTINGS_ERROR).map(code => `options.error.${code}`),
  ]);
  for (const key of keys) {
    for (const [locale, catalog] of [['zh-CN', zh], ['en', en]]) {
      assert.equal(typeof catalog[key], 'string', `${locale} is missing ${key}`);
      assert.ok(catalog[key].trim().length > 0, `${locale} has empty copy for ${key}`);
    }
  }
  // The dialog footer carries no status prose; the old change-count keys are gone.
  for (const key of ['dialog.options.changed', 'dialog.options.no_changes']) {
    assert.equal(en[key], undefined, `en ${key}`);
    assert.equal(zh[key], undefined, `zh-CN ${key}`);
  }
});
