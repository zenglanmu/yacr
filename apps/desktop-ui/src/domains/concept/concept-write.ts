// Split out of `preferences-draft-defaults.ts` (piece 3) to keep both files within the 500-line gate.
import { FORMAT_NOTICE_SETTING } from '../../cad/format-notice-setting.ts';
import { SUPPORT_FILE_SEARCH_PATHS_KEY, sameSupportPaths } from '../../options/options-files.ts';
import { THEME_CHOICES, WGPU_BACKENDS, parseIntegerText, parseRealText } from '../../options/options.ts';
import { ACIS_VERSIONS, DXF_VERSIONS, PLOT_FORMATS } from '../../options/options-tables.ts';
import { GPU_FIELDS } from '../../options/gpu-fields.ts';
import { MSAA_MODES } from '../../options/msaa-fields.ts';
import { ORBIT_POLE_MODES } from '../../options/orbit-fields.ts';

import { ACIS_VERSION_CHOICES, ACIS_VERSION_SETTING, APERTURE_SIZE_MAX, APERTURE_SIZE_MIN, APERTURE_SIZE_SETTING, AXES_SETTING, BACKGROUND_MODEL_SETTING, BACKGROUND_PAPER_SETTING, CROSSHAIR_PERCENT_FIELD, CROSSHAIR_SIZE_MAX, CROSSHAIR_SIZE_MIN, CROSSHAIR_SIZE_SETTING, DEFAULT_RECOVERY_SECONDS, DXF_VERSION_CHOICES, DXF_VERSION_SETTING, FONTS_DIR_OVERRIDE_FIELD, FONTS_DIR_SETTING, GPU_BUDGET_PERCENT_MAX, GPU_BUDGET_PERCENT_MIN, GPU_BUDGET_PERCENT_SETTING, GPU_BUDGET_RANGE, GPU_STORAGE_DISABLED_SETTING, GRID_SETTING, GRIP_OBJ_LIMIT_MAX, GRIP_OBJ_LIMIT_MIN, GRIP_OBJ_LIMIT_SETTING, GRIP_SIZE_MAX, GRIP_SIZE_MIN, GRIP_SIZE_SETTING, HOVER_PREVIEW_SETTING, IMPORT_MAX_MESH_EDGES_SETTING, LEFT_DRAG_PANS_SETTING, MSAA_MODE_CHOICES, MSAA_MODE_SETTING, NAVBAR_VISIBLE_SETTING, ORBIT_POLE_MODE_CHOICES, ORBIT_POLE_MODE_SETTING, ORBIT_SENSITIVITY_MAX, ORBIT_SENSITIVITY_MIN, ORBIT_SENSITIVITY_SETTING, PDF_INCLUDE_LAYERS_SETTING, PICKBOX_SIZE_MAX, PICKBOX_SIZE_MIN, PICKBOX_SIZE_SETTING, PINCH_PAN_DEADZONE_MAX, PINCH_PAN_DEADZONE_MIN, PINCH_PAN_DEADZONE_SETTING, PINCH_SWITCH_CHANNEL_SETTING, PINCH_ZOOM_DEADZONE_MAX, PINCH_ZOOM_DEADZONE_MIN, PINCH_ZOOM_DEADZONE_SETTING, PLOT_FORMAT_CHOICES, PLOT_FORMAT_SETTING, RECOVERY_INTERVAL_SETTING, RECOVERY_SECONDS_MAX, REF_PATH_TYPE_CHOICES, REF_PATH_TYPE_SETTING, SELECTION_HIGHLIGHT_SETTING, SNAP_ENABLED_SETTING, SNAP_HINTS_SETTING, SNAP_SPACING_MAX, SNAP_SPACING_MIN, SNAP_SPACING_SETTING, THEME_SETTING, THEME_SETTING_CHOICES, VIEW_CUBE_IN_2D_SETTING, VIEW_CUBE_IN_3D_SETTING, WGPU_BACKEND_CHOICES, WGPU_BACKEND_SETTING, ZOOM_WHEEL_SETTING, gpuBudgetRange, isAcisVersion, isDxfVersion, isMsaaMode, isOrbitPoleMode, isPlotFormat, isRefPathType, isTheme, isWgpuBackend } from "./recovery-interval.ts";
import type { ConceptAcisVersion, ConceptDxfVersion, ConceptMsaaMode, ConceptOrbitPoleMode, ConceptPlotFormat, ConceptPreferencesSettings, ConceptRefPathType, ConceptTheme, ConceptWgpuBackend } from "./recovery-interval.ts";


/** One changed settings write, in the shape `cad_set_setting` accepts. */
export type ConceptPreferenceWrite =
  | {
    readonly field: typeof RECOVERY_INTERVAL_SETTING;
    readonly key: typeof RECOVERY_INTERVAL_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof ZOOM_WHEEL_SETTING;
    readonly key: typeof ZOOM_WHEEL_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof FORMAT_NOTICE_SETTING;
    readonly key: typeof FORMAT_NOTICE_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof SUPPORT_FILE_SEARCH_PATHS_KEY;
    readonly key: typeof SUPPORT_FILE_SEARCH_PATHS_KEY;
    readonly value: string[];
  }
  | {
    readonly field: typeof GRID_SETTING;
    readonly key: typeof GRID_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof AXES_SETTING;
    readonly key: typeof AXES_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof SELECTION_HIGHLIGHT_SETTING;
    readonly key: typeof SELECTION_HIGHLIGHT_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof SNAP_HINTS_SETTING;
    readonly key: typeof SNAP_HINTS_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof SNAP_ENABLED_SETTING;
    readonly key: typeof SNAP_ENABLED_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof HOVER_PREVIEW_SETTING;
    readonly key: typeof HOVER_PREVIEW_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof CROSSHAIR_SIZE_SETTING;
    readonly key: typeof CROSSHAIR_SIZE_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof PICKBOX_SIZE_SETTING;
    readonly key: typeof PICKBOX_SIZE_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof APERTURE_SIZE_SETTING;
    readonly key: typeof APERTURE_SIZE_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof GRIP_SIZE_SETTING;
    readonly key: typeof GRIP_SIZE_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof GRIP_OBJ_LIMIT_SETTING;
    readonly key: typeof GRIP_OBJ_LIMIT_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof SNAP_SPACING_SETTING;
    readonly key: typeof SNAP_SPACING_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof LEFT_DRAG_PANS_SETTING;
    readonly key: typeof LEFT_DRAG_PANS_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof ORBIT_SENSITIVITY_SETTING;
    readonly key: typeof ORBIT_SENSITIVITY_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof ORBIT_POLE_MODE_SETTING;
    readonly key: typeof ORBIT_POLE_MODE_SETTING;
    readonly value: ConceptOrbitPoleMode;
  }
  | {
    readonly field: typeof PINCH_PAN_DEADZONE_SETTING;
    readonly key: typeof PINCH_PAN_DEADZONE_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof PINCH_ZOOM_DEADZONE_SETTING;
    readonly key: typeof PINCH_ZOOM_DEADZONE_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof PINCH_SWITCH_CHANNEL_SETTING;
    readonly key: typeof PINCH_SWITCH_CHANNEL_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof NAVBAR_VISIBLE_SETTING;
    readonly key: typeof NAVBAR_VISIBLE_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof VIEW_CUBE_IN_2D_SETTING;
    readonly key: typeof VIEW_CUBE_IN_2D_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof VIEW_CUBE_IN_3D_SETTING;
    readonly key: typeof VIEW_CUBE_IN_3D_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof WGPU_BACKEND_SETTING;
    readonly key: typeof WGPU_BACKEND_SETTING;
    readonly value: ConceptWgpuBackend;
  }
  | {
    readonly field: typeof MSAA_MODE_SETTING;
    readonly key: typeof MSAA_MODE_SETTING;
    readonly value: ConceptMsaaMode;
  }
  | {
    readonly field: typeof GPU_STORAGE_DISABLED_SETTING;
    readonly key: typeof GPU_STORAGE_DISABLED_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof GPU_BUDGET_PERCENT_SETTING;
    readonly key: typeof GPU_BUDGET_PERCENT_SETTING;
    readonly value: number;
  }
  | {
    readonly field: typeof THEME_SETTING;
    readonly key: typeof THEME_SETTING;
    readonly value: ConceptTheme;
  }
  | {
    readonly field: typeof BACKGROUND_MODEL_SETTING;
    readonly key: typeof BACKGROUND_MODEL_SETTING;
    readonly value: string;
  }
  | {
    readonly field: typeof BACKGROUND_PAPER_SETTING;
    readonly key: typeof BACKGROUND_PAPER_SETTING;
    readonly value: string;
  }
  | {
    readonly field: typeof FONTS_DIR_SETTING;
    readonly key: typeof FONTS_DIR_SETTING;
    readonly value: string;
  }
  | {
    readonly field: typeof REF_PATH_TYPE_SETTING;
    readonly key: typeof REF_PATH_TYPE_SETTING;
    readonly value: ConceptRefPathType;
  }
  | {
    readonly field: typeof PLOT_FORMAT_SETTING;
    readonly key: typeof PLOT_FORMAT_SETTING;
    readonly value: ConceptPlotFormat;
  }
  | {
    readonly field: typeof DXF_VERSION_SETTING;
    readonly key: typeof DXF_VERSION_SETTING;
    readonly value: ConceptDxfVersion;
  }
  | {
    readonly field: typeof ACIS_VERSION_SETTING;
    readonly key: typeof ACIS_VERSION_SETTING;
    readonly value: ConceptAcisVersion;
  }
  | {
    readonly field: typeof PDF_INCLUDE_LAYERS_SETTING;
    readonly key: typeof PDF_INCLUDE_LAYERS_SETTING;
    readonly value: boolean;
  }
  | {
    readonly field: typeof IMPORT_MAX_MESH_EDGES_SETTING;
    readonly key: typeof IMPORT_MAX_MESH_EDGES_SETTING;
    readonly value: number;
  };

/** The staged edits of one window session. */
export interface ConceptPreferencesDraft {
  readonly largeToolIcons: boolean;
  /** Exact seconds text, or `null` when the host did not report the key. */
  readonly recoverySecondsText: string | null;
  readonly zoomWheel: boolean | null;
  readonly formatNoticeEnabled: boolean | null;
  readonly supportPaths: readonly string[] | null;
  /** Staged grid checkbox, or `null` when the host did not report the key. */
  readonly grid: boolean | null;
  /** Staged axes checkbox, or `null` when the host did not report the key. */
  readonly axes: boolean | null;
  /** Staged selection-highlight checkbox, or `null` when not reported. */
  readonly selectionHighlight: boolean | null;
  /** Staged snap-hints checkbox, or `null` when not reported. */
  readonly snapHints: boolean | null;
  /** Staged snap-enabled checkbox, or `null` when not reported. */
  readonly snapEnabled: boolean | null;
  /** Staged hover-preview checkbox, or `null` when not reported. */
  readonly hoverPreview: boolean | null;
  /** Exact percent text, or `null` when the host did not report the key. */
  readonly crosshairSizeText: string | null;
  /** Exact pixel text, or `null` when the host did not report the key. */
  readonly pickboxSizeText: string | null;
  /** Exact aperture pixel text, or `null` when not reported. */
  readonly apertureSizeText: string | null;
  /** Exact grip pixel text, or `null` when not reported. */
  readonly gripSizeText: string | null;
  /** Exact grip limit text, or `null` when not reported. */
  readonly gripObjLimitText: string | null;
  /** Exact snap spacing text, or `null` when not reported. */
  readonly snapSpacingText: string | null;
  /** Staged left-drag-pans checkbox, or `null` when not reported. */
  readonly leftDragPans: boolean | null;
  /** Exact orbit sensitivity percent text, or `null` when not reported. */
  readonly orbitSensitivityText: string | null;
  /** Staged orbit pole-behaviour token, or `null` when not reported. */
  readonly orbitPoleMode: ConceptOrbitPoleMode | null;
  /** Exact two-finger pan deadzone text, or `null` when not reported. */
  readonly pinchPanDeadzoneText: string | null;
  /** Exact two-finger zoom deadzone text, or `null` when not reported. */
  readonly pinchZoomDeadzoneText: string | null;
  /** Staged pinch switch-channel checkbox, or `null` when not reported. */
  readonly pinchSwitchChannel: boolean | null;
  /** Staged navigation-bar checkbox, or `null` when not reported. */
  readonly navbarVisible: boolean | null;
  /** Staged 2D ViewCube checkbox, or `null` when not reported. */
  readonly viewCubeIn2d: boolean | null;
  /** Staged 3D ViewCube checkbox, or `null` when not reported. */
  readonly viewCubeIn3d: boolean | null;
  /** Staged graphics backend token, or `null` when not reported. */
  readonly wgpuBackend: ConceptWgpuBackend | null;
  /** Staged anti-aliasing token, or `null` when not reported. */
  readonly msaaMode: ConceptMsaaMode | null;
  /** Staged GPU-storage opt-out, or `null` when not reported. */
  readonly gpuStorageDisabled: boolean | null;
  /** Exact GPU memory budget text, or `null` when not reported. */
  readonly gpuBudgetPercentText: string | null;
  /** Staged interface-theme token, or `null` when not reported. */
  readonly theme: ConceptTheme | null;
  /** Staged model-background hex text, or `null` when not reported. */
  readonly backgroundModelText: string | null;
  /** Staged paper-background hex text, or `null` when not reported. */
  readonly backgroundPaperText: string | null;
  /** Staged saved fonts override (`''` clears), or `null` when unavailable. */
  readonly fontsDirOverride: string | null;
  /** Effective fonts directory for display, from the last real snapshot. */
  readonly fontsDirEffective: string | null;
  /** Host verdict for the missing-directory warning. */
  readonly fontsDirMissing: boolean;
  /** Staged reference-path token, or `null` when not reported. */
  readonly refPathType: ConceptRefPathType | null;
  /** Staged plot-format token, or `null` when not reported. */
  readonly plotFormat: ConceptPlotFormat | null;
  /** Staged DXF-version token, or `null` when not reported. */
  readonly dxfVersion: ConceptDxfVersion | null;
  /** Staged ACIS-version token, or `null` when not reported. */
  readonly acisVersion: ConceptAcisVersion | null;
  /** Staged PDF layer-information checkbox, or `null` when not reported. */
  readonly pdfIncludeLayers: boolean | null;
  /** Exact import edge-segment budget text, or `null` when not reported. */
  readonly importMaxMeshEdgesText: string | null;
}

/** The writes a draft implies, plus a local validation error if one exists. */
export interface ConceptPreferencesPlan {
  readonly writes: readonly ConceptPreferenceWrite[];
  readonly error:
    | 'invalid_recovery_seconds'
    | 'invalid_crosshair_size'
    | 'invalid_pickbox_size'
    | 'invalid_aperture_size'
    | 'invalid_grip_size'
    | 'invalid_grip_obj_limit'
    | 'invalid_snap_spacing'
    | 'invalid_orbit_sensitivity'
    | 'invalid_pinch_pan_deadzone'
    | 'invalid_pinch_zoom_deadzone'
    | 'invalid_gpu_budget_percent'
    | 'invalid_import_max_mesh_edges'
    | 'invalid_background_model'
    | 'invalid_background_paper'
    | null;
}

/** The result of staging one path add. */
export interface ConceptPreferencesPathAddResult {
  readonly draft: ConceptPreferencesDraft;
  readonly error: string | null;
}

/** The settings fields kept across a Workspace reset. */
export interface ConceptPreferencesStagedSettings {
  readonly recoverySecondsText: string | null;
  readonly zoomWheel: boolean | null;
  readonly formatNoticeEnabled: boolean | null;
  readonly supportPaths: readonly string[] | null;
  readonly grid: boolean | null;
  readonly axes: boolean | null;
  readonly selectionHighlight: boolean | null;
  readonly snapHints: boolean | null;
  readonly snapEnabled: boolean | null;
  readonly hoverPreview: boolean | null;
  readonly crosshairSizeText: string | null;
  readonly pickboxSizeText: string | null;
  readonly apertureSizeText: string | null;
  readonly gripSizeText: string | null;
  readonly gripObjLimitText: string | null;
  readonly snapSpacingText: string | null;
  readonly leftDragPans: boolean | null;
  readonly orbitSensitivityText: string | null;
  readonly orbitPoleMode: ConceptOrbitPoleMode | null;
  readonly pinchPanDeadzoneText: string | null;
  readonly pinchZoomDeadzoneText: string | null;
  readonly pinchSwitchChannel: boolean | null;
  readonly navbarVisible: boolean | null;
  readonly viewCubeIn2d: boolean | null;
  readonly viewCubeIn3d: boolean | null;
  readonly wgpuBackend: ConceptWgpuBackend | null;
  readonly msaaMode: ConceptMsaaMode | null;
  readonly gpuStorageDisabled: boolean | null;
  readonly gpuBudgetPercentText: string | null;
  readonly theme: ConceptTheme | null;
  readonly backgroundModelText: string | null;
  readonly backgroundPaperText: string | null;
  readonly fontsDirOverride: string | null;
  readonly fontsDirEffective: string | null;
  readonly fontsDirMissing: boolean;
  readonly refPathType: ConceptRefPathType | null;
  readonly plotFormat: ConceptPlotFormat | null;
  readonly dxfVersion: ConceptDxfVersion | null;
  readonly acisVersion: ConceptAcisVersion | null;
  readonly pdfIncludeLayers: boolean | null;
  readonly importMaxMeshEdgesText: string | null;
}

/** Parse an exact whole-second interval in the host's 0..3600 range. */
export function parseRecoverySeconds(text: string): number | null {
  const trimmed = text.trim();
  if (!/^\d+$/.test(trimmed)) return null;
  const seconds = Number(trimmed);
  if (!Number.isSafeInteger(seconds)) return null;
  if (seconds < 0 || seconds > RECOVERY_SECONDS_MAX) return null;
  return seconds;
}

export function settingsRecoverySeconds(value: unknown): number | null {
  if (typeof value === 'number') {
    if (!Number.isInteger(value) || value < 0 || value > RECOVERY_SECONDS_MAX) return null;
    return value;
  }
  if (typeof value === 'string') return parseRecoverySeconds(value);
  return null;
}

function parseBoundedIntegerText(
  text: string,
  min: number,
  max: number,
): number | null {
  const trimmed = text.trim();
  if (!/^\d+$/.test(trimmed)) return null;
  const value = Number(trimmed);
  if (!Number.isSafeInteger(value)) return null;
  if (value < min || value > max) return null;
  return value;
}

/** Parse the crosshair size text as a whole percent in 1..100. */
export function parseCrosshairSize(text: string): number | null {
  return parseBoundedIntegerText(text, CROSSHAIR_SIZE_MIN, CROSSHAIR_SIZE_MAX);
}

/** Parse the pickbox size text as whole pixels in 1..50. */
export function parsePickboxSize(text: string): number | null {
  return parseBoundedIntegerText(text, PICKBOX_SIZE_MIN, PICKBOX_SIZE_MAX);
}

/** Parse the aperture box text as whole pixels in 1..50. */
export function parseApertureSize(text: string): number | null {
  return parseBoundedIntegerText(text, APERTURE_SIZE_MIN, APERTURE_SIZE_MAX);
}

/** Parse the grip square text as whole pixels in 1..255. */
export function parseGripSize(text: string): number | null {
  return parseBoundedIntegerText(text, GRIP_SIZE_MIN, GRIP_SIZE_MAX);
}

/** Parse the grip display limit as whole objects in 0..32767. */
export function parseGripObjLimit(text: string): number | null {
  return parseBoundedIntegerText(text, GRIP_OBJ_LIMIT_MIN, GRIP_OBJ_LIMIT_MAX);
}

/** Parse the GPU memory budget text as a whole percent in 10..80. */
export function parseGpuBudgetPercent(text: string): number | null {
  const value = parseIntegerText(text);
  if (value === null) return null;
  return value >= GPU_BUDGET_PERCENT_MIN && value <= GPU_BUDGET_PERCENT_MAX ? value : null;
}

/** Parse the snap spacing text as a finite positive drawing-unit spacing. */
export function parseSnapSpacing(text: string): number | null {
  return parseRealText(text, { min: SNAP_SPACING_MIN, max: SNAP_SPACING_MAX });
}

/** Read a strictly finite positive snap spacing within the field bounds. */
export function settingsSnapSpacing(value: unknown): number | null {
  if (typeof value !== 'number') return null;
  if (!Number.isFinite(value) || value <= 0 || value > SNAP_SPACING_MAX) return null;
  return value;
}

/** Parse the orbit sensitivity text as a finite 25..200 percent rate. */
export function parseOrbitSensitivity(text: string): number | null {
  return parseRealText(text, { min: ORBIT_SENSITIVITY_MIN, max: ORBIT_SENSITIVITY_MAX });
}

/** Read a strictly finite orbit sensitivity rate within the field bounds. */
export function settingsOrbitSensitivity(value: unknown): number | null {
  if (typeof value !== 'number') return null;
  if (!Number.isFinite(value) || value < ORBIT_SENSITIVITY_MIN || value > ORBIT_SENSITIVITY_MAX) {
    return null;
  }
  return value;
}

/** Parse the two-finger pan deadzone text as whole pixels in 2..48. */
export function parsePinchPanDeadzone(text: string): number | null {
  return parseBoundedIntegerText(text, PINCH_PAN_DEADZONE_MIN, PINCH_PAN_DEADZONE_MAX);
}

/** Parse the two-finger zoom deadzone text as whole pixels in 2..48. */
export function parsePinchZoomDeadzone(text: string): number | null {
  return parseBoundedIntegerText(text, PINCH_ZOOM_DEADZONE_MIN, PINCH_ZOOM_DEADZONE_MAX);
}

/** Format an optional numeric setting as exact text without inventing a default. */
export function optionalNumberText(value: number | null | undefined): string | null {
  return value === null || value === undefined ? null : String(value);
}

export function settingsBoundedInteger(
  value: unknown,
  min: number,
  max: number,
): number | null {
  if (typeof value !== 'number') return null;
  if (!Number.isInteger(value) || value < min || value > max) return null;
  return value;
}

export function frozenSupportPaths(
  paths: readonly string[] | null | undefined,
): readonly string[] | null {
  if (paths === null || paths === undefined) return null;
  return Object.freeze([...paths]);
}
export { parseBoundedIntegerText };
