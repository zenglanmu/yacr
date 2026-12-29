// Split out of `concept-preferences-settings.test.ts` (piece 3) to keep both files within the 500-line gate.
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

import { BANNED, TOOLBAR, makeSettings } from "./snapshot-keeps.ts";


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
