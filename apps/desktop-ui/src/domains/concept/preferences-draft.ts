// The Preferences window's local draft and its commit/reset transitions.
//
// The window edits a copy of the real large-icon toolbar preference and the
// real settings behind General, Compatibility and Files (`recoveryInterval` in
// seconds, `zoomWheel`, `formatNoticeEnabled` and the ordered
// `supportFileSearchPaths` list). Toolbar visibility switches write the toolbar
// store directly from the Workspace page and are not part of this draft. The
// settings values are seeded from `cad_settings` and written one changed key at
// a time through `cad_set_setting`; OK writes only what differs from the
// baseline, while Cancel, the title-bar X and the backdrop discard the draft.
// Reset Workspace is an action rather than a draft edit: it immediately resets
// the real toolbar/tray stores and keeps the staged settings fields. Keeping
// these transitions here (pure imports, no React) lets the Node tests pin the
// exact OK/Cancel/Reset semantics.
//
// The recovery interval is shown in exact whole seconds (0..3600) so a stored
// value such as 90 seconds is neither rounded nor changed.
//
// The Drawing page edits `grid`, `crosshairSize` (whole percent, 1..100) and
// `pickboxSize` (whole pixels, 1..50). `cad_settings` reports the crosshair
// value under `crosshairPercent` while the write key is `crosshairSize`.
// Its Display helpers group edits five real root booleans: `axes`,
// `selectionHighlight`, `snapHints`, `snapEnabled` and `hoverPreview`. Each is
// read strictly as a boolean and stays `null` when the host omits it.
// The selection/grip/snap rows edit four more real root numbers under the same
// camelCase keys: `apertureSize` (whole pixels, 1..50), `gripSize` (whole
// pixels, 1..255), `gripObjLimit` (whole objects, 0..32767) and `snapSpacing`
// (a finite positive drawing-unit spacing up to 1,000,000). Each missing or
// out-of-range snapshot value stays `null` and is never guessed or written.
// The Pointer & Navigation group edits five more real root settings:
// `leftDragPans` and `pinchSwitchChannel` booleans, `orbitSensitivityPercent`
// (a finite 25..200 rate, read as exact text and parsed like the Options real
// field) and the two-finger deadzones `pinchPanDeadzonePx` and
// `pinchZoomDeadzonePx` (whole pixels 2..48). Missing or invalid values stay
// `null` and are never guessed or written.
//
// The Workspace page also edits three real root navigation booleans:
// `navbarVisible`, `viewCubeIn2d` and `viewCubeIn3d`. The `cad_settings`
// snapshot reports those same camelCase keys; the page never touches the
// derived ViewCube display bitmask. It also stages the root `theme` token
// (`dark` or `light`) from the same snapshot; Reset Workspace keeps all four.
//
// The Graphics page edits one real root setting: `wgpu_backend` (both the
// snapshot field and the write key, never camelCased). The Options table owns
// the closed token list; a missing or unknown value stays `null`, never `auto`.
//
// The Files page edits the saved fonts directory (`fontsDirOverride` in the
// snapshot, written through the `fontsDir` key). An absent override is the
// documented "nothing saved" value (`''`) when the host names a local fonts
// directory; a carrier without one leaves the draft `null`. The effective
// directory and the host's `fontsDirMissing` verdict are for display only.
import {
  conceptToolbarPrefsSnapshot,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
} from './toolbar-prefs.ts';
import type { ConceptToolbarPrefs } from './toolbar-prefs.ts';
import { resetConceptTrayPanels } from './tray-layout.ts';
import type { SettingsSnapshot } from '../../options/options.ts';
import { FORMAT_NOTICE_SETTING } from '../../cad/format-notice-setting.ts';
import {
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  moveSupportPathDown,
  moveSupportPathUp,
  removeSupportPath,
  sameSupportPaths,
} from '../../options/options-files.ts';
import { fontsDirKnown, fontsDirMissing } from '../../options/fonts-dir.ts';
import { addConceptSupportPath, supportPathsSettingFrom } from './preferences-files.ts';
import {
  APERTURE_SIZE_MAX,
  APERTURE_SIZE_MIN,
  APERTURE_SIZE_SETTING,
  AXES_SETTING,
  BACKGROUND_MODEL_SETTING,
  BACKGROUND_PAPER_SETTING,
  CROSSHAIR_PERCENT_FIELD,
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  CROSSHAIR_SIZE_SETTING,
  DEFAULT_RECOVERY_SECONDS,
  FONTS_DIR_OVERRIDE_FIELD,
  FONTS_DIR_SETTING,
  GRID_SETTING,
  GRIP_OBJ_LIMIT_MAX,
  GRIP_OBJ_LIMIT_MIN,
  GRIP_OBJ_LIMIT_SETTING,
  GRIP_SIZE_MAX,
  GRIP_SIZE_MIN,
  GRIP_SIZE_SETTING,
  HOVER_PREVIEW_SETTING,
  LEFT_DRAG_PANS_SETTING,
  MSAA_MODE_CHOICES,
  MSAA_MODE_SETTING,
  NAVBAR_VISIBLE_SETTING,
  ORBIT_SENSITIVITY_MAX,
  ORBIT_SENSITIVITY_MIN,
  ORBIT_SENSITIVITY_SETTING,
  PINCH_PAN_DEADZONE_MAX,
  PINCH_PAN_DEADZONE_MIN,
  PINCH_PAN_DEADZONE_SETTING,
  PINCH_SWITCH_CHANNEL_SETTING,
  PINCH_ZOOM_DEADZONE_MAX,
  PINCH_ZOOM_DEADZONE_MIN,
  PINCH_ZOOM_DEADZONE_SETTING,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  PICKBOX_SIZE_SETTING,
  RECOVERY_INTERVAL_SETTING,
  RECOVERY_SECONDS_MAX,
  SELECTION_HIGHLIGHT_SETTING,
  SNAP_SPACING_MAX,
  SNAP_SPACING_MIN,
  SNAP_SPACING_SETTING,
  SNAP_ENABLED_SETTING,
  SNAP_HINTS_SETTING,
  VIEW_CUBE_IN_2D_SETTING,
  VIEW_CUBE_IN_3D_SETTING,
  WGPU_BACKEND_SETTING,
  ZOOM_WHEEL_SETTING,
  frozenSupportPaths,
  isMsaaMode,
  isWgpuBackend,
  optionalSupportPathsEqual,
  optionalNumberText,
  parseOrbitSensitivity,
  parsePinchPanDeadzone,
  parsePinchZoomDeadzone,
  parseRecoverySeconds,
  settingsSnapSpacing,
  settingsBoundedInteger,
  settingsRecoverySeconds,
} from './preferences-draft-defaults.ts';
import type {
  ConceptMsaaMode,
  ConceptPreferencesDraft,
  ConceptPreferencesPathAddResult,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
  ConceptWgpuBackend,
} from './preferences-draft-defaults.ts';
import { themeSettingFrom } from './preferences-draft-defaults.ts';
import { conceptPreferencesWrites } from './preferences-draft-transitions.ts';
import {
  backgroundDraftFields,
  backgroundKeepFields,
  backgroundSettingsFrom,
  sameBackgroundDraftFields,
} from './preferences-draft-background.ts';
import {
  pointerDraftFields,
  pointerKeepFields,
  pointerSettingsFrom,
  samePointerDraftFields,
} from './preferences-draft-pointer.ts';

export { FORMAT_NOTICE_SETTING };
export { SUPPORT_FILE_SEARCH_PATHS_KEY };
export { conceptPreferencesWrites };

export {
  APERTURE_SIZE_MAX,
  APERTURE_SIZE_MIN,
  APERTURE_SIZE_SETTING,
  AXES_SETTING,
  BACKGROUND_MODEL_SETTING,
  BACKGROUND_PAPER_SETTING,
  CROSSHAIR_PERCENT_FIELD,
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  CROSSHAIR_SIZE_SETTING,
  DEFAULT_RECOVERY_SECONDS,
  FONTS_DIR_OVERRIDE_FIELD,
  FONTS_DIR_SETTING,
  GRID_SETTING,
  GRIP_OBJ_LIMIT_MAX,
  GRIP_OBJ_LIMIT_MIN,
  GRIP_OBJ_LIMIT_SETTING,
  GRIP_SIZE_MAX,
  GRIP_SIZE_MIN,
  GRIP_SIZE_SETTING,
  HOVER_PREVIEW_SETTING,
  LEFT_DRAG_PANS_SETTING,
  MSAA_MODE_CHOICES,
  MSAA_MODE_SETTING,
  NAVBAR_VISIBLE_SETTING,
  ORBIT_SENSITIVITY_MAX,
  ORBIT_SENSITIVITY_MIN,
  ORBIT_SENSITIVITY_SETTING,
  PINCH_PAN_DEADZONE_MAX,
  PINCH_PAN_DEADZONE_MIN,
  PINCH_PAN_DEADZONE_SETTING,
  PINCH_SWITCH_CHANNEL_SETTING,
  PINCH_ZOOM_DEADZONE_MAX,
  PINCH_ZOOM_DEADZONE_MIN,
  PINCH_ZOOM_DEADZONE_SETTING,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  PICKBOX_SIZE_SETTING,
  RECOVERY_INTERVAL_SETTING,
  RECOVERY_SECONDS_MAX,
  SELECTION_HIGHLIGHT_SETTING,
  SNAP_SPACING_MAX,
  SNAP_SPACING_MIN,
  SNAP_SPACING_SETTING,
  SNAP_ENABLED_SETTING,
  SNAP_HINTS_SETTING,
  THEME_SETTING,
  THEME_SETTING_CHOICES,
  VIEW_CUBE_IN_2D_SETTING,
  VIEW_CUBE_IN_3D_SETTING,
  WGPU_BACKEND_CHOICES,
  WGPU_BACKEND_SETTING,
  ZOOM_WHEEL_SETTING,
  isMsaaMode,
  isTheme,
  isWgpuBackend,
  parseApertureSize,
  parseCrosshairSize,
  parseGripObjLimit,
  parseGripSize,
  parseOrbitSensitivity,
  parsePinchPanDeadzone,
  parsePinchZoomDeadzone,
  parsePickboxSize,
  parseRecoverySeconds,
  parseSnapSpacing,
  withConceptPreferencesTheme,
} from './preferences-draft-defaults.ts';
export {
  withConceptPreferencesBackgroundModelText,
  withConceptPreferencesBackgroundPaperText,
} from './preferences-draft-background.ts';
export {
  withConceptPreferencesLeftDragPans,
  withConceptPreferencesOrbitSensitivityText,
  withConceptPreferencesPinchPanDeadzoneText,
  withConceptPreferencesPinchSwitchChannel,
  withConceptPreferencesPinchZoomDeadzoneText,
} from './preferences-draft-pointer.ts';
export type {
  ConceptMsaaMode,
  ConceptPreferenceWrite,
  ConceptPreferencesDraft,
  ConceptPreferencesPathAddResult,
  ConceptPreferencesPlan,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
  ConceptTheme,
  ConceptWgpuBackend,
} from './preferences-draft-defaults.ts';
export type {
  ConceptPreferencesBackgroundDraft,
  ConceptPreferencesBackgroundSettings,
} from './preferences-draft-background.ts';
export type {
  ConceptPreferencesPointerDraft,
  ConceptPreferencesPointerSettings,
} from './preferences-draft-pointer.ts';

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
    fontsDir,
    fontsDirOverride,
    fontsDirMissing: fontsDirMissing(snapshot),
    ...backgroundSettingsFrom(snapshot),
    ...pointerSettingsFrom(snapshot),
  });
}

function draftFontsDirOverride(settings: ConceptPreferencesSettings): string | null {
  if (!fontsDirKnown({ fontsDir: settings.fontsDir })) return null;
  return typeof settings.fontsDirOverride === 'string' ? settings.fontsDirOverride.trim() : '';
}

function draftFontsDirEffective(settings: ConceptPreferencesSettings): string | null {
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
    fontsDirOverride: draftFontsDirOverride(settings),
    fontsDirEffective: draftFontsDirEffective(settings),
    fontsDirMissing: settings.fontsDirMissing === true,
    ...backgroundDraftFields(settings),
    ...pointerDraftFields(settings),
  });
}

/** Adopt a read-back settings snapshot, keeping the toolbar draft untouched. */
export function withConceptPreferencesSettings(
  draft: ConceptPreferencesDraft,
  settings: ConceptPreferencesSettings,
): ConceptPreferencesDraft {
  const recoverySecondsText = settings.recoverySeconds === null
    ? null
    : String(settings.recoverySeconds);
  const grid = settings.grid ?? null;
  const crosshairSizeText = settings.crosshairSize === null || settings.crosshairSize === undefined
    ? null
    : String(settings.crosshairSize);
  const pickboxSizeText = settings.pickboxSize === null || settings.pickboxSize === undefined
    ? null
    : String(settings.pickboxSize);
  const apertureSizeText = optionalNumberText(settings.apertureSize);
  const gripSizeText = optionalNumberText(settings.gripSize);
  const gripObjLimitText = optionalNumberText(settings.gripObjLimit);
  const snapSpacingText = optionalNumberText(settings.snapSpacing);
  const wgpuBackend = settings.wgpuBackend ?? null;
  const msaaMode = settings.msaaMode ?? null;
  const theme = settings.theme ?? null;
  const fontsDirOverride = draftFontsDirOverride(settings);
  const fontsDirEffective = draftFontsDirEffective(settings);
  const fontsDirMissing = settings.fontsDirMissing === true;
  const pointer = pointerDraftFields(settings);
  if (
    draft.recoverySecondsText === recoverySecondsText
    && draft.zoomWheel === settings.zoomWheel
    && draft.formatNoticeEnabled === settings.formatNoticeEnabled
    && optionalSupportPathsEqual(draft.supportPaths, settings.supportPaths)
    && draft.grid === grid
    && draft.axes === settings.axes
    && draft.selectionHighlight === settings.selectionHighlight
    && draft.snapHints === settings.snapHints
    && draft.snapEnabled === settings.snapEnabled
    && draft.hoverPreview === settings.hoverPreview
    && draft.crosshairSizeText === crosshairSizeText
    && draft.pickboxSizeText === pickboxSizeText
    && draft.apertureSizeText === apertureSizeText
    && draft.gripSizeText === gripSizeText
    && draft.gripObjLimitText === gripObjLimitText
    && draft.snapSpacingText === snapSpacingText
    && draft.navbarVisible === settings.navbarVisible
    && draft.viewCubeIn2d === settings.viewCubeIn2d
    && draft.viewCubeIn3d === settings.viewCubeIn3d
    && draft.wgpuBackend === wgpuBackend
    && draft.msaaMode === msaaMode
    && draft.theme === theme
    && draft.fontsDirOverride === fontsDirOverride
    && draft.fontsDirEffective === fontsDirEffective
    && draft.fontsDirMissing === fontsDirMissing
    && sameBackgroundDraftFields(draft, backgroundDraftFields(settings))
    && samePointerDraftFields(draft, pointer)
  ) {
    return draft;
  }
  return Object.freeze({
    ...draft,
    recoverySecondsText,
    zoomWheel: settings.zoomWheel,
    formatNoticeEnabled: settings.formatNoticeEnabled,
    supportPaths: frozenSupportPaths(settings.supportPaths),
    grid,
    axes: settings.axes,
    selectionHighlight: settings.selectionHighlight,
    snapHints: settings.snapHints,
    snapEnabled: settings.snapEnabled,
    hoverPreview: settings.hoverPreview,
    crosshairSizeText,
    pickboxSizeText,
    apertureSizeText,
    gripSizeText,
    gripObjLimitText,
    snapSpacingText,
    navbarVisible: settings.navbarVisible,
    viewCubeIn2d: settings.viewCubeIn2d,
    viewCubeIn3d: settings.viewCubeIn3d,
    wgpuBackend,
    msaaMode,
    theme,
    fontsDirOverride,
    fontsDirEffective,
    fontsDirMissing,
    ...backgroundDraftFields(settings),
    ...pointer,
  });
}

/** Stage one Workspace checkbox change; an identical value keeps the draft. */
export function withConceptPreferencesLargeToolIcons(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.largeToolIcons === value) return draft;
  return Object.freeze({ ...draft, largeToolIcons: value });
}

/** Stage the exact-seconds text; an unavailable setting is not editable. */
export function withConceptPreferencesRecoverySecondsText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.recoverySecondsText === null || draft.recoverySecondsText === value) return draft;
  return Object.freeze({ ...draft, recoverySecondsText: value });
}

/** Whether the staged seconds text reads as auto-save being on. */
export function conceptPreferencesAutoSaveEnabled(draft: ConceptPreferencesDraft): boolean {
  const text = draft.recoverySecondsText;
  if (text === null) return false;
  const seconds = parseRecoverySeconds(text);
  return seconds !== null ? seconds > 0 : text.trim() !== '';
}

/**
 * Stage the Auto-save checkbox: off writes 0; on writes the default interval
 * when the current value is 0 or not a positive number, and otherwise keeps
 * the user's existing positive interval.
 */
export function withConceptPreferencesAutoSave(
  draft: ConceptPreferencesDraft,
  enabled: boolean,
): ConceptPreferencesDraft {
  if (draft.recoverySecondsText === null) return draft;
  if (!enabled) {
    return withConceptPreferencesRecoverySecondsText(draft, '0');
  }
  const seconds = parseRecoverySeconds(draft.recoverySecondsText);
  if (seconds !== null && seconds > 0) return draft;
  return withConceptPreferencesRecoverySecondsText(draft, String(DEFAULT_RECOVERY_SECONDS));
}

/** Stage the Compatibility mouse-wheel checkbox; unavailable stays untouched. */
export function withConceptPreferencesZoomWheel(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.zoomWheel === null || draft.zoomWheel === value) return draft;
  return Object.freeze({ ...draft, zoomWheel: value });
}

/** Stage the General format-notice checkbox; unavailable stays untouched. */
export function withConceptPreferencesFormatNotice(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.formatNoticeEnabled === null || draft.formatNoticeEnabled === value) return draft;
  return Object.freeze({ ...draft, formatNoticeEnabled: value });
}

/** Stage the Drawing grid checkbox; unavailable stays untouched. */
export function withConceptPreferencesGrid(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.grid === null || draft.grid === value) return draft;
  return Object.freeze({ ...draft, grid: value });
}

/** Stage the axes checkbox; unavailable stays untouched. */
export function withConceptPreferencesAxes(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.axes === null || draft.axes === value) return draft;
  return Object.freeze({ ...draft, axes: value });
}

/** Stage the selection-highlight checkbox; unavailable stays untouched. */
export function withConceptPreferencesSelectionHighlight(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.selectionHighlight === null || draft.selectionHighlight === value) return draft;
  return Object.freeze({ ...draft, selectionHighlight: value });
}

/** Stage the snap-hints checkbox; unavailable stays untouched. */
export function withConceptPreferencesSnapHints(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.snapHints === null || draft.snapHints === value) return draft;
  return Object.freeze({ ...draft, snapHints: value });
}

/** Stage the snap-enabled checkbox; unavailable stays untouched. */
export function withConceptPreferencesSnapEnabled(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.snapEnabled === null || draft.snapEnabled === value) return draft;
  return Object.freeze({ ...draft, snapEnabled: value });
}

/** Stage the hover-preview checkbox; unavailable stays untouched. */
export function withConceptPreferencesHoverPreview(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.hoverPreview === null || draft.hoverPreview === value) return draft;
  return Object.freeze({ ...draft, hoverPreview: value });
}

/** Stage the exact crosshair-size text; unavailable stays untouched. */
export function withConceptPreferencesCrosshairSizeText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.crosshairSizeText === null || draft.crosshairSizeText === value) return draft;
  return Object.freeze({ ...draft, crosshairSizeText: value });
}

/** Stage the exact pickbox-size text; unavailable stays untouched. */
export function withConceptPreferencesPickboxSizeText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.pickboxSizeText === null || draft.pickboxSizeText === value) return draft;
  return Object.freeze({ ...draft, pickboxSizeText: value });
}

/** Stage the exact aperture-size text; unavailable stays untouched. */
export function withConceptPreferencesApertureSizeText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.apertureSizeText === null || draft.apertureSizeText === value) return draft;
  return Object.freeze({ ...draft, apertureSizeText: value });
}

/** Stage the exact grip-size text; unavailable stays untouched. */
export function withConceptPreferencesGripSizeText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.gripSizeText === null || draft.gripSizeText === value) return draft;
  return Object.freeze({ ...draft, gripSizeText: value });
}

/** Stage the exact grip-limit text; unavailable stays untouched. */
export function withConceptPreferencesGripObjLimitText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.gripObjLimitText === null || draft.gripObjLimitText === value) return draft;
  return Object.freeze({ ...draft, gripObjLimitText: value });
}

/** Stage the exact snap-spacing text; unavailable stays untouched. */
export function withConceptPreferencesSnapSpacingText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.snapSpacingText === null || draft.snapSpacingText === value) return draft;
  return Object.freeze({ ...draft, snapSpacingText: value });
}

/** Stage the navigation-bar checkbox; unavailable stays untouched. */
export function withConceptPreferencesNavbarVisible(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.navbarVisible === null || draft.navbarVisible === value) return draft;
  return Object.freeze({ ...draft, navbarVisible: value });
}

/** Stage the 2D ViewCube checkbox; unavailable stays untouched. */
export function withConceptPreferencesViewCubeIn2d(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.viewCubeIn2d === null || draft.viewCubeIn2d === value) return draft;
  return Object.freeze({ ...draft, viewCubeIn2d: value });
}

/** Stage the 3D ViewCube checkbox; unavailable stays untouched. */
export function withConceptPreferencesViewCubeIn3d(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.viewCubeIn3d === null || draft.viewCubeIn3d === value) return draft;
  return Object.freeze({ ...draft, viewCubeIn3d: value });
}

/** Stage the Graphics backend choice; unknown tokens and unavailable stay put. */
export function withConceptPreferencesWgpuBackend(draft: ConceptPreferencesDraft, value: string): ConceptPreferencesDraft {
  if (draft.wgpuBackend === null || !isWgpuBackend(value)) return draft;
  return draft.wgpuBackend === value ? draft : Object.freeze({ ...draft, wgpuBackend: value });
}

/** Stage the Graphics anti-aliasing choice; unknown tokens and unavailable stay put. */
export function withConceptPreferencesMsaaMode(draft: ConceptPreferencesDraft, value: string): ConceptPreferencesDraft {
  if (draft.msaaMode === null || !isMsaaMode(value) || draft.msaaMode === value) return draft;
  return Object.freeze({ ...draft, msaaMode: value });
}

/** Stage the saved fonts directory; `''` clears it, unavailable stays put. */
export function withConceptPreferencesFontsDirOverride(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.fontsDirOverride === null) return draft;
  const next = value.trim();
  if (draft.fontsDirOverride === next) return draft;
  return Object.freeze({ ...draft, fontsDirOverride: next });
}

function replaceSupportPaths(
  draft: ConceptPreferencesDraft,
  paths: readonly string[],
): ConceptPreferencesDraft {
  if (draft.supportPaths === null) return draft;
  if (sameSupportPaths(paths, draft.supportPaths)) return draft;
  return Object.freeze({ ...draft, supportPaths: frozenSupportPaths(paths) });
}

/** Replace the staged search-path list with an already validated sequence. */
export function withConceptPreferencesSupportPaths(
  draft: ConceptPreferencesDraft,
  paths: readonly string[],
): ConceptPreferencesDraft {
  return replaceSupportPaths(draft, paths);
}

/** Stage adding one folder; invalid and duplicate values keep the draft. */
export function addConceptPreferencesSupportPath(
  draft: ConceptPreferencesDraft,
  raw: string,
): ConceptPreferencesPathAddResult {
  if (draft.supportPaths === null) return { draft, error: null };
  const result = addConceptSupportPath(draft.supportPaths, raw);
  if (!result.ok) return { draft, error: result.code };
  return { draft: replaceSupportPaths(draft, result.paths), error: null };
}

/** Stage removing the folder at `index`; unavailable stays untouched. */
export function removeConceptPreferencesSupportPath(
  draft: ConceptPreferencesDraft,
  index: number,
): ConceptPreferencesDraft {
  if (draft.supportPaths === null) return draft;
  return replaceSupportPaths(draft, removeSupportPath(draft.supportPaths, index));
}

/** Stage moving the folder at `index` one step up. */
export function moveConceptPreferencesSupportPathUp(
  draft: ConceptPreferencesDraft,
  index: number,
): ConceptPreferencesDraft {
  if (draft.supportPaths === null) return draft;
  return replaceSupportPaths(draft, moveSupportPathUp(draft.supportPaths, index));
}

/** Stage moving the folder at `index` one step down. */
export function moveConceptPreferencesSupportPathDown(
  draft: ConceptPreferencesDraft,
  index: number,
): ConceptPreferencesDraft {
  if (draft.supportPaths === null) return draft;
  return replaceSupportPaths(draft, moveSupportPathDown(draft.supportPaths, index));
}

/** Whether OK would change anything (`false` lets the caller skip a write). */
export function conceptPreferencesDraftDirty(
  draft: ConceptPreferencesDraft,
  baseline: ConceptPreferencesSettings,
  snapshot: ConceptToolbarPrefs = conceptToolbarPrefsSnapshot(),
): boolean {
  if (draft.largeToolIcons !== snapshot.largeIcons) return true;
  const plan = conceptPreferencesWrites(draft, baseline);
  return plan.error !== null || plan.writes.length > 0;
}

/** OK's local toolbar commit: write the staged large-icon choice to the store. */
export function applyConceptPreferencesToolbarDraft(
  draft: ConceptPreferencesDraft,
  snapshot: ConceptToolbarPrefs = conceptToolbarPrefsSnapshot(),
): void {
  if (draft.largeToolIcons === snapshot.largeIcons) return;
  setConceptToolbarLargeIcons(draft.largeToolIcons);
}

/**
 * Reset Workspace: run the real toolbar/tray resets immediately and return the
 * draft that now matches the reset toolbar state while keeping the staged
 * settings fields.
 */
export function resetConceptWorkspace(
  keep: Partial<ConceptPreferencesStagedSettings> = {},
): ConceptPreferencesDraft {
  resetConceptToolbarVisibility();
  setConceptToolbarLargeIcons(false);
  setConceptToolbarTooltips(true);
  resetConceptTrayPanels();
  return Object.freeze({
    largeToolIcons: conceptToolbarPrefsSnapshot().largeIcons,
    recoverySecondsText: keep.recoverySecondsText ?? null,
    zoomWheel: keep.zoomWheel ?? null,
    formatNoticeEnabled: keep.formatNoticeEnabled ?? null,
    supportPaths: frozenSupportPaths(keep.supportPaths),
    grid: keep.grid ?? null,
    axes: keep.axes ?? null,
    selectionHighlight: keep.selectionHighlight ?? null,
    snapHints: keep.snapHints ?? null,
    snapEnabled: keep.snapEnabled ?? null,
    hoverPreview: keep.hoverPreview ?? null,
    crosshairSizeText: keep.crosshairSizeText ?? null,
    pickboxSizeText: keep.pickboxSizeText ?? null,
    apertureSizeText: keep.apertureSizeText ?? null,
    gripSizeText: keep.gripSizeText ?? null,
    gripObjLimitText: keep.gripObjLimitText ?? null,
    snapSpacingText: keep.snapSpacingText ?? null,
    navbarVisible: keep.navbarVisible ?? null,
    viewCubeIn2d: keep.viewCubeIn2d ?? null,
    viewCubeIn3d: keep.viewCubeIn3d ?? null,
    wgpuBackend: keep.wgpuBackend ?? null,
    msaaMode: keep.msaaMode ?? null,
    theme: keep.theme ?? null,
    fontsDirOverride: keep.fontsDirOverride ?? null,
    fontsDirEffective: keep.fontsDirEffective ?? null,
    fontsDirMissing: keep.fontsDirMissing ?? false,
    ...backgroundKeepFields(keep),
    ...pointerKeepFields(keep),
  });
}
