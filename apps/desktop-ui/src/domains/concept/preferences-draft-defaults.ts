// The Preferences draft's settings vocabulary: the real keys, numeric bounds,
// staged shapes, exact-text parsers and snapshot coercion helpers shared by
// the draft. This module imports only the Options/notice key definitions and
// the shared Options token lists; it never reaches the shell, the host,
// the UI layers or browser storage. `preferences-draft.ts` re-exports the
// public names.
import { FORMAT_NOTICE_SETTING } from '../../cad/format-notice-setting.ts';
import { SUPPORT_FILE_SEARCH_PATHS_KEY, sameSupportPaths } from '../../options/options-files.ts';
import { THEME_CHOICES, WGPU_BACKENDS, parseIntegerText, parseRealText } from '../../options/options.ts';
import { ACIS_VERSIONS, DXF_VERSIONS, PLOT_FORMATS } from '../../options/options-tables.ts';
import { GPU_FIELDS } from '../../options/gpu-fields.ts';
import { MSAA_MODES } from '../../options/msaa-fields.ts';
import { ORBIT_POLE_MODES } from '../../options/orbit-fields.ts';
import { ACIS_VERSION_CHOICES, ACIS_VERSION_SETTING, APERTURE_SIZE_MAX, APERTURE_SIZE_MIN, APERTURE_SIZE_SETTING, AXES_SETTING, BACKGROUND_MODEL_SETTING, BACKGROUND_PAPER_SETTING, CROSSHAIR_PERCENT_FIELD, CROSSHAIR_SIZE_MAX, CROSSHAIR_SIZE_MIN, CROSSHAIR_SIZE_SETTING, DEFAULT_RECOVERY_SECONDS, DXF_VERSION_CHOICES, DXF_VERSION_SETTING, FONTS_DIR_OVERRIDE_FIELD, FONTS_DIR_SETTING, GPU_BUDGET_PERCENT_MAX, GPU_BUDGET_PERCENT_MIN, GPU_BUDGET_PERCENT_SETTING, GPU_BUDGET_RANGE, GPU_STORAGE_DISABLED_SETTING, GRID_SETTING, GRIP_OBJ_LIMIT_MAX, GRIP_OBJ_LIMIT_MIN, GRIP_OBJ_LIMIT_SETTING, GRIP_SIZE_MAX, GRIP_SIZE_MIN, GRIP_SIZE_SETTING, HOVER_PREVIEW_SETTING, IMPORT_MAX_MESH_EDGES_SETTING, LEFT_DRAG_PANS_SETTING, MSAA_MODE_CHOICES, MSAA_MODE_SETTING, NAVBAR_VISIBLE_SETTING, ORBIT_POLE_MODE_CHOICES, ORBIT_POLE_MODE_SETTING, ORBIT_SENSITIVITY_MAX, ORBIT_SENSITIVITY_MIN, ORBIT_SENSITIVITY_SETTING, PDF_INCLUDE_LAYERS_SETTING, PICKBOX_SIZE_MAX, PICKBOX_SIZE_MIN, PICKBOX_SIZE_SETTING, PINCH_PAN_DEADZONE_MAX, PINCH_PAN_DEADZONE_MIN, PINCH_PAN_DEADZONE_SETTING, PINCH_SWITCH_CHANNEL_SETTING, PINCH_ZOOM_DEADZONE_MAX, PINCH_ZOOM_DEADZONE_MIN, PINCH_ZOOM_DEADZONE_SETTING, PLOT_FORMAT_CHOICES, PLOT_FORMAT_SETTING, RECOVERY_INTERVAL_SETTING, RECOVERY_SECONDS_MAX, REF_PATH_TYPE_CHOICES, REF_PATH_TYPE_SETTING, SELECTION_HIGHLIGHT_SETTING, SNAP_ENABLED_SETTING, SNAP_HINTS_SETTING, SNAP_SPACING_MAX, SNAP_SPACING_MIN, SNAP_SPACING_SETTING, THEME_SETTING, THEME_SETTING_CHOICES, VIEW_CUBE_IN_2D_SETTING, VIEW_CUBE_IN_3D_SETTING, WGPU_BACKEND_CHOICES, WGPU_BACKEND_SETTING, ZOOM_WHEEL_SETTING, gpuBudgetRange, isAcisVersion, isDxfVersion, isMsaaMode, isOrbitPoleMode, isPlotFormat, isRefPathType, isTheme, isWgpuBackend } from "./recovery-interval.ts";
import type { ConceptAcisVersion, ConceptDxfVersion, ConceptMsaaMode, ConceptOrbitPoleMode, ConceptPlotFormat, ConceptPreferencesSettings, ConceptRefPathType, ConceptTheme, ConceptWgpuBackend } from "./recovery-interval.ts";
import { frozenSupportPaths, optionalNumberText, parseApertureSize, parseBoundedIntegerText, parseCrosshairSize, parseGpuBudgetPercent, parseGripObjLimit, parseGripSize, parseOrbitSensitivity, parsePickboxSize, parsePinchPanDeadzone, parsePinchZoomDeadzone, parseRecoverySeconds, parseSnapSpacing, settingsBoundedInteger, settingsOrbitSensitivity, settingsRecoverySeconds, settingsSnapSpacing } from "./concept-write.ts";
import type { ConceptPreferenceWrite, ConceptPreferencesDraft, ConceptPreferencesPathAddResult, ConceptPreferencesPlan, ConceptPreferencesStagedSettings } from "./concept-write.ts";

export function optionalSupportPathsEqual(
  left: readonly string[] | null,
  right: readonly string[] | null,
): boolean {
  if (left === null || right === null) return left === right;
  return sameSupportPaths(left, right);
}

/** Read the strict `theme` token from a `cad_settings` snapshot. */
export function themeSettingFrom(
  snapshot: Readonly<Record<string, unknown>> | null | undefined,
): ConceptTheme | null {
  const theme = snapshot?.[THEME_SETTING];
  return isTheme(theme) ? theme : null;
}

/** Stage the interface-theme choice; unknown tokens and unavailable stay put. */
export function withConceptPreferencesTheme(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.theme === null || !isTheme(value) || draft.theme === value) return draft;
  return Object.freeze({ ...draft, theme: value });
}

/** The changed `theme` write, or `null` when unavailable or unchanged. */
export function themePreferenceWrite(
  draft: ConceptPreferencesDraft,
  baseline: ConceptPreferencesSettings,
): ConceptPreferenceWrite | null {
  if (baseline.theme === null || draft.theme === null || draft.theme === baseline.theme) return null;
  return { field: THEME_SETTING, key: THEME_SETTING, value: draft.theme };
}

/** Stage the reference-path choice; unknown tokens and unavailable stay put. */
export function withConceptPreferencesRefPathType(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.refPathType === null || !isRefPathType(value) || draft.refPathType === value) {
    return draft;
  }
  return Object.freeze({ ...draft, refPathType: value });
}
export { ACIS_VERSION_CHOICES, ACIS_VERSION_SETTING, APERTURE_SIZE_MAX, APERTURE_SIZE_MIN, APERTURE_SIZE_SETTING, AXES_SETTING, BACKGROUND_MODEL_SETTING, BACKGROUND_PAPER_SETTING, CROSSHAIR_PERCENT_FIELD, CROSSHAIR_SIZE_MAX, CROSSHAIR_SIZE_MIN, CROSSHAIR_SIZE_SETTING, DEFAULT_RECOVERY_SECONDS, DXF_VERSION_CHOICES, DXF_VERSION_SETTING, FONTS_DIR_OVERRIDE_FIELD, FONTS_DIR_SETTING, GPU_BUDGET_PERCENT_MAX, GPU_BUDGET_PERCENT_MIN, GPU_BUDGET_PERCENT_SETTING, GPU_STORAGE_DISABLED_SETTING, GRID_SETTING, GRIP_OBJ_LIMIT_MAX, GRIP_OBJ_LIMIT_MIN, GRIP_OBJ_LIMIT_SETTING, GRIP_SIZE_MAX, GRIP_SIZE_MIN, GRIP_SIZE_SETTING, HOVER_PREVIEW_SETTING, IMPORT_MAX_MESH_EDGES_SETTING, LEFT_DRAG_PANS_SETTING, MSAA_MODE_CHOICES, MSAA_MODE_SETTING, NAVBAR_VISIBLE_SETTING, ORBIT_POLE_MODE_CHOICES, ORBIT_POLE_MODE_SETTING, ORBIT_SENSITIVITY_MAX, ORBIT_SENSITIVITY_MIN, ORBIT_SENSITIVITY_SETTING, PDF_INCLUDE_LAYERS_SETTING, PICKBOX_SIZE_MAX, PICKBOX_SIZE_MIN, PICKBOX_SIZE_SETTING, PINCH_PAN_DEADZONE_MAX, PINCH_PAN_DEADZONE_MIN, PINCH_PAN_DEADZONE_SETTING, PINCH_SWITCH_CHANNEL_SETTING, PINCH_ZOOM_DEADZONE_MAX, PINCH_ZOOM_DEADZONE_MIN, PINCH_ZOOM_DEADZONE_SETTING, PLOT_FORMAT_CHOICES, PLOT_FORMAT_SETTING, RECOVERY_INTERVAL_SETTING, RECOVERY_SECONDS_MAX, REF_PATH_TYPE_CHOICES, REF_PATH_TYPE_SETTING, SELECTION_HIGHLIGHT_SETTING, SNAP_ENABLED_SETTING, SNAP_HINTS_SETTING, SNAP_SPACING_MAX, SNAP_SPACING_MIN, SNAP_SPACING_SETTING, THEME_SETTING, THEME_SETTING_CHOICES, VIEW_CUBE_IN_2D_SETTING, VIEW_CUBE_IN_3D_SETTING, WGPU_BACKEND_CHOICES, WGPU_BACKEND_SETTING, ZOOM_WHEEL_SETTING, isAcisVersion, isDxfVersion, isMsaaMode, isOrbitPoleMode, isPlotFormat, isRefPathType, isTheme, isWgpuBackend } from "./recovery-interval.ts";
export type { ConceptAcisVersion, ConceptDxfVersion, ConceptMsaaMode, ConceptOrbitPoleMode, ConceptPlotFormat, ConceptPreferencesSettings, ConceptRefPathType, ConceptTheme, ConceptWgpuBackend } from "./recovery-interval.ts";
export { frozenSupportPaths, optionalNumberText, parseApertureSize, parseCrosshairSize, parseGpuBudgetPercent, parseGripObjLimit, parseGripSize, parseOrbitSensitivity, parsePickboxSize, parsePinchPanDeadzone, parsePinchZoomDeadzone, parseRecoverySeconds, parseSnapSpacing, settingsBoundedInteger, settingsOrbitSensitivity, settingsRecoverySeconds, settingsSnapSpacing } from "./concept-write.ts";
export type { ConceptPreferenceWrite, ConceptPreferencesDraft, ConceptPreferencesPathAddResult, ConceptPreferencesPlan, ConceptPreferencesStagedSettings } from "./concept-write.ts";
