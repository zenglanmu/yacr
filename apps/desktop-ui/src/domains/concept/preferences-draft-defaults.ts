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

/** The real settings keys this window reads and writes. */
export const RECOVERY_INTERVAL_SETTING = 'recoveryInterval';
export const ZOOM_WHEEL_SETTING = 'zoomWheel';
export const GRID_SETTING = 'grid';
export const AXES_SETTING = 'axes';
export const SELECTION_HIGHLIGHT_SETTING = 'selectionHighlight';
export const SNAP_HINTS_SETTING = 'snapHints';
export const SNAP_ENABLED_SETTING = 'snapEnabled';
export const HOVER_PREVIEW_SETTING = 'hoverPreview';
export const CROSSHAIR_SIZE_SETTING = 'crosshairSize';
export const PICKBOX_SIZE_SETTING = 'pickboxSize';
export const APERTURE_SIZE_SETTING = 'apertureSize';
export const GRIP_SIZE_SETTING = 'gripSize';
export const GRIP_OBJ_LIMIT_SETTING = 'gripObjLimit';
export const SNAP_SPACING_SETTING = 'snapSpacing';
export const LEFT_DRAG_PANS_SETTING = 'leftDragPans';
export const ORBIT_SENSITIVITY_SETTING = 'orbitSensitivityPercent';
export const ORBIT_POLE_MODE_SETTING = 'orbitPoleMode';
export const PINCH_PAN_DEADZONE_SETTING = 'pinchPanDeadzonePx';
export const PINCH_ZOOM_DEADZONE_SETTING = 'pinchZoomDeadzonePx';
export const PINCH_SWITCH_CHANNEL_SETTING = 'pinchSwitchChannel';
export const NAVBAR_VISIBLE_SETTING = 'navbarVisible';
export const VIEW_CUBE_IN_2D_SETTING = 'viewCubeIn2d';
export const VIEW_CUBE_IN_3D_SETTING = 'viewCubeIn3d';
export const WGPU_BACKEND_SETTING = 'wgpu_backend';
export const MSAA_MODE_SETTING = 'msaaMode';
export const GPU_STORAGE_DISABLED_SETTING = 'gpuStorageDisabled';
export const GPU_BUDGET_PERCENT_SETTING = 'gpuBudgetPercent';
export const THEME_SETTING = 'theme';
export const BACKGROUND_MODEL_SETTING = 'backgroundModel';
export const BACKGROUND_PAPER_SETTING = 'backgroundPaper';
export const FONTS_DIR_SETTING = 'fontsDir';
export const FONTS_DIR_OVERRIDE_FIELD = 'fontsDirOverride';
export const REF_PATH_TYPE_SETTING = 'refPathType';
export const PLOT_FORMAT_SETTING = 'plotFormat';
export const DXF_VERSION_SETTING = 'dxfVersion';
export const ACIS_VERSION_SETTING = 'acisVersion';
export const PDF_INCLUDE_LAYERS_SETTING = 'pdfIncludeLayers';
export const IMPORT_MAX_MESH_EDGES_SETTING = 'importMaxMeshEdges';

/** The three graphics-backend tokens the Options table and host share. */
export type ConceptWgpuBackend = 'auto' | 'vulkan' | 'dx12';

/** Whether a value is one of the real graphics-backend wire tokens. */
export function isWgpuBackend(value: unknown): value is ConceptWgpuBackend {
  return typeof value === 'string' && WGPU_BACKENDS.includes(value);
}

/** The selectable backend tokens in the Options table's order. */
export const WGPU_BACKEND_CHOICES: readonly ConceptWgpuBackend[] = Object.freeze(
  WGPU_BACKENDS.filter(isWgpuBackend),
);

/** The three anti-aliasing tokens the Options table and host share. */
export type ConceptMsaaMode = 'off' | '2x' | '4x';

/** Whether a value is one of the real anti-aliasing wire tokens. */
export function isMsaaMode(value: unknown): value is ConceptMsaaMode {
  return typeof value === 'string' && MSAA_MODES.includes(value);
}

/** The selectable anti-aliasing tokens in the Options table's order. */
export const MSAA_MODE_CHOICES: readonly ConceptMsaaMode[] = Object.freeze(
  MSAA_MODES.filter(isMsaaMode),
);

/** The two interface-theme tokens the Options table and host share. */
export type ConceptTheme = 'dark' | 'light';

/** Whether a value is one of the real interface-theme wire tokens. */
export function isTheme(value: unknown): value is ConceptTheme {
  return typeof value === 'string' && THEME_CHOICES.includes(value);
}

/** The selectable theme tokens in the Options table's order. */
export const THEME_SETTING_CHOICES: readonly ConceptTheme[] = Object.freeze(
  THEME_CHOICES.filter(isTheme),
);

/** The three reference-path tokens the host setting and the Files page share. */
export type ConceptRefPathType = 'full' | 'relative' | 'none';

/** Whether a value is one of the real reference-path wire tokens. */
export function isRefPathType(value: unknown): value is ConceptRefPathType {
  return value === 'full' || value === 'relative' || value === 'none';
}

/** The selectable reference-path tokens in the Files page's order. */
export const REF_PATH_TYPE_CHOICES: readonly ConceptRefPathType[] = Object.freeze([
  'full',
  'relative',
  'none',
]);

/** The two plot-format tokens the Options table and host share. */
export type ConceptPlotFormat = 'svg' | 'pdf';

/** Whether a value is one of the real plot-format wire tokens. */
export function isPlotFormat(value: unknown): value is ConceptPlotFormat {
  return typeof value === 'string' && PLOT_FORMATS.includes(value);
}

/** The selectable plot-format tokens in the Options table's order. */
export const PLOT_FORMAT_CHOICES: readonly ConceptPlotFormat[] = Object.freeze(
  PLOT_FORMATS.filter(isPlotFormat),
);

/** The three DXF-version tokens the Options table and host share. */
export type ConceptDxfVersion = '2010' | '2013' | '2018';

/** Whether a value is one of the real DXF-version wire tokens. */
export function isDxfVersion(value: unknown): value is ConceptDxfVersion {
  return typeof value === 'string' && DXF_VERSIONS.includes(value);
}

/** The selectable DXF-version tokens in the Options table's order. */
export const DXF_VERSION_CHOICES: readonly ConceptDxfVersion[] = Object.freeze(
  DXF_VERSIONS.filter(isDxfVersion),
);

/** The two ACIS-version tokens the Options table and host share. */
export type ConceptAcisVersion = '7.0' | '21.0';

/** Whether a value is one of the real ACIS-version wire tokens. */
export function isAcisVersion(value: unknown): value is ConceptAcisVersion {
  return typeof value === 'string' && ACIS_VERSIONS.includes(value);
}

/** The selectable ACIS-version tokens in the Options table's order. */
export const ACIS_VERSION_CHOICES: readonly ConceptAcisVersion[] = Object.freeze(
  ACIS_VERSIONS.filter(isAcisVersion),
);

/** The three orbit pole-behaviour tokens the Options table and host share. */
export type ConceptOrbitPoleMode = 'clamp' | 'free' | 'roll';

/** Whether a value is one of the real orbit pole-behaviour wire tokens. */
export function isOrbitPoleMode(value: unknown): value is ConceptOrbitPoleMode {
  return typeof value === 'string' && ORBIT_POLE_MODES.includes(value);
}

/** The selectable orbit pole-behaviour tokens in the Options table's order. */
export const ORBIT_POLE_MODE_CHOICES: readonly ConceptOrbitPoleMode[] = Object.freeze(
  ORBIT_POLE_MODES.filter(isOrbitPoleMode),
);

/** The read field `cad_settings` reports the crosshair size under. */
export const CROSSHAIR_PERCENT_FIELD = 'crosshairPercent';

function gpuBudgetRange(): { readonly min: number; readonly max: number } {
  const field = GPU_FIELDS.find(candidate => candidate.id === GPU_BUDGET_PERCENT_SETTING);
  if (!field || field.kind !== 'number') throw new Error('gpuBudgetPercent field is a number row');
  return { min: field.min, max: field.max };
}

const GPU_BUDGET_RANGE = gpuBudgetRange();

/** GPU memory budget in whole percent (the Options field's inclusive range). */
export const GPU_BUDGET_PERCENT_MIN = GPU_BUDGET_RANGE.min;
export const GPU_BUDGET_PERCENT_MAX = GPU_BUDGET_RANGE.max;

/** Recovery snapshot ceiling, in seconds (the host key's inclusive maximum). */
export const RECOVERY_SECONDS_MAX = 3600;

/** Crosshair span in whole percent (the Options field's inclusive range). */
export const CROSSHAIR_SIZE_MIN = 1;
export const CROSSHAIR_SIZE_MAX = 100;

/** Pickbox size in whole pixels (the Options field's inclusive range). */
export const PICKBOX_SIZE_MIN = 1;
export const PICKBOX_SIZE_MAX = 50;

/** Selection aperture box in whole pixels (the Options field's inclusive range). */
export const APERTURE_SIZE_MIN = 1;
export const APERTURE_SIZE_MAX = 50;

/** Grip square side in whole pixels (the Options field's inclusive range). */
export const GRIP_SIZE_MIN = 1;
export const GRIP_SIZE_MAX = 255;

/** Grip display limit in whole objects (0 means no limit). */
export const GRIP_OBJ_LIMIT_MIN = 0;
export const GRIP_OBJ_LIMIT_MAX = 32767;

/** Snap spacing in drawing units (finite and strictly positive, up to 1e6). */
export const SNAP_SPACING_MIN = Number.MIN_VALUE;
export const SNAP_SPACING_MAX = 1_000_000;

/** 3D orbit drag rate in percent (the Options field's closed f64 range). */
export const ORBIT_SENSITIVITY_MIN = 25;
export const ORBIT_SENSITIVITY_MAX = 200;

/** Two-finger pan deadzone in whole CSS pixels (2..48). */
export const PINCH_PAN_DEADZONE_MIN = 2;
export const PINCH_PAN_DEADZONE_MAX = 48;

/** Two-finger zoom deadzone in whole CSS pixels (2..48). */
export const PINCH_ZOOM_DEADZONE_MIN = 2;
export const PINCH_ZOOM_DEADZONE_MAX = 48;

/** The interval staged when auto-save is checked while it is currently off. */
export const DEFAULT_RECOVERY_SECONDS = 300;

/** The real settings values the window seeds from `cad_settings`. */
export interface ConceptPreferencesSettings {
  /** `recoveryInterval` in seconds, 0..3600, or `null` when not reported. */
  readonly recoverySeconds: number | null;
  /** `zoomWheel` as a boolean, or `null` when not reported. */
  readonly zoomWheel: boolean | null;
  /** `formatNoticeEnabled` as a boolean, or `null` when not reported. */
  readonly formatNoticeEnabled: boolean | null;
  /** `supportFileSearchPaths` in order, or `null` when not reported. */
  readonly supportPaths: readonly string[] | null;
  /** `grid` as a boolean, or `null` when not reported. */
  readonly grid: boolean | null;
  /** `axes` as a boolean, or `null` when not reported. */
  readonly axes: boolean | null;
  /** `selectionHighlight` as a boolean, or `null` when not reported. */
  readonly selectionHighlight: boolean | null;
  /** `snapHints` as a boolean, or `null` when not reported. */
  readonly snapHints: boolean | null;
  /** `snapEnabled` as a boolean, or `null` when not reported. */
  readonly snapEnabled: boolean | null;
  /** `hoverPreview` as a boolean, or `null` when not reported. */
  readonly hoverPreview: boolean | null;
  /** `crosshairPercent` as whole percent 1..100, or `null` when not reported. */
  readonly crosshairSize: number | null;
  /** `pickboxSize` as whole pixels 1..50, or `null` when not reported. */
  readonly pickboxSize: number | null;
  /** `apertureSize` as whole pixels 1..50, or `null` when not reported. */
  readonly apertureSize: number | null;
  /** `gripSize` as whole pixels 1..255, or `null` when not reported. */
  readonly gripSize: number | null;
  /** `gripObjLimit` as whole objects 0..32767, or `null` when not reported. */
  readonly gripObjLimit: number | null;
  /** `snapSpacing` as a finite positive spacing in drawing units, or `null`. */
  readonly snapSpacing: number | null;
  /** `leftDragPans` as a boolean, or `null` when not reported. */
  readonly leftDragPans: boolean | null;
  /** `orbitSensitivityPercent` as a finite 25..200 rate, or `null`. */
  readonly orbitSensitivityPercent: number | null;
  /** Root `orbitPoleMode` token, or `null` when missing or unrecognised. */
  readonly orbitPoleMode: ConceptOrbitPoleMode | null;
  /** `pinchPanDeadzonePx` as whole pixels 2..48, or `null`. */
  readonly pinchPanDeadzonePx: number | null;
  /** `pinchZoomDeadzonePx` as whole pixels 2..48, or `null`. */
  readonly pinchZoomDeadzonePx: number | null;
  /** `pinchSwitchChannel` as a boolean, or `null` when not reported. */
  readonly pinchSwitchChannel: boolean | null;
  /** Root `navbarVisible` boolean, or `null` when not reported. */
  readonly navbarVisible: boolean | null;
  /** Root `viewCubeIn2d` boolean, or `null` when not reported. */
  readonly viewCubeIn2d: boolean | null;
  /** Root `viewCubeIn3d` boolean, or `null` when not reported. */
  readonly viewCubeIn3d: boolean | null;
  /** Root `wgpu_backend` token, or `null` when missing or unrecognised. */
  readonly wgpuBackend: ConceptWgpuBackend | null;
  /** Root `msaaMode` token, or `null` when missing or unrecognised. */
  readonly msaaMode: ConceptMsaaMode | null;
  /** Root `gpuStorageDisabled` boolean, or `null` when not reported. */
  readonly gpuStorageDisabled: boolean | null;
  /** Root `gpuBudgetPercent` whole percent 10..80, or `null` when not reported. */
  readonly gpuBudgetPercent: number | null;
  /** Root `theme` token, or `null` when missing or unrecognised. */
  readonly theme: ConceptTheme | null;
  /** Root `backgroundModel` `#rrggbb` colour, or `null` when missing or invalid. */
  readonly backgroundModel: string | null;
  /** Root `backgroundPaper` `#rrggbb` colour, or `null` when missing or invalid. */
  readonly backgroundPaper: string | null;
  /** Effective fonts directory reported under `fontsDir`, or `null`. */
  readonly fontsDir: string | null;
  /** Saved fonts override reported under `fontsDirOverride`, or `null`. */
  readonly fontsDirOverride: string | null;
  /** Host verdict that the saved fonts choice no longer resolves. */
  readonly fontsDirMissing: boolean;
  /** Root `refPathType` token, or `null` when missing or unrecognised. */
  readonly refPathType: ConceptRefPathType | null;
  /** Root `plotFormat` token, or `null` when missing or unrecognised. */
  readonly plotFormat: ConceptPlotFormat | null;
  /** Root `dxfVersion` token, or `null` when missing or unrecognised. */
  readonly dxfVersion: ConceptDxfVersion | null;
  /** Root `acisVersion` token, or `null` when missing or unrecognised. */
  readonly acisVersion: ConceptAcisVersion | null;
  /** Root `pdfIncludeLayers` boolean, or `null` when not reported. */
  readonly pdfIncludeLayers: boolean | null;
  /** Root `importMaxMeshEdges` integer in the Options range, or `null`. */
  readonly importMaxMeshEdges: number | null;
}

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
