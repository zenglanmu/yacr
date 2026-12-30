// Options dialog audit: focus/opener contract, Escape ownership, busy/commit
// races, every section's real settings/plugin channels, validation, a11y
// attributes, catalog-key closure and the options stylesheet's scoping /
// touch-size / narrow-window rules.
//
// These are source/behaviour assertions plus the pure options model, not a
// rendered-DOM mount: the React tree is not mounted under Node here, and no
// build/test command is run by the suite.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createTranslator } from '../src/i18n.ts';
import {
  OPTIONS_FIELDS,
  OPTIONS_KEYS,
  OPTIONS_TABS,
  SETTINGS_READ_COMMAND,
  SETTINGS_WRITE_COMMAND,
  applyPayload,
  dirtyFields,
  draftFromSettings,
  fieldsForTab,
  isOptionsCommand,
  optionsTabs,
  settleSettings,
  tabById,
  validateDraft,
  validateField,
  writeAll,
  writeSetting,
} from '../src/options/options.ts';
import {
  PENDING_PAGES,
  PENDING_UNAVAILABLE_KEY,
  pageHasRealFields,
  pendingPageKeys,
  pendingTab,
} from '../src/options/options-pending.ts';
import {
  FILES_ACTIONS,
  FILES_CATEGORIES,
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  supportPathsPayload,
} from '../src/options/options-files.ts';
import { PROFILES_ACTIONS } from '../src/options/profiles.ts';
import {
  readPluginStatus,
  setPluginEnabled,
  uninstallPlugin,
} from '../src/plugins/plugin-manager.ts';
import { readCatalog, readModule } from './helpers.ts';

const zh = await readCatalog('zh-CN');
const en = await readCatalog('en');
const tEn = createTranslator({ 'zh-CN': zh, en }, 'en');

const CJK = /[\u3400-\u4dbf\u4e00-\u9fff\u3000-\u303f\uff00-\uffef]/;
const PRODUCT = /\b(?:AutoCAD|Revit|SolidWorks|ArchiCAD|BricsCAD)\b/i;
const DEV_NOTE = /\b(?:TODO|FIXME|XXX|HACK)\b/;

const OPTIONS_SOURCE_FILES = [
  'components/OptionsDialog.tsx',
  'components/OptionsFields.tsx',
  'components/OptionsFilesView.tsx',
  'components/OptionsFooter.tsx',
  'components/OptionsPendingView.tsx',
  'components/OptionsPluginRow.tsx',
  'components/OptionsPlugins.tsx',
  'components/OptionsPluginsStates.tsx',
  'components/OptionControl.tsx',
  'components/options.css',
  'options/options.ts',
  'options/options-draft.ts',
  'options/options-tables.ts',
  'options/options-files.ts',
  'options/options-pending.ts',
  'options/options-pending-fields.ts',
  'options/plugins-view.ts',
  'options/profiles.ts',
];

const OPTIONS_COMPONENTS = [
  'components/OptionsDialog.tsx',
  'components/OptionsFields.tsx',
  'components/OptionsFilesView.tsx',
  'components/OptionsFooter.tsx',
  'components/OptionsPendingView.tsx',
  'components/OptionsPluginRow.tsx',
  'components/OptionsPlugins.tsx',
  'components/OptionsPluginsStates.tsx',
  'components/OptionControl.tsx',
];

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
    snapSpacing: 10,
    pickboxSize: 6,
    apertureSize: 12,
    leftDragPans: false,
    orbitSensitivityPercent: 100,
    gpuStorageDisabled: true,
    gpuBudgetPercent: 80,
    importMaxMeshEdges: 16_000_000,
    plotFormat: 'svg',
    dxfVersion: '2010',
    acisVersion: '7.0',
    fontsDir: '/usr/share/fonts',
    fontsDirOverride: '/usr/share/fonts',
    theme: 'dark',
    wgpu_backend: 'auto',
    drawingUnit: 'drawing',
    displayUnit: 'drawing',
    unitPrecision: 3,
    recoveryInterval: 60,
    ...overrides,
  };
}

function recordingInvoke(handler) {
  const calls = [];
  const invoke = async (command, args) => {
    calls.push(args === undefined ? { command } : { command, args });
    return typeof handler === 'function' ? handler(command, args, calls.length) : handler;
  };
  return { invoke, calls };
}

function pluginFrame(overrides = {}) {
  return {
    supported: true,
    carrier: 'linux',
    plugins: [],
    activeDecoder: null,
    sessionActiveDecoder: null,
    restartRequired: false,
    diagnostics: [],
    ...overrides,
  };
}

function stripComments(text) {
  return text.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');
}

function escapeRegExp(text) {
  return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

/** Every comma-separated selector in a stylesheet. */
function selectorsOf(css) {
  const code = css.replace(/\/\*[\s\S]*?\*\//g, '');
  const out = [];
  const pattern = /([^{}]+)\{/g;
  let match;
  while ((match = pattern.exec(code)) !== null) {
    for (const part of match[1].split(',')) {
      const selector = part.trim();
      if (selector !== '') out.push(selector);
    }
  }
  return out;
}

/** Raw declaration text of the first rule whose selector list matches. */
function ruleBody(css, selector) {
  const pattern = new RegExp(`${escapeRegExp(selector)}\\s*\\{([^}]*)\\}`, 'g');
  const match = pattern.exec(css.replace(/\/\*[\s\S]*?\*\//g, ''));
  return match === null ? '' : match[1];
}

function px(value) {
  const match = /^(-?[\d.]+)px$/.exec(value ?? '');
  return match === null ? Number.NaN : Number(match[1]);
}

/** Read the one declaration value from a rule body. */
function decl(body, name) {
  const pattern = new RegExp(`(?:^|;)\\s*${escapeRegExp(name)}\\s*:\\s*([^;]+)`);
  const match = pattern.exec(body);
  return match === null ? undefined : match[1].replace(/\s+/g, ' ').trim();
}

// --- entry point and real host channels ------------------------------------

test('every open path reaches the one host popup and the requested page is consumed once', async () => {
  const opener = await readModule('options/open-options.ts');
  assert.ok(opener.includes('requestOptionsTab(tab);'));
  assert.ok(opener.includes("requestOpenPopup('options')"));
  // A plain open clears the deep-link slot; only the host owns the popup kind.
  assert.equal(/requestOpenPopup\('(?!options')/.test(opener), false);

  const shell = await readModule('shell/shell-value.ts');
  assert.ok(shell.includes("action === 'options'"));
  assert.ok(shell.includes('openOptionsDialog(requestOpenPopup)'));
  assert.ok(shell.includes("action === 'plugins'"));
  assert.ok(shell.includes("openOptionsDialog(requestOpenPopup, 'plugins')"));
  assert.ok(shell.includes("action === 'conceptExtensionManager'"));
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('resolveOptionsTabId(takeOptionsTab())'));
  assert.ok(dialog.includes('tabs.some(entry => entry.id === requested)'));
});

test('the dialog talks to the host only through the settings helpers (no raw invoke names)', async () => {
  assert.equal(SETTINGS_READ_COMMAND, 'cad_settings');
  assert.equal(SETTINGS_WRITE_COMMAND, 'cad_set_setting');
  assert.equal(isOptionsCommand(' options '), true);
  assert.equal(isOptionsCommand('OPTIONS2'), false);

  for (const name of [
    'components/OptionsDialog.tsx',
    'components/OptionsFields.tsx',
    'components/OptionsFilesView.tsx',
    'components/OptionsPlugins.tsx',
    'components/OptionsPluginRow.tsx',
    'components/OptionsPluginsStates.tsx',
    'components/OptionsPendingView.tsx',
  ]) {
    const source = await readModule(name);
    assert.equal(
      /invoke\(\s*['"]/.test(source),
      false,
      `${name} must not name a host command directly`,
    );
  }
  const dialog = await readModule('components/OptionsDialog.tsx');
  assert.ok(dialog.includes('readSettings(invoke)'));
  assert.ok(dialog.includes('writeAll(invoke, entries)'));
  assert.ok(dialog.includes('settleSettings(invoke, entries)'));
  const files = await readModule('components/OptionsFilesView.tsx');
  assert.ok(files.includes('writeSetting(invoke, SUPPORT_FILE_SEARCH_PATHS_KEY, expected)'));
  assert.ok(files.includes('settleSupportPaths(invoke, expected)'));
  const plugins = await readModule('components/OptionsPlugins.tsx');
  for (const call of [
    'readPluginStatus(invoke)',
    'setPluginEnabled(invoke, row.id, enabled)',
    'uninstallPlugin(invoke, row.id)',
    'installPluginFile(invoke, file)',
  ]) {
    assert.ok(plugins.includes(call), `plugins tab uses ${call}`);
  }
  // No second implementation of the plugin IPC lives in the tab.
  assert.equal(/cad_plugin_/.test(plugins), false);
});

test('the staged path binds every field value to its real write key', () => {
  const wire = snapshot();
  const draft = draftFromSettings(wire, 'en');
  assert.equal(draft.theme, 'dark');
  assert.equal(draft.grid, true);
  assert.equal(draft.crosshairSize, '5');
  assert.equal(draft.wgpuBackend, 'auto');
  // A clean seed writes nothing.
  assert.deepEqual(applyPayload(draft, wire), []);
  assert.deepEqual(dirtyFields(draft, wire, 'en'), []);

  // Two changed rows produce the typed write keys, in field-table order.
  const changed = { ...draft, theme: 'light', crosshairSize: '25' };
  assert.deepEqual(applyPayload(changed, wire), [
    { field: 'theme', key: 'theme', value: 'light' },
    { field: 'crosshairSize', key: 'crosshairSize', value: 25 },
  ]);

  // The language row is not a `cad_settings` key: it never enters the payload.
  const languageDraft = { ...draft, language: 'zh-CN' };
  assert.equal(languageDraft.language, 'zh-CN');
  assert.equal(applyPayload(languageDraft, wire).some(entry => entry.field === 'language'), false);
});

test('writeAll and settleSettings use the real cad_set_setting / cad_settings round trip', async () => {
  const wire = snapshot();
  const draft = { ...draftFromSettings(wire, 'en'), theme: 'light', crosshairSize: '25' };
  const entries = applyPayload(draft, wire);
  const written = recordingInvoke({ accepted: true });
  assert.deepEqual(await writeAll(written.invoke, entries), { kind: 'accepted' });
  assert.deepEqual(written.calls, [
    { command: 'cad_set_setting', args: { key: 'theme', value: 'light' } },
    { command: 'cad_set_setting', args: { key: 'crosshairSize', value: 25 } },
  ]);

  // A refusal names the field and key that produced it; the rest do not run.
  const refused = recordingInvoke((command, args) => {
    if (args?.key === 'crosshairSize') throw 'settings.invalid_value: bad';
    return { accepted: true };
  });
  assert.deepEqual(await writeAll(refused.invoke, entries), {
    kind: 'failed', field: 'crosshairSize', key: 'crosshairSize', code: 'settings.invalid_value',
  });
  assert.equal(refused.calls.length, 2);

  // The confirmation re-reads the snapshot and only reports ok when the values
  // are really visible; a stale snapshot stays stale.
  const settledWire = snapshot({ theme: 'light', crosshairPercent: 25 });
  const settled = recordingInvoke(() => settledWire);
  const ok = await settleSettings(settled.invoke, entries, { attempts: 1, delayMs: 0, sleep: async () => {} });
  assert.equal(ok.kind, 'ok');
  assert.equal(settled.calls.every(call => call.command === 'cad_settings'), true);

  const stale = recordingInvoke(() => snapshot());
  const staleResult = await settleSettings(stale.invoke, entries, { attempts: 1, delayMs: 0, sleep: async () => {} });
  assert.equal(staleResult.kind, 'stale');
});

test('the theme and language controls use their real confirmed channels', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  // Theme: never applied while staging, only after the read-back shows the value.
  assert.ok(dialog.includes("import { THEME_SETTING_KEY, applyConfirmedTheme } from '../theme/theme.ts'"));
  assert.ok(dialog.includes('entries.some(entry => entry.key === THEME_SETTING_KEY)'));
  assert.ok(dialog.includes('applyConfirmedTheme(settled.settings.theme)'));
  const failedAt = dialog.indexOf('if (settled.kind !== \'ok\')');
  const applyAt = dialog.indexOf('applyConfirmedTheme(settled.settings.theme)');
  assert.ok(failedAt > 0 && applyAt > failedAt, 'theme applies only past the failed/stale branch');
  // Language: localStorage-backed storeLocale + shared i18n context, not a setting write.
  assert.ok(dialog.includes('storeLocale(language);'));
  assert.ok(dialog.includes('setLocale(language as Locale);'));
  assert.ok(dialog.includes('languageChanged(draft, baselineLocale)'));
});

test('Files writes the whole ordered list under its real key and confirms by read-back', async () => {
  assert.equal(SUPPORT_FILE_SEARCH_PATHS_KEY, 'supportFileSearchPaths');
  const payload = supportPathsPayload([' /opt/a ', '/opt/b']);
  assert.deepEqual(payload, ['/opt/a', '/opt/b']);
  const written = recordingInvoke({ accepted: true });
  assert.deepEqual(await writeSetting(written.invoke, SUPPORT_FILE_SEARCH_PATHS_KEY, payload), {
    kind: 'accepted',
  });
  assert.deepEqual(written.calls, [
    { command: 'cad_set_setting', args: { key: 'supportFileSearchPaths', value: ['/opt/a', '/opt/b'] } },
  ]);
  const view = await readModule('components/OptionsFilesView.tsx');
  expectIncludes(view, [
    'filesActionState(selection, paths.length, canPick)',
    'FILES_ACTIONS.map',
    'onSettingsAdopted(settled.settings)',
    "renderReal('fontsDir')",
    "renderReal('fontsDirEffective')",
  ]);
});

test('Plugins uses the real plugin-manager IPC and never claims a live reload', async () => {
  const calls = recordingInvoke(command => {
    if (command === 'cad_plugin_enable') {
      return { accepted: true, restartRequired: true, status: pluginFrame({ restartRequired: true }) };
    }
    if (command === 'cad_plugin_uninstall') {
      return { accepted: true, restartRequired: false, status: pluginFrame() };
    }
    if (command === 'cad_plugin_status') return pluginFrame();
    throw new Error(`unexpected ${command}`);
  });
  const enabled = await setPluginEnabled(calls.invoke, 'tch', false);
  assert.equal(enabled.accepted, true);
  assert.equal(enabled.restartRequired, true);
  assert.deepEqual(calls.calls[0], { command: 'cad_plugin_enable', args: { id: 'tch', enabled: false } });
  const removed = await uninstallPlugin(calls.invoke, 'tch');
  assert.equal(removed.accepted, true);
  assert.deepEqual(calls.calls[1], { command: 'cad_plugin_uninstall', args: { id: 'tch' } });
  const frame = await readPluginStatus(calls.invoke);
  assert.equal(frame.supported, true);
  assert.deepEqual(calls.calls.map(call => call.command), [
    'cad_plugin_enable', 'cad_plugin_uninstall', 'cad_plugin_status',
  ]);

  const plugins = await readModule('components/OptionsPlugins.tsx');
  expectIncludes(plugins, [
    'result.accepted === true',
    'setMutationRestart(true)',
    "t('plugins.restart')",
    'subscribeVendorSettled',
    'lastVendorSettled',
  ]);
  // No fake success sentence and no auto-restart path.
  assert.equal(/location\.reload|window\.location/.test(plugins), false);
  assert.equal(/plugins\.success|Installed successfully/i.test(plugins), false);
});

// --- focus, Escape, busy/commit race ---------------------------------------

test('the dialog takes initial focus, traps Tab in its card and restores the opener', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  expectIncludes(dialog, [
    'const FOCUSABLE = [',
    "'button:not([disabled])'",
    "'input:not([disabled])'",
    "'select:not([disabled])'",
    "'textarea:not([disabled])'",
    "'[href]'",
    "'[tabindex]:not([tabindex=\"-1\"])'",
    'const previous = document.activeElement;',
    'document.getElementById(`options-tab-${activeTab}`)',
    'closest<HTMLElement>(\'[role="dialog"]\')',
    'previous instanceof HTMLElement && previous.isConnected',
    'previous.focus({ preventScroll: true });',
    "window.addEventListener('keydown', onKeyDown, true)",
    "window.removeEventListener('keydown', onKeyDown, true)",
    "if (event.key !== 'Tab' || event.defaultPrevented) return;",
    'const inside = active !== null && card.contains(active);',
    'if (event.shiftKey && (!inside || active === first))',
    'last.focus();',
    'first.focus();',
  ]);
  // The card includes the overlay header close button: the cycle is queried on
  // the nearest role=dialog, not only on the options shell.
  assert.ok(dialog.includes('const card = root.closest<HTMLElement>(\'[role="dialog"]\') ?? root;'));
  // The dialog itself never owns Escape (PopupOverlay does).
  assert.equal(/['"]Escape['"]/.test(dialog), false);
  // No stray vertical/arrow key capture in the horizontal tab strip.
  assert.equal(dialog.includes('ArrowUp'), false);
  assert.equal(dialog.includes('ArrowDown'), false);

  const overlay = await readModule('components/PopupOverlay.tsx');
  expectIncludes(overlay, [
    'role="dialog"',
    "aria-modal={popup?.modal === true ? 'true' : undefined}",
    'aria-label={dialogTitle || undefined}',
    "if (event.key !== 'Escape' || event.defaultPrevented) return;",
    'if (event.isComposing || event.keyCode === 229) return;',
    'requestClose();',
    'closePopup(invoke)',
  ]);
});

test('commit is guarded synchronously so two clicks cannot both write, and busy disables Apply/OK', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  expectIncludes(dialog, [
    'const committingRef = useRef(false);',
    'if (!draft || !settings || busy || committingRef.current) return;',
    'committingRef.current = true;',
    'committingRef.current = false;',
    'disabled={!ready || busy || dirtyCount === 0 || hasLocalErrors}',
    'disabled={busy || (!pluginsTab && !ready)}',
    'aria-busy={busy || undefined}',
    "if (pluginsTab && !ready) {",
  ]);
  // The guard is set before the first await and cleared on both the refusal and
  // the settled branches.
  const guardAt = dialog.indexOf('committingRef.current = true;');
  const writeAt = dialog.indexOf('const written = await writeAll(invoke, entries);');
  assert.ok(guardAt > 0 && writeAt > guardAt);
  const cleared = dialog.split('committingRef.current = false;').length - 1;
  assert.ok(cleared >= 3, `expected guard clears on every exit, saw ${cleared}`);

  const files = await readModule('components/OptionsFilesView.tsx');
  expectIncludes(files, [
    'const inFlight = useRef(false);',
    'if (busy || inFlight.current) return false;',
    'inFlight.current = true;',
    'inFlight.current = false;',
    'aria-busy={busy || undefined}',
  ]);
  const plugins = await readModule('components/OptionsPlugins.tsx');
  assert.ok(plugins.includes('if (inFlight.current) return false;'));
  assert.ok(plugins.includes('inFlight.current = true;'));
  assert.ok(plugins.includes('aria-busy={busy || undefined}'));
  // Focus restored after a mutation waits for the busy render, because the
  // target control is disabled while `busy` is true.
  assert.ok(plugins.includes('const focusSoon = useCallback'));
  assert.ok(plugins.includes('window.setTimeout(() => {'));
  assert.ok(plugins.includes('if (alive.current) target()?.focus();'));
});

// --- sections, fields, validation, accessibility ---------------------------

test('every tab and section owns the fields it claims (and placeholders stay honest)', () => {
  assert.deepEqual(OPTIONS_TABS.map(tab => tab.id), [
    'files', 'display', 'openSave', 'plot', 'system', 'user', 'drafting', 'modeling3d',
    'selection', 'profiles', 'plugins',
  ]);
  assert.deepEqual(optionsTabs().map(tab => tab.id), OPTIONS_TABS.map(tab => tab.id));
  assert.deepEqual(OPTIONS_TABS.filter(tab => tab.pending === true).map(tab => tab.id), ['system']);
  assert.deepEqual(
    OPTIONS_TABS.filter(tab => tab.selfRendered === true).map(tab => tab.id),
    ['profiles', 'plugins'],
  );
  for (const field of OPTIONS_FIELDS) {
    assert.ok(tabById(field.tab), `${field.id} points at a declared tab`);
    assert.notEqual(field.tab, 'plugins', `${field.id} must not sit on the extension tab`);
  }
  // Files owns the two font rows and renders the real tree; System is the only
  // unmodelled shell and owns no field at all; Plugins/Profiles are self-rendered.
  assert.deepEqual(fieldsForTab('files').map(field => field.id), ['fontsDir', 'fontsDirEffective']);
  assert.deepEqual(fieldsForTab('plugins'), []);
  assert.deepEqual(fieldsForTab('system'), []);
  assert.equal(pageHasRealFields(PENDING_PAGES.system), false);
  assert.equal(pageHasRealFields(PENDING_PAGES.files), true);
  assert.equal(pendingTab('plugins'), null);
  for (const tab of ['display', 'openSave', 'plot', 'user', 'drafting', 'modeling3d', 'selection']) {
    assert.ok(fieldsForTab(tab).length > 0, `${tab} has at least one real field`);
    assert.equal(pageHasRealFields(PENDING_PAGES[tab]), true, `${tab} renders its real rows in groups`);
  }
});

test('the client validation mirror rejects malformed values for every control kind', () => {
  const invalid = 'settings.invalid_value';
  assert.equal(validateField('grid', 'true'), invalid);
  assert.equal(validateField('grid', true), null);
  assert.equal(validateField('crosshairSize', '0'), invalid);
  assert.equal(validateField('crosshairSize', '101'), invalid);
  assert.equal(validateField('crosshairSize', '5'), null);
  assert.equal(validateField('snapSpacing', '0'), invalid);
  assert.equal(validateField('snapSpacing', '2.5'), null);
  assert.equal(validateField('backgroundModel', 'red'), invalid);
  assert.equal(validateField('backgroundModel', '#aabbcc'), null);
  assert.equal(validateField('theme', 'blue'), invalid);
  assert.equal(validateField('theme', 'light'), null);
  assert.equal(validateField('plotFormat', 'eps'), 'settings.invalid_plot_format');
  assert.equal(validateField('plotFormat', 'pdf'), null);
  assert.equal(validateField('language', 'fr'), invalid);
  assert.equal(validateField('language', 'en'), null);
  assert.equal(validateField('no-such-field', 'x'), 'settings.unknown_key');

  // A bad draft is reported per field and blocks before any write.
  const draft = { ...draftFromSettings(snapshot(), 'en'), crosshairSize: '101', backgroundModel: 'red' };
  const errors = validateDraft(draft);
  assert.equal(errors.crosshairSize, invalid);
  assert.equal(errors.backgroundModel, invalid);
  assert.ok(Object.keys(errors).length >= 2);
});

test('accessibility attributes are present on dialog, fields, errors and busy states', async () => {
  const dialog = await readModule('components/OptionsDialog.tsx');
  expectIncludes(dialog, [
    'role="tablist"',
    'aria-orientation="horizontal"',
    'role="tab"',
    'aria-selected={selected}',
    'aria-controls={PANEL_ID}',
    'role="tabpanel"',
    'aria-labelledby={tab ? `options-tab-${tab}` : undefined}',
    'aria-label={tab ? undefined : label}',
    'aria-busy={busy || undefined}',
    'tabIndex={-1}',
    'role="alert"',
    'role="status" aria-live="polite"',
  ]);
  const fields = await readModule('components/OptionsFields.tsx');
  expectIncludes(fields, [
    'aria-invalid={invalid || undefined}',
    'aria-describedby={description}',
    'htmlFor={ids.input}',
    'id={ids.help}',
    'id={ids.error}',
    'role="alert"',
    'return error ? `${ids.help} ${ids.error}` : ids.help;',
    'role="status"',
  ]);
  const control = await readModule('components/OptionControl.tsx');
  expectIncludes(control, [
    'aria-invalid={error ? true : undefined}',
    'aria-describedby={description}',
    'disabled={missing}',
  ]);
  const files = await readModule('components/OptionsFilesView.tsx');
  expectIncludes(files, [
    'role="tree"',
    'role="treeitem"',
    'aria-selected={categorySelected}',
    'aria-selected={pathSelected}',
    'aria-expanded={editable ? true : undefined}',
    'aria-invalid={error ? true : undefined}',
    "aria-describedby={error ? 'options-files-error' : undefined}",
    'id="options-files-error"',
    'role="alert"',
    'role="status" aria-live="polite"',
  ]);
  const plugins = await readModule('components/OptionsPlugins.tsx');
  expectIncludes(plugins, [
    'aria-busy={busy || undefined}',
    'aria-describedby={`${INSTALL_FILE_ID} ${INSTALL_WARNING_ID}`}',
    'role="alert"',
  ]);
  const pluginRow = await readModule('components/OptionsPluginRow.tsx');
  expectIncludes(pluginRow, [
    'aria-describedby={`${ids.meta} ${ids.state}`}',
    'aria-describedby={ids.confirm}',
  ]);
  const states = await readModule('components/OptionsPluginsStates.tsx');
  expectIncludes(states, [
    'aria-busy="true"',
    'role="status" aria-live="polite"',
    'role="alert"',
  ]);
  const pending = await readModule('components/OptionsPendingView.tsx');
  expectIncludes(pending, [
    'aria-describedby={reasonId}',
    'aria-disabled="true"',
    'data-pending="true"',
  ]);
  // Disabled placeholders still carry no event handler of their own.
  const pendingSlice = pending.slice(pending.indexOf('const PENDING_ID_PREFIX'));
  for (const handler of ['onClick', 'onChange', 'onInput', 'onSubmit', 'onBlur', 'onFocus']) {
    assert.equal(pendingSlice.includes(handler), false, `pending placeholders must not own ${handler}`);
  }
});

// --- catalog closure, no hardcoded copy, no new keys -----------------------

test('every key the dialog reads exists in both catalogs and the two catalogs match', async () => {
  const keys = new Set([PENDING_UNAVAILABLE_KEY]);
  for (const value of Object.values(OPTIONS_KEYS)) keys.add(value);
  for (const tab of OPTIONS_TABS) {
    for (const key of pendingPageKeys(tab.id)) keys.add(key);
  }
  for (const field of OPTIONS_FIELDS) {
    keys.add(field.labelKey);
    if (field.helpKey) keys.add(field.helpKey);
    if (field.unitKey) keys.add(field.unitKey);
    if (field.choiceKeyPrefix && field.choices) {
      for (const choice of field.choices) keys.add(`${field.choiceKeyPrefix}.${choice}`);
    }
  }
  for (const choice of ['zh-CN', 'en']) keys.add(`options.language.${choice}`);
  for (const category of FILES_CATEGORIES) keys.add(category.labelKey);
  for (const action of FILES_ACTIONS) keys.add(action.labelKey);
  for (const action of PROFILES_ACTIONS) keys.add(action.labelKey);
  // Literal t('...') keys in the option components.
  for (const name of OPTIONS_COMPONENTS) {
    const source = await readModule(name);
    for (const match of source.matchAll(/\bt\(\s*['"]([A-Za-z0-9_.]+)['"]/g)) keys.add(match[1]);
  }
  for (const key of keys) {
    assert.equal(typeof en[key], 'string', `en missing ${key}`);
    assert.equal(typeof zh[key], 'string', `zh-CN missing ${key}`);
    assert.ok(en[key].trim().length > 0, `en empty ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN empty ${key}`);
  }
  // The option/plugins/dialog keys are the same set in both catalogs (no
  // one-sided key and no key silently dropped from a translation).
  const scoped = key => key.startsWith('options.') || key.startsWith('plugins.')
    || key.startsWith('dialog.options.') || key.startsWith('file.options');
  assert.deepEqual(
    Object.keys(en).filter(scoped).sort(),
    Object.keys(zh).filter(scoped).sort(),
  );
  // The option copy stays neutral: no development tone or vendor product name.
  for (const key of keys) {
    assert.equal(PRODUCT.test(en[key]), false, `en product name in ${key}`);
    assert.equal(PRODUCT.test(zh[key]), false, `zh-CN product name in ${key}`);
    assert.equal(/not model|unmodell|in this build|placeholder/i.test(en[key]), false, `en dev tone in ${key}`);
    assert.equal(/未建模|本构建|本宿主|占位/.test(zh[key]), false, `zh dev tone in ${key}`);
  }
  assert.equal(tEn('dialog.options.title').length > 0, true);
});

test('the options modules carry no hardcoded CJK, product name or dev note', async () => {
  for (const name of OPTIONS_SOURCE_FILES) {
    const source = await readModule(name);
    assert.equal(CJK.test(source), false, `${name} carries hardcoded CJK`);
    assert.equal(DEV_NOTE.test(source), false, `${name} carries a development note`);
    assert.equal(PRODUCT.test(stripComments(source)), false, `${name} hardcodes a product name`);
  }
});

// --- stylesheet: scoping, touch targets, narrow scrolling ------------------

test('the options stylesheet stays dialog-scoped and keeps 22px touch targets', async () => {
  const css = await readModule('components/options.css');
  const selectors = selectorsOf(css);
  assert.ok(selectors.length > 40, 'the stylesheet was parsed');
  for (const selector of selectors) {
    const scoped = selector.startsWith('.options')
      || selector.startsWith(':root[data-layout="mobile"] .options')
      || selector.startsWith('.popup-overlay[data-yacr-popup="options"]');
    assert.ok(scoped, `unscoped selector in options.css: ${selector}`);
  }

  // Tabs and the compact controls meet the 22px floor; the small xs buttons and
  // native radio/checkbox glyphs are raised by the dialog-scoped floor.
  const tab = ruleBody(css, '.options-tabs .options-tab');
  assert.ok(px(decl(tab, 'height')) >= 22, 'tab height');
  const touchButtons = ruleBody(css, '.options-shell .ui-button,\n.options-shell .ui-icon-button');
  assert.ok(px(decl(touchButtons, 'min-height')) >= 22, 'dialog buttons min-height');
  assert.ok(px(decl(touchButtons, 'min-width')) >= 22, 'dialog buttons min-width');
  const touchInputs = ruleBody(css, '.options-shell input[type="checkbox"],\n.options-shell input[type="radio"]');
  assert.ok(px(decl(touchInputs, 'min-height')) >= 22, 'checkbox/radio min-height');
  const headerClose = ruleBody(css, '.popup-overlay[data-yacr-popup="options"] .palette__head .ui-icon-button');
  assert.ok(px(decl(headerClose, 'min-height')) >= 22, 'overlay close min-height');
  const treeRow = ruleBody(css, '.options-files__category,\n.options-files__path');
  assert.ok(px(decl(treeRow, 'min-height')) >= 22, 'tree row min-height');
  const pendingInput = ruleBody(css, '.options-pending__input,\n.options-pending__select,\n.options-pending__list');
  assert.ok(px(decl(pendingInput, 'height')) >= 22, 'pending input height');
  // The live path/profile editors reuse the pending input surface: the base rule
  // stays editable and only the real :disabled state greys out.
  assert.equal(decl(pendingInput, 'cursor'), undefined);
  assert.equal(decl(pendingInput, 'opacity'), undefined);
  const pendingDisabled = ruleBody(
    css,
    '.options-pending__input:disabled,\n.options-pending__select:disabled,\n.options-pending__list:disabled',
  );
  assert.equal(decl(pendingDisabled, 'cursor'), 'not-allowed');
  assert.equal(decl(pendingDisabled, 'opacity'), '.85');
});

test('the options layout scrolls inside the card and stacks on the compact layout', async () => {
  const css = await readModule('components/options.css');
  const shell = ruleBody(css, '.options-shell');
  assert.equal(decl(shell, 'overflow'), 'hidden');
  assert.equal(decl(shell, 'min-width'), '0');
  assert.equal(decl(shell, 'min-height'), '0');
  const tabs = ruleBody(css, '.options-tabs');
  assert.equal(decl(tabs, 'flex-wrap'), 'wrap');
  assert.equal(decl(tabs, 'overflow-x'), 'auto');
  assert.equal(decl(tabs, 'min-width'), '0');
  // The content column is the dialog's scroller (shared inline metrics).
  const layout = await readModule('popup/popup-layout-options.ts');
  assert.ok(layout.includes("overflow: 'auto'"));
  assert.ok(layout.includes('minHeight: 0'));
  // Each two-column section stacks on the compact layout instead of overflowing.
  for (const selector of [
    ':root[data-layout="mobile"] .options-files__layout',
    ':root[data-layout="mobile"] .options-profiles__layout',
  ]) {
    const body = ruleBody(css, selector);
    assert.equal(decl(body, 'flex-direction'), 'column', `compact layout stacks ${selector}`);
  }
  const pendingStack = ruleBody(
    css,
    ':root[data-layout="mobile"] .options-pending__layout,\n:root[data-layout="mobile"] .options-pending__columns',
  );
  assert.equal(decl(pendingStack, 'flex-direction'), 'column');
  // The pending/steps grids keep min-width 0 so a long label wraps rather than
  // widening the dialog.
  assert.ok(layout.includes("gridTemplateColumns: 'minmax(120px, 28%) minmax(0, 1fr)'"));
});

function expectIncludes(source, needles) {
  for (const needle of needles) {
    assert.ok(source.includes(needle), `missing: ${needle}`);
  }
}
