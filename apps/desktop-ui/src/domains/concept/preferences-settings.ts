// Read-back confirmation for the real Preferences settings, including the
// ordered `supportFileSearchPaths` list.
//
// `settleSettings` compares each entry through the Options field table; the
// search-path list is not an Options field, so the Preferences window confirms
// every changed key here with its own comparison. A queued write is reported as
// settled only after a fresh `cad_settings` read carries the exact value
// (order-sensitive for the path list), and a read failure or exhausted retry
// budget is never treated as success.
import { readSettings } from '../../options/options.ts';
import type { SettleOptions } from '../../options/options.ts';
import type { Invoke, SettingsSnapshot } from '../../options/options-draft.ts';
import { FORMAT_NOTICE_SETTING } from '../../cad/format-notice-setting.ts';
import {
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  sameSupportPaths,
} from '../../options/options-files.ts';
import {
  APERTURE_SIZE_SETTING,
  AXES_SETTING,
  BACKGROUND_MODEL_SETTING,
  BACKGROUND_PAPER_SETTING,
  CROSSHAIR_SIZE_SETTING,
  FONTS_DIR_OVERRIDE_FIELD,
  FONTS_DIR_SETTING,
  GPU_BUDGET_PERCENT_SETTING,
  GPU_STORAGE_DISABLED_SETTING,
  GRID_SETTING,
  GRIP_OBJ_LIMIT_SETTING,
  GRIP_SIZE_SETTING,
  HOVER_PREVIEW_SETTING,
  LEFT_DRAG_PANS_SETTING,
  MSAA_MODE_SETTING,
  NAVBAR_VISIBLE_SETTING,
  ORBIT_POLE_MODE_SETTING,
  ORBIT_SENSITIVITY_SETTING,
  PINCH_PAN_DEADZONE_SETTING,
  PINCH_SWITCH_CHANNEL_SETTING,
  PINCH_ZOOM_DEADZONE_SETTING,
  PICKBOX_SIZE_SETTING,
  RECOVERY_INTERVAL_SETTING,
  REF_PATH_TYPE_SETTING,
  SELECTION_HIGHLIGHT_SETTING,
  SNAP_SPACING_SETTING,
  SNAP_ENABLED_SETTING,
  SNAP_HINTS_SETTING,
  THEME_SETTING,
  VIEW_CUBE_IN_2D_SETTING,
  VIEW_CUBE_IN_3D_SETTING,
  WGPU_BACKEND_SETTING,
  ZOOM_WHEEL_SETTING,
  conceptPreferencesSettingsFrom,
} from './preferences-draft.ts';
import type { ConceptPreferenceWrite } from './preferences-draft.ts';
import { supportPathsSettingFrom } from './preferences-files.ts';
import { backgroundPreferenceWriteVisible } from './preferences-draft-background.ts';
import {
  ACIS_VERSION_SETTING,
  DXF_VERSION_SETTING,
  IMPORT_MAX_MESH_EDGES_SETTING,
  PDF_INCLUDE_LAYERS_SETTING,
  PLOT_FORMAT_SETTING,
} from './preferences-draft-defaults.ts';

/** The host's settled answer: the verified snapshot, or why there is none. */
export type ConceptPreferencesSettleResult =
  | { readonly kind: 'ok'; readonly settings: SettingsSnapshot }
  | { readonly kind: 'failed'; readonly error: string }
  | { readonly kind: 'stale'; readonly settings: SettingsSnapshot | null };

/** Whether one snapshot really carries the written value for one key. */
export function conceptPreferenceWriteVisible(
  settings: SettingsSnapshot | null | undefined,
  write: ConceptPreferenceWrite,
): boolean {
  const mapped = conceptPreferencesSettingsFrom(settings);
  switch (write.key) {
    case RECOVERY_INTERVAL_SETTING:
      return mapped.recoverySeconds === write.value;
    case ZOOM_WHEEL_SETTING:
      return mapped.zoomWheel === write.value;
    case FORMAT_NOTICE_SETTING: {
      const value = settings?.[FORMAT_NOTICE_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case SUPPORT_FILE_SEARCH_PATHS_KEY: {
      const actual = supportPathsSettingFrom(settings);
      return actual !== null && sameSupportPaths(actual, write.value);
    }
    case GRID_SETTING: {
      const value = settings?.[GRID_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case AXES_SETTING: {
      const value = settings?.[AXES_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case SELECTION_HIGHLIGHT_SETTING: {
      const value = settings?.[SELECTION_HIGHLIGHT_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case SNAP_HINTS_SETTING: {
      const value = settings?.[SNAP_HINTS_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case SNAP_ENABLED_SETTING: {
      const value = settings?.[SNAP_ENABLED_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case HOVER_PREVIEW_SETTING: {
      const value = settings?.[HOVER_PREVIEW_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case CROSSHAIR_SIZE_SETTING:
      return mapped.crosshairSize === write.value;
    case PICKBOX_SIZE_SETTING:
      return mapped.pickboxSize === write.value;
    case APERTURE_SIZE_SETTING:
      return mapped.apertureSize === write.value;
    case GRIP_SIZE_SETTING:
      return mapped.gripSize === write.value;
    case GRIP_OBJ_LIMIT_SETTING:
      return mapped.gripObjLimit === write.value;
    case SNAP_SPACING_SETTING:
      return mapped.snapSpacing === write.value;
    case LEFT_DRAG_PANS_SETTING: {
      const value = settings?.[LEFT_DRAG_PANS_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case ORBIT_SENSITIVITY_SETTING:
      return mapped.orbitSensitivityPercent === write.value;
    case ORBIT_POLE_MODE_SETTING: {
      const value = settings?.[ORBIT_POLE_MODE_SETTING];
      return typeof value === 'string' && value === write.value;
    }
    case PINCH_PAN_DEADZONE_SETTING:
      return mapped.pinchPanDeadzonePx === write.value;
    case PINCH_ZOOM_DEADZONE_SETTING:
      return mapped.pinchZoomDeadzonePx === write.value;
    case PINCH_SWITCH_CHANNEL_SETTING: {
      const value = settings?.[PINCH_SWITCH_CHANNEL_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case NAVBAR_VISIBLE_SETTING: {
      const value = settings?.[NAVBAR_VISIBLE_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case VIEW_CUBE_IN_2D_SETTING: {
      const value = settings?.[VIEW_CUBE_IN_2D_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case VIEW_CUBE_IN_3D_SETTING: {
      const value = settings?.[VIEW_CUBE_IN_3D_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case WGPU_BACKEND_SETTING: {
      const value = settings?.[WGPU_BACKEND_SETTING];
      return typeof value === 'string' && value === write.value;
    }
    case MSAA_MODE_SETTING: {
      const value = settings?.[MSAA_MODE_SETTING];
      return typeof value === 'string' && value === write.value;
    }
    case GPU_STORAGE_DISABLED_SETTING: {
      const value = settings?.[GPU_STORAGE_DISABLED_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case GPU_BUDGET_PERCENT_SETTING: {
      const value = settings?.[GPU_BUDGET_PERCENT_SETTING];
      return typeof value === 'number' && Number.isInteger(value) && value === write.value;
    }
    case THEME_SETTING: {
      const value = settings?.[THEME_SETTING];
      return typeof value === 'string' && value === write.value;
    }
    case BACKGROUND_MODEL_SETTING:
      return backgroundPreferenceWriteVisible(settings?.[BACKGROUND_MODEL_SETTING], write.value);
    case BACKGROUND_PAPER_SETTING:
      return backgroundPreferenceWriteVisible(settings?.[BACKGROUND_PAPER_SETTING], write.value);
    case FONTS_DIR_SETTING: {
      const actual = settings?.[FONTS_DIR_OVERRIDE_FIELD];
      const expected = write.value.trim();
      if (expected.length === 0) {
        return actual === undefined
          || actual === null
          || (typeof actual === 'string' && actual.trim().length === 0);
      }
      return typeof actual === 'string' && actual.trim() === expected;
    }
    case REF_PATH_TYPE_SETTING: {
      const value = settings?.[REF_PATH_TYPE_SETTING];
      return typeof value === 'string' && value === write.value;
    }
    case PLOT_FORMAT_SETTING: {
      const value = settings?.[PLOT_FORMAT_SETTING];
      return typeof value === 'string' && value === write.value;
    }
    case DXF_VERSION_SETTING: {
      const value = settings?.[DXF_VERSION_SETTING];
      return typeof value === 'string' && value === write.value;
    }
    case ACIS_VERSION_SETTING: {
      const value = settings?.[ACIS_VERSION_SETTING];
      return typeof value === 'string' && value === write.value;
    }
    case PDF_INCLUDE_LAYERS_SETTING: {
      const value = settings?.[PDF_INCLUDE_LAYERS_SETTING];
      return typeof value === 'boolean' && value === write.value;
    }
    case IMPORT_MAX_MESH_EDGES_SETTING: {
      const value = settings?.[IMPORT_MAX_MESH_EDGES_SETTING];
      return typeof value === 'number' && Number.isInteger(value) && value === write.value;
    }
    default:
      return false;
  }
}

const defaultSleep = (ms: number): Promise<void> =>
  new Promise(resolve => { setTimeout(resolve, ms); });

/**
 * Re-read `cad_settings` until every changed key matches its staged value.
 *
 * The retry budget and waiting state follow the shared options settle loop. A
 * failed read returns its real text; budget exhaustion returns `stale` with the
 * last snapshot so the caller keeps the dialog and the draft open.
 */
export async function settleConceptPreferencesSettings(
  invoke: Invoke,
  writes: readonly ConceptPreferenceWrite[],
  { attempts = 12, delayMs = 100, sleep = defaultSleep }: SettleOptions = {},
): Promise<ConceptPreferencesSettleResult> {
  const rounds = Math.max(1, attempts);
  let last: SettingsSnapshot | null = null;
  for (let round = 0; round < rounds; round += 1) {
    if (round > 0) await sleep(delayMs);
    const read = await readSettings(invoke);
    if (read.kind === 'failed') return { kind: 'failed', error: read.error };
    if (read.kind === 'waiting') continue;
    last = read.settings;
    if (writes.every(write => conceptPreferenceWriteVisible(read.settings, write))) {
      return { kind: 'ok', settings: read.settings };
    }
  }
  return { kind: 'stale', settings: last };
}
