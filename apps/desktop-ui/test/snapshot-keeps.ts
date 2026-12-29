// Split out of `concept-preferences-settings.test.ts` (piece 2) to keep both files within the 500-line gate.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readCatalog, readModule } from './helpers.ts';
import {
  CROSSHAIR_PERCENT_FIELD,
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  CROSSHAIR_SIZE_SETTING,
  DEFAULT_RECOVERY_SECONDS,
  FONTS_DIR_OVERRIDE_FIELD,
  FONTS_DIR_SETTING,
  FORMAT_NOTICE_SETTING,
  GRID_SETTING,
  MSAA_MODE_SETTING,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  PICKBOX_SIZE_SETTING,
  RECOVERY_SECONDS_MAX,
  RECOVERY_INTERVAL_SETTING,
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  THEME_SETTING,
  WGPU_BACKEND_SETTING,
  ZOOM_WHEEL_SETTING,
  addConceptPreferencesSupportPath,
  conceptPreferencesAutoSaveEnabled,
  conceptPreferencesDraftDirty,
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
  conceptPreferencesWrites,
  moveConceptPreferencesSupportPathDown,
  moveConceptPreferencesSupportPathUp,
  parseCrosshairSize,
  parsePickboxSize,
  parseRecoverySeconds,
  removeConceptPreferencesSupportPath,
  resetConceptWorkspace,
  withConceptPreferencesAutoSave,
  withConceptPreferencesCrosshairSizeText,
  withConceptPreferencesFontsDirOverride,
  withConceptPreferencesFormatNotice,
  withConceptPreferencesGrid,
  withConceptPreferencesLargeToolIcons,
  withConceptPreferencesMsaaMode,
  withConceptPreferencesNavbarVisible,
  withConceptPreferencesPickboxSizeText,
  withConceptPreferencesRecoverySecondsText,
  withConceptPreferencesSettings,
  withConceptPreferencesSupportPaths,
  withConceptPreferencesTheme,
  withConceptPreferencesViewCubeIn2d,
  withConceptPreferencesViewCubeIn3d,
  withConceptPreferencesWgpuBackend,
  withConceptPreferencesZoomWheel,
} from '../src/domains/concept/preferences-draft.ts';
import {
  conceptPreferenceWriteVisible,
  settleConceptPreferencesSettings,
} from '../src/domains/concept/preferences-settings.ts';


const TOOLBAR = Object.freeze({ hidden: [], largeIcons: false, tooltips: true });
const BANNED = /SketchUp|Trimble|2026|2027|未建模|尚未实现|pending|not implemented|\bADR\b|\bcontract\b|\bstub\b|参考实现/i;

function makeSettings(overrides = {}) {
  return Object.freeze({
    recoverySeconds: 90,
    zoomWheel: false,
    formatNoticeEnabled: true,
    supportPaths: Object.freeze(['/opt/a']),
    grid: true,
    crosshairSize: 60,
    pickboxSize: 12,
    apertureSize: 10, gripSize: 5, gripObjLimit: 100, snapSpacing: 0.5, leftDragPans: false, orbitSensitivityPercent: 100, orbitPoleMode: 'clamp', pinchPanDeadzonePx: 12, pinchZoomDeadzonePx: 12, pinchSwitchChannel: false,
    axes: true,
    selectionHighlight: true,
    snapHints: true,
    snapEnabled: false,
    hoverPreview: true,
    navbarVisible: true,
    viewCubeIn2d: true,
    viewCubeIn3d: true,
    wgpuBackend: 'auto',
    msaaMode: '4x', gpuStorageDisabled: false, gpuBudgetPercent: 50,
    theme: 'dark',
    backgroundModel: null, backgroundPaper: null,
    fontsDir: '/opt/fonts',
    fontsDirOverride: '/opt/fonts',
    fontsDirMissing: false,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdges: null,
    ...overrides,
  });
}

test('the settings snapshot keeps exact recovery seconds, booleans and the ordered path list', () => {
  assert.deepEqual(conceptPreferencesSettingsFrom({
    recoveryInterval: 90,
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportFileSearchPaths: [' /opt/a ', '/opt/b'],
    grid: true,
    crosshairPercent: 60,
    pickboxSize: 12,
    apertureSize: 10, gripSize: 5, gripObjLimit: 100, snapSpacing: 0.5, leftDragPans: false, orbitSensitivityPercent: 100, orbitPoleMode: 'free', pinchPanDeadzonePx: 12, pinchZoomDeadzonePx: 12, pinchSwitchChannel: false,
    axes: true,
    selectionHighlight: false,
    snapHints: true,
    snapEnabled: false,
    hoverPreview: true,
    navbarVisible: false,
    viewCubeIn2d: true,
    viewCubeIn3d: false,
    wgpu_backend: 'vulkan',
    msaaMode: '2x', gpuStorageDisabled: true, gpuBudgetPercent: 42,
    theme: 'light',
    backgroundModel: null, backgroundPaper: null,
    fontsDir: ' /usr/share/fonts ',
    fontsDirOverride: ' /opt/fonts ',
    fontsDirMissing: true,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdges: null,
  }), {
    recoverySeconds: 90,
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportPaths: ['/opt/a', '/opt/b'],
    grid: true,
    crosshairSize: 60,
    pickboxSize: 12,
    apertureSize: 10, gripSize: 5, gripObjLimit: 100, snapSpacing: 0.5, leftDragPans: false, orbitSensitivityPercent: 100, pinchPanDeadzonePx: 12, pinchZoomDeadzonePx: 12, pinchSwitchChannel: false,
    orbitPoleMode: 'free',
    axes: true,
    selectionHighlight: false,
    snapHints: true,
    snapEnabled: false,
    hoverPreview: true,
    navbarVisible: false,
    viewCubeIn2d: true,
    viewCubeIn3d: false,
    wgpuBackend: 'vulkan',
    msaaMode: '2x', gpuStorageDisabled: true, gpuBudgetPercent: 42,
    theme: 'light',
    backgroundModel: null, backgroundPaper: null,
    fontsDir: '/usr/share/fonts',
    fontsDirOverride: '/opt/fonts',
    fontsDirMissing: true,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdges: null,
  });
  assert.deepEqual(conceptPreferencesSettingsFrom({
    recoveryInterval: 0,
    zoomWheel: false,
    formatNoticeEnabled: true,
    supportFileSearchPaths: [],
    grid: false,
    crosshairPercent: 100,
    pickboxSize: 50,
    apertureSize: 10, gripSize: 5, gripObjLimit: 100, snapSpacing: 0.5, leftDragPans: false, orbitSensitivityPercent: 100, pinchPanDeadzonePx: 12, pinchZoomDeadzonePx: 12, pinchSwitchChannel: false,
    navbarVisible: true,
    viewCubeIn2d: false,
    viewCubeIn3d: true,
    wgpu_backend: 'dx12',
    msaaMode: 'off',
  }), {
    recoverySeconds: 0,
    zoomWheel: false,
    formatNoticeEnabled: true,
    supportPaths: [],
    grid: false,
    crosshairSize: 100,
    pickboxSize: 50,
    apertureSize: 10, gripSize: 5, gripObjLimit: 100, snapSpacing: 0.5, leftDragPans: false, orbitSensitivityPercent: 100, pinchPanDeadzonePx: 12, pinchZoomDeadzonePx: 12, pinchSwitchChannel: false,
    orbitPoleMode: null,
    axes: null,
    selectionHighlight: null,
    snapHints: null,
    snapEnabled: null,
    hoverPreview: null,
    navbarVisible: true,
    viewCubeIn2d: false,
    viewCubeIn3d: true,
    wgpuBackend: 'dx12',
    msaaMode: 'off', gpuStorageDisabled: null, gpuBudgetPercent: null,
    theme: null,
    backgroundModel: null, backgroundPaper: null,
    fontsDir: null, fontsDirOverride: null, fontsDirMissing: false,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdges: null,
  });
  assert.deepEqual(conceptPreferencesSettingsFrom({
    recoveryInterval: RECOVERY_SECONDS_MAX,
    zoomWheel: false,
  }), {
    recoverySeconds: 3600,
    zoomWheel: false,
    formatNoticeEnabled: null,
    supportPaths: null,
    grid: null,
    crosshairSize: null,
    pickboxSize: null,
    apertureSize: null, gripSize: null, gripObjLimit: null, snapSpacing: null, leftDragPans: null, orbitSensitivityPercent: null, pinchPanDeadzonePx: null, pinchZoomDeadzonePx: null, pinchSwitchChannel: null,
    orbitPoleMode: null,
    axes: null,
    selectionHighlight: null,
    snapHints: null,
    snapEnabled: null,
    hoverPreview: null,
    navbarVisible: null,
    viewCubeIn2d: null,
    viewCubeIn3d: null,
    wgpuBackend: null,
    msaaMode: null, gpuStorageDisabled: null, gpuBudgetPercent: null,
    theme: null,
    backgroundModel: null, backgroundPaper: null,
    fontsDir: null, fontsDirOverride: null, fontsDirMissing: false,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdges: null,
  });
  for (const invalid of [-1, 3601, 1.5, 'abc', null, true]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ recoveryInterval: invalid }).recoverySeconds,
      null,
      `recoveryInterval ${String(invalid)} is not reported as a valid interval`,
    );
  }
  // `cad_settings` serialises the host's bool; 0/1 numbers are not coerced.
  for (const invalid of [0, 1, 'true', null]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ zoomWheel: invalid }).zoomWheel,
      null,
      `zoomWheel ${String(invalid)} is not the boolean wire shape`,
    );
    assert.equal(
      conceptPreferencesSettingsFrom({ formatNoticeEnabled: invalid }).formatNoticeEnabled,
      null,
      `formatNoticeEnabled ${String(invalid)} is not the boolean wire shape`,
    );
    assert.equal(
      conceptPreferencesSettingsFrom({ grid: invalid }).grid,
      null,
      `grid ${String(invalid)} is not the boolean wire shape`,
    );
  }
  // The crosshair value is read from `crosshairPercent`, in whole 1..100.
  for (const invalid of [0, 101, 1.5, -1, '60', null, true]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ crosshairPercent: invalid }).crosshairSize,
      null,
      `crosshairPercent ${String(invalid)} is not reported as a valid size`,
    );
  }
  assert.equal(conceptPreferencesSettingsFrom({ crosshairSize: 60 }).crosshairSize, null,
    'the read snapshot uses crosshairPercent, not the write key');
  // The pickbox value is read from `pickboxSize`, in whole 1..50.
  for (const invalid of [0, 51, 2.5, -1, '12', null, true]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ pickboxSize: invalid }).pickboxSize,
      null,
      `pickboxSize ${String(invalid)} is not reported as a valid size`,
    );
  }
  // A malformed or absent path list stays unavailable, never a fabricated [].
  for (const invalid of [undefined, null, 'x', 1, true, {}, ['/ok', 2], [''], ['/bad\nline']]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ supportFileSearchPaths: invalid }).supportPaths,
      null,
      `supportFileSearchPaths ${JSON.stringify(invalid)} is unavailable`,
    );
  }
  // Anti-aliasing reads only the three Options tokens; anything else is absent.
  for (const token of ['off', '2x', '4x']) {
    assert.equal(conceptPreferencesSettingsFrom({ msaaMode: token }).msaaMode, token);
  }
  for (const invalid of ['8x', '1x', 'OFF', 2, null, true]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ msaaMode: invalid }).msaaMode,
      null,
      `msaaMode ${String(invalid)} is unavailable`,
    );
  }
  // The interface theme reads only the two Options tokens; anything else is absent.
  for (const token of ['dark', 'light']) {
    assert.equal(conceptPreferencesSettingsFrom({ theme: token }).theme, token);
  }
  for (const invalid of ['Dark', 'Light', 'auto', ' dark', 'dark ', '', 0, true, null]) {
    assert.equal(
      conceptPreferencesSettingsFrom({ theme: invalid }).theme,
      null,
      `theme ${String(invalid)} is unavailable`,
    );
  }
  assert.deepEqual(conceptPreferencesSettingsFrom(null), {
    recoverySeconds: null,
    zoomWheel: null,
    formatNoticeEnabled: null,
    supportPaths: null,
    grid: null,
    crosshairSize: null,
    pickboxSize: null,
    apertureSize: null, gripSize: null, gripObjLimit: null, snapSpacing: null, leftDragPans: null, orbitSensitivityPercent: null, pinchPanDeadzonePx: null, pinchZoomDeadzonePx: null, pinchSwitchChannel: null,
    orbitPoleMode: null,
    axes: null,
    selectionHighlight: null,
    snapHints: null,
    snapEnabled: null,
    hoverPreview: null,
    navbarVisible: null,
    viewCubeIn2d: null,
    viewCubeIn3d: null,
    wgpuBackend: null,
    msaaMode: null, gpuStorageDisabled: null, gpuBudgetPercent: null,
    theme: null,
    backgroundModel: null, backgroundPaper: null,
    fontsDir: null, fontsDirOverride: null, fontsDirMissing: false,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdges: null,
  });
});

test('drawing-aid sizes parse as whole bounded values', () => {
  assert.equal(CROSSHAIR_SIZE_MIN, 1);
  assert.equal(CROSSHAIR_SIZE_MAX, 100);
  assert.equal(PICKBOX_SIZE_MIN, 1);
  assert.equal(PICKBOX_SIZE_MAX, 50);
  assert.equal(CROSSHAIR_PERCENT_FIELD, 'crosshairPercent');
  assert.equal(CROSSHAIR_SIZE_SETTING, 'crosshairSize');
  assert.equal(PICKBOX_SIZE_SETTING, 'pickboxSize');
  assert.equal(GRID_SETTING, 'grid');
  assert.equal(parseCrosshairSize('1'), 1);
  assert.equal(parseCrosshairSize(' 100 '), 100);
  assert.equal(parseCrosshairSize('060'), 60);
  for (const invalid of ['', ' ', '0', '-1', '101', '1.5', '1e2', 'abc', 'NaN']) {
    assert.equal(parseCrosshairSize(invalid), null, `crosshair ${JSON.stringify(invalid)} is refused`);
  }
  assert.equal(parsePickboxSize('1'), 1);
  assert.equal(parsePickboxSize('50'), 50);
  for (const invalid of ['', ' ', '0', '-1', '51', '1.5', '1e1', 'abc', 'NaN']) {
    assert.equal(parsePickboxSize(invalid), null, `pickbox ${JSON.stringify(invalid)} is refused`);
  }
});

test('recovery seconds parsing enforces the 0..3600 integer range', () => {
  assert.equal(parseRecoverySeconds('0'), 0);
  assert.equal(parseRecoverySeconds('300'), 300);
  assert.equal(parseRecoverySeconds(' 3600 '), 3600);
  assert.equal(parseRecoverySeconds('0005'), 5);
  for (const invalid of ['', ' ', '3601', '-1', '-0', '5.5', '1e3', 'abc', 'NaN']) {
    assert.equal(parseRecoverySeconds(invalid), null, `${JSON.stringify(invalid)} is refused`);
  }
});

test('the draft seeds from real settings and only changed keys become writes', () => {
  const baseline = makeSettings();
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: '90',
    zoomWheel: false,
    formatNoticeEnabled: true,
    supportPaths: ['/opt/a'],
    grid: true,
    crosshairSizeText: '60',
    pickboxSizeText: '12',
    apertureSizeText: '10', gripSizeText: '5', gripObjLimitText: '100', snapSpacingText: '0.5', leftDragPans: false, orbitSensitivityText: '100', pinchPanDeadzoneText: '12', pinchZoomDeadzoneText: '12', pinchSwitchChannel: false,
    orbitPoleMode: 'clamp',
    axes: true,
    selectionHighlight: true,
    snapHints: true,
    snapEnabled: false,
    hoverPreview: true,
    navbarVisible: true,
    viewCubeIn2d: true,
    viewCubeIn3d: true,
    wgpuBackend: 'auto',
    msaaMode: '4x', gpuStorageDisabled: false, gpuBudgetPercentText: '50',
    theme: 'dark',
    backgroundModelText: null, backgroundPaperText: null,
    fontsDirOverride: '/opt/fonts',
    fontsDirEffective: '/opt/fonts',
    fontsDirMissing: false,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdgesText: null,
  });
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), false);

  const edited = withConceptPreferencesSupportPaths(
    withConceptPreferencesFormatNotice(
      withConceptPreferencesZoomWheel(
        withConceptPreferencesRecoverySecondsText(draft, '120'),
        true,
      ),
      false,
    ),
    ['/opt/b', '/opt/a'],
  );
  assert.deepEqual(conceptPreferencesWrites(edited, baseline), {
    writes: [
      { field: RECOVERY_INTERVAL_SETTING, key: 'recoveryInterval', value: 120 },
      { field: ZOOM_WHEEL_SETTING, key: 'zoomWheel', value: true },
      { field: FORMAT_NOTICE_SETTING, key: 'formatNoticeEnabled', value: false },
      {
        field: SUPPORT_FILE_SEARCH_PATHS_KEY,
        key: 'supportFileSearchPaths',
        value: ['/opt/b', '/opt/a'],
      },
    ],
    error: null,
  });
  assert.equal(conceptPreferencesDraftDirty(edited, baseline, TOOLBAR), true);

  const same = withConceptPreferencesRecoverySecondsText(draft, '90');
  assert.equal(same, draft);
  assert.deepEqual(conceptPreferencesWrites(same, baseline).writes, []);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesZoomWheel(draft, false), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesFormatNotice(draft, true), baseline).writes.length, 0);
  assert.equal(conceptPreferencesWrites(withConceptPreferencesSupportPaths(draft, ['/opt/a']), baseline).writes.length, 0);
});

test('an unreadable recovery interval reports a local error and writes nothing', () => {
  const baseline = makeSettings();
  const draft = withConceptPreferencesZoomWheel(
    withConceptPreferencesRecoverySecondsText(
      conceptPreferencesDraftFrom(baseline, TOOLBAR),
      '120.5',
    ),
    true,
  );
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), {
    writes: [],
    error: 'invalid_recovery_seconds',
  });
  assert.equal(conceptPreferencesDraftDirty(draft, baseline, TOOLBAR), true);
});
export { BANNED, TOOLBAR, makeSettings };
