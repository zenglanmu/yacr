// Preferences > Workspace: the Getting Started and Large Tool Set visibility
// switches.
//
// Both checkboxes write the shared toolbar-prefs store straight away, exactly
// like the Toolbars window, and derive their checked state from the same
// snapshot through `useSyncExternalStore`. Reset Workspace resets that store,
// so subscribers follow. "Use large tool buttons" stays in the staged draft
// (OK commits it, Cancel discards it). These suites run plain Node without a
// DOM, so the store behaviour is exercised directly and the page is checked as
// source for its binding, labels and lack of fake or disabled controls.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { readCatalog, readModule } from './helpers.ts';
import {
  closeConceptPreferencesDialog,
  openConceptPreferencesDialog,
} from '../src/domains/concept/preferences-dialog.ts';
import {
  applyConceptPreferencesToolbarDraft,
  conceptPreferencesDraftFrom,
  resetConceptWorkspace,
  withConceptPreferencesLargeToolIcons,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptToolbarPrefsSnapshot,
  conceptToolbarVisible,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarPrefsStorageForTests,
  setConceptToolbarTooltips,
  setConceptToolbarVisible,
  subscribeConceptToolbarPrefs,
} from '../src/domains/concept/toolbar-prefs.ts';

const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;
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

function restoreDefaults() {
  resetConceptToolbarVisibility();
  setConceptToolbarLargeIcons(false);
  setConceptToolbarTooltips(true);
  closeConceptPreferencesDialog();
}

/** The boolean each Workspace switch shows, derived from the live snapshot. */
function switches(prefs = conceptToolbarPrefsSnapshot()) {
  return {
    gettingStarted: !prefs.hidden.includes('gettingStarted'),
    largeToolSet: !prefs.hidden.includes('largeToolSet'),
  };
}

test('both Workspace switches start visible and follow the hidden list', () => {
  restoreDefaults();
  assert.deepEqual(switches(), { gettingStarted: true, largeToolSet: true });

  const seen = [];
  let calls = 0;
  const off = subscribeConceptToolbarPrefs(() => {
    calls += 1;
    seen.push(switches());
  });

  setConceptToolbarVisible('gettingStarted', false);
  assert.deepEqual(switches(), { gettingStarted: false, largeToolSet: true });
  assert.deepEqual(conceptToolbarPrefsSnapshot().hidden, ['gettingStarted']);
  assert.equal(calls, 1);
  assert.deepEqual(seen.at(-1), { gettingStarted: false, largeToolSet: true });

  setConceptToolbarVisible('largeToolSet', false);
  assert.deepEqual(switches(), { gettingStarted: false, largeToolSet: false });
  assert.deepEqual(conceptToolbarPrefsSnapshot().hidden, ['gettingStarted', 'largeToolSet']);
  assert.equal(calls, 2);

  setConceptToolbarVisible('gettingStarted', true);
  assert.deepEqual(switches(), { gettingStarted: true, largeToolSet: false });
  assert.deepEqual(conceptToolbarPrefsSnapshot().hidden, ['largeToolSet']);
  assert.equal(calls, 3);

  setConceptToolbarVisible('largeToolSet', true);
  assert.deepEqual(switches(), { gettingStarted: true, largeToolSet: true });
  assert.deepEqual(conceptToolbarPrefsSnapshot().hidden, []);
  assert.equal(calls, 4);

  setConceptToolbarVisible('gettingStarted', true);
  assert.equal(calls, 4, 'an already visible toolbar is a no-op');
  off();
  restoreDefaults();
});

test('a Toolbars window write reaches the Workspace switch through the same store', () => {
  restoreDefaults();
  // The Toolbars window writes with the same setter and both surfaces read
  // `!hidden.includes(id)`; hiding one toolbar leaves the other switch alone.
  setConceptToolbarVisible('gettingStarted', false);
  assert.deepEqual(switches(), { gettingStarted: false, largeToolSet: true });
  assert.equal(conceptToolbarVisible('gettingStarted'), false);
  assert.equal(conceptToolbarVisible('largeToolSet'), true);
  assert.equal(conceptToolbarVisible('concept.drawing'), true);

  setConceptToolbarVisible('concept.drawing', false);
  assert.deepEqual(switches(), { gettingStarted: false, largeToolSet: true });
  assert.deepEqual(conceptToolbarPrefsSnapshot().hidden, ['concept.drawing', 'gettingStarted']);

  setConceptToolbarVisible('gettingStarted', true);
  assert.deepEqual(switches(), { gettingStarted: true, largeToolSet: true });
  restoreDefaults();
});

test('Reset Workspace restores both switches through the subscription and keeps the settings draft', () => {
  restoreDefaults();
  setConceptToolbarVisible('gettingStarted', false);
  setConceptToolbarVisible('largeToolSet', false);
  setConceptToolbarLargeIcons(true);
  setConceptToolbarTooltips(false);
  assert.deepEqual(switches(), { gettingStarted: false, largeToolSet: false });

  const seen = [];
  const off = subscribeConceptToolbarPrefs(() => { seen.push(switches()); });
  const kept = {
    recoverySecondsText: '120',
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportPaths: ['/opt/support'],
    leftDragPans: true,
    orbitSensitivityText: '125.5',
    orbitPoleMode: 'roll',
    pinchPanDeadzoneText: '12',
    pinchZoomDeadzoneText: '16',
    pinchSwitchChannel: true,
    navbarVisible: false,
    viewCubeIn2d: true,
    viewCubeIn3d: false,
    wgpuBackend: 'vulkan',
    msaaMode: '2x',
    gpuStorageDisabled: true,
    gpuBudgetPercentText: '65',
    theme: 'light',
  };
  const draft = resetConceptWorkspace(kept);

  assert.deepEqual(conceptToolbarPrefsSnapshot(), { hidden: [], largeIcons: false, tooltips: true });
  assert.deepEqual(switches(), { gettingStarted: true, largeToolSet: true });
  assert.ok(seen.length > 0, 'the reset notifies the subscribed switches');
  assert.deepEqual(seen.at(-1), { gettingStarted: true, largeToolSet: true });
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: '120',
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportPaths: ['/opt/support'],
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
    leftDragPans: true,
    orbitSensitivityText: '125.5',
    orbitPoleMode: 'roll',
    pinchPanDeadzoneText: '12',
    pinchZoomDeadzoneText: '16',
    pinchSwitchChannel: true,
    navbarVisible: false,
    viewCubeIn2d: true,
    viewCubeIn3d: false,
    wgpuBackend: 'vulkan',
    msaaMode: '2x',
    gpuStorageDisabled: true,
    gpuBudgetPercentText: '65',
    theme: 'light',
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
  assert.equal(draft.wgpuBackend, 'vulkan', 'Reset Workspace keeps the root graphics backend');
  assert.equal(draft.msaaMode, '2x', 'Reset Workspace keeps the root anti-aliasing setting');
  assert.equal(draft.gpuStorageDisabled, true, 'Reset Workspace keeps the staged GPU storage switch');
  assert.equal(draft.gpuBudgetPercentText, '65', 'Reset Workspace keeps the staged GPU memory budget');
  assert.equal(draft.theme, 'light', 'Reset Workspace keeps the staged interface theme');
  off();
  restoreDefaults();
});

test('Use large tool buttons keeps its staged OK/Cancel behaviour', () => {
  restoreDefaults();
  openConceptPreferencesDialog();
  const initial = conceptPreferencesDraftFrom(NO_SETTINGS);
  const staged = withConceptPreferencesLargeToolIcons(initial, true);
  assert.equal(staged.largeToolIcons, true);
  assert.equal(conceptToolbarPrefsSnapshot().largeIcons, false, 'staging never writes the store');

  closeConceptPreferencesDialog();
  assert.equal(conceptToolbarPrefsSnapshot().largeIcons, false, 'Cancel drops the staged value');

  openConceptPreferencesDialog();
  applyConceptPreferencesToolbarDraft(staged);
  closeConceptPreferencesDialog();
  assert.equal(conceptToolbarPrefsSnapshot().largeIcons, true, 'OK commits the staged value');
  assert.equal(conceptPreferencesDraftFrom(NO_SETTINGS).largeToolIcons, true, 'reopening reads it back');
  restoreDefaults();
});

test('the visibility switches keep working when storage is unavailable', () => {
  setConceptToolbarPrefsStorageForTests(null);
  resetConceptToolbarVisibility();
  setConceptToolbarVisible('gettingStarted', false);
  assert.equal(conceptToolbarVisible('gettingStarted'), false);
  assert.deepEqual(switches(), { gettingStarted: false, largeToolSet: true });
  setConceptToolbarVisible('largeToolSet', false);
  assert.deepEqual(switches(), { gettingStarted: false, largeToolSet: false });
  setConceptToolbarPrefsStorageForTests(undefined);
  restoreDefaults();
});

test('the Workspace page binds both switches to the shared store through useSyncExternalStore', async () => {
  const page = await readModule('domains/concept/ConceptWorkspacePage.tsx');

  assert.match(page, /import React, \{ useSyncExternalStore \} from 'react';/);
  assert.match(
    page,
    /import \{\s*conceptToolbarPrefsSnapshot,\s*setConceptToolbarVisible,\s*subscribeConceptToolbarPrefs,\s*\} from '\.\/toolbar-prefs\.ts';/,
  );
  assert.match(
    page,
    /const prefs = useSyncExternalStore\(\s*subscribeConceptToolbarPrefs,\s*conceptToolbarPrefsSnapshot,\s*conceptToolbarPrefsSnapshot,\s*\);/,
  );
  assert.match(page, /const gettingStartedVisible = !prefs\.hidden\.includes\('gettingStarted'\);/);
  assert.match(page, /const largeToolSetVisible = !prefs\.hidden\.includes\('largeToolSet'\);/);
  assert.match(page, /checked=\{gettingStartedVisible\}/);
  assert.match(page, /checked=\{largeToolSetVisible\}/);
  assert.match(page, /setConceptToolbarVisible\('gettingStarted', event\.target\.checked\)/);
  assert.match(page, /setConceptToolbarVisible\('largeToolSet', event\.target\.checked\)/);

  const row = (id, checked, toolbarId, labelKey) => new RegExp(
    `<input\\s+id="${id}"\\s+type="checkbox"\\s+className="concept-preferences__check"\\s+checked=\\{${checked}\\}\\s+onChange=\\{event => setConceptToolbarVisible\\('${toolbarId}', event\\.target\\.checked\\)\\}\\s*/>\\s*<label htmlFor="${id}" className="concept-preferences__label">\\s*\\{t\\('${labelKey}'\\)\\}\\s*</label>`,
  );
  assert.match(
    page,
    row(
      'concept-preferences-show-getting-started',
      'gettingStartedVisible',
      'gettingStarted',
      'concept.preferences.workspace.show_getting_started',
    ),
  );
  assert.match(
    page,
    row(
      'concept-preferences-show-large-tool-set',
      'largeToolSetVisible',
      'largeToolSet',
      'concept.preferences.workspace.show_large_tool_set',
    ),
  );

  assert.match(page, /id="concept-preferences-large-tool-buttons"/);
  assert.match(page, /checked=\{draft\.largeToolIcons\}/);
  assert.match(page, /onChange=\{event => onLargeToolIcons\(event\.target\.checked\)\}/);
  assert.match(page, /onClick=\{onReset\}/);

  const liveRows = page.slice(
    page.indexOf('concept.preferences.workspace.toolbars_section'),
    page.indexOf('concept.preferences.workspace.reset_section'),
  );
  assert.doesNotMatch(liveRows, /disabled/, 'the toolbar switches are live, never disabled placeholders');
  assert.doesNotMatch(liveRows, /title=/, 'no unavailable tooltip replaces a real toolbar switch');
  assert.doesNotMatch(liveRows, /unavailable\(/);
  const optionsRow = page.slice(
    page.indexOf('id="concept-preferences-large-tool-buttons"'),
    page.indexOf('concept.preferences.workspace.navigation_section'),
  );
  assert.doesNotMatch(optionsRow, /disabled/, 'the large tool buttons choice stays live');
  assert.doesNotMatch(page, /aria-hidden="true"/, 'the checkbox labels stay exposed');
  assert.doesNotMatch(page, /useState/);
  assert.doesNotMatch(page, /localStorage|invoke\(|cad_command|shell\.submitCommand|createPortal/);
});

test('the Preferences window mounts the extracted Workspace page with live wiring', async () => {
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  assert.match(pageContent, /import \{ ConceptWorkspacePage \} from '\.\/ConceptWorkspacePage\.tsx';/);
  assert.match(
    pageContent,
    /case 'workspace':\s*return \(\s*<ConceptWorkspacePage\s+t=\{t\}\s+draft=\{draft\}\s+busy=\{controls\.busy\}\s+settingsReady=\{controls\.settingsReady\}\s+onLargeToolIcons=\{controls\.onLargeToolIcons\}\s+onTheme=\{controls\.onTheme\}\s+onBackgroundModelText=\{controls\.onBackgroundModelText\}\s+onBackgroundPaperText=\{controls\.onBackgroundPaperText\}\s+onNavbarVisible=\{controls\.onNavbarVisible\}\s+onViewCubeIn2d=\{controls\.onViewCubeIn2d\}\s+onViewCubeIn3d=\{controls\.onViewCubeIn3d\}\s+onReset=\{controls\.onReset\}\s*\/>\s*\);/,
  );
  assert.doesNotMatch(dialog, /function WorkspacePage\(/);
  assert.doesNotMatch(hook, /function WorkspacePage\(/);
  assert.match(hook, /setDraft\(current => resetConceptWorkspace\(current\)\)/);
  assert.match(hook, /withConceptPreferencesLargeToolIcons\(current, value\)/);
  assert.match(hook, /withConceptPreferencesTheme\(current, value\)/);
  assert.match(hook, /withConceptPreferencesNavbarVisible\(current, value\)/);
  assert.match(hook, /withConceptPreferencesViewCubeIn2d\(current, value\)/);
  assert.match(hook, /withConceptPreferencesViewCubeIn3d\(current, value\)/);
  assert.match(hook, /applyConceptPreferencesToolbarDraft\(draft\)/);
});

test('the Toolbars window and the Workspace switches share the same store surface', async () => {
  const toolbars = await readModule('domains/concept/ConceptToolbarsDialog.tsx');
  const toolbarsState = await readModule('domains/concept/useToolbarsDialogState.ts');
  const toolbarsList = await readModule('domains/concept/ToolbarsDialogList.tsx');
  const workspace = await readModule('domains/concept/ConceptWorkspacePage.tsx');
  const storeRead = /useSyncExternalStore\(\s*subscribeConceptToolbarPrefs,\s*conceptToolbarPrefsSnapshot,\s*conceptToolbarPrefsSnapshot,?\s*\)/;
  assert.match(toolbarsState, storeRead);
  assert.match(workspace, storeRead);
  assert.match(toolbars, /useToolbarsDialogState\(\)/);
  assert.match(toolbarsState, /setConceptToolbarVisible\(id, checked\)/);
  assert.match(toolbarsList, /onToggleBuiltin\(row\.id, event\.target\.checked\)/);
  assert.match(workspace, /setConceptToolbarVisible\(/);
});

test('the toolbar visibility switches do not duplicate state in the preferences draft', async () => {
  const draft = await readModule('domains/concept/preferences-draft.ts');
  assert.doesNotMatch(draft, /gettingStarted|largeToolSet|hidden/);
  assert.match(draft, /resetConceptToolbarVisibility\(\)/);
});

test('the new Workspace labels are bilingual, unbranded and complete', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const added = [
    'concept.preferences.workspace.toolbars_section',
    'concept.preferences.workspace.show_getting_started',
    'concept.preferences.workspace.show_large_tool_set',
  ];
  for (const key of added) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses forbidden wording`);
  }
  assert.equal(zh['concept.preferences.workspace.show_getting_started'], '显示入门工具栏');
  assert.equal(en['concept.preferences.workspace.show_getting_started'], 'Show Getting Started toolbar');
  assert.equal(zh['concept.preferences.workspace.show_large_tool_set'], '显示大工具集');
  assert.equal(en['concept.preferences.workspace.show_large_tool_set'], 'Show Large Tool Set');

  const zhKeys = Object.keys(zh).filter(key => key.startsWith('concept.preferences.workspace.')).sort();
  const enKeys = Object.keys(en).filter(key => key.startsWith('concept.preferences.workspace.')).sort();
  assert.deepEqual(zhKeys, enKeys, 'the two catalogs carry the same Workspace keys');
});

test('the Workspace switches reuse the measured checkbox rows and labelled controls', async () => {
  const fx = JSON.parse(
    await readFile(new URL('./fixtures/sketchup-2026-preferences-dialog.json', import.meta.url), 'utf8'),
  );
  assert.ok(fx.tallPages.includes('workspace'), 'the Workspace page uses the tall window');

  const css = await readModule('domains/concept/concept-preferences.css');
  assert.match(css, /\.concept-preferences__row \{[^}]*?min-height:\s*18px/);
  assert.match(css, /\.concept-preferences__check \{[^}]*?width:\s*13px[^}]*?height:\s*13px/);
  assert.match(css, /\.concept-preferences__label \{[^}]*?cursor:\s*pointer/);

  const page = await readModule('domains/concept/ConceptWorkspacePage.tsx');
  assert.match(page, /className="concept-preferences__row"/);
  assert.match(page, /className="concept-preferences__check"/);
  assert.match(page, /className="concept-preferences__label"/);

  const ids = [...page.matchAll(/<input\s+id="(concept-preferences-[a-z0-9-]+)"\s+type="checkbox"/g)]
    .map(match => match[1]);
  assert.deepEqual(ids, [
    'concept-preferences-large-tool-buttons',
    'concept-preferences-show-navbar',
    'concept-preferences-show-viewcube-2d',
    'concept-preferences-show-viewcube-3d',
    'concept-preferences-show-getting-started',
    'concept-preferences-show-large-tool-set',
  ]);
  for (const id of ids) {
    assert.match(page, new RegExp(`htmlFor="${id}"`), `${id} has a programmatic label`);
  }

  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  assert.match(dialog, /role="dialog"/);
  assert.match(dialog, /aria-modal="true"/);
  assert.match(dialog, /aria-labelledby="concept-preferences-title"/);
});
