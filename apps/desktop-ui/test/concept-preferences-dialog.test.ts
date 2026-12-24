// The concept Preferences window, its draft/commit semantics and its menu wiring.
//
// The store side is exercised directly: open/close transitions, the Workspace
// draft (open reads live values, OK commits, Cancel/X/backdrop discard) and
// Reset Workspace's immediate reset + draft sync. The React window, the shell
// action table entries and the CSS metrics are source-checked because these
// suites run plain Node without a DOM. `panel-actions.ts` is read as text: it
// imports the Model Info dialog module that another lane adds, so this suite
// must not execute that module itself.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  closeConceptPreferencesDialog,
  conceptPreferencesDialogOpen,
  openConceptPreferencesDialog,
  subscribeConceptPreferencesDialog,
} from '../src/domains/concept/preferences-dialog.ts';
import {
  applyConceptPreferencesToolbarDraft,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  resetConceptWorkspace,
  withConceptPreferencesFontsDirOverride,
  withConceptPreferencesLargeToolIcons,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptToolbarPrefsSnapshot,
  conceptToolbarVisible,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
  setConceptToolbarVisible,
} from '../src/domains/concept/toolbar-prefs.ts';
import {
  conceptTrayLayoutSnapshot,
  resetConceptTrayPanels,
  setConceptTrayPanelVisible,
} from '../src/domains/concept/tray-layout.ts';
import { CONCEPT_SHORTCUTS } from '../src/domains/concept/shortcuts.ts';
import { CONCEPT_PREFERENCES_SHORTCUTS } from '../src/domains/concept/preferences-shortcuts.ts';
import { CONCEPT_MENUS } from '../src/domains/concept/menus.ts';
import { SHELL_ACTIONS } from '../src/ribbon/actions.ts';

const FIXTURE = new URL('./fixtures/sketchup-2026-preferences-dialog.json', import.meta.url);
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

// The two real settings keys are absent in this pure toolbar-store test; the
// settings tests below seed them from a real `cad_settings` snapshot.
const NO_SETTINGS = Object.freeze({
  recoverySeconds: null,
  zoomWheel: null,
  formatNoticeEnabled: null,
  supportPaths: null,
  grid: null,
  axes: null,
  selectionHighlight: null,
  snapHints: null,
  snapEnabled: null,
  hoverPreview: null,
  crosshairSize: null,
  pickboxSize: null,
  apertureSize: null,
  gripSize: null,
  gripObjLimit: null,
  snapSpacing: null,
  leftDragPans: null,
  orbitSensitivityPercent: null,
  pinchPanDeadzonePx: null,
  pinchZoomDeadzonePx: null,
  pinchSwitchChannel: null,
  orbitPoleMode: null,
  navbarVisible: null,
  viewCubeIn2d: null,
  viewCubeIn3d: null,
  wgpuBackend: null,
  msaaMode: null,
  gpuStorageDisabled: null,
  gpuBudgetPercent: null,
  theme: null,
  backgroundModel: null,
  backgroundPaper: null,
  fontsDir: null,
  fontsDirOverride: null,
  fontsDirMissing: false,
  refPathType: null,
  plotFormat: null,
  dxfVersion: null,
  acisVersion: null,
  pdfIncludeLayers: null,
  importMaxMeshEdges: null,
});

async function fixture() {
  return JSON.parse(await readFile(FIXTURE, 'utf8'));
}

function restoreDefaults() {
  resetConceptToolbarVisibility();
  setConceptToolbarLargeIcons(false);
  setConceptToolbarTooltips(true);
  resetConceptTrayPanels();
  closeConceptPreferencesDialog();
}

test('the Preferences dialog open flag notifies only on transitions', () => {
  restoreDefaults();
  assert.equal(conceptPreferencesDialogOpen(), false);
  let calls = 0;
  const off = subscribeConceptPreferencesDialog(() => { calls += 1; });
  openConceptPreferencesDialog();
  assert.equal(conceptPreferencesDialogOpen(), true);
  assert.equal(calls, 1);
  openConceptPreferencesDialog();
  assert.equal(calls, 1, 'opening an open window is a no-op');
  closeConceptPreferencesDialog();
  assert.equal(conceptPreferencesDialogOpen(), false);
  assert.equal(calls, 2);
  closeConceptPreferencesDialog();
  assert.equal(calls, 2, 'closing a closed window is a no-op');
  off();
  openConceptPreferencesDialog();
  assert.equal(calls, 2, 'unsubscribed listeners stop receiving notifications');
  restoreDefaults();
});

test('opening reads the live toolbar values into a fresh draft', () => {
  restoreDefaults();
  assert.deepEqual(conceptPreferencesDraftFrom(NO_SETTINGS), {
    largeToolIcons: false,
    recoverySecondsText: null,
    zoomWheel: null,
    formatNoticeEnabled: null,
    supportPaths: null,
    grid: null,
    axes: null,
    selectionHighlight: null,
    snapHints: null,
    snapEnabled: null,
    hoverPreview: null,
    crosshairSizeText: null,
    pickboxSizeText: null,
    apertureSizeText: null,
    gripSizeText: null,
    gripObjLimitText: null,
    snapSpacingText: null,
    leftDragPans: null,
    orbitSensitivityText: null,
    pinchPanDeadzoneText: null,
    pinchZoomDeadzoneText: null,
    pinchSwitchChannel: null,
    orbitPoleMode: null,
    navbarVisible: null,
    viewCubeIn2d: null,
    viewCubeIn3d: null,
    wgpuBackend: null,
    msaaMode: null,
    gpuStorageDisabled: null,
    gpuBudgetPercentText: null,
    theme: null,
    backgroundModelText: null,
    backgroundPaperText: null,
    fontsDirOverride: null,
    fontsDirEffective: null,
    fontsDirMissing: false,
    refPathType: null,
    plotFormat: null,
    dxfVersion: null,
    acisVersion: null,
    pdfIncludeLayers: null,
    importMaxMeshEdgesText: null,
  });
  setConceptToolbarLargeIcons(true);
  assert.deepEqual(conceptPreferencesDraftFrom(NO_SETTINGS), {
    largeToolIcons: true,
    recoverySecondsText: null,
    zoomWheel: null,
    formatNoticeEnabled: null,
    supportPaths: null,
    grid: null,
    axes: null,
    selectionHighlight: null,
    snapHints: null,
    snapEnabled: null,
    hoverPreview: null,
    crosshairSizeText: null,
    pickboxSizeText: null,
    apertureSizeText: null,
    gripSizeText: null,
    gripObjLimitText: null,
    snapSpacingText: null,
    leftDragPans: null,
    orbitSensitivityText: null,
    pinchPanDeadzoneText: null,
    pinchZoomDeadzoneText: null,
    pinchSwitchChannel: null,
    orbitPoleMode: null,
    navbarVisible: null,
    viewCubeIn2d: null,
    viewCubeIn3d: null,
    wgpuBackend: null,
    msaaMode: null,
    gpuStorageDisabled: null,
    gpuBudgetPercentText: null,
    theme: null,
    backgroundModelText: null,
    backgroundPaperText: null,
    fontsDirOverride: null,
    fontsDirEffective: null,
    fontsDirMissing: false,
    refPathType: null,
    plotFormat: null,
    dxfVersion: null,
    acisVersion: null,
    pdfIncludeLayers: null,
    importMaxMeshEdgesText: null,
  });
  assert.deepEqual(conceptPreferencesDraftFrom(NO_SETTINGS, conceptToolbarPrefsSnapshot()), {
    largeToolIcons: true,
    recoverySecondsText: null,
    zoomWheel: null,
    formatNoticeEnabled: null,
    supportPaths: null,
    grid: null,
    axes: null,
    selectionHighlight: null,
    snapHints: null,
    snapEnabled: null,
    hoverPreview: null,
    crosshairSizeText: null,
    pickboxSizeText: null,
    apertureSizeText: null,
    gripSizeText: null,
    gripObjLimitText: null,
    snapSpacingText: null,
    leftDragPans: null,
    orbitSensitivityText: null,
    pinchPanDeadzoneText: null,
    pinchZoomDeadzoneText: null,
    pinchSwitchChannel: null,
    orbitPoleMode: null,
    navbarVisible: null,
    viewCubeIn2d: null,
    viewCubeIn3d: null,
    wgpuBackend: null,
    msaaMode: null,
    gpuStorageDisabled: null,
    gpuBudgetPercentText: null,
    theme: null,
    backgroundModelText: null,
    backgroundPaperText: null,
    fontsDirOverride: null,
    fontsDirEffective: null,
    fontsDirMissing: false,
    refPathType: null,
    plotFormat: null,
    dxfVersion: null,
    acisVersion: null,
    pdfIncludeLayers: null,
    importMaxMeshEdgesText: null,
  });
  restoreDefaults();
});

test('Workspace edits stay in the draft until OK commits them', () => {
  restoreDefaults();
  const initial = conceptPreferencesDraftFrom(NO_SETTINGS);
  const staged = withConceptPreferencesLargeToolIcons(initial, true);
  assert.equal(staged.largeToolIcons, true);
  assert.equal(withConceptPreferencesLargeToolIcons(staged, true), staged, 'an identical edit keeps the draft');
  assert.equal(conceptToolbarPrefsSnapshot().largeIcons, false, 'editing the draft never writes the store');
  assert.equal(conceptPreferencesDraftDirty(staged, NO_SETTINGS), true);

  // The OK sequence: apply the draft, then close the dialog.
  applyConceptPreferencesToolbarDraft(staged);
  closeConceptPreferencesDialog();
  assert.equal(conceptToolbarPrefsSnapshot().largeIcons, true);
  assert.equal(conceptPreferencesDraftDirty(staged, NO_SETTINGS), false, 'after OK the draft matches the store');
  assert.equal(conceptPreferencesDraftFrom(NO_SETTINGS).largeToolIcons, true, 'reopening reads the committed value');

  // Staging the opposite value and closing without OK keeps the committed value.
  const next = withConceptPreferencesLargeToolIcons(conceptPreferencesDraftFrom(NO_SETTINGS), false);
  assert.equal(conceptPreferencesDraftDirty(next, NO_SETTINGS), true);
  closeConceptPreferencesDialog();
  assert.equal(conceptToolbarPrefsSnapshot().largeIcons, true, 'Cancel/X discard the staged value');
  restoreDefaults();
});

test('Reset Workspace resets the real stores immediately and syncs the draft', () => {
  restoreDefaults();
  setConceptToolbarVisible('concept.drawing', false);
  setConceptToolbarVisible('largeToolSet', false);
  setConceptToolbarLargeIcons(true);
  setConceptToolbarTooltips(false);
  setConceptTrayPanelVisible('concept.outliner', false);
  assert.equal(conceptToolbarVisible('concept.drawing'), false);
  assert.equal(conceptTrayLayoutSnapshot().hidden.length, 1);

  const draft = resetConceptWorkspace();
  assert.deepEqual(conceptToolbarPrefsSnapshot(), { hidden: [], largeIcons: false, tooltips: true });
  assert.deepEqual(conceptTrayLayoutSnapshot().hidden, []);
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: null,
    zoomWheel: null,
    formatNoticeEnabled: null,
    supportPaths: null,
    grid: null,
    axes: null,
    selectionHighlight: null,
    snapHints: null,
    snapEnabled: null,
    hoverPreview: null,
    crosshairSizeText: null,
    pickboxSizeText: null,
    apertureSizeText: null,
    gripSizeText: null,
    gripObjLimitText: null,
    snapSpacingText: null,
    leftDragPans: null,
    orbitSensitivityText: null,
    pinchPanDeadzoneText: null,
    pinchZoomDeadzoneText: null,
    pinchSwitchChannel: null,
    orbitPoleMode: null,
    navbarVisible: null,
    viewCubeIn2d: null,
    viewCubeIn3d: null,
    wgpuBackend: null,
    msaaMode: null,
    gpuStorageDisabled: null,
    gpuBudgetPercentText: null,
    theme: null,
    backgroundModelText: null,
    backgroundPaperText: null,
    fontsDirOverride: null,
    fontsDirEffective: null,
    fontsDirMissing: false,
    refPathType: null,
    plotFormat: null,
    dxfVersion: null,
    acisVersion: null,
    pdfIncludeLayers: null,
    importMaxMeshEdgesText: null,
  });
  assert.equal(conceptPreferencesDraftDirty(draft, NO_SETTINGS), false);
  restoreDefaults();
});

test('a staged fonts directory is discarded by Cancel and only OK sends the fontsDir write', () => {
  restoreDefaults();
  const baseline = conceptPreferencesSettingsFrom({
    fontsDir: '/opt/fonts',
    fontsDirMissing: false,
    refPathType: null,
    plotFormat: null,
    dxfVersion: null,
    acisVersion: null,
    pdfIncludeLayers: null,
    importMaxMeshEdges: null,
  });
  const staged = withConceptPreferencesFontsDirOverride(
    conceptPreferencesDraftFrom(baseline),
    '/opt/picked',
  );
  assert.equal(staged.fontsDirOverride, '/opt/picked');
  assert.deepEqual(conceptPreferencesWrites(staged, baseline).writes, [
    { field: 'fontsDir', key: 'fontsDir', value: '/opt/picked' },
  ]);

  closeConceptPreferencesDialog();
  const reopened = conceptPreferencesDraftFrom(baseline);
  assert.equal(reopened.fontsDirOverride, '', 'a fresh draft reads the unchanged saved override');
  assert.deepEqual(conceptPreferencesWrites(reopened, baseline), { writes: [], error: null });
  restoreDefaults();
});

test('Window > Manage Trays, Model Info and Preferences are shell-action rows in official order', () => {
  assert.equal(SHELL_ACTIONS.conceptPreferences, 'conceptPreferences');
  assert.equal(SHELL_ACTIONS.conceptModelInfo, 'conceptModelInfo');

  const windowTab = CONCEPT_MENUS.find(tab => tab.id === 'window');
  const defaultTray = windowTab?.panels.find(entry => entry.id === 'concept.window.default_tray');
  const trays = windowTab?.panels.find(entry => entry.id === 'concept.window.trays');
  const panel = windowTab?.panels.find(entry => entry.id === 'concept.window.preferences');
  assert.ok(defaultTray, 'the Window Default Tray submenu panel exists');
  assert.ok(trays, 'the Window trays panel exists');
  assert.ok(panel, 'the Window preferences panel exists');
  assert.deepEqual(defaultTray.items[0]?.id, 'DEFAULTTRAY');
  assert.deepEqual(trays.items.map(item => item.id), ['MANAGETRAYS', 'NEWTRAY']);
  assert.deepEqual(panel.items.map(item => item.id), ['MODELINFO', 'PREFERENCES']);

  const modelInfo = panel.items.find(item => item.id === 'MODELINFO');
  assert.equal(modelInfo?.action, SHELL_ACTIONS.conceptModelInfo);
  assert.equal(modelInfo?.labelKey, 'concept.preferences.model_info');
  assert.equal(modelInfo?.command, undefined);
  assert.equal(modelInfo?.pendingKey, undefined);
  assert.equal(modelInfo?.standardView, undefined);

  const preferences = panel.items.find(item => item.id === 'PREFERENCES');
  assert.equal(preferences?.action, SHELL_ACTIONS.conceptPreferences);
  assert.equal(preferences?.labelKey, 'concept.preferences.menu_preferences');
  assert.equal(preferences?.command, undefined);
  assert.equal(preferences?.pendingKey, undefined);

  const tray = defaultTray.items.find(item => item.id === 'DEFAULTTRAY');
  assert.equal(tray?.action, SHELL_ACTIONS.domainTray, 'the Default Tray row is kept');

  const manage = trays.items.find(item => item.id === 'MANAGETRAYS');
  assert.equal(manage?.action, SHELL_ACTIONS.conceptManageTrays);
  assert.equal(manage?.labelKey, 'concept.trays.manage');
  assert.equal(manage?.command, undefined);
  assert.equal(manage?.pendingKey, undefined);
});

test('PANEL_ACTIONS maps both new shell tokens to the open functions', async () => {
  const source = await readModule('chrome/panel-actions.ts');
  assert.match(source, /import \{ openConceptPreferencesDialog \} from '\.\.\/domains\/concept\/preferences-dialog\.ts';/);
  assert.match(source, /import \{ openConceptModelInfoDialog \} from '\.\.\/domains\/concept\/model-info-dialog\.ts';/);
  assert.match(source, /conceptPreferences: openConceptPreferencesDialog,/);
  assert.match(source, /conceptModelInfo: openConceptModelInfoDialog,/);
});

test('ConceptDialogs portals the Toolbars, Preferences and Model Info windows', async () => {
  const host = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  assert.match(host, /import \{ ConceptPreferencesDialog \} from '\.\/ConceptPreferencesDialog\.tsx';/);
  assert.match(host, /import \{ ConceptModelInfoDialog \} from '\.\/ConceptModelInfoDialog\.tsx';/);
  assert.match(host, /\{open \? <ConceptToolbarsDialog \/> : null\}/);
  assert.match(host, /<ConceptPreferencesDialog \/>/);
  assert.match(host, /<ConceptModelInfoDialog \/>/);
  assert.match(host, /createPortal\(\s*<>[\s\S]*document\.body,/);
  assert.doesNotMatch(host, /if \(!open\) return null;/, 'the portal stays mounted for the self-gated dialogs');
});

test('the Preferences window keeps its official page order and live Workspace wiring', async () => {
  const fx = await fixture();
  const source = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  assert.match(source, /export function ConceptPreferencesDialog\(\)/);
  assert.match(source, /if \(!open\) return null;/);
  assert.doesNotMatch(source, /createPortal/, 'the window host owns the portal');
  assert.match(source, /role="dialog"/);
  assert.match(source, /aria-modal="true"/);
  assert.match(source, /aria-labelledby="concept-preferences-title"/);
  assert.match(hook, /event\.key !== 'Escape'/);
  assert.match(hook, /event\.stopPropagation\(\)/);
  assert.match(hook, /closeConceptPreferencesDialog\(\)/);
  assert.match(hook, /pageRefs\.current\[page\]\?\.focus\(\)/);
  assert.match(hook, /previous\.isConnected\) previous\.focus\(\)/);
  assert.doesNotMatch(source, /\[page, setPage\] = useState/, 'the selected page is store-driven so deep links update an open window');
  assert.doesNotMatch(hook, /\[page, setPage\] = useState/, 'the selected page is store-driven so deep links update an open window');
  assert.match(source, /onSelect=\{selectConceptPreferencesPage\}/);
  assert.match(chrome, /onSelect\(entry\.id\)/);
  assert.match(hook, /applyConceptPreferencesToolbarDraft\(draft\)/);
  assert.match(hook, /setDraft\(current => resetConceptWorkspace\(current\)\)/);
  assert.match(hook, /withConceptPreferencesLargeToolIcons\(current, value\)/);
  assert.match(pageContent, /import \{ ConceptPreferencesGraphicsPage \} from '\.\/ConceptPreferencesGraphicsPage\.tsx';/);
  assert.match(pageContent, /<ConceptPreferencesGraphicsPage/);
  assert.match(pageContent, /onWgpuBackend=\{controls\.onWgpuBackend\}/);
  assert.match(pageContent, /onMsaaMode=\{controls\.onMsaaMode\}/);
  assert.match(hook, /withConceptPreferencesWgpuBackend\(current, value\)/);
  assert.match(hook, /withConceptPreferencesMsaaMode\(current, value\)/);
  assert.match(hook, /import \{ canPickDirectory \} from '\.\.\/\.\.\/options\/fonts-dir\.ts';/);
  assert.match(hook, /const canPick = canPickDirectory\(shell\);/);
  assert.match(pageContent, /<ConceptPreferencesFilesPage[\s\S]*?canPick=\{controls\.canPick\}[\s\S]*?onFontsDirOverride=\{controls\.onFontsDirOverride\}/);
  assert.match(hook, /onFontsDirOverride: value => setDraft\(current => withConceptPreferencesFontsDirOverride\(current, value\)\)/);
  assert.match(hook, /fontsDir: null,\s*\n\s*fontsDirOverride: null,\s*\n\s*fontsDirMissing: false,/);
  const confirm = hook.slice(hook.indexOf('async function confirm'), hook.indexOf('function resetWorkspace'));
  assert.match(confirm, /if \(result\.kind !== 'accepted'\)[\s\S]*?setError\(t\('concept\.preferences\.error\.write_failed', \{ reason: result\.code \}\)\);[\s\S]*?return;/);
  assert.match(confirm, /if \(settled\.kind !== 'ok'\)[\s\S]*?setError\(t\('concept\.preferences\.error\.confirm_failed', \{ reason \}\)\);[\s\S]*?return;/);
  assert.match(confirm, /const next = conceptPreferencesSettingsFrom\(settled\.settings\);/);
  assert.match(confirm, /setDraft\(current => withConceptPreferencesSettings\(current, next\)\);/);
  assert.doesNotMatch(confirm, /writeSetting\(invoke, ['"]fontsDirOverride['"]/);
  assert.match(source, /onClose=\{closeConceptPreferencesDialog\}/, 'the title-bar X discards the draft');
  assert.match(source, /onCancel=\{closeConceptPreferencesDialog\}/, 'Cancel discards the draft');
  assert.match(source, /import \{ useConceptPreferencesDialog \} from '\.\/useConceptPreferencesDialog\.ts';/);
  assert.match(source, /useConceptPreferencesDialog\(\)/);
  assert.match(chrome, /onClick=\{onClose\}/);
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(chrome, /concept\.preferences\.pages_label/);

  const pageIds = [...hook.matchAll(/labelKey: 'concept\.preferences\.page\.([a-z]+)'/g)].map(match => match[1]);
  assert.deepEqual(pageIds, fx.pages, 'the sidebar follows the documented category order');
  for (const page of fx.tallPages) {
    assert.match(hook, new RegExp(`id: '${page}'[^}]*tall: true`), `${page} uses the tall window`);
  }

  // The Shortcuts page is its own component with real add/clear/reset wiring.
  assert.match(pageContent, /import \{ ConceptShortcutsPage \} from '\.\/ConceptShortcutsPage\.tsx';/);
  assert.match(pageContent, /case 'shortcuts': return <ConceptShortcutsPage t=\{t\} \/>;/);
  assert.match(hook, /dataset\.shortcutCapture === 'true'/);
  const shortcuts = await readModule('domains/concept/ConceptShortcutsPage.tsx');
  const side = await readModule('domains/concept/ShortcutsSidePanel.tsx');
  assert.match(side, /placeholder=\{t\('concept\.preferences\.shortcuts\.add_shortcut'\)\}/);
  assert.match(side, /concept\.preferences\.shortcuts\.reset_all/);
  assert.match(shortcuts, /CONCEPT_SHORTCUT_FUNCTIONS\.filter/);
  assert.match(shortcuts, /setShortcut\(selectedCommand, key\)/);
  assert.match(shortcuts, /clearShortcut\(selectedCommand, activeKey\)/);
  assert.match(shortcuts, /resetAllShortcuts\(\)/);
  assert.match(side, /role="alert"/);
  assert.match(shortcuts, /event\.key === 'Escape'/);
  assert.doesNotMatch(shortcuts, /invoke\(|cad_command/);
});

test('the Shortcuts rows mirror the real key table in default order', async () => {
  const rows = CONCEPT_PREFERENCES_SHORTCUTS;
  assert.deepEqual(rows.map(row => row.keys === '' ? 'space' : row.keys), [
    'space', 'B', 'E', 'L', 'R', 'C', 'A', 'M', 'P', 'Q', 'S', 'F', 'T', 'O', 'H', 'Z', 'Shift+Z', 'G',
  ]);
  const select = rows.find(row => row.id === 'select');
  assert.equal(select?.command, null);
  assert.equal(select?.keysKey, 'concept.preferences.shortcuts.key_space');
  const fit = rows.find(row => row.id === 'fit');
  assert.equal(fit?.command, 'FIT');
  assert.equal(fit?.keys, 'Shift+Z');
  for (const row of rows) {
    if (row.keys.length === 1) {
      assert.equal(row.command, CONCEPT_SHORTCUTS[row.keys.toLowerCase()], `${row.keys} mirrors the real table`);
    }
  }
  for (const locale of ['zh-CN', 'en']) {
    const catalog = await readCatalog(locale);
    for (const row of rows) {
      assert.ok(catalog[row.labelKey], `${locale} is missing ${row.labelKey}`);
      if (row.keysKey) assert.ok(catalog[row.keysKey], `${locale} is missing ${row.keysKey}`);
    }
  }
});

test('new concept.preferences catalog keys are bilingual, unbranded and complete', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.preferences.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.preferences.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'the two catalogs carry the same Preferences keys');
  assert.ok(zhKeys.length >= 100, `only ${zhKeys.length} Preferences keys were found`);

  assert.equal(zh['concept.preferences.title'], '首选项');
  assert.equal(en['concept.preferences.title'], 'Preferences');
  assert.equal(zh['concept.preferences.unavailable'], '此设置不可用');
  assert.equal(en['concept.preferences.unavailable'], 'Unavailable');
  assert.equal(zh['concept.preferences.menu_preferences'], '首选项');
  assert.equal(en['concept.preferences.menu_preferences'], 'Preferences');
  assert.equal(zh['concept.preferences.model_info'], '模型信息');
  assert.equal(en['concept.preferences.model_info'], 'Model Info');

  for (const key of zhKeys) {
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses forbidden wording`);
  }
  for (const page of ['accessibility', 'applications', 'compatibility', 'drawing', 'files', 'general', 'graphics', 'shortcuts', 'template', 'workspace']) {
    assert.ok(zh[`concept.preferences.page.${page}`], `zh-CN page ${page} exists`);
    assert.ok(en[`concept.preferences.page.${page}`], `en page ${page} exists`);
  }
});

test('the new Preferences files avoid product branding and development wording', async () => {
  for (const file of [
    'domains/concept/preferences-dialog.ts',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-defaults.ts',
    'domains/concept/preferences-draft-pointer.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-files.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/preferences-shortcuts.ts',
    'domains/concept/ConceptPreferencesDialog.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/ConceptPreferencesChrome.tsx',
    'domains/concept/ConceptPreferencesGeneralPage.tsx',
    'domains/concept/ConceptPreferencesStaticPages.tsx',
    'domains/concept/ConceptPreferencesGraphicsPage.tsx',
    'domains/concept/ConceptPreferencesDrawingPage.tsx',
    'domains/concept/DrawingPreferencesGrid.tsx',
    'domains/concept/DrawingPreferencesHelpers.tsx',
    'domains/concept/DrawingPreferencesSelection.tsx',
    'domains/concept/DrawingPreferencesPointer.tsx',
    'domains/concept/ConceptPreferencesFilesPage.tsx',
    'domains/concept/FilesExportDefaultsGroup.tsx',
    'domains/concept/FilesImportDefaultsGroup.tsx',
    'domains/concept/ConceptShortcutsPage.tsx',
    'domains/concept/ShortcutsCommandList.tsx',
    'domains/concept/ShortcutsSidePanel.tsx',
    'domains/concept/shortcut-defaults.ts',
    'domains/concept/shortcut-commands.ts',
    'domains/concept/shortcut-overrides.ts',
    'domains/concept/concept-preferences.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});

test('the Preferences window uses the measured desktop geometry and colors', async () => {
  const fx = await fixture();
  const css = await readModule('domains/concept/concept-preferences.css');

  assert.match(css, new RegExp(`width:\\s*min\\(${fx.window.width}px, calc\\(100vw - 32px\\)\\)`));
  assert.match(css, new RegExp(`\\.concept-preferences \\{[^}]*?height:\\s*${fx.window.height}px`));
  assert.match(css, new RegExp(`\\.concept-preferences--tall \\{[^}]*?height:\\s*${fx.window.tallHeight}px`));
  assert.match(css, new RegExp(`border:\\s*1px solid ${fx.borders.window}`));

  assert.match(css, new RegExp(`\\.concept-preferences__titlebar \\{[^}]*?height:\\s*${fx.title.height}px[^}]*?background:\\s*${fx.title.background}`));
  assert.match(css, new RegExp(`\\.concept-preferences__title \\{[^}]*?color:\\s*${fx.title.text}`));
  assert.match(css, new RegExp(`\\.concept-preferences__title-icon \\{[^}]*?color:\\s*${fx.title.icon}`));
  assert.match(css, new RegExp(`background:\\s*${fx.backgrounds.client}`));

  assert.match(css, new RegExp(`\\.concept-preferences__sidebar \\{[^}]*?width:\\s*${fx.sidebar.width}px`));
  assert.match(css, new RegExp(`border-right:\\s*1px solid ${fx.borders.divider}`));
  assert.match(css, new RegExp(`\\.concept-preferences__page \\{[^}]*?height:\\s*${fx.sidebar.rowHeight}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__page\\.is-selected \\{[^}]*?background:\\s*${fx.backgrounds.sidebarSelected}`));
  assert.match(css, new RegExp(`\\.concept-preferences__group-title \\{[^}]*?border-bottom:\\s*1px solid ${fx.borders.groupRule}`));

  assert.match(css, new RegExp(`\\.concept-preferences__button \\{[^}]*?height:\\s*${fx.footer.buttonHeight}px[^}]*?border:\\s*1px solid ${fx.button.border}[^}]*?background:\\s*${fx.button.background}`));
  assert.match(css, new RegExp(`\\.concept-preferences__button:disabled \\{[^}]*?background:\\s*${fx.button.disabledBackground}[^}]*?border-color:\\s*${fx.button.disabledBorder}[^}]*?color:\\s*${fx.button.disabledText}`));
  assert.match(css, new RegExp(`\\.concept-preferences__button--default \\{[^}]*?width:\\s*${fx.footer.buttonWidth}px[^}]*?border-color:\\s*${fx.button.defaultBorder}`));
  assert.match(css, new RegExp(`\\.concept-preferences__footer \\.concept-preferences__button \\{[^}]*?width:\\s*${fx.footer.buttonWidth}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__footer \\{[^}]*?gap:\\s*${fx.footer.flexGap}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__button--cancel \\{[^}]*?margin-left:\\s*${fx.footer.cancelMarginLeft}px`));

  assert.match(css, new RegExp(`\\.concept-preferences__list \\{[^}]*?height:\\s*${fx.list.height}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__list-row \\{[^}]*?height:\\s*${fx.list.rowHeight}px`));
  assert.match(css, new RegExp(`\\.concept-preferences__check \\{[^}]*?width:\\s*13px[^}]*?height:\\s*13px`));
});
