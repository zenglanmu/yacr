// Split out of `concept-preferences-dialog.test.ts` (piece 2) to keep both files within the 500-line gate.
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
export { BANNED, FIXTURE, NO_SETTINGS, fixture, restoreDefaults };
