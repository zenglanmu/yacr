// Split out of `preferences-draft-defaults.ts` (piece 2) to keep both files within the 500-line gate.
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
export { GPU_BUDGET_RANGE, gpuBudgetRange };
