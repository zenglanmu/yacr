// Preferences > Workspace real navigation/ViewCube visibility switches.
//
// `navbarVisible`, `viewCubeIn2d` and `viewCubeIn3d` are root booleans on the
// real `cad_settings` snapshot. They are staged in the Preferences draft, written
// only when changed through `cad_set_setting`, confirmed by a read-back and
// disabled with the neutral unavailable title when the host does not report
// them. The React wiring is source-checked because these suites run plain Node
// without a DOM.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  NAVBAR_VISIBLE_SETTING,
  VIEW_CUBE_IN_2D_SETTING,
  VIEW_CUBE_IN_3D_SETTING,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  resetConceptWorkspace,
  withConceptPreferencesNavbarVisible,
  withConceptPreferencesViewCubeIn2d,
  withConceptPreferencesViewCubeIn3d,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptToolbarPrefsSnapshot,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
} from '../src/domains/concept/toolbar-prefs.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';

const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function snapshot(overrides = {}) {
  return Object.freeze({
    recoveryInterval: 90,
    zoomWheel: false,
    formatNoticeEnabled: true,
    supportFileSearchPaths: ['/opt/a'],
    grid: true,
    crosshairPercent: 60,
    pickboxSize: 12,
    navbarVisible: true,
    viewCubeIn2d: true,
    viewCubeIn3d: true,
    ...overrides,
  });
}

function settingsOf(overrides = {}) {
  return conceptPreferencesSettingsFrom(snapshot(overrides));
}

function draftOf(overrides = {}) {
  return conceptPreferencesDraftFrom(settingsOf(overrides), TOOLBAR);
}

function restoreDefaults() {
  resetConceptToolbarVisibility();
  setConceptToolbarLargeIcons(false);
  setConceptToolbarTooltips(true);
}

test('the real read keys are strict booleans on the cad_settings snapshot', () => {
  assert.equal(NAVBAR_VISIBLE_SETTING, 'navbarVisible');
  assert.equal(VIEW_CUBE_IN_2D_SETTING, 'viewCubeIn2d');
  assert.equal(VIEW_CUBE_IN_3D_SETTING, 'viewCubeIn3d');

  const mixed = conceptPreferencesSettingsFrom({
    navbarVisible: false,
    viewCubeIn2d: true,
    viewCubeIn3d: false,
    msaaMode: '2x',
  });
  assert.equal(mixed.navbarVisible, false, 'a reported false is a real value');
  assert.equal(mixed.viewCubeIn2d, true);
  assert.equal(mixed.viewCubeIn3d, false);

  for (const invalid of [undefined, null, 0, 1, 'true', 'false', {}, []]) {
    const mapped = conceptPreferencesSettingsFrom({
      navbarVisible: invalid,
      viewCubeIn2d: invalid,
      viewCubeIn3d: invalid,
    });
    assert.equal(mapped.navbarVisible, null, `navbarVisible ${String(invalid)} is unavailable`);
    assert.equal(mapped.viewCubeIn2d, null, `viewCubeIn2d ${String(invalid)} is unavailable`);
    assert.equal(mapped.viewCubeIn3d, null, `viewCubeIn3d ${String(invalid)} is unavailable`);
  }

  const bitmaskOnly = conceptPreferencesSettingsFrom({ navvcubeDisplay: 3 });
  assert.equal(bitmaskOnly.navbarVisible, null, 'the ViewCube bitmask is not a navbar value');
  assert.equal(bitmaskOnly.viewCubeIn2d, null, 'the ViewCube bitmask is not a 2D gate value');
  assert.equal(bitmaskOnly.viewCubeIn3d, null, 'the ViewCube bitmask is not a 3D gate value');
});

test('the draft seeds real navigation values and writes only changed booleans', () => {
  const baseline = settingsOf({ navbarVisible: false, viewCubeIn2d: true, viewCubeIn3d: false });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.navbarVisible, false);
  assert.equal(draft.viewCubeIn2d, true);
  assert.equal(draft.viewCubeIn3d, false);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const edited = withConceptPreferencesNavbarVisible(
    withConceptPreferencesViewCubeIn2d(
      withConceptPreferencesViewCubeIn3d(draft, true),
      false,
    ),
    true,
  );
  assert.equal(draft.navbarVisible, false, 'staging never mutates the old draft');
  assert.equal(edited.navbarVisible, true);
  assert.equal(edited.viewCubeIn2d, false);
  assert.equal(edited.viewCubeIn3d, true);
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [
      { field: NAVBAR_VISIBLE_SETTING, key: 'navbarVisible', value: true },
      { field: VIEW_CUBE_IN_2D_SETTING, key: 'viewCubeIn2d', value: false },
      { field: VIEW_CUBE_IN_3D_SETTING, key: 'viewCubeIn3d', value: true },
    ],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  assert.equal(withConceptPreferencesNavbarVisible(edited, true), edited);
  assert.equal(withConceptPreferencesViewCubeIn2d(edited, false), edited);
  assert.equal(withConceptPreferencesViewCubeIn3d(edited, true), edited);
  assert.equal(withConceptPreferencesNavbarVisible(draft, false), draft);
  assert.equal(withConceptPreferencesViewCubeIn2d(draft, true), draft);
  assert.equal(withConceptPreferencesViewCubeIn3d(draft, false), draft);
});

test('absent navigation keys stay unavailable and are never edited or written', () => {
  const baseline = conceptPreferencesSettingsFrom({});
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.navbarVisible, null);
  assert.equal(draft.viewCubeIn2d, null);
  assert.equal(draft.viewCubeIn3d, null);

  assert.equal(withConceptPreferencesNavbarVisible(draft, true), draft);
  assert.equal(withConceptPreferencesViewCubeIn2d(draft, true), draft);
  assert.equal(withConceptPreferencesViewCubeIn3d(draft, true), draft);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  // A known baseline does not turn a null draft into a write either.
  assert.deepEqual(conceptPreferencesWrites(draft, settingsOf()), { writes: [], error: null });
});

test('read-back visibility requires the exact boolean for each navigation key', () => {
  const baseline = settingsOf();
  const draft = withConceptPreferencesNavbarVisible(
    withConceptPreferencesViewCubeIn2d(
      withConceptPreferencesViewCubeIn3d(draftOf(), false),
      false,
    ),
    false,
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  assert.equal(writes.length, 3);
  const [navbarWrite, cube2dWrite, cube3dWrite] = writes;
  assert.equal(navbarWrite.key, 'navbarVisible');
  assert.equal(cube2dWrite.key, 'viewCubeIn2d');
  assert.equal(cube3dWrite.key, 'viewCubeIn3d');
  for (const write of writes) assert.equal(typeof write.value, 'boolean');

  assert.equal(conceptPreferenceWriteVisible({ navbarVisible: false }, navbarWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ navbarVisible: true }, navbarWrite), false);
  assert.equal(conceptPreferenceWriteVisible({}, navbarWrite), false);
  assert.equal(conceptPreferenceWriteVisible({ navbarVisible: 0 }, navbarWrite), false);
  assert.equal(conceptPreferenceWriteVisible({ navvcubeDisplay: 0 }, navbarWrite), false);

  assert.equal(conceptPreferenceWriteVisible({ viewCubeIn2d: false }, cube2dWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ viewCubeIn2d: true }, cube2dWrite), false);
  assert.equal(conceptPreferenceWriteVisible({}, cube2dWrite), false);
  assert.equal(conceptPreferenceWriteVisible({ viewCubeIn2d: 'false' }, cube2dWrite), false);

  assert.equal(conceptPreferenceWriteVisible({ viewCubeIn3d: false }, cube3dWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ viewCubeIn3d: true }, cube3dWrite), false);
  assert.equal(conceptPreferenceWriteVisible({}, cube3dWrite), false);
  assert.equal(conceptPreferenceWriteVisible({ viewCubeIn3d: 1 }, cube3dWrite), false);
});

test('settle confirms all changed navigation writes through cad_settings', async () => {
  const baseline = settingsOf();
  const draft = withConceptPreferencesNavbarVisible(
    withConceptPreferencesViewCubeIn2d(
      withConceptPreferencesViewCubeIn3d(draftOf(), false),
      false,
    ),
    false,
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  const targets = [
    { navbarVisible: true, viewCubeIn2d: false, viewCubeIn3d: false },
    { navbarVisible: false, viewCubeIn2d: false, viewCubeIn3d: false },
  ];
  let reads = 0;
  const invoke = async (command) => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    return targets[Math.min(reads - 1, targets.length - 1)];
  };
  const settled = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(settled.kind, 'ok');
  assert.equal(reads, 2);

  const stale = await settleConceptPreferencesSettings(
    async () => ({ navbarVisible: true, viewCubeIn2d: true, viewCubeIn3d: true }),
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.equal(stale.kind, 'stale');

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('Reset Workspace resets toolbar/tray state but keeps staged navigation settings', () => {
  restoreDefaults();
  setConceptToolbarLargeIcons(true);
  setConceptToolbarTooltips(false);
  const draft = resetConceptWorkspace({
    recoverySecondsText: '120',
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportPaths: ['/opt/support'],
    grid: true,
    crosshairSizeText: '60',
    pickboxSizeText: '12',
    navbarVisible: false,
    viewCubeIn2d: true,
    viewCubeIn3d: false,
    msaaMode: '2x',
  });
  assert.deepEqual(conceptToolbarPrefsSnapshot(), { hidden: [], largeIcons: false, tooltips: true });
  assert.equal(draft.largeToolIcons, false);
  assert.equal(draft.navbarVisible, false, 'Reset Workspace does not reset the root navbar setting');
  assert.equal(draft.viewCubeIn2d, true);
  assert.equal(draft.viewCubeIn3d, false);
  assert.equal(draft.grid, true);
  assert.equal(draft.pickboxSizeText, '12');
  assert.equal(draft.msaaMode, '2x', 'Reset Workspace keeps the staged anti-aliasing setting');
  restoreDefaults();
});

test('the Workspace page renders the three navigation checkboxes with real staged wiring', async () => {
  const page = await readModule('domains/concept/ConceptWorkspacePage.tsx');
  const dialog = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const pageContent = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const draftSource = [
    await readModule('domains/concept/preferences-draft.ts'),
    await readModule('domains/concept/preferences-draft-settings.ts'),
    await readModule('domains/concept/preferences-draft-defaults.ts'),
    await readModule('domains/concept/preferences-draft-transitions.ts'),
  ].join('\n');
  const settingsSource = await readModule('domains/concept/preferences-settings.ts');

  assert.match(page, /export function ConceptWorkspacePage\(/);
  assert.match(page, /concept\.preferences\.workspace\.navigation_section/);
  assert.match(page, /const navbarAvailable = settingsReady && draft\.navbarVisible !== null;/);
  assert.match(page, /const viewCube2dAvailable = settingsReady && draft\.viewCubeIn2d !== null;/);
  assert.match(page, /const viewCube3dAvailable = settingsReady && draft\.viewCubeIn3d !== null;/);
  assert.match(page, /concept\.preferences\.unavailable/);

  const rows = [
    ['concept-preferences-show-navbar', 'navbarVisible', 'navbarAvailable', 'navbarTitle', 'onNavbarVisible', 'show_navbar'],
    ['concept-preferences-show-viewcube-2d', 'viewCubeIn2d', 'viewCube2dAvailable', 'viewCube2dTitle', 'onViewCubeIn2d', 'show_viewcube_2d'],
    ['concept-preferences-show-viewcube-3d', 'viewCubeIn3d', 'viewCube3dAvailable', 'viewCube3dTitle', 'onViewCubeIn3d', 'show_viewcube_3d'],
  ];
  for (const [id, field, available, title, handler, labelKey] of rows) {
    assert.match(page, new RegExp(`id="${id}"`));
    assert.match(page, new RegExp(`checked=\\{draft\\.${field} === true\\}`));
    assert.match(page, new RegExp(`disabled=\\{!${available} \\|\\| busy\\}`));
    assert.match(page, new RegExp(`title=\\{${title}\\}`));
    assert.match(page, new RegExp(`onChange=\\{event => ${handler}\\(event\\.target\\.checked\\)\\}`));
    assert.match(page, new RegExp(`htmlFor="${id}"`));
    assert.match(page, new RegExp(`concept\\.preferences\\.workspace\\.${labelKey}`));
  }
  assert.match(page, /readonly busy: boolean;/);
  assert.match(page, /readonly settingsReady: boolean;/);
  assert.doesNotMatch(page, /disabled=\{false\}/);
  assert.doesNotMatch(page, /navigator|navigationSettings|viewCubeVisible|setViewCube|aria-hidden="true"/);
  assert.doesNotMatch(page, /useState/);
  assert.doesNotMatch(page, /localStorage|sessionStorage|invoke\(|writeSetting|cad_command|shell\.submitCommand|cad_status/);

  assert.match(draftSource, /export const NAVBAR_VISIBLE_SETTING = 'navbarVisible';/);
  assert.match(draftSource, /export const VIEW_CUBE_IN_2D_SETTING = 'viewCubeIn2d';/);
  assert.match(draftSource, /export const VIEW_CUBE_IN_3D_SETTING = 'viewCubeIn3d';/);
  assert.match(draftSource, /snapshot\?\.\[NAVBAR_VISIBLE_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[VIEW_CUBE_IN_2D_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[VIEW_CUBE_IN_3D_SETTING\]/);
  assert.match(draftSource, /typeof navbar === 'boolean' \? navbar : null/);
  assert.match(draftSource, /typeof viewCubeIn2d === 'boolean' \? viewCubeIn2d : null/);
  assert.match(draftSource, /typeof viewCubeIn3d === 'boolean' \? viewCubeIn3d : null/);
  assert.match(draftSource, /field: NAVBAR_VISIBLE_SETTING,\s*\n\s*key: NAVBAR_VISIBLE_SETTING,\s*\n\s*value: draft\.navbarVisible,/);
  assert.match(draftSource, /field: VIEW_CUBE_IN_2D_SETTING,\s*\n\s*key: VIEW_CUBE_IN_2D_SETTING,\s*\n\s*value: draft\.viewCubeIn2d,/);
  assert.match(draftSource, /field: VIEW_CUBE_IN_3D_SETTING,\s*\n\s*key: VIEW_CUBE_IN_3D_SETTING,\s*\n\s*value: draft\.viewCubeIn3d,/);
  assert.doesNotMatch(draftSource, /navvcubeDisplay/, 'the UI never edits the derived ViewCube bitmask');
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);

  assert.match(settingsSource, /case NAVBAR_VISIBLE_SETTING:/);
  assert.match(settingsSource, /case VIEW_CUBE_IN_2D_SETTING:/);
  assert.match(settingsSource, /case VIEW_CUBE_IN_3D_SETTING:/);
  assert.doesNotMatch(settingsSource, /navvcubeDisplay/);

  assert.match(pageContent, /import \{ ConceptWorkspacePage \} from '\.\/ConceptWorkspacePage\.tsx';/);
  assert.match(pageContent, /busy=\{controls\.busy\}/);
  assert.match(pageContent, /settingsReady=\{controls\.settingsReady\}/);
  assert.match(pageContent, /onNavbarVisible=\{controls\.onNavbarVisible\}/);
  assert.match(pageContent, /onViewCubeIn2d=\{controls\.onViewCubeIn2d\}/);
  assert.match(pageContent, /onViewCubeIn3d=\{controls\.onViewCubeIn3d\}/);
  assert.match(hook, /withConceptPreferencesNavbarVisible\(current, value\)/);
  assert.match(hook, /withConceptPreferencesViewCubeIn2d\(current, value\)/);
  assert.match(hook, /withConceptPreferencesViewCubeIn3d\(current, value\)/);
  assert.match(hook, /readSettings\(invoke\)/);
  assert.match(hook, /conceptPreferencesSettingsFrom\(read\.settings\)/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.match(hook, /if \(result\.kind !== 'accepted'\) \{[\s\S]*?setError\([\s\S]*?return;/, 'a refused write keeps the dialog and draft open');
  assert.match(hook, /if \(settled\.kind !== 'ok'\) \{[\s\S]*?setError\([\s\S]*?return;/, 'an unconfirmed read-back keeps the dialog and draft open');
  assert.match(hook, /setBaseline\(next\);[\s\S]*?applyConceptPreferencesToolbarDraft\(draft\);[\s\S]*?closeConceptPreferencesDialog\(\);/);
  assert.match(dialog, /onClose=\{closeConceptPreferencesDialog\}/, 'the title-bar X closes without writing');
  assert.match(dialog, /onCancel=\{closeConceptPreferencesDialog\}/, 'Cancel closes without writing');
  assert.match(chrome, /onClick=\{onClose\}/);
  assert.match(chrome, /onClick=\{onCancel\}/);
  assert.match(hook, /event\.key !== 'Escape'/);
  assert.match(dialog, /if \(event\.target === event\.currentTarget && !busy\) closeConceptPreferencesDialog\(\);/);
  assert.match(hook, /settingsReady: loadPhase === 'ready' && baseline !== null/);
  assert.match(hook, /setLoadPhase\('failed'\)/);
  assert.doesNotMatch(dialog, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
});

test('navigation labels are bilingual, placeholder-matched and unbranded', async () => {
  const zh = await readCatalog('zh-CN');
  const en = await readCatalog('en');
  const keys = [
    'concept.preferences.workspace.navigation_section',
    'concept.preferences.workspace.show_navbar',
    'concept.preferences.workspace.show_viewcube_2d',
    'concept.preferences.workspace.show_viewcube_3d',
  ];
  for (const key of keys) {
    assert.ok(zh[key], `zh-CN is missing ${key}`);
    assert.ok(en[key], `en is missing ${key}`);
    assert.ok(zh[key].trim().length > 0, `zh-CN ${key} is empty`);
    assert.ok(en[key].trim().length > 0, `en ${key} is empty`);
    assert.doesNotMatch(zh[key], BANNED, `zh-CN ${key} uses forbidden wording`);
    assert.doesNotMatch(en[key], BANNED, `en ${key} uses forbidden wording`);
    const zhSlots = [...zh[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    const enSlots = [...en[key].matchAll(/\{([a-z]+)\}/g)].map(match => match[1]).sort();
    assert.deepEqual(zhSlots, enSlots, `${key} uses the same placeholders`);
  }
  assert.equal(zh['concept.preferences.workspace.navigation_section'], '导航');
  assert.equal(en['concept.preferences.workspace.navigation_section'], 'Navigation');
  assert.equal(zh['concept.preferences.workspace.show_navbar'], '显示导航栏');
  assert.equal(en['concept.preferences.workspace.show_navbar'], 'Show Navigation Bar');
  assert.equal(zh['concept.preferences.workspace.show_viewcube_2d'], '在 2D 视图中显示 ViewCube');
  assert.equal(en['concept.preferences.workspace.show_viewcube_2d'], 'Show ViewCube in 2D views');
  assert.equal(zh['concept.preferences.workspace.show_viewcube_3d'], '在 3D 视图中显示 ViewCube');
  assert.equal(en['concept.preferences.workspace.show_viewcube_3d'], 'Show ViewCube in 3D views');
});

test('navigation rows reuse the measured checkbox/label styles and stay a11y-labelled', async () => {
  const css = await readModule('domains/concept/concept-preferences.css');
  const page = await readModule('domains/concept/ConceptWorkspacePage.tsx');
  assert.match(css, /\.concept-preferences__row \{[^}]*?min-height:\s*18px/);
  assert.match(css, /\.concept-preferences__check \{[^}]*?width:\s*13px[^}]*?height:\s*13px/);
  assert.match(css, /\.concept-preferences__label \{[^}]*?cursor:\s*pointer/);
  assert.match(css, /\.concept-preferences__label--disabled \{[^}]*?cursor:\s*default/);
  assert.doesNotMatch(css, BANNED);

  assert.match(page, /className="concept-preferences__row"/);
  assert.match(page, /className="concept-preferences__check"/);
  assert.match(page, /className="concept-preferences__label"/);
  assert.match(page, /concept-preferences__label--disabled/);

  for (const file of [
    'domains/concept/ConceptWorkspacePage.tsx',
    'domains/concept/ConceptPreferencesDialog.tsx',
    'domains/concept/useConceptPreferencesDialog.ts',
    'domains/concept/ConceptPreferencesPageContent.tsx',
    'domains/concept/preferences-draft.ts',
    'domains/concept/preferences-draft-settings.ts',
    'domains/concept/preferences-draft-transitions.ts',
    'domains/concept/preferences-settings.ts',
    'domains/concept/concept-preferences.css',
  ]) {
    const source = await readModule(file);
    assert.doesNotMatch(source, BANNED, `${file} contains wording that must stay out of the UI`);
  }
});
