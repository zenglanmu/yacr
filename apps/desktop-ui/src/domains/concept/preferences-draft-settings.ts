// Settings snapshot mapping and draft seed helpers for the Preferences window.
//
// `conceptPreferencesSettingsFrom` reads the real `cad_settings` snapshot
// strictly into the settings shape owned by the window: a missing or invalid
// value stays `null` and is never guessed. `conceptPreferencesDraftFrom` seeds
// a fresh draft (called on open) from those settings. Both reuse the background
// and pointer field helpers so every field keeps one strict rule; the draft
// module keeps the read-back adopt transition and the per-field staging.
//
// This module imports only the settings vocabulary, the Options key/snapshot
// helpers and the sibling draft field helpers; it never reaches the shell, the
// host, storage or the draft module.
import type { SettingsSnapshot } from '../../options/options.ts';
import { FORMAT_NOTICE_SETTING } from '../../cad/format-notice-setting.ts';
import { fontsDirKnown, fontsDirMissing } from '../../options/fonts-dir.ts';
import { conceptToolbarPrefsSnapshot } from './toolbar-prefs.ts';
import type { ConceptToolbarPrefs } from './toolbar-prefs.ts';
import { supportPathsSettingFrom } from './preferences-files.ts';
import {
  APERTURE_SIZE_MAX,
  APERTURE_SIZE_MIN,
  APERTURE_SIZE_SETTING,
  AXES_SETTING,
  CROSSHAIR_PERCENT_FIELD,
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  FONTS_DIR_OVERRIDE_FIELD,
  GRID_SETTING,
  GRIP_OBJ_LIMIT_MAX,
  GRIP_OBJ_LIMIT_MIN,
  GRIP_OBJ_LIMIT_SETTING,
  GRIP_SIZE_MAX,
  GRIP_SIZE_MIN,
  GRIP_SIZE_SETTING,
  HOVER_PREVIEW_SETTING,
  MSAA_MODE_SETTING,
  NAVBAR_VISIBLE_SETTING,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  PICKBOX_SIZE_SETTING,
  RECOVERY_INTERVAL_SETTING,
  REF_PATH_TYPE_SETTING,
  SELECTION_HIGHLIGHT_SETTING,
  SNAP_ENABLED_SETTING,
  SNAP_HINTS_SETTING,
  SNAP_SPACING_SETTING,
  VIEW_CUBE_IN_2D_SETTING,
  VIEW_CUBE_IN_3D_SETTING,
  WGPU_BACKEND_SETTING,
  ZOOM_WHEEL_SETTING,
  frozenSupportPaths,
  isMsaaMode,
  isRefPathType,
  isWgpuBackend,
  optionalNumberText,
  settingsBoundedInteger,
  settingsRecoverySeconds,
  settingsSnapSpacing,
  themeSettingFrom,
} from './preferences-draft-defaults.ts';
import type {
  ConceptPreferencesDraft,
  ConceptPreferencesSettings,
} from './preferences-draft-defaults.ts';
import {
  backgroundDraftFields,
  backgroundSettingsFrom,
} from './preferences-draft-background.ts';
import {
  pointerDraftFields,
  pointerSettingsFrom,
} from './preferences-draft-pointer.ts';
import {
  gpuDraftFields,
  gpuSettingsFrom,
} from './preferences-draft-gpu.ts';
import {
  exportDefaultsDraftFields,
  exportDefaultsSettingsFrom,
} from './preferences-draft-export-defaults.ts';
import {
  ioDefaultsDraftFields,
  ioDefaultsSettingsFrom,
} from './preferences-draft-io-defaults.ts';

/** Map the `cad_settings` snapshot to the real keys this window owns. */
export function conceptPreferencesSettingsFrom(
  snapshot: SettingsSnapshot | null | undefined,
): ConceptPreferencesSettings {
  const recoverySeconds = settingsRecoverySeconds(snapshot?.[RECOVERY_INTERVAL_SETTING]);
  const zoom = snapshot?.[ZOOM_WHEEL_SETTING];
  const notice = snapshot?.[FORMAT_NOTICE_SETTING];
  const grid = snapshot?.[GRID_SETTING];
  const axes = snapshot?.[AXES_SETTING];
  const selectionHighlight = snapshot?.[SELECTION_HIGHLIGHT_SETTING];
  const snapHints = snapshot?.[SNAP_HINTS_SETTING];
  const snapEnabled = snapshot?.[SNAP_ENABLED_SETTING];
  const hoverPreview = snapshot?.[HOVER_PREVIEW_SETTING];
  const crosshair = snapshot?.[CROSSHAIR_PERCENT_FIELD];
  const pickbox = snapshot?.[PICKBOX_SIZE_SETTING];
  const aperture = snapshot?.[APERTURE_SIZE_SETTING];
  const gripSize = snapshot?.[GRIP_SIZE_SETTING];
  const gripLimit = snapshot?.[GRIP_OBJ_LIMIT_SETTING];
  const snapSpacing = snapshot?.[SNAP_SPACING_SETTING];
  const navbar = snapshot?.[NAVBAR_VISIBLE_SETTING];
  const viewCubeIn2d = snapshot?.[VIEW_CUBE_IN_2D_SETTING];
  const viewCubeIn3d = snapshot?.[VIEW_CUBE_IN_3D_SETTING];
  const wgpuBackend = snapshot?.[WGPU_BACKEND_SETTING];
  const msaaMode = snapshot?.[MSAA_MODE_SETTING];
  const theme = themeSettingFrom(snapshot);
  const refPathType = snapshot?.[REF_PATH_TYPE_SETTING];
  const fontsDirValue = snapshot?.fontsDir;
  const fontsDir = fontsDirKnown(snapshot) && typeof fontsDirValue === 'string'
    ? fontsDirValue.trim()
    : null;
  const fontsDirOverrideValue = snapshot?.[FONTS_DIR_OVERRIDE_FIELD];
  const fontsDirOverride = typeof fontsDirOverrideValue === 'string'
    ? fontsDirOverrideValue.trim()
    : null;
  return Object.freeze({
    recoverySeconds,
    zoomWheel: typeof zoom === 'boolean' ? zoom : null,
    formatNoticeEnabled: typeof notice === 'boolean' ? notice : null,
    supportPaths: frozenSupportPaths(supportPathsSettingFrom(snapshot)),
    grid: typeof grid === 'boolean' ? grid : null,
    axes: typeof axes === 'boolean' ? axes : null,
    selectionHighlight: typeof selectionHighlight === 'boolean' ? selectionHighlight : null,
    snapHints: typeof snapHints === 'boolean' ? snapHints : null,
    snapEnabled: typeof snapEnabled === 'boolean' ? snapEnabled : null,
    hoverPreview: typeof hoverPreview === 'boolean' ? hoverPreview : null,
    crosshairSize: settingsBoundedInteger(
      crosshair,
      CROSSHAIR_SIZE_MIN,
      CROSSHAIR_SIZE_MAX,
    ),
    pickboxSize: settingsBoundedInteger(pickbox, PICKBOX_SIZE_MIN, PICKBOX_SIZE_MAX),
    apertureSize: settingsBoundedInteger(aperture, APERTURE_SIZE_MIN, APERTURE_SIZE_MAX),
    gripSize: settingsBoundedInteger(gripSize, GRIP_SIZE_MIN, GRIP_SIZE_MAX),
    gripObjLimit: settingsBoundedInteger(gripLimit, GRIP_OBJ_LIMIT_MIN, GRIP_OBJ_LIMIT_MAX),
    snapSpacing: settingsSnapSpacing(snapSpacing),
    navbarVisible: typeof navbar === 'boolean' ? navbar : null,
    viewCubeIn2d: typeof viewCubeIn2d === 'boolean' ? viewCubeIn2d : null,
    viewCubeIn3d: typeof viewCubeIn3d === 'boolean' ? viewCubeIn3d : null,
    wgpuBackend: isWgpuBackend(wgpuBackend) ? wgpuBackend : null,
    msaaMode: isMsaaMode(msaaMode) ? msaaMode : null,
    theme,
    refPathType: isRefPathType(refPathType) ? refPathType : null,
    fontsDir,
    fontsDirOverride,
    fontsDirMissing: fontsDirMissing(snapshot),
    ...backgroundSettingsFrom(snapshot),
    ...pointerSettingsFrom(snapshot),
    ...gpuSettingsFrom(snapshot),
    ...exportDefaultsSettingsFrom(snapshot),
    ...ioDefaultsSettingsFrom(snapshot),
  });
}

export function draftFontsDirOverride(settings: ConceptPreferencesSettings): string | null {
  if (!fontsDirKnown({ fontsDir: settings.fontsDir })) return null;
  return typeof settings.fontsDirOverride === 'string' ? settings.fontsDirOverride.trim() : '';
}

export function draftFontsDirEffective(settings: ConceptPreferencesSettings): string | null {
  return fontsDirKnown({ fontsDir: settings.fontsDir }) && typeof settings.fontsDir === 'string'
    ? settings.fontsDir.trim()
    : null;
}

/** Read the current real preferences into a fresh draft (called on open). */
export function conceptPreferencesDraftFrom(
  settings: ConceptPreferencesSettings,
  snapshot: ConceptToolbarPrefs = conceptToolbarPrefsSnapshot(),
): ConceptPreferencesDraft {
  return Object.freeze({
    largeToolIcons: snapshot.largeIcons,
    recoverySecondsText: settings.recoverySeconds === null ? null : String(settings.recoverySeconds),
    zoomWheel: settings.zoomWheel,
    formatNoticeEnabled: settings.formatNoticeEnabled,
    supportPaths: frozenSupportPaths(settings.supportPaths),
    grid: settings.grid ?? null,
    axes: settings.axes ?? null,
    selectionHighlight: settings.selectionHighlight ?? null,
    snapHints: settings.snapHints ?? null,
    snapEnabled: settings.snapEnabled ?? null,
    hoverPreview: settings.hoverPreview ?? null,
    crosshairSizeText: settings.crosshairSize === null || settings.crosshairSize === undefined
      ? null
      : String(settings.crosshairSize),
    pickboxSizeText: settings.pickboxSize === null || settings.pickboxSize === undefined
      ? null
      : String(settings.pickboxSize),
    apertureSizeText: optionalNumberText(settings.apertureSize),
    gripSizeText: optionalNumberText(settings.gripSize),
    gripObjLimitText: optionalNumberText(settings.gripObjLimit),
    snapSpacingText: optionalNumberText(settings.snapSpacing),
    navbarVisible: settings.navbarVisible ?? null,
    viewCubeIn2d: settings.viewCubeIn2d ?? null,
    viewCubeIn3d: settings.viewCubeIn3d ?? null,
    wgpuBackend: settings.wgpuBackend ?? null,
    msaaMode: settings.msaaMode ?? null,
    theme: settings.theme ?? null,
    refPathType: settings.refPathType ?? null,
    fontsDirOverride: draftFontsDirOverride(settings),
    fontsDirEffective: draftFontsDirEffective(settings),
    fontsDirMissing: settings.fontsDirMissing === true,
    ...backgroundDraftFields(settings),
    ...pointerDraftFields(settings),
    ...gpuDraftFields(settings),
    ...exportDefaultsDraftFields(settings),
    ...ioDefaultsDraftFields(settings),
  });
}
