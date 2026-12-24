// Concept Preferences dialog state hook (round 196).
//
// The window keeps the rendered layer, title bar, sidebar, notices, page
// content and footer; `useConceptPreferencesDialog.ts` owns the sidebar page
// subscription, draft/baseline, host read phases, write plan, per-key writes,
// read-back settle, confirmed theme apply, Reset Workspace, Escape/focus
// effects, page order and controls builder. This suite pins that split, the
// named exports, the exact import sets, the one-way dependencies, the
// state/effect ownership and the confirm/load ordering without changing any
// window behaviour.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readModule } from './helpers.ts';

const DIALOG = 'domains/concept/ConceptPreferencesDialog.tsx';
const HOOK = 'domains/concept/useConceptPreferencesDialog.ts';
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

test('the window binds the named dialog state hook and keeps only rendered markup', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');

  // Host compatibility and the public entry stay unchanged.
  assert.match(dialog, /export function ConceptPreferencesDialog\(\)/);
  assert.match(dialog, /if \(!open\) return null;/);
  assert.match(host, /import \{ ConceptPreferencesDialog \} from '\.\/ConceptPreferencesDialog\.tsx';/);
  assert.match(host, /<ConceptPreferencesDialog \/>/);

  // The window imports and calls the hook exactly once, and keeps no local
  // state, ref, effect, shell read, settings read/write, settle or theme call.
  assert.match(dialog, /import \{ useConceptPreferencesDialog \} from '\.\/useConceptPreferencesDialog\.ts';/);
  assert.equal(dialog.split('useConceptPreferencesDialog(').length - 1, 1, 'one dialog state hook call site');
  assert.match(dialog, /} = useConceptPreferencesDialog\(\);/);
  assert.equal((dialog.match(/\buseState(?:<|\()/g) ?? []).length, 0, 'the window owns no state hooks');
  assert.equal((dialog.match(/\buseRef(?:<|\()/g) ?? []).length, 0, 'the window owns no refs');
  assert.equal((dialog.match(/\buseEffect\(/g) ?? []).length, 0, 'the window owns no effects');
  assert.equal((dialog.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'the window keeps only the open flag');
  for (const forbidden of [
    'useI18n',
    'useShell',
    'canPickDirectory',
    'readSettings(',
    'writeSetting(',
    'settleConceptPreferencesSettings(',
    'applyConfirmedTheme(',
    'conceptPreferencesWrites(',
    'applyConceptPreferencesToolbarDraft(',
    'resetConceptWorkspace(',
    'withConceptPreferences',
    'setDraft(',
    'window.addEventListener',
    'dataset.shortcutCapture',
    'EMPTY_SETTINGS',
    'const PAGES',
  ]) {
    assert.ok(!dialog.includes(forbidden), `the window must not own ${forbidden}`);
  }

  // The window renders the same measured structure and hands every shared
  // value and callback to the presentational modules.
  assert.match(dialog, /className="concept-preferences-layer"/);
  assert.match(dialog, /role="dialog"/);
  assert.match(dialog, /aria-modal="true"/);
  assert.match(dialog, /aria-labelledby="concept-preferences-title"/);
  assert.match(dialog, /<ConceptPreferencesTitleBar t=\{t\} busy=\{busy\} onClose=\{closeConceptPreferencesDialog\} \/>/);
  assert.match(dialog, /pages=\{pages\}/);
  assert.match(dialog, /onPageRef=\{\(id, node\) => \{ pageRefs\.current\[id\] = node; \}\}/);
  assert.match(dialog, /onSelect=\{selectConceptPreferencesPage\}/);
  assert.match(dialog, /onKeyDown=\{onPageKeyDown\}/);
  assert.match(dialog, /<ConceptPreferencesPageContent page=\{page\} t=\{t\} draft=\{draft\} controls=\{controls\} \/>/);
  assert.match(dialog, /onConfirm=\{\(\) => \{ void confirm\(\); \}\}/);
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/);
  assert.match(dialog, /if \(event\.target === event\.currentTarget && !busy\) closeConceptPreferencesDialog\(\);/);
  assert.match(dialog, /concept\.preferences\.loading/);
  assert.match(dialog, /concept\.preferences\.error\.load_failed/);
  assert.match(dialog, /role="status"/);
  assert.match(dialog, /role="alert"/);
  assert.match(dialog, /import '\.\/concept-preferences\.css';/);

  // The hook is a named export, not a component and not a copy of the window.
  assert.match(hook, /export function useConceptPreferencesDialog\(\)/);
  assert.doesNotMatch(hook, /export function ConceptPreferencesDialog/);
  assert.doesNotMatch(hook, /function PreferencesWindow/);
  assert.ok(!hook.includes('concept-preferences__layer'), 'the hook owns no rendered markup');
  assert.ok(!hook.includes('role="dialog"'), 'the hook owns no dialog markup');
  assert.ok(!hook.includes('concept-preferences.css'), 'the hook owns no stylesheet import');
});

test('the dialog state hook imports only its presentation and helper dependencies', async () => {
  const hook = await readModule(HOOK);
  const imports = [...hook.matchAll(/from ['"]([^'"]+)['"]/g)].map(match => match[1]);
  assert.deepEqual(
    [...new Set(imports)].sort(),
    [
      '../../context.ts',
      '../../host/invoke.ts',
      '../../options/fonts-dir.ts',
      '../../options/options.ts',
      '../../theme/theme.ts',
      './ConceptPreferencesPageContent.tsx',
      './preferences-dialog.ts',
      './preferences-draft-io-defaults.ts',
      './preferences-draft.ts',
      './preferences-settings.ts',
      'react',
    ].sort(),
  );
  for (const match of hook.matchAll(/from ['"]([^'"]+)['"]/g)) {
    if (match[1].startsWith('.')) {
      assert.match(match[1], /\.(ts|tsx)$/, 'relative imports keep explicit extensions');
    }
  }
  assert.match(hook, /import type \{ KeyboardEvent as ReactKeyboardEvent \} from 'react';/);
  assert.match(hook, /import type \{ ConceptPreferencesPageId \} from '\.\/preferences-dialog\.ts';/);
  assert.match(hook, /import type \{ ConceptPreferencesDraft, ConceptPreferencesSettings \} from '\.\/preferences-draft\.ts';/);
  assert.match(hook, /import type \{ PreferencesPageControls \} from '\.\/ConceptPreferencesPageContent\.tsx';/);
  assert.match(hook, /import \{ useEffect, useRef, useState, useSyncExternalStore \} from 'react';/);
  assert.ok(!hook.includes('concept-preferences.css'), 'no stylesheet import');
  assert.ok(!hook.includes('ConceptPreferencesChrome'), 'no chrome import');
  assert.ok(!hook.includes('ConceptPreferencesDialog.tsx'), 'no import back into the window');

  // The page content never imports the state hook; the hook only type-imports
  // the controls shape, so the dependency stays one-way.
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  assert.ok(!pageContent.includes('useConceptPreferencesDialog'), 'the page content never imports the hook');
  assert.ok(!pageContent.includes('preferences-settings'), 'the page content never imports the settle helper');
  for (const file of [
    'domains/concept/preferences-dialog.ts',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-defaults.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-draft-background.ts',
    'domains/concept/preferences-draft-pointer.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/ConceptPreferencesChrome.tsx',
    'domains/concept/ConceptPreferencesGeneralPage.tsx',
    'domains/concept/ConceptPreferencesDrawingPage.tsx',
    'domains/concept/ConceptPreferencesFilesPage.tsx',
    'domains/concept/FilesExportDefaultsGroup.tsx',
    'domains/concept/FilesImportDefaultsGroup.tsx',
    'domains/concept/ConceptPreferencesGraphicsPage.tsx',
    'domains/concept/ConceptPreferencesStaticPages.tsx',
    'domains/concept/ConceptShortcutsPage.tsx',
    'domains/concept/ConceptWorkspacePage.tsx',
  ]) {
    const source = await readModule(file);
    assert.ok(!source.includes('useConceptPreferencesDialog'), `no cycle back from ${file}`);
  }
});

test('the hook owns every shared state, effect, read/write/settle path and page order', async () => {
  const hook = await readModule(HOOK);
  const dialog = await readModule(DIALOG);

  assert.equal((hook.match(/\buseState(?:<|\()/g) ?? []).length, 6, 'six state owners');
  assert.equal((hook.match(/\buseRef(?:<|\()/g) ?? []).length, 2, 'two focus/status refs');
  assert.equal((hook.match(/\buseEffect\(/g) ?? []).length, 4, 'four effects');
  assert.equal((hook.match(/\buseSyncExternalStore\(/g) ?? []).length, 1, 'one sidebar page subscription');
  for (const needle of [
    'const [draft, setDraft] = useState<ConceptPreferencesDraft>',
    'const [baseline, setBaseline] = useState<ConceptPreferencesSettings | null>(null);',
    "const [loadPhase, setLoadPhase] = useState<'loading' | 'ready' | 'failed'>('loading');",
    'const [loadError, setLoadError] = useState<string | null>(null);',
    'const [busy, setBusy] = useState(false);',
    'const [error, setError] = useState<string | null>(null);',
    'const pageRefs = useRef<Partial<Record<PageId, HTMLButtonElement | null>>>({});',
    'const statusErrorRef = useRef<string | null>(null);',
    'const page = useSyncExternalStore(',
    'subscribeConceptPreferencesDialog,',
    'conceptPreferencesDialogPage,',
    'const active = PAGES.find(entry => entry.id === page) ?? PAGES[0];',
    'async function confirm(): Promise<void> {',
    'function resetWorkspace(): void {',
    'const controls: PreferencesPageControls = {',
    'onReset: resetWorkspace,',
    'return {',
    't,',
    'page,',
    'pages: PAGES,',
    'pageRefs,',
    'controls,',
    'onPageKeyDown,',
    'confirm,',
  ]) {
    assert.ok(hook.includes(needle), needle);
  }
  assert.ok(!dialog.includes('async function confirm'), 'the window no longer defines confirm');
  assert.ok(!dialog.includes('function resetWorkspace'), 'the window no longer defines reset');
  assert.ok(!dialog.includes('const controls: PreferencesPageControls'), 'the window no longer builds controls');
  assert.ok(!dialog.includes('const PAGES'), 'the window no longer owns the page order');

  // The page order, tall flags and page keys stay identical to the sidebar
  // order and the page switch.
  const pageIds = [...hook.matchAll(/labelKey: 'concept\.preferences\.page\.([a-z]+)'/g)].map(match => match[1]);
  assert.deepEqual(pageIds, [
    'accessibility',
    'applications',
    'compatibility',
    'drawing',
    'files',
    'general',
    'graphics',
    'shortcuts',
    'template',
    'workspace',
  ]);
  for (const page of ['drawing', 'files', 'general', 'graphics', 'shortcuts', 'workspace']) {
    assert.match(hook, new RegExp(`id: '${page}'[^}]*tall: true`), `${page} keeps the tall window`);
  }
  for (const page of ['accessibility', 'applications', 'compatibility', 'template']) {
    assert.match(hook, new RegExp(`id: '${page}'[^}]*tall: false`), `${page} keeps the short window`);
  }

  // Keyboard page navigation and focus restoration stay in the hook.
  assert.match(hook, /event\.key === 'ArrowDown' \|\| event\.key === 'ArrowRight'/);
  assert.match(hook, /event\.key === 'ArrowUp' \|\| event\.key === 'ArrowLeft'/);
  assert.match(hook, /event\.key === 'Home'/);
  assert.match(hook, /event\.key === 'End'/);
  assert.match(hook, /selectConceptPreferencesPage\(target\);/);
  assert.match(hook, /pageRefs\.current\[target\]\?\.focus\(\);/);
  assert.match(hook, /pageRefs\.current\[page\]\?\.focus\(\);/);
  assert.match(hook, /previous\.isConnected\) previous\.focus\(\);/);
  assert.match(hook, /dataset\.shortcutCapture === 'true'/);
  assert.match(hook, /window\.addEventListener\('keydown', onKeyDown, true\);/);
  assert.match(hook, /window\.removeEventListener\('keydown', onKeyDown, true\);/);
  assert.match(hook, /event\.preventDefault\(\);/);
  assert.match(hook, /event\.stopPropagation\(\);/);
  assert.match(hook, /if \(event\.key !== 'Escape' \|\| event\.isComposing \|\| busy\) return;/);

  // The host settings read keeps its waiting retry, failure text and ready
  // baseline sync.
  assert.match(hook, /readSettings\(invoke\)/);
  assert.match(hook, /if \(read\.kind === 'ok'\)/);
  assert.match(hook, /const settings = conceptPreferencesSettingsFrom\(read\.settings\);/);
  assert.match(hook, /setBaseline\(settings\);/);
  assert.match(hook, /setDraft\(current => withConceptPreferencesSettings\(current, settings\)\);/);
  assert.match(hook, /setLoadError\(null\);/);
  assert.match(hook, /setLoadPhase\('ready'\);/);
  assert.match(hook, /if \(read\.kind === 'waiting'\)/);
  assert.match(hook, /setTimeout\(\(\) => \{ void load\(\); \}, 250\);/);
  assert.match(hook, /setLoadError\(read\.error\);/);
  assert.match(hook, /setLoadPhase\('failed'\);/);
  assert.ok(hook.indexOf("if (read.kind === 'ok')") < hook.indexOf("if (read.kind === 'waiting')"));
  assert.ok(hook.indexOf("if (read.kind === 'waiting')") < hook.indexOf('setLoadPhase(\'failed\')'));

  // The status error ref keeps the shell error before the settle fallback.
  assert.match(hook, /const statusError = shell\.status\?\.error;/);
  assert.match(hook, /statusErrorRef\.current = typeof statusError === 'string' && statusError\.length > 0/);
  assert.match(hook, /statusErrorRef\.current \?\? t\('concept\.preferences\.error\.unconfirmed'\)/);

  // The effect order stays identical: status error, load, Escape, focus.
  const statusAt = hook.indexOf("}, [shell.status?.error]);");
  const loadAt = hook.indexOf('void load();');
  const keyAt = hook.indexOf("window.addEventListener('keydown', onKeyDown, true);");
  const focusAt = hook.indexOf('pageRefs.current[page]?.focus();');
  const previousAt = hook.indexOf('const previous = document.activeElement;');
  assert.ok(statusAt > 0 && loadAt > statusAt, 'status ref effect precedes the settings load');
  assert.ok(keyAt > loadAt, 'the settings load precedes the Escape listener');
  assert.ok(previousAt > keyAt && focusAt > previousAt, 'the focus effect comes last');
});

test('confirm keeps the planned write, settle, theme and close ordering', async () => {
  const hook = await readModule(HOOK);
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
  assert.ok(confirm.length > 0, 'the hook defines confirm');

  const order = [
    'if (busy) return;',
    'if (baseline === null) {',
    'const planned = conceptPreferencesWrites(draft, baseline);',
    'if (planned.error !== null) {',
    'invalid_recovery_seconds: \'concept.preferences.error.invalid_interval\'',
    'setError(t(errorKey[planned.error]));',
    'return;',
    'if (planned.writes.length === 0) {',
    'setBusy(true);',
    'for (const write of planned.writes) {',
    'const result = await writeSetting(invoke, write.key, write.value);',
    'if (result.kind !== \'accepted\') {',
    "setError(t('concept.preferences.error.write_failed', { reason: result.code }));",
    'const settled = await settleConceptPreferencesSettings(invoke, planned.writes);',
    'if (settled.kind !== \'ok\') {',
    'settled.kind === \'failed\'',
    "t('concept.preferences.error.confirm_failed', { reason })",
    'const next = conceptPreferencesSettingsFrom(settled.settings);',
    'if (planned.writes.some(write => write.key === THEME_SETTING)) {',
    'applyConfirmedTheme(settled.settings.theme);',
    'setBaseline(next);',
    'setDraft(current => withConceptPreferencesSettings(current, next));',
    'applyConceptPreferencesToolbarDraft(draft);',
    'closeConceptPreferencesDialog();',
    '} finally {',
    'setBusy(false);',
  ];
  let last = -1;
  for (const needle of order) {
    const at = confirm.indexOf(needle, last + 1);
    assert.ok(at > last, `${needle} keeps its confirm order`);
    last = at;
  }

  // The baseline-less path applies the toolbar draft and closes without any
  // host write; the empty plan does the same.
  assert.match(
    confirm,
    /if \(baseline === null\) \{\s*applyConceptPreferencesToolbarDraft\(draft\);\s*closeConceptPreferencesDialog\(\);\s*return;\s*\}/,
  );
  assert.match(
    confirm,
    /if \(planned\.writes\.length === 0\) \{\s*applyConceptPreferencesToolbarDraft\(draft\);\s*closeConceptPreferencesDialog\(\);\s*return;\s*\}/,
  );
  // Every refused write returns before the settle; every failed or stale
  // settle returns before the theme apply, baseline, draft and close.
  const refused = confirm.indexOf('if (result.kind !== \'accepted\')');
  const settleCall = confirm.indexOf('settleConceptPreferencesSettings(invoke, planned.writes)');
  assert.ok(refused > 0 && refused < settleCall);
  const settledCheck = confirm.indexOf('if (settled.kind !== \'ok\')');
  const nextSettings = confirm.indexOf('conceptPreferencesSettingsFrom(settled.settings)');
  assert.ok(settledCheck > settleCall && nextSettings > settledCheck);
  assert.ok(confirm.indexOf('THEME_SETTING') > nextSettings);
  assert.ok(confirm.indexOf('applyConfirmedTheme(settled.settings.theme)') > confirm.indexOf('THEME_SETTING'));
  assert.match(confirm, /const reason = settled\.kind === 'failed'\s*\n\s*\? settled\.error\s*\n\s*: \(statusErrorRef\.current \?\? t\('concept\.preferences\.error\.unconfirmed'\)\);/);
  assert.match(confirm, /setError\(t\('concept\.preferences\.error\.confirm_failed', \{ reason \}\)\);\s*return;/);

  // The write plan and the invalid error map keep their exact keys and copy.
  for (const error of [
    'invalid_recovery_seconds',
    'invalid_crosshair_size',
    'invalid_pickbox_size',
    'invalid_aperture_size',
    'invalid_grip_size',
    'invalid_grip_obj_limit',
    'invalid_snap_spacing',
    'invalid_orbit_sensitivity',
    'invalid_pinch_pan_deadzone',
    'invalid_pinch_zoom_deadzone',
    'invalid_background_model',
    'invalid_background_paper',
  ]) {
    assert.match(confirm, new RegExp(`${error}: 'concept\\.preferences\\.error\\.`), `${error} keeps its error key`);
  }
  assert.match(
    confirm,
    /invalid_gpu_budget_percent: 'options\.error\.settings\.invalid_value'/,
    'the GPU budget error reuses the neutral Options invalid-value key',
  );
  assert.match(
    confirm,
    /invalid_import_max_mesh_edges: 'options\.error\.settings\.invalid_value'/,
    'the import budget error reuses the neutral Options invalid-value key',
  );
  assert.doesNotMatch(confirm, /writeSetting\(invoke, ['"]fontsDirOverride['"]/);
  assert.doesNotMatch(confirm, /invoke\(\s*['"]cad_/, 'no raw host command in confirm');
  assert.doesNotMatch(hook, /localStorage|sessionStorage|indexedDB/, 'no extra storage');
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_/, 'no raw command name in the hook');
  assert.doesNotMatch(hook, /window\.confirm/, 'no browser confirm');

  // Reset Workspace resets the draft and clears the error, and is wired as the
  // page Reset callback.
  assert.match(
    hook,
    /function resetWorkspace\(\): void \{\s*setDraft\(current => resetConceptWorkspace\(current\)\);\s*setError\(null\);\s*\}/,
  );
  assert.match(hook, /onReset: resetWorkspace,/);

  // The controls builder keeps every field and the readiness flag semantics.
  assert.match(hook, /settingsReady: loadPhase === 'ready' && baseline !== null,/);
  assert.match(hook, /busy,/);
  assert.match(hook, /canPick,/);
  const builderStart = hook.indexOf('const controls: PreferencesPageControls = {');
  const builderEnd = hook.indexOf('\n  };', builderStart);
  const builder = hook.slice(builderStart, builderEnd);
  for (const field of [
    'busy', 'settingsReady', 'onLargeToolIcons', 'onTheme', 'onBackgroundModelText',
    'onBackgroundPaperText', 'onRecoverySecondsText', 'onAutoSave', 'onFormatNotice',
    'onZoomWheel', 'onGrid', 'onAxes', 'onSelectionHighlight', 'onSnapHints',
    'onSnapEnabled', 'onHoverPreview', 'onCrosshairSizeText', 'onPickboxSizeText',
    'onApertureSizeText', 'onGripSizeText', 'onGripObjLimitText', 'onSnapSpacingText',
    'onLeftDragPans', 'onOrbitPoleMode', 'onOrbitSensitivityText', 'onPinchPanDeadzoneText',
    'onPinchZoomDeadzoneText', 'onPinchSwitchChannel', 'onSupportPaths', 'canPick',
    'onFontsDirOverride', 'onNavbarVisible', 'onViewCubeIn2d', 'onViewCubeIn3d',
    'onWgpuBackend', 'onMsaaMode', 'onGpuStorageDisabled', 'onGpuBudgetPercentText', 'onReset',
    'onPlotFormat', 'onDxfVersion', 'onAcisVersion',
    'onPdfIncludeLayers', 'onImportMaxMeshEdgesText',
  ]) {
    assert.match(builder, new RegExp(`\\b${field}(?::|,)`), `the builder keeps ${field}`);
  }
});

test('the dialog and its state hook stay within their line budgets and wording rules', async () => {
  const dialog = await readModule(DIALOG);
  const hook = await readModule(HOOK);
  const dialogLines = dialog.split('\n').length;
  const hookLines = hook.split('\n').length;
  assert.ok(dialogLines >= 100 && dialogLines <= 220, `the window renders only markup (got ${dialogLines})`);
  assert.ok(hookLines >= 300 && hookLines <= 1000, `the hook owns the shared flow (got ${hookLines})`);
  for (const [name, source] of [
    ['ConceptPreferencesDialog.tsx', dialog],
    ['useConceptPreferencesDialog.ts', hook],
  ]) {
    assert.doesNotMatch(source, BANNED, `${name} contains wording that must stay out of the UI`);
    assert.ok(!/[\u3400-\u4dbf\u4e00-\u9fff]/.test(source), `${name} has no hardcoded CJK`);
  }
});
