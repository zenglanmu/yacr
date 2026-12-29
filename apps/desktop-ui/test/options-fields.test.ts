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
import { readCatalog, readModule, readShellSource, readSplitSource } from './helpers.ts';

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



test('the WGPU backend rows read like the language row, in both catalogs', async () => {
  const field = fieldById('wgpuBackend');
  // The label/help copy follows the field-table convention (both catalogs).
  assert.equal(zh[field.labelKey], 'WGPU 后端');
  assert.equal(en[field.labelKey], 'WGPU backend');
  assert.ok(zh[field.helpKey].trim().length > 0);
  assert.ok(en[field.helpKey].trim().length > 0);
  // Each choice reads through its own catalog key, exactly like a language name
  // does: the wire spelling is never shown raw.
  const tzh = createTranslator({ 'zh-CN': zh, en }, 'zh-CN');
  assert.deepEqual(WGPU_BACKENDS.map(choice => en[`${field.choiceKeyPrefix}.${choice}`]), [
    'Auto', 'Vulkan', 'DirectX 12',
  ]);
  assert.deepEqual(WGPU_BACKENDS.map(choice => zh[`${field.choiceKeyPrefix}.${choice}`]), [
    '自动', 'Vulkan', 'DirectX 12',
  ]);
  for (const choice of WGPU_BACKENDS) {
    assert.notEqual(tzh(`${field.choiceKeyPrefix}.${choice}`), `${field.choiceKeyPrefix}.${choice}`,
      `${choice} has no copy, so the raw key would be rendered`);
  }
  // The selector is a native select, the same control the language row uses.
  const dialog = [
    await readModule('components/OptionsDialog.tsx'),
    await readModule('components/OptionsFields.tsx'),
    await readModule('components/OptionControl.tsx'),
  ].join('\n');
  assert.ok(dialog.includes('choiceKeyPrefix'), 'a copy-carrying select must resolve through the catalog');
});

test('the snap spacing is a decimal drafting row, written through cad_set_setting', async () => {
  const field = fieldById('snapSpacing');
  assert.equal(field.kind, 'real');
  assert.equal(field.tab, 'drafting');
  // The host's `cad_settings` field and its `cad_set_setting` key agree here, and
  // both are the camelCase wire spelling of `SNAPUNIT` (`snap_spacing`).
  assert.equal(field.wire, 'snapSpacing');
  assert.equal(field.key, 'snapSpacing');
  // The range mirrors `snap_spacing_is_valid` (finite, strictly positive) plus a
  // typo guard; the host re-validates and its refusal is authoritative.
  assert.equal(field.min, Number.MIN_VALUE);
  assert.equal(field.max, 1_000_000);
  assert.equal(field.unitKey, 'options.unit.drawing_units');
  assert.equal(field.labelKey, 'options.field.snapSpacing');
  assert.equal(field.helpKey, 'options.help.snapSpacing');
  assert.ok(fieldsForTab('drafting').includes(field));

  // Seeded from the snapshot (a fraction survives as text), validated, diffed.
  const wire = snapshot({ snapSpacing: 2.5 });
  assert.equal(draftFromSettings(wire).snapSpacing, '2.5');
  assert.equal(validateField('snapSpacing', draftFromSettings(wire).snapSpacing), null);
  // A textually different equal value is not a change.
  assert.deepEqual(dirtyFields({ ...draftFromSettings(wire), snapSpacing: '2.50' }, wire), []);
  const draft = { ...draftFromSettings(wire), snapSpacing: '0.5' };
  assert.deepEqual(applyPayload(draft, wire), [
    { field: 'snapSpacing', key: 'snapSpacing', value: 0.5 },
  ]);

  // The very same staged write path as every other writable field: one typed
  // `cad_set_setting` call, a JSON **number** (never a string the host would
  // read as text and refuse).
  const granted = recordingInvoke({ accepted: true });
  assert.deepEqual(await writeAll(granted.invoke, applyPayload(draft, wire)), { kind: 'accepted' });
  assert.deepEqual(granted.calls, [
    { command: 'cad_set_setting', args: { key: 'snapSpacing', value: 0.5 } },
  ]);
  // A refusal keeps the host's code and names the field it came from.
  const refused = recordingInvoke(() => { throw 'settings.invalid_value: spacing must be > 0'; });
  assert.deepEqual(await writeAll(refused.invoke, applyPayload(draft, wire)), {
    kind: 'failed', field: 'snapSpacing', key: 'snapSpacing', code: 'settings.invalid_value',
  });
  // And the re-read check recognises the written real, so settle cannot claim a
  // value the host does not have.
  const entry = { field: 'snapSpacing', key: 'snapSpacing', value: 0.5 };
  assert.equal(entryVisible(snapshot({ snapSpacing: 0.5 }), entry), true);
  assert.equal(entryVisible(snapshot({ snapSpacing: 2.5 }), entry), false);

  // Both catalogs carry the row's copy, and it reads as drawing units.
  assert.equal(zh[field.labelKey], '捕捉间距');
  assert.equal(en[field.labelKey], 'Snap spacing');
  assert.equal(zh[field.unitKey], '单位');
  assert.equal(en[field.unitKey], 'units');
  assert.ok(zh[field.helpKey].trim().length > 0);
  assert.ok(en[field.helpKey].trim().length > 0);

  // Rendered by the shared numeric editor, not a bespoke control.
  const dialog = [
    await readModule('components/OptionsDialog.tsx'),
    await readModule('components/OptionsFields.tsx'),
    await readModule('components/OptionControl.tsx'),
  ].join('\n');
  assert.ok(!dialog.includes('snapSpacing'), 'no special case for this field');
  assert.ok(dialog.includes("case 'real':"));
  assert.ok(dialog.includes("inputMode={decimal ? 'decimal' : 'numeric'}"));
  assert.ok(dialog.includes("step={decimal ? 'any' : undefined}"));
  assert.ok(dialog.includes('t(field.unitKey)'));
});

test('the left drag scheme is a generic boolean selection row, written through cad_set_setting', async () => {
  const field = fieldById('leftDragPans');
  assert.equal(field.kind, 'bool');
  assert.equal(field.tab, 'selection');
  // The snapshot field, the write key and the persisted leaf are the same
  // camelCase spelling, so the three cannot drift apart.
  assert.equal(field.wire, 'leftDragPans');
  assert.equal(field.key, 'leftDragPans');
  assert.equal(field.labelKey, 'options.field.leftDragPans');
  assert.equal(field.helpKey, 'options.help.leftDragPans');
  assert.ok(fieldsForTab('selection').includes(field));

  // Seeded from the host snapshot, never from a local default.
  const wire = snapshot({ leftDragPans: true });
  assert.equal(draftFromSettings(wire).leftDragPans, true);
  assert.equal(draftFromSettings({}).leftDragPans, null);
  // A host that does not report it: not dirty, never written.
  assert.deepEqual(dirtyFields(draftFromSettings({}), {}), []);
  assert.deepEqual(applyPayload(draftFromSettings({}), {}), []);
  // An equal value is not a change.
  assert.deepEqual(dirtyFields({ ...draftFromSettings(wire), leftDragPans: true }, wire), []);

  // Changing it stages exactly one typed boolean write.
  const draft = { ...draftFromSettings(wire), leftDragPans: false };
  assert.deepEqual(applyPayload(draft, wire), [
    { field: 'leftDragPans', key: 'leftDragPans', value: false },
  ]);
  const granted = recordingInvoke({ accepted: true });
  assert.deepEqual(await writeAll(granted.invoke, applyPayload(draft, wire)), { kind: 'accepted' });
  assert.deepEqual(granted.calls, [
    { command: 'cad_set_setting', args: { key: 'leftDragPans', value: false } },
  ]);
  // The re-read check recognises the written boolean.
  const entry = { field: 'leftDragPans', key: 'leftDragPans', value: false };
  assert.equal(entryVisible(snapshot({ leftDragPans: false }), entry), true);
  assert.equal(entryVisible(snapshot({ leftDragPans: true }), entry), false);

  // A non-boolean is the host's stable refusal, mirrored here.
  assert.equal(validateField('leftDragPans', true), null);
  assert.equal(validateField('leftDragPans', false), null);
  for (const bad of ['on', 'true', 1, null]) {
    assert.equal(validateField('leftDragPans', bad), SETTINGS_ERROR.invalidValue, String(bad));
  }

  // Both catalogs carry the row's copy.
  assert.equal(zh[field.labelKey], '左键拖动平移');
  assert.equal(en[field.labelKey], 'Left-drag pans');
  assert.ok(zh[field.helpKey].trim().length > 0);
  assert.ok(en[field.helpKey].trim().length > 0);

  // Rendered by the shared boolean editor: no per-field branch in the dialog.
  const dialog = [
    await readModule('components/OptionsDialog.tsx'),
    await readModule('components/OptionsFields.tsx'),
    await readModule('components/OptionControl.tsx'),
  ].join('\n');
  assert.ok(!dialog.includes('leftDragPans'), 'no special case for this field');
  assert.ok(dialog.includes("case 'bool':"));
});

test('the options popup kind is allowlisted and carries no payload', () => {
  assert.ok(POPUP_KINDS.includes('options'));
  assert.deepEqual(popupView('options', undefined), {
    kind: 'options', requestedKind: 'options',
  });
  // A payload with settings-shaped fields is ignored: the dialog reads the
  // snapshot itself, so an injected one can never become the baseline.
  const injected = popupView('options', { kind: 'options', grid: false, crosshairPercent: 99 });
  assert.deepEqual(injected, { kind: 'options', requestedKind: 'options' });
});

test('the model is pure and the dialog owns no IPC text of its own', async () => {
  const model = await readModule('options/options.ts');
  // No JSX/React/DOM in the model: it is importable from a node test.
  for (const forbidden of ["from 'react'", 'React.', 'document.', 'window.', '<div']) {
    assert.ok(!model.includes(forbidden), `options.mjs must stay pure: ${forbidden}`);
  }
  // Both IPC names are declared once, in the model.
  assert.ok(model.includes(`'cad_settings'`));
  assert.ok(model.includes(`'cad_set_setting'`));

  // The footer (Cancel/Apply/OK) and the field editors are their own components.
  const dialog = [
    await readModule('components/OptionsDialog.tsx'),
    await readModule('components/OptionsFields.tsx'),
    await readModule('components/OptionControl.tsx'),
    await readModule('components/OptionsFooter.tsx'),
  ].join('\n');
  assert.ok(dialog.includes("from '../options/options.ts'"));
  assert.ok(dialog.includes('setLocale'));
  assert.ok(dialog.includes('storeLocale'));
  // The dialog never builds the write IPC or the payload itself: it calls the
  // helpers above, so the wire contract has exactly one owner.
  assert.ok(!dialog.includes('SETTINGS_WRITE_COMMAND'));
  assert.ok(dialog.includes('writeAll('));
  assert.ok(dialog.includes('applyPayload('));
  // Cancel/Escape close without writing: only Apply and OK call `commit`.
  assert.match(dialog, /onClick=\{onClose\}>\{t\(OPTIONS_KEYS\.cancel\)\}/);
  assert.match(dialog, /commit\('apply'\)/);
  assert.match(dialog, /onCommit\('close'\)/);
  // Keyboard closing is PopupOverlay's (Escape), not a second local handler.
  assert.ok(!/['"]Escape['"]/.test(dialog), 'the dialog must not handle Escape itself');
});

test('every entry point opens the same host-owned popup, and Plugins selects its page', async () => {
  const app = await readShellSource();
  const selectors = await readModule('commands/local-selectors.ts');
  // The typed word is intercepted before the command is admitted.
  assert.ok(selectors.includes('isOptionsCommand(text)'), 'the command line must intercept OPTIONS');
  assert.ok(app.indexOf('runLocalSelector(text') < app.indexOf('submitting.current = true'), 'the intercept runs first');
  // One opener for the dialog: a plain open clears the deep-link slot, so a
  // stale File > Plugins request can never hijack it.
  assert.ok(app.includes("import { openOptionsDialog } from './options/open-options.ts'"));
  assert.ok(app.includes('requestOptions: tab => openOptionsDialog(requestOpenPopup, tab)'));
  assert.ok(app.includes('openOptionsPopup: () => openOptionsDialog(requestOpenPopup)'));
  assert.ok(app.includes("action === 'options'"));
  assert.ok(app.includes("action === 'plugins'"));
  // File > Plugins is the only caller that carries a page, and it opens the very
  // same Options dialog (never a second popup kind).
  assert.ok(app.includes("openOptionsDialog(requestOpenPopup, 'plugins')"));
  assert.equal(app.includes("requestOpenPopup('plugins')"), false);
  assert.ok(app.indexOf("action === 'plugins'") < app.indexOf("openOptionsDialog(requestOpenPopup, 'plugins')"));

  const ribbon = await readModule('ribbon/panel-items.ts');
  const actions = await readModule('ribbon/actions.ts');
  assert.ok(actions.includes("options: 'options'"));
  assert.ok(actions.includes("plugins: 'plugins'"));
  assert.ok(ribbon.includes('labelKey: OPTIONS_KEYS.ribbonEntry'));
  assert.ok(ribbon.includes("action: 'options'"));
  // The Plugins entry is a File-tab action with its own label key, never a
  // router command (the dialog and its page selection are chrome-local).
  assert.ok(ribbon.includes("labelKey: 'file.plugins'"));
  assert.ok(ribbon.includes('action: SHELL_ACTIONS.plugins'));

  const status = await readModule('components/StatusBar.tsx');
  assert.ok(status.includes('shell.openOptionsPopup'));
  assert.ok(status.includes('OPTIONS_KEYS.title'));
  assert.ok(!/statusbar__workspace"\s+disabled/.test(status), 'the settings button is enabled now');
});

test('the dialog card size is UI-owned, not a mirror of a host window', async () => {
  // The metrics split into the dialog chrome and the Options surfaces.
  const layout = `${await readModule('popup/popup-layout-dialog.ts')}\n${await readModule('popup/popup-layout-options.ts')}`;
  assert.ok(layout.includes('export const OPTIONS_WIDTH = 720;'));
  assert.ok(layout.includes('export const OPTIONS_HEIGHT = 560;'));
  assert.ok(layout.includes('export const POPUP_CARD_SIZE = Object.freeze({'));
  // The label column is responsive inside the dialog instead of a fixed 148px.
  assert.ok(layout.includes("gridTemplateColumns: 'minmax(120px, 28%) minmax(0, 1fr)'"));
  // No host window exists any more: the former Rust constants must be gone.
  const rust = await readSplitSource(new URL('../../../crates/cad-ui-core/src/popup/mod.rs', import.meta.url));
  assert.equal(rust.includes('pub const OPTIONS_WIDTH'), false);
  assert.equal(rust.includes('pub const OPTIONS_HEIGHT'), false);
  assert.ok(rust.includes('PopupKind::Options'));
  assert.ok(rust.includes('"options" => Ok(Self::Options)'));
});
