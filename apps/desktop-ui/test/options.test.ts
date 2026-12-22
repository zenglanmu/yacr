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

test('the tabs are the official 2024 order plus the Plugins extension', () => {
  assert.deepEqual(OPTIONS_TABS.map(tab => tab.id), [
    'files', 'display', 'openSave', 'plot', 'system', 'user', 'drafting', 'modeling3d',
    'selection', 'profiles', 'plugins',
  ]);
  assert.deepEqual(tabById('drafting').labelKey, 'options.tab.drafting');
  assert.equal(tabById('nope'), null);
  // Every settings tab has a field, the unmodelled shells state their pending
  // boundary, and the Plugins tab draws its own content. A tab that lost its
  // last control and owns none of those flags would be dropped by
  // `optionsTabs()`.
  const rendered = optionsTabs();
  assert.deepEqual(rendered.map(tab => tab.id), OPTIONS_TABS.map(tab => tab.id));
  for (const tab of rendered) {
    if (tab.selfRendered) {
      assert.deepEqual(fieldsForTab(tab.id), [], `${tab.id} must not also own settings fields`);
      continue;
    }
    if (tab.pending) {
      assert.deepEqual(fieldsForTab(tab.id), [], `${tab.id} is an unmodelled shell, not a settings page`);
      continue;
    }
    assert.ok(fieldsForTab(tab.id).length > 0, `${tab.id} would be empty`);
  }
  assert.deepEqual(fieldsForTab('no-such-tab'), []);
});

test('every field sits on a declared tab exactly once and nothing else exists', () => {
  const ids = OPTIONS_FIELDS.map(field => field.id);
  assert.equal(new Set(ids).size, ids.length, 'a field id is declared twice');
  for (const field of OPTIONS_FIELDS) {
    assert.ok(tabById(field.tab), `${field.id} points at an undeclared tab`);
    assert.equal(fieldById(field.id), field);
    // Two copy families are in use: the dialog's own `options.field.*` /
    // `options.help.*` rows, and the export-version rows whose copy the host lane
    // already published under `options.setting.<key>.{label,help}`.
    assert.ok(
      field.labelKey.startsWith('options.field.') || field.labelKey.startsWith('options.setting.'),
      field.id,
    );
    assert.ok(
      field.helpKey.startsWith('options.help.') || field.helpKey.startsWith('options.setting.'),
      field.id,
    );
  }
  assert.equal(fieldById('nope'), null);
  assert.deepEqual(fieldsForTab('display').map(field => field.id), [
    'theme', 'backgroundModel', 'backgroundPaper', 'crosshairSize', 'grid', 'axes',
    'selectionHighlight', 'snapHints', 'gpuStorageDisabled', 'gpuBudgetPercent', 'msaaMode',
  ]);
  assert.deepEqual(fieldsForTab('drafting').map(field => field.id), [
    'snapEnabled', 'snapSpacing', 'orbitSensitivity', 'orbitPoleMode',
    'pinchPanDeadzone', 'pinchZoomDeadzone', 'pinchSwitchChannel',
  ]);
  assert.deepEqual(fieldsForTab('selection').map(field => field.id), [
    'hoverPreview', 'pickboxSize', 'apertureSize', 'gripObjLimit', 'gripSize', 'leftDragPans',
  ]);
  assert.deepEqual(fieldsForTab('plot').map(field => field.id), ['plotFormat']);
  assert.deepEqual(fieldsForTab('openSave').map(field => field.id), [
    'dxfVersion', 'acisVersion', 'importMaxMeshEdges', 'recoveryInterval',
  ]);
  assert.deepEqual(fieldsForTab('files').map(field => field.id), [
    'fontsDir', 'fontsDirEffective',
  ]);
  assert.deepEqual(fieldsForTab('modeling3d').map(field => field.id), ['zoomWheel']);
  assert.deepEqual(fieldsForTab('user').map(field => field.id), [
    'drawingUnit', 'displayUnit', 'unitPrecision', 'language', 'wgpuBackend', 'formatNoticeEnabled',
  ]);
  assert.deepEqual(fieldsForTab('system'), [], 'system must stay an unmodelled shell');
  assert.deepEqual(fieldsForTab('profiles'), [], 'profiles is a self-rendered page, not a field list');
});

test('each control is the editor its backend value really needs', () => {
  const kinds = Object.fromEntries(OPTIONS_FIELDS.map(field => [field.id, field.kind]));
  assert.deepEqual(kinds, {
    theme: 'select',
    backgroundModel: 'color',
    backgroundPaper: 'color',
    crosshairSize: 'number',
    grid: 'bool',
    axes: 'bool',
    selectionHighlight: 'bool',
    snapHints: 'bool',
    snapEnabled: 'bool',
    hoverPreview: 'bool',
    snapSpacing: 'real',
    pickboxSize: 'number',
    apertureSize: 'number',
    gripObjLimit: 'number',
    gripSize: 'number',
    leftDragPans: 'bool',
    orbitSensitivity: 'real',
    orbitPoleMode: 'select',
    pinchPanDeadzone: 'number',
    pinchZoomDeadzone: 'number',
    pinchSwitchChannel: 'bool',
    gpuStorageDisabled: 'bool',
    gpuBudgetPercent: 'number',
    msaaMode: 'select',
    plotFormat: 'select',
    dxfVersion: 'select',
    acisVersion: 'select',
    drawingUnit: 'select',
    displayUnit: 'select',
    importMaxMeshEdges: 'number',
    unitPrecision: 'number',
    recoveryInterval: 'number',
    fontsDir: 'path', fontsDirEffective: 'readonly',
    language: 'locale', wgpuBackend: 'select', formatNoticeEnabled: 'bool',
    zoomWheel: 'bool',
  });
  // Number controls carry the host's own range and a unit suffix, never a clamp.
  assert.deepEqual(
    OPTIONS_FIELDS.filter(field => field.kind === 'number').map(field => [field.id, field.min, field.max]),
    [
      ['crosshairSize', 1, 100], ['gpuBudgetPercent', 10, 80], ['pickboxSize', 1, 50],
      ['apertureSize', 1, 50], ['gripObjLimit', 0, 32767], ['gripSize', 1, 255],
      ['pinchPanDeadzone', 2, 48], ['pinchZoomDeadzone', 2, 48],
      ['importMaxMeshEdges', 100000, 100000000],
      ['unitPrecision', 0, 8], ['recoveryInterval', 0, 3600],
    ],
  );
  // The orbit sensitivity is the `real` percentage (the host range is f64, not an
  // integer set); it carries the same inclusive bounds as a number row.
  assert.deepEqual(
    OPTIONS_FIELDS.filter(field => field.kind === 'real').map(field => [field.id, field.min, field.max]),
    [['snapSpacing', Number.MIN_VALUE, 1_000_000], ['orbitSensitivity', 25, 200]],
  );
  for (const field of OPTIONS_FIELDS.filter(entry => entry.kind === 'number' || entry.kind === 'real')) {
    assert.ok(field.unitKey, `${field.id} needs a unit`);
  }
  // The plot selector offers exactly the two formats the host can produce.
  assert.deepEqual(fieldById('plotFormat').choices, ['svg', 'pdf']);
  assert.deepEqual(PLOT_FORMATS, ['svg', 'pdf']);
  // The Save-As version selectors offer exactly the host's closed token lists,
  // default first, and carry the export lane's already published copy.
  assert.deepEqual(fieldById('dxfVersion').choices, ['2010', '2013', '2018']);
  assert.deepEqual(DXF_VERSIONS, ['2010', '2013', '2018']);
  assert.deepEqual(fieldById('acisVersion').choices, ['7.0', '21.0']);
  assert.deepEqual(ACIS_VERSIONS, ['7.0', '21.0']);
  // A token outside the list is the host's generic invalid value, not the plot
  // format refusal.
  assert.equal(fieldById('dxfVersion').errorCode, undefined);
  assert.equal(fieldById('acisVersion').errorCode, undefined);
  assert.deepEqual(LOCALE_CHOICES, ['zh-CN', 'en']);
  // The WGPU selector offers exactly the shared enum, with its own copy.
  assert.deepEqual(WGPU_BACKENDS, ['auto', 'vulkan', 'dx12']);
  assert.deepEqual(fieldById('wgpuBackend').choices, WGPU_BACKENDS);
  assert.equal(fieldById('wgpuBackend').choiceKeyPrefix, 'options.wgpuBackend');
  // The plot format keeps the host's dedicated refusal; the backend is a plain
  // enum mismatch.
  assert.equal(fieldById('plotFormat').errorCode, SETTINGS_ERROR.invalidPlotFormat);
  assert.equal(fieldById('wgpuBackend').errorCode, undefined);
});

test('the WGPU backend uses the shared snake_case wire key on both directions', () => {
  const field = fieldById('wgpuBackend');
  // The config key another lane reads is `wgpu_backend`: never camelCased.
  assert.equal(field.wire, 'wgpu_backend');
  assert.equal(field.key, 'wgpu_backend');
  assert.equal(field.tab, 'user');
  assert.equal(field.labelKey, 'options.field.wgpuBackend');
  assert.equal(field.helpKey, 'options.help.wgpuBackend');
});

test('the wire field and the write key differ only where the host says so', () => {
  // Read from `cad_settings`, written through `cad_set_setting`.
  const differing = OPTIONS_FIELDS.filter(field => field.wire && field.key && field.wire !== field.key);
  assert.deepEqual(differing.map(field => [field.id, field.wire, field.key]), [
    ['crosshairSize', 'crosshairPercent', 'crosshairSize'], ['fontsDir', 'fontsDirOverride', 'fontsDir'],
  ]);
  // Only the effective directory row and the UI language carry no write key.
  assert.deepEqual(
    OPTIONS_FIELDS.filter(field => !field.key).map(field => field.id),
    ['fontsDirEffective', 'language'],
  );
});

// --- validation (the client-side mirror of crates/cad-host/src/settings.rs) --

test('integers are parsed strictly and never silently coerced', () => {
  assert.equal(parseIntegerText('40'), 40);
  assert.equal(parseIntegerText(' 40 '), 40);
  assert.equal(parseIntegerText(7), 7);
  for (const bad of ['', ' ', '4 0', '40.0', '-1', '+1', '4e1', '0x10', null, undefined, {}, [], 1.5, NaN]) {
    assert.equal(parseIntegerText(bad), null, `${String(bad)} must not parse`);
  }
});

test('reals are parsed exactly, and the host positive rule is mirrored', () => {
  assert.equal(parseRealText('2.5'), 2.5);
  assert.equal(parseRealText(' 0.5 '), 0.5);
  assert.equal(parseRealText('10'), 10);
  assert.equal(parseRealText(2.5), 2.5);
  assert.equal(parseRealText('.5'), 0.5);
  assert.equal(parseRealText('2.'), 2);
  for (const bad of [
    '', ' ', '0', '0.0', '-1', '-0.5', 'abc', '2,5', '0x10', 'Infinity', 'NaN', '2 5',
    null, undefined, {}, [], NaN, Infinity, -Infinity, 0, -1,
  ]) {
    assert.equal(parseRealText(bad), null, `${String(bad)} must not parse`);
  }
  // A field passes its own bounds in; the seeder does not (see `draftFromSettings`).
  const field = fieldById('snapSpacing');
  assert.equal(parseRealText('1000000', field), 1_000_000);
  assert.equal(parseRealText('2000001', field), null);
  // The snapshot's text form round-trips, including exponent spellings.
  for (const value of [0.5, 2.5, 10, 1e-7, 1234.5678]) {
    assert.equal(parseRealText(String(value)), value, `${value} must round-trip`);
  }
});

test('the validation table matches the host ranges and codes', () => {
  const cases = [
    // [field, value, expected]
    ['crosshairSize', '1', null],
    ['crosshairSize', '40', null],
    ['crosshairSize', '100', null],
    ['crosshairSize', '0', SETTINGS_ERROR.invalidValue],
    ['crosshairSize', '101', SETTINGS_ERROR.invalidValue],
    ['crosshairSize', '', SETTINGS_ERROR.invalidValue],
    ['crosshairSize', '4.5', SETTINGS_ERROR.invalidValue],
    ['pickboxSize', '1', null],
    ['pickboxSize', '50', null],
    ['pickboxSize', '51', SETTINGS_ERROR.invalidValue],
    ['apertureSize', '50', null],
    ['apertureSize', '51', SETTINGS_ERROR.invalidValue],
    // The grip display limit accepts the system variable's whole range,
    // including 0 ("no limit"); 32768 and a fraction are refused.
    ['gripObjLimit', '0', null],
    ['gripObjLimit', '32767', null],
    ['gripObjLimit', '32768', SETTINGS_ERROR.invalidValue],
    ['gripObjLimit', '-1', SETTINGS_ERROR.invalidValue],
    ['gripObjLimit', '2.5', SETTINGS_ERROR.invalidValue],
    ['gripObjLimit', '', SETTINGS_ERROR.invalidValue],
    // The grip square size accepts 1-255 logical pixels; 0 is not a size (it
    // would draw nothing and be unhittable) and nothing is clamped.
    ['gripSize', '1', null],
    ['gripSize', '5', null],
    ['gripSize', '255', null],
    ['gripSize', '0', SETTINGS_ERROR.invalidValue],
    ['gripSize', '256', SETTINGS_ERROR.invalidValue],
    ['gripSize', '2.5', SETTINGS_ERROR.invalidValue],
    ['gripSize', '-1', SETTINGS_ERROR.invalidValue],
    ['gripSize', '', SETTINGS_ERROR.invalidValue],
    // The snap spacing is a real: a fraction is legal (the host's
    // `snap_spacing_is_valid` is `finite && > 0`), zero and negatives are not.
    ['snapSpacing', '2.5', null],
    ['snapSpacing', '0.5', null],
    ['snapSpacing', '10', null],
    ['snapSpacing', 2.5, null],
    ['snapSpacing', '1000000', null],
    ['snapSpacing', '0', SETTINGS_ERROR.invalidValue],
    ['snapSpacing', 0, SETTINGS_ERROR.invalidValue],
    ['snapSpacing', '-1', SETTINGS_ERROR.invalidValue],
    ['snapSpacing', '-0.5', SETTINGS_ERROR.invalidValue],
    ['snapSpacing', 'abc', SETTINGS_ERROR.invalidValue],
    ['snapSpacing', '', SETTINGS_ERROR.invalidValue],
    ['snapSpacing', '2000001', SETTINGS_ERROR.invalidValue],
    ['snapSpacing', NaN, SETTINGS_ERROR.invalidValue],
    // The GPU budget is a percentage of the card, capped at 80 so the
    // compositor/WebView keep 20 %: the floor and the cap are accepted, anything
    // outside is a refusal (never clamped).
    ['gpuBudgetPercent', '10', null],
    ['gpuBudgetPercent', '80', null],
    ['gpuBudgetPercent', '81', SETTINGS_ERROR.invalidValue],
    ['gpuBudgetPercent', '9', SETTINGS_ERROR.invalidValue],
    ['gpuBudgetPercent', '90', SETTINGS_ERROR.invalidValue],
    ['gpuBudgetPercent', '100', SETTINGS_ERROR.invalidValue],
    ['gpuBudgetPercent', '101', SETTINGS_ERROR.invalidValue],
    ['gpuBudgetPercent', '', SETTINGS_ERROR.invalidValue],
    ['gpuBudgetPercent', '80.5', SETTINGS_ERROR.invalidValue],
    // The GPU-storage opt-out is a plain boolean.
    ['gpuStorageDisabled', true, null],
    ['gpuStorageDisabled', false, null],
    ['gpuStorageDisabled', 'false', SETTINGS_ERROR.invalidValue],
    ['gpuStorageDisabled', 1, SETTINGS_ERROR.invalidValue],
    // The orbit sensitivity is the host's closed f64 percentage range, inclusive:
    // a fraction is legal, and nothing outside 25–200 is clamped.
    ['orbitSensitivity', '25', null],
    ['orbitSensitivity', '100', null],
    ['orbitSensitivity', '200', null],
    ['orbitSensitivity', 60, null],
    ['orbitSensitivity', '60.5', null],
    ['orbitSensitivity', '70.5', null],
    ['orbitSensitivity', '24', SETTINGS_ERROR.invalidValue],
    ['orbitSensitivity', '24.9', SETTINGS_ERROR.invalidValue],
    ['orbitSensitivity', '201', SETTINGS_ERROR.invalidValue],
    ['orbitSensitivity', '200.1', SETTINGS_ERROR.invalidValue],
    ['orbitSensitivity', '0', SETTINGS_ERROR.invalidValue],
    ['orbitSensitivity', '', SETTINGS_ERROR.invalidValue],
    ['backgroundModel', '#abc', SETTINGS_ERROR.invalidValue],
    ['backgroundModel', '#aabb', SETTINGS_ERROR.invalidValue],
    ['backgroundModel', '#aabbcc', null],
    ['backgroundModel', '#AABBCC', null],
    ['backgroundModel', ' #aabbcc ', null],
    ['backgroundModel', '#aabbccdd', SETTINGS_ERROR.invalidValue],
    ['backgroundModel', 'red', SETTINGS_ERROR.invalidValue],
    ['backgroundPaper', '0x112233', SETTINGS_ERROR.invalidValue],
    ['grid', true, null],
    ['grid', false, null],
    ['grid', 'true', SETTINGS_ERROR.invalidValue],
    ['grid', 1, SETTINGS_ERROR.invalidValue],
    ['snapEnabled', true, null],
    ['hoverPreview', false, null],
    ['plotFormat', 'svg', null],
    ['plotFormat', 'pdf', null],
    ['plotFormat', 'png', SETTINGS_ERROR.invalidPlotFormat],
    ['plotFormat', 'SVG', SETTINGS_ERROR.invalidPlotFormat],
    // The Save-As version tokens are a closed set: a neighbour version or a
    // differently spelled token is the generic invalid value, never a silent
    // fallback to the default.
    ['dxfVersion', '2010', null],
    ['dxfVersion', '2013', null],
    ['dxfVersion', '2018', null],
    ['dxfVersion', '2007', SETTINGS_ERROR.invalidValue],
    ['dxfVersion', 'r2018', SETTINGS_ERROR.invalidValue],
    ['dxfVersion', 2018, SETTINGS_ERROR.invalidValue],
    ['acisVersion', '7.0', null],
    ['acisVersion', '21.0', null],
    ['acisVersion', '2016', SETTINGS_ERROR.invalidValue],
    ['acisVersion', '7', SETTINGS_ERROR.invalidValue],
    ['acisVersion', 21, SETTINGS_ERROR.invalidValue],
    ['wgpuBackend', 'auto', null],
    ['wgpuBackend', 'vulkan', null],
    ['wgpuBackend', 'dx12', null],
    // A backend outside the shared enum is a plain invalid value (the host's own
    // `settings.invalid_value`), never the plot-format sentence and never clamped
    // to `auto`.
    ['wgpuBackend', 'Vulkan', SETTINGS_ERROR.invalidValue],
    ['wgpuBackend', 'metal', SETTINGS_ERROR.invalidValue],
    ['wgpuBackend', '', SETTINGS_ERROR.invalidValue],
    ['wgpuBackend', null, SETTINGS_ERROR.invalidValue],
    ['language', 'zh-CN', null],
    ['language', 'en', null],
    ['language', 'fr', SETTINGS_ERROR.invalidValue],
    ['fontsDir', '/usr/share/fonts', null],
    ['nope', '1', SETTINGS_ERROR.unknownKey],
  ];
  for (const [id, value, expected] of cases) {
    assert.equal(validateField(id, value), expected, `${id} = ${JSON.stringify(value)}`);
  }
});
