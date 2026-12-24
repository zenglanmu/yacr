// The real settings half of the concept Preferences window.
//
// The pure helper contracts are exercised directly: `cad_settings` snapshot
// mapping, exact whole-second recovery intervals (0 disables, 3600 is the
// ceiling), the default interval staged by the Auto-save checkbox, the boolean
// `zoomWheel` and `formatNoticeEnabled` reads/writes, the ordered
// `supportFileSearchPaths` list, changed-key-only writes, read-back
// confirmation and unavailable keys. The React wiring is source-checked
// because these suites run plain Node without a DOM.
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

test('an unreported key stays unavailable and is never edited or written', () => {
  const baseline = Object.freeze({
    recoverySeconds: null,
    zoomWheel: null,
    formatNoticeEnabled: null,
    supportPaths: null,
    grid: null,
    crosshairSize: null,
    pickboxSize: null,
    apertureSize: null, gripSize: null, gripObjLimit: null, snapSpacing: null, leftDragPans: null, orbitSensitivityPercent: null, orbitPoleMode: null, pinchPanDeadzonePx: null, pinchZoomDeadzonePx: null, pinchSwitchChannel: null,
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
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: null,
    zoomWheel: null,
    formatNoticeEnabled: null,
    supportPaths: null,
    grid: null,
    crosshairSizeText: null,
    pickboxSizeText: null,
    apertureSizeText: null, gripSizeText: null, gripObjLimitText: null, snapSpacingText: null, leftDragPans: null, orbitSensitivityText: null, pinchPanDeadzoneText: null, pinchZoomDeadzoneText: null, pinchSwitchChannel: null,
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
    msaaMode: null, gpuStorageDisabled: null, gpuBudgetPercentText: null,
    theme: null,
    backgroundModelText: null, backgroundPaperText: null,
    fontsDirOverride: null,
    fontsDirEffective: null,
    fontsDirMissing: false,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdgesText: null,
  });
  assert.equal(withConceptPreferencesRecoverySecondsText(draft, '60'), draft);
  assert.equal(withConceptPreferencesAutoSave(draft, true), draft);
  assert.equal(withConceptPreferencesZoomWheel(draft, true), draft);
  assert.equal(withConceptPreferencesFormatNotice(draft, true), draft);
  assert.equal(withConceptPreferencesSupportPaths(draft, ['/opt/a']), draft);
  assert.equal(withConceptPreferencesGrid(draft, true), draft);
  assert.equal(withConceptPreferencesCrosshairSizeText(draft, '60'), draft);
  assert.equal(withConceptPreferencesPickboxSizeText(draft, '12'), draft);
  assert.equal(withConceptPreferencesNavbarVisible(draft, true), draft);
  assert.equal(withConceptPreferencesViewCubeIn2d(draft, true), draft);
  assert.equal(withConceptPreferencesViewCubeIn3d(draft, true), draft);
  assert.equal(withConceptPreferencesWgpuBackend(draft, 'vulkan'), draft);
  assert.equal(withConceptPreferencesMsaaMode(draft, '2x'), draft);
  assert.equal(withConceptPreferencesTheme(draft, 'light'), draft);
  assert.equal(withConceptPreferencesFontsDirOverride(draft, '/opt/fonts'), draft);
  assert.deepEqual(addConceptPreferencesSupportPath(draft, '/opt/a'), { draft, error: null });
  assert.equal(removeConceptPreferencesSupportPath(draft, 0), draft);
  assert.equal(moveConceptPreferencesSupportPathUp(draft, 0), draft);
  assert.equal(moveConceptPreferencesSupportPathDown(draft, 0), draft);
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });

  const toolbarOnly = withConceptPreferencesLargeToolIcons(draft, true);
  assert.deepEqual(conceptPreferencesWrites(toolbarOnly, baseline).writes, []);
  assert.equal(conceptPreferencesDraftDirty(toolbarOnly, baseline, TOOLBAR), true);
});

test('Auto-save off writes 0, on stages the default 300 seconds and keeps a positive value', () => {
  assert.equal(DEFAULT_RECOVERY_SECONDS, 300);
  const baseline = makeSettings();
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);

  const off = withConceptPreferencesAutoSave(draft, false);
  assert.equal(off.recoverySecondsText, '0');
  assert.equal(conceptPreferencesAutoSaveEnabled(off), false);
  assert.deepEqual(conceptPreferencesWrites(off, baseline).writes, [
    { field: RECOVERY_INTERVAL_SETTING, key: 'recoveryInterval', value: 0 },
  ]);

  const on = withConceptPreferencesAutoSave(off, true);
  assert.equal(on.recoverySecondsText, '300');
  assert.equal(conceptPreferencesAutoSaveEnabled(on), true);
  assert.deepEqual(conceptPreferencesWrites(on, baseline).writes, [
    { field: RECOVERY_INTERVAL_SETTING, key: 'recoveryInterval', value: 300 },
  ]);

  const custom = withConceptPreferencesRecoverySecondsText(draft, '45');
  assert.equal(withConceptPreferencesAutoSave(custom, true), custom, 'a positive interval is kept');
  assert.equal(withConceptPreferencesAutoSave(custom, false).recoverySecondsText, '0');
  assert.equal(conceptPreferencesAutoSaveEnabled(withConceptPreferencesAutoSave(
    withConceptPreferencesRecoverySecondsText(draft, 'abc'), true,
  )), true, 'checking an unreadable value stages the default interval');
});

test('the format notice and the whole path list are staged independently', () => {
  const baseline = makeSettings();
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);

  const noticeOff = withConceptPreferencesFormatNotice(draft, false);
  assert.notEqual(noticeOff, draft);
  assert.equal(noticeOff.formatNoticeEnabled, false);
  assert.equal(withConceptPreferencesFormatNotice(noticeOff, false), noticeOff);
  assert.deepEqual(conceptPreferencesWrites(noticeOff, baseline).writes, [
    { field: FORMAT_NOTICE_SETTING, key: 'formatNoticeEnabled', value: false },
  ]);
  assert.equal(conceptPreferencesDraftDirty(noticeOff, baseline, TOOLBAR), true);

  const added = addConceptPreferencesSupportPath(draft, ' /opt/b ');
  assert.equal(added.error, null);
  assert.deepEqual(added.draft.supportPaths, ['/opt/a', '/opt/b']);
  assert.deepEqual(conceptPreferencesWrites(added.draft, baseline).writes, [
    {
      field: SUPPORT_FILE_SEARCH_PATHS_KEY,
      key: 'supportFileSearchPaths',
      value: ['/opt/a', '/opt/b'],
    },
  ]);
  assert.equal(conceptPreferencesDraftDirty(added.draft, baseline, TOOLBAR), true);

  const invalid = addConceptPreferencesSupportPath(draft, '   ');
  assert.equal(invalid.error, 'files.invalid_path');
  assert.equal(invalid.draft, draft);
  const duplicate = addConceptPreferencesSupportPath(draft, '/opt/a');
  assert.equal(duplicate.error, 'support_paths.duplicate');
  assert.equal(duplicate.draft, draft);

  const moved = moveConceptPreferencesSupportPathDown(added.draft, 0);
  assert.deepEqual(moved.supportPaths, ['/opt/b', '/opt/a']);
  assert.deepEqual(conceptPreferencesWrites(moved, baseline).writes, [
    {
      field: SUPPORT_FILE_SEARCH_PATHS_KEY,
      key: 'supportFileSearchPaths',
      value: ['/opt/b', '/opt/a'],
    },
  ]);
  const back = moveConceptPreferencesSupportPathUp(moved, 1);
  assert.deepEqual(back.supportPaths, ['/opt/a', '/opt/b']);
  const removed = removeConceptPreferencesSupportPath(back, 1);
  assert.deepEqual(removed.supportPaths, ['/opt/a']);
  assert.equal(conceptPreferencesDraftDirty(removed, baseline, TOOLBAR), false);
});

test('read-back settings adopt into the draft without disturbing the toolbar choice', () => {
  const draft = withConceptPreferencesLargeToolIcons(
    conceptPreferencesDraftFrom(makeSettings(), TOOLBAR),
    true,
  );
  assert.deepEqual(
    withConceptPreferencesSettings(draft, makeSettings({
      recoverySeconds: 300,
      zoomWheel: true,
      formatNoticeEnabled: false,
      supportPaths: ['/opt/x', '/opt/y'],
      wgpuBackend: 'dx12',
      msaaMode: '2x',
      theme: 'light',
    })),
    {
      largeToolIcons: true,
      recoverySecondsText: '300',
      zoomWheel: true,
      formatNoticeEnabled: false,
      supportPaths: ['/opt/x', '/opt/y'],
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
      wgpuBackend: 'dx12',
      msaaMode: '2x', gpuStorageDisabled: false, gpuBudgetPercentText: '50',
      theme: 'light',
      backgroundModelText: null, backgroundPaperText: null,
      fontsDirOverride: '/opt/fonts',
      fontsDirEffective: '/opt/fonts',
      fontsDirMissing: false,
      refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdgesText: null,
    },
  );
  assert.equal(withConceptPreferencesSettings(draft, makeSettings()), draft);
  assert.notEqual(
    withConceptPreferencesSettings(draft, makeSettings({ supportPaths: ['/opt/a', '/opt/b'] })),
    draft,
    'a reordered path list is a real change',
  );
});

test('Reset Workspace keeps the staged settings fields while resetting the toolbar', () => {
  const draft = resetConceptWorkspace({
    recoverySecondsText: '300',
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportPaths: ['/opt/a', '/opt/b'],
    grid: true,
    crosshairSizeText: '60',
    pickboxSizeText: '12',
    apertureSizeText: '10', gripSizeText: '5', gripObjLimitText: '100', snapSpacingText: '0.5', leftDragPans: false, orbitSensitivityText: '100', pinchPanDeadzoneText: '12', pinchZoomDeadzoneText: '12', pinchSwitchChannel: false,
    orbitPoleMode: 'roll',
    axes: false,
    selectionHighlight: true,
    snapHints: false,
    snapEnabled: true,
    hoverPreview: false,
    navbarVisible: false,
    viewCubeIn2d: false,
    viewCubeIn3d: true,
    wgpuBackend: 'vulkan',
    msaaMode: 'off', gpuStorageDisabled: true, gpuBudgetPercentText: '65',
    theme: 'light',
    backgroundModelText: null, backgroundPaperText: null,
    fontsDirOverride: '/opt/fonts',
    fontsDirEffective: '/opt/fonts',
    fontsDirMissing: false,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdgesText: null,
  });
  assert.deepEqual(draft, {
    largeToolIcons: false,
    recoverySecondsText: '300',
    zoomWheel: true,
    formatNoticeEnabled: false,
    supportPaths: ['/opt/a', '/opt/b'],
    grid: true,
    crosshairSizeText: '60',
    pickboxSizeText: '12',
    apertureSizeText: '10', gripSizeText: '5', gripObjLimitText: '100', snapSpacingText: '0.5', leftDragPans: false, orbitSensitivityText: '100', pinchPanDeadzoneText: '12', pinchZoomDeadzoneText: '12', pinchSwitchChannel: false,
    orbitPoleMode: 'roll',
    axes: false,
    selectionHighlight: true,
    snapHints: false,
    snapEnabled: true,
    hoverPreview: false,
    navbarVisible: false,
    viewCubeIn2d: false,
    viewCubeIn3d: true,
    wgpuBackend: 'vulkan',
    msaaMode: 'off', gpuStorageDisabled: true, gpuBudgetPercentText: '65',
    theme: 'light',
    backgroundModelText: null, backgroundPaperText: null,
    fontsDirOverride: '/opt/fonts',
    fontsDirEffective: '/opt/fonts',
    fontsDirMissing: false,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdgesText: null,
  });
});

test('write visibility compares each key exactly, including path order and absence', () => {
  const baseline = makeSettings();
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  const plan = conceptPreferencesWrites(
    withConceptPreferencesSupportPaths(
      withConceptPreferencesFormatNotice(
        withConceptPreferencesRecoverySecondsText(draft, '120'),
        false,
      ),
      ['/opt/b', '/opt/a'],
    ),
    baseline,
  );
  const [recovery, notice, paths] = plan.writes;
  assert.equal(recovery.key, 'recoveryInterval');
  assert.equal(notice.key, 'formatNoticeEnabled');
  assert.equal(paths.key, 'supportFileSearchPaths');

  assert.equal(conceptPreferenceWriteVisible({ recoveryInterval: 120 }, recovery), true);
  assert.equal(conceptPreferenceWriteVisible({ recoveryInterval: 90 }, recovery), false);
  assert.equal(conceptPreferenceWriteVisible({ recoveryInterval: '120' }, recovery), true, 'the shared parser trims text');

  assert.equal(conceptPreferenceWriteVisible({ formatNoticeEnabled: false }, notice), true);
  assert.equal(conceptPreferenceWriteVisible({ formatNoticeEnabled: true }, notice), false);
  assert.equal(conceptPreferenceWriteVisible({}, notice), false, 'an absent key is not the written false');
  assert.equal(conceptPreferenceWriteVisible({ formatNoticeEnabled: 0 }, notice), false);

  const goodPaths = { supportFileSearchPaths: [' /opt/b ', '/opt/a'] };
  assert.equal(conceptPreferenceWriteVisible(goodPaths, paths), true);
  assert.equal(
    conceptPreferenceWriteVisible({ supportFileSearchPaths: ['/opt/a', '/opt/b'] }, paths),
    false,
    'reversed order is not the written sequence',
  );
  assert.equal(conceptPreferenceWriteVisible({ supportFileSearchPaths: [] }, paths), false);
  assert.equal(conceptPreferenceWriteVisible({}, paths), false, 'an absent key is not an empty list');
  assert.equal(
    conceptPreferenceWriteVisible({ supportFileSearchPaths: ['/opt/b', '/opt/a', 2] }, paths),
    false,
  );

  const backendWrite = conceptPreferencesWrites(
    withConceptPreferencesWgpuBackend(draft, 'vulkan'),
    baseline,
  ).writes[0];
  assert.equal(backendWrite.field, WGPU_BACKEND_SETTING);
  assert.equal(backendWrite.key, 'wgpu_backend');
  assert.equal(backendWrite.value, 'vulkan');
  assert.equal(conceptPreferenceWriteVisible({ wgpu_backend: 'vulkan' }, backendWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ wgpu_backend: 'auto' }, backendWrite), false);
  assert.equal(conceptPreferenceWriteVisible({ wgpuBackend: 'vulkan' }, backendWrite), false);

  const msaaWrite = conceptPreferencesWrites(
    withConceptPreferencesMsaaMode(draft, 'off'),
    baseline,
  ).writes[0];
  assert.equal(msaaWrite.field, MSAA_MODE_SETTING);
  assert.equal(msaaWrite.key, 'msaaMode');
  assert.equal(msaaWrite.value, 'off');
  assert.equal(conceptPreferenceWriteVisible({ msaaMode: 'off' }, msaaWrite), true);
  assert.equal(conceptPreferenceWriteVisible({ msaaMode: '4x' }, msaaWrite), false);
  assert.equal(conceptPreferenceWriteVisible({ msaa_mode: 'off' }, msaaWrite), false);
  assert.equal(conceptPreferenceWriteVisible({}, msaaWrite), false);
});

test('the fonts directory writes through fontsDir and confirms through fontsDirOverride', () => {
  assert.equal(FONTS_DIR_SETTING, 'fontsDir');
  assert.equal(FONTS_DIR_OVERRIDE_FIELD, 'fontsDirOverride');
  const baseline = makeSettings({
    fontsDir: '/opt/fonts',
    fontsDirOverride: null,
    fontsDirMissing: false,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdges: null,
  });
  const draft = conceptPreferencesDraftFrom(baseline, TOOLBAR);
  assert.equal(draft.fontsDirOverride, '');
  assert.equal(draft.fontsDirEffective, '/opt/fonts');
  assert.deepEqual(conceptPreferencesWrites(draft, baseline), { writes: [], error: null });

  const picked = withConceptPreferencesFontsDirOverride(draft, '/opt/picked');
  const plan = conceptPreferencesWrites(picked, baseline);
  assert.deepEqual(plan, {
    writes: [{ field: 'fontsDir', key: 'fontsDir', value: '/opt/picked' }],
    error: null,
  });
  const [write] = plan.writes;
  assert.equal(conceptPreferenceWriteVisible({ fontsDirOverride: '/opt/picked' }, write), true);
  assert.equal(conceptPreferenceWriteVisible({ fontsDir: '/opt/picked' }, write), false);

  const cleared = withConceptPreferencesFontsDirOverride(
    conceptPreferencesDraftFrom(makeSettings({
      fontsDir: '/opt/fonts',
      fontsDirOverride: '/opt/old',
      fontsDirMissing: false,
      refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdges: null,
    }), TOOLBAR),
    '',
  );
  const clearedPlan = conceptPreferencesWrites(cleared, makeSettings({
    fontsDir: '/opt/fonts',
    fontsDirOverride: '/opt/old',
    fontsDirMissing: false,
    refPathType: null, plotFormat: null, dxfVersion: null, acisVersion: null, pdfIncludeLayers: null, importMaxMeshEdges: null,
  }));
  assert.deepEqual(clearedPlan.writes, [{ field: 'fontsDir', key: 'fontsDir', value: '' }]);
  assert.equal(conceptPreferenceWriteVisible({}, clearedPlan.writes[0]), true);
  assert.equal(conceptPreferenceWriteVisible({ fontsDirOverride: '/opt/old' }, clearedPlan.writes[0]), false);

  const noLocal = conceptPreferencesSettingsFrom({ fontsDirMissing: true });
  const unavailable = conceptPreferencesDraftFrom(noLocal, TOOLBAR);
  assert.equal(unavailable.fontsDirOverride, null);
  assert.equal(withConceptPreferencesFontsDirOverride(unavailable, '/opt/x'), unavailable);
  assert.deepEqual(conceptPreferencesWrites(unavailable, noLocal), { writes: [], error: null });
});

test('settle retries waiting reads and confirms all changed keys', async () => {
  const baseline = makeSettings();
  const draft = withConceptPreferencesSupportPaths(
    withConceptPreferencesFormatNotice(conceptPreferencesDraftFrom(baseline, TOOLBAR), false),
    ['/opt/b', '/opt/a'],
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  const targets = [
    { formatNoticeEnabled: true, supportFileSearchPaths: ['/opt/a'] },
    { formatNoticeEnabled: true, supportFileSearchPaths: ['/opt/a'] },
    { formatNoticeEnabled: false, supportFileSearchPaths: ['/opt/b', '/opt/a'] },
  ];
  let reads = 0;
  const invoke = async (command) => {
    assert.equal(command, 'cad_settings');
    reads += 1;
    if (reads === 1) throw 'cad_waiting';
    return targets[Math.min(reads - 1, targets.length - 1)];
  };
  const result = await settleConceptPreferencesSettings(invoke, writes, {
    attempts: 4,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(result.kind, 'ok');
  assert.equal(reads, 3);
  assert.deepEqual(result.settings, targets.at(-1));
});

test('settle reports stale when the read-back never matches and failed keeps the read error', async () => {
  const baseline = makeSettings();
  const draft = withConceptPreferencesSupportPaths(
    conceptPreferencesDraftFrom(baseline, TOOLBAR),
    ['/opt/b', '/opt/a'],
  );
  const writes = conceptPreferencesWrites(draft, baseline).writes;
  let reads = 0;
  const staleInvoke = async () => {
    reads += 1;
    return { supportFileSearchPaths: ['/opt/a', '/opt/b'] };
  };
  const stale = await settleConceptPreferencesSettings(staleInvoke, writes, {
    attempts: 2,
    delayMs: 0,
    sleep: async () => {},
  });
  assert.equal(stale.kind, 'stale');
  assert.equal(reads, 2);
  assert.deepEqual(stale.settings, { supportFileSearchPaths: ['/opt/a', '/opt/b'] });

  const failed = await settleConceptPreferencesSettings(
    async () => { throw 'settings.read_failed'; },
    writes,
    { attempts: 2, delayMs: 0, sleep: async () => {} },
  );
  assert.deepEqual(failed, { kind: 'failed', error: 'settings.read_failed' });
});

test('Preferences reads settings on open and writes each changed key through cad_set_setting', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesDialog.tsx');
  const hook = await readModule('domains/concept/useConceptPreferencesDialog.ts');
  const chrome = await readModule('domains/concept/ConceptPreferencesChrome.tsx');
  const draftSource = [
    await readModule('domains/concept/preferences-draft.ts'),
    await readModule('domains/concept/preferences-draft-settings.ts'),
    await readModule('domains/concept/preferences-draft-defaults.ts'),
    await readModule('domains/concept/preferences-draft-transitions.ts'),
  ].join('\n');

  assert.match(hook, /import \{ readSettings, writeSetting \} from '\.\.\/\.\.\/options\/options\.ts';/);
  assert.match(hook, /import \{ invoke \} from '\.\.\/\.\.\/host\/invoke\.ts';/);
  assert.match(hook, /import \{ settleConceptPreferencesSettings \} from '\.\/preferences-settings\.ts';/);
  assert.match(hook, /readSettings\(invoke\)/, 'opening reads the real settings snapshot');
  assert.match(hook, /read\.kind === 'waiting'/, 'the host waiting state is retried rather than treated as a value');
  assert.match(hook, /setLoadError\(read\.error\)/, 'a failed read keeps the host text');
  assert.match(source, /concept\.preferences\.error\.load_failed/);
  assert.match(hook, /conceptPreferencesWrites\(draft, baseline\)/);
  assert.match(hook, /writeSetting\(invoke, write\.key, write\.value\)/);
  assert.match(hook, /if \(result\.kind !== 'accepted'\)/);
  assert.match(hook, /reason: result\.code/, 'a refused write shows the host code');
  assert.match(hook, /concept\.preferences\.error\.write_failed/);
  assert.match(hook, /settleConceptPreferencesSettings\(invoke, planned\.writes\)/);
  assert.doesNotMatch(hook, /settleSettings\(/, 'the path list needs its own whole-list confirmation');
  assert.match(hook, /settled\.kind === 'failed'/);
  assert.match(hook, /concept\.preferences\.error\.confirm_failed/);
  assert.match(hook, /concept\.preferences\.error\.invalid_interval/);
  assert.match(hook, /setDraft\(current => withConceptPreferencesSettings\(current, settings\)\)/);
  assert.match(source, /onConfirm=\{\(\) => \{ void confirm\(\); \}\}/);
  assert.match(chrome, /onClick=\{onConfirm\}/);
  assert.doesNotMatch(source, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);
  assert.doesNotMatch(hook, /invoke\(\s*['"]cad_(settings|set_setting)['"]|localStorage|sessionStorage/);

  assert.match(draftSource, /export const RECOVERY_INTERVAL_SETTING = 'recoveryInterval';/);
  assert.match(draftSource, /export const ZOOM_WHEEL_SETTING = 'zoomWheel';/);
  assert.match(draftSource, /export const GRID_SETTING = 'grid';/);
  assert.match(draftSource, /export const CROSSHAIR_SIZE_SETTING = 'crosshairSize';/);
  assert.match(draftSource, /export const PICKBOX_SIZE_SETTING = 'pickboxSize';/);
  assert.match(draftSource, /export const WGPU_BACKEND_SETTING = 'wgpu_backend';/);
  assert.match(draftSource, /export const MSAA_MODE_SETTING = 'msaaMode';/);
  assert.match(draftSource, /snapshot\?\.\[WGPU_BACKEND_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[MSAA_MODE_SETTING\]/);
  assert.match(draftSource, /export const CROSSHAIR_PERCENT_FIELD = 'crosshairPercent';/);
  assert.match(draftSource, /snapshot\?\.\[RECOVERY_INTERVAL_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[ZOOM_WHEEL_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[FORMAT_NOTICE_SETTING\]/);
  assert.match(draftSource, /typeof zoom === 'boolean' \? zoom : null/);
  assert.match(draftSource, /typeof notice === 'boolean' \? notice : null/);
  assert.match(draftSource, /supportPathsSettingFrom\(snapshot\)/);
  assert.match(draftSource, /snapshot\?\.\[CROSSHAIR_PERCENT_FIELD\]/);
  assert.match(draftSource, /snapshot\?\.\[PICKBOX_SIZE_SETTING\]/);
  assert.match(draftSource, /snapshot\?\.\[GRID_SETTING\]/);
  assert.match(draftSource, /export const FONTS_DIR_SETTING = 'fontsDir';/);
  assert.match(draftSource, /export const FONTS_DIR_OVERRIDE_FIELD = 'fontsDirOverride';/);
  assert.match(draftSource, /fontsDirOverride: keep\.fontsDirOverride \?\? null,/);
  assert.match(draftSource, /export const REF_PATH_TYPE_SETTING = 'refPathType';/);
  assert.match(draftSource, /snapshot\?\.\[REF_PATH_TYPE_SETTING\]/);
  assert.match(draftSource, /refPathType: keep\.refPathType \?\? null,/);
  assert.match(draftSource, /value: draft\.refPathType,/);
  assert.match(draftSource, /value: seconds/);
  assert.match(draftSource, /value: draft\.zoomWheel/);
  assert.match(draftSource, /value: draft\.formatNoticeEnabled/);
  assert.match(draftSource, /value: supportPathsPayload\(draft\.supportPaths\)/);
  assert.match(draftSource, /value: draft\.grid/);
  assert.match(draftSource, /value: crosshair/);
  assert.match(draftSource, /value: pickbox/);
  assert.match(draftSource, /field: WGPU_BACKEND_SETTING,\s*\n\s*key: WGPU_BACKEND_SETTING,\s*\n\s*value: draft\.wgpuBackend,/);
  assert.match(draftSource, /field: MSAA_MODE_SETTING,\s*\n\s*key: MSAA_MODE_SETTING,\s*\n\s*value: draft\.msaaMode,/);
  assert.doesNotMatch(draftSource, /invoke\(|localStorage|sessionStorage/);
});

test('General auto-save, format notice and Compatibility wheel are real controls; unrelated rows stay disabled', async () => {
  const source = await readModule('domains/concept/ConceptPreferencesPageContent.tsx');
  const generalSource = await readModule('domains/concept/ConceptPreferencesGeneralPage.tsx');
  const general = generalSource.slice(generalSource.indexOf('export function ConceptPreferencesGeneralPage'));
  const compatibility = source.slice(source.indexOf('function CompatibilityPage'), source.indexOf('interface PreferencesPageControls'));

  assert.match(general, /id="concept-preferences-auto-save"/);
  assert.match(general, /checked=\{conceptPreferencesAutoSaveEnabled\(draft\)\}/);
  assert.match(general, /disabled=\{!available \|\| busy\}/);
  assert.match(general, /onChange=\{event => onAutoSave\(event\.target\.checked\)\}/);
  assert.match(general, /id="concept-preferences-auto-save-seconds"/);
  assert.match(general, /type="number"/);
  assert.match(general, /min=\{0\}[\s\S]{0,80}max=\{3600\}/);
  assert.match(general, /value=\{secondsText \?\? ''\}/);
  assert.match(general, /onChange=\{event => onRecoverySecondsText\(event\.target\.value\)\}/);
  assert.match(general, /concept\.preferences\.general\.auto_save_hint/);
  assert.doesNotMatch(general, /readOnly/, 'the auto-save controls are editable when the setting is available');

  assert.match(general, /id="concept-preferences-format-notice"/);
  assert.match(general, /checked=\{draft\.formatNoticeEnabled === true\}/);
  assert.match(general, /disabled=\{!noticeAvailable \|\| busy\}/);
  assert.match(general, /onChange=\{event => onFormatNotice\(event\.target\.checked\)\}/);
  assert.match(general, /concept\.preferences\.general\.format_notice_hint/);
  assert.match(general, /DisabledCheck t=\{t\} id="concept-preferences-urgent-only" labelKey="concept\.preferences\.general\.urgent_only"/);
  assert.match(general, /id="concept-preferences-create-backup"/);
  assert.match(general, /id="concept-preferences-auto-fix"/);
  assert.match(compatibility, /id="concept-preferences-invert-wheel"/);
  assert.match(compatibility, /checked=\{draft\.zoomWheel === true\}/);
  assert.match(compatibility, /disabled=\{!available \|\| busy\}/);
  assert.match(compatibility, /onChange=\{event => onZoomWheel\(event\.target\.checked\)\}/);
  assert.match(compatibility, /concept\.preferences\.compatibility\.invert_wheel_hint/);
  assert.match(compatibility, /id="concept-preferences-bounding-box" labelKey="concept\.preferences\.compatibility\.bounding_box"/);
  assert.doesNotMatch(compatibility, /readOnly/);
});
