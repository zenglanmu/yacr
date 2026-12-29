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
// The Pointer & Navigation group edits six more real root settings:
// `leftDragPans` and `pinchSwitchChannel` booleans, `orbitSensitivityPercent`
// (a finite 25..200 rate, read as exact text and parsed like the Options real
// field), the `orbitPoleMode` token (the Options table's closed
// `clamp`/`free`/`roll` set) and the two-finger deadzones `pinchPanDeadzonePx`
// and `pinchZoomDeadzonePx` (whole pixels 2..48). Missing or invalid values
// stay `null` and are never guessed or written.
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
// The same page stages the root `refPathType` token (`full`, `relative` or
// `none`); a missing or unknown value stays `null` and is never guessed.
// The snapshot mapping and the fresh-draft seed helper live in
// preferences-draft-settings.ts; this module re-exports them and keeps the
// adopt transition, per-field staging, dirty check, toolbar commit and reset.
import {
  conceptToolbarPrefsSnapshot,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
} from './toolbar-prefs.ts';
import type { ConceptToolbarPrefs } from './toolbar-prefs.ts';
import { resetConceptTrayPanels } from './tray-layout.ts';
import { FORMAT_NOTICE_SETTING } from '../../cad/format-notice-setting.ts';
import {
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  moveSupportPathDown,
  moveSupportPathUp,
  removeSupportPath,
  sameSupportPaths,
} from '../../options/options-files.ts';
import { addConceptSupportPath } from './preferences-files.ts';
import {
  DEFAULT_RECOVERY_SECONDS,
  frozenSupportPaths,
  isMsaaMode,
  isWgpuBackend,
  optionalNumberText,
  optionalSupportPathsEqual,
  parseRecoverySeconds,
} from './preferences-draft-defaults.ts';
import type {
  ConceptPreferencesDraft,
  ConceptPreferencesPathAddResult,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
} from './preferences-draft-defaults.ts';
import { conceptPreferencesWrites } from './preferences-draft-transitions.ts';
import {
  backgroundDraftFields,
  backgroundKeepFields,
  sameBackgroundDraftFields,
} from './preferences-draft-background.ts';
import {
  pointerDraftFields,
  pointerKeepFields,
  samePointerDraftFields,
} from './preferences-draft-pointer.ts';
import {
  gpuDraftFields,
  gpuKeepFields,
  sameGpuDraftFields,
} from './preferences-draft-gpu.ts';
import { exportDefaultsDraftFields, exportDefaultsKeepFields, sameExportDefaultsDraftFields } from './preferences-draft-export-defaults.ts';
import { ioDefaultsDraftFields, ioDefaultsKeepFields, sameIoDefaultsDraftFields } from './preferences-draft-io-defaults.ts';
import {
  draftFontsDirEffective,
  draftFontsDirOverride,
} from './preferences-draft-settings.ts';
import { addConceptPreferencesSupportPath, applyConceptPreferencesToolbarDraft, conceptPreferencesAutoSaveEnabled, conceptPreferencesDraftDirty, moveConceptPreferencesSupportPathDown, moveConceptPreferencesSupportPathUp, removeConceptPreferencesSupportPath, replaceSupportPaths, withConceptPreferencesApertureSizeText, withConceptPreferencesAutoSave, withConceptPreferencesAxes, withConceptPreferencesCrosshairSizeText, withConceptPreferencesFontsDirOverride, withConceptPreferencesFormatNotice, withConceptPreferencesGrid, withConceptPreferencesGripObjLimitText, withConceptPreferencesGripSizeText, withConceptPreferencesHoverPreview, withConceptPreferencesLargeToolIcons, withConceptPreferencesMsaaMode, withConceptPreferencesNavbarVisible, withConceptPreferencesPickboxSizeText, withConceptPreferencesRecoverySecondsText, withConceptPreferencesSelectionHighlight, withConceptPreferencesSettings, withConceptPreferencesSnapEnabled, withConceptPreferencesSnapHints, withConceptPreferencesSnapSpacingText, withConceptPreferencesSupportPaths, withConceptPreferencesViewCubeIn2d, withConceptPreferencesViewCubeIn3d, withConceptPreferencesWgpuBackend, withConceptPreferencesZoomWheel } from "./concept-settings.ts";

export { FORMAT_NOTICE_SETTING };
export { SUPPORT_FILE_SEARCH_PATHS_KEY };
export { conceptPreferencesWrites };
export {
  conceptPreferencesDraftFrom,
  conceptPreferencesSettingsFrom,
} from './preferences-draft-settings.ts';

export {
  ACIS_VERSION_CHOICES,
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
  DXF_VERSION_CHOICES,
  FONTS_DIR_OVERRIDE_FIELD,
  FONTS_DIR_SETTING,
  GPU_BUDGET_PERCENT_MAX,
  GPU_BUDGET_PERCENT_MIN,
  GPU_BUDGET_PERCENT_SETTING,
  GPU_STORAGE_DISABLED_SETTING,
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
  ORBIT_POLE_MODE_CHOICES,
  ORBIT_POLE_MODE_SETTING,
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
  PLOT_FORMAT_CHOICES,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  PICKBOX_SIZE_SETTING,
  RECOVERY_INTERVAL_SETTING,
  RECOVERY_SECONDS_MAX,
  REF_PATH_TYPE_CHOICES,
  REF_PATH_TYPE_SETTING,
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
  isOrbitPoleMode,
  isRefPathType,
  isTheme,
  isWgpuBackend,
  parseApertureSize,
  parseCrosshairSize,
  parseGpuBudgetPercent,
  parseGripObjLimit,
  parseGripSize,
  parseOrbitSensitivity,
  parsePinchPanDeadzone,
  parsePinchZoomDeadzone,
  parsePickboxSize,
  parseRecoverySeconds,
  parseSnapSpacing,
  withConceptPreferencesRefPathType,
  withConceptPreferencesTheme,
} from './preferences-draft-defaults.ts';
export {
  withConceptPreferencesBackgroundModelText,
  withConceptPreferencesBackgroundPaperText,
} from './preferences-draft-background.ts';
export {
  gpuBudgetRowVisible,
  withConceptPreferencesGpuBudgetPercentText,
  withConceptPreferencesGpuStorageDisabled,
} from './preferences-draft-gpu.ts';
export {
  withConceptPreferencesAcisVersion,
  withConceptPreferencesDxfVersion,
  withConceptPreferencesPlotFormat,
} from './preferences-draft-export-defaults.ts';
export {
  withConceptPreferencesLeftDragPans,
  withConceptPreferencesOrbitPoleMode,
  withConceptPreferencesOrbitSensitivityText,
  withConceptPreferencesPinchPanDeadzoneText,
  withConceptPreferencesPinchSwitchChannel,
  withConceptPreferencesPinchZoomDeadzoneText,
} from './preferences-draft-pointer.ts';
export type {
  ConceptMsaaMode,
  ConceptOrbitPoleMode,
  ConceptPreferenceWrite,
  ConceptPreferencesDraft,
  ConceptPreferencesPathAddResult,
  ConceptPreferencesPlan,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
  ConceptTheme,
  ConceptWgpuBackend,
  ConceptRefPathType,
} from './preferences-draft-defaults.ts';
export type {
  ConceptPreferencesBackgroundDraft,
  ConceptPreferencesBackgroundSettings,
} from './preferences-draft-background.ts';
export type {
  ConceptPreferencesGpuDraft,
  ConceptPreferencesGpuSettings,
} from './preferences-draft-gpu.ts';
export type {
  ConceptPreferencesExportDefaultsDraft,
  ConceptPreferencesExportDefaultsSettings,
} from './preferences-draft-export-defaults.ts';
export type {
  ConceptPreferencesPointerDraft,
  ConceptPreferencesPointerSettings,
} from './preferences-draft-pointer.ts';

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
    refPathType: keep.refPathType ?? null,
    fontsDirOverride: keep.fontsDirOverride ?? null,
    fontsDirEffective: keep.fontsDirEffective ?? null,
    fontsDirMissing: keep.fontsDirMissing ?? false,
    ...backgroundKeepFields(keep),
    ...pointerKeepFields(keep),
    ...gpuKeepFields(keep),
    ...exportDefaultsKeepFields(keep),
    ...ioDefaultsKeepFields(keep),
  });
}
export { addConceptPreferencesSupportPath, applyConceptPreferencesToolbarDraft, conceptPreferencesAutoSaveEnabled, conceptPreferencesDraftDirty, moveConceptPreferencesSupportPathDown, moveConceptPreferencesSupportPathUp, removeConceptPreferencesSupportPath, withConceptPreferencesApertureSizeText, withConceptPreferencesAutoSave, withConceptPreferencesAxes, withConceptPreferencesCrosshairSizeText, withConceptPreferencesFontsDirOverride, withConceptPreferencesFormatNotice, withConceptPreferencesGrid, withConceptPreferencesGripObjLimitText, withConceptPreferencesGripSizeText, withConceptPreferencesHoverPreview, withConceptPreferencesLargeToolIcons, withConceptPreferencesMsaaMode, withConceptPreferencesNavbarVisible, withConceptPreferencesPickboxSizeText, withConceptPreferencesRecoverySecondsText, withConceptPreferencesSelectionHighlight, withConceptPreferencesSettings, withConceptPreferencesSnapEnabled, withConceptPreferencesSnapHints, withConceptPreferencesSnapSpacingText, withConceptPreferencesSupportPaths, withConceptPreferencesViewCubeIn2d, withConceptPreferencesViewCubeIn3d, withConceptPreferencesWgpuBackend, withConceptPreferencesZoomWheel } from "./concept-settings.ts";
