// The Preferences window's changed-settings write plan.
//
// The window stages a copy of the real settings and OK writes only the keys
// that differ from the baseline, in this module's fixed order. The draft
// handlers stay in `preferences-draft.ts`; this module imports only the
// settings vocabulary and the Options key/field helpers, so it never reaches
// the shell, the host, the UI layers or browser storage.
import { FORMAT_NOTICE_SETTING } from '../../cad/format-notice-setting.ts';
import {
  SUPPORT_FILE_SEARCH_PATHS_KEY,
  sameSupportPaths,
  supportPathsPayload,
} from '../../options/options-files.ts';
import {
  APERTURE_SIZE_SETTING,
  AXES_SETTING,
  CROSSHAIR_SIZE_SETTING,
  FONTS_DIR_SETTING,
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
  VIEW_CUBE_IN_2D_SETTING,
  VIEW_CUBE_IN_3D_SETTING,
  WGPU_BACKEND_SETTING,
  ZOOM_WHEEL_SETTING,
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
  themePreferenceWrite,
} from './preferences-draft-defaults.ts';
import type {
  ConceptPreferenceWrite,
  ConceptPreferencesDraft,
  ConceptPreferencesPlan,
  ConceptPreferencesSettings,
} from './preferences-draft-defaults.ts';
import { backgroundPreferenceWrites } from './preferences-draft-background.ts';
import { gpuPreferenceWrites } from './preferences-draft-gpu.ts';
import { exportDefaultsPreferenceWrites } from './preferences-draft-export-defaults.ts';
import { ioPreferenceWrites } from './preferences-draft-io-defaults.ts';

/**
 * The changed real settings writes in commit order.
 *
 * A value equal to the baseline is skipped; an unavailable key is never
 * written; an unreadable recovery text reports a local error so the caller can
 * keep the dialog open without sending any write. The path list is one write
 * of the whole ordered array.
 */
export function conceptPreferencesWrites(
  draft: ConceptPreferencesDraft,
  baseline: ConceptPreferencesSettings,
): ConceptPreferencesPlan {
  const writes: ConceptPreferenceWrite[] = [];
  if (baseline.recoverySeconds !== null && draft.recoverySecondsText !== null) {
    const seconds = parseRecoverySeconds(draft.recoverySecondsText);
    if (seconds === null) return { writes: [], error: 'invalid_recovery_seconds' };
    if (seconds !== baseline.recoverySeconds) {
      writes.push({
        field: RECOVERY_INTERVAL_SETTING,
        key: RECOVERY_INTERVAL_SETTING,
        value: seconds,
      });
    }
  }
  if (
    baseline.zoomWheel !== null
    && draft.zoomWheel !== null
    && draft.zoomWheel !== baseline.zoomWheel
  ) {
    writes.push({ field: ZOOM_WHEEL_SETTING, key: ZOOM_WHEEL_SETTING, value: draft.zoomWheel });
  }
  if (
    baseline.formatNoticeEnabled !== null
    && draft.formatNoticeEnabled !== null
    && draft.formatNoticeEnabled !== baseline.formatNoticeEnabled
  ) {
    writes.push({
      field: FORMAT_NOTICE_SETTING,
      key: FORMAT_NOTICE_SETTING,
      value: draft.formatNoticeEnabled,
    });
  }
  if (
    baseline.supportPaths !== null
    && draft.supportPaths !== null
    && !sameSupportPaths(draft.supportPaths, baseline.supportPaths)
  ) {
    writes.push({
      field: SUPPORT_FILE_SEARCH_PATHS_KEY,
      key: SUPPORT_FILE_SEARCH_PATHS_KEY,
      value: supportPathsPayload(draft.supportPaths),
    });
  }
  if (
    baseline.fontsDir !== null
    && baseline.fontsDir !== undefined
    && draft.fontsDirOverride !== null
  ) {
    const fontsDirOverride = draft.fontsDirOverride.trim();
    const baselineOverride = (baseline.fontsDirOverride ?? '').trim();
    if (fontsDirOverride !== baselineOverride) {
      writes.push({
        field: FONTS_DIR_SETTING,
        key: FONTS_DIR_SETTING,
        value: fontsDirOverride,
      });
    }
  }
  if (
    baseline.refPathType !== null
    && draft.refPathType !== null
    && draft.refPathType !== baseline.refPathType
  ) {
    writes.push({
      field: REF_PATH_TYPE_SETTING,
      key: REF_PATH_TYPE_SETTING,
      value: draft.refPathType,
    });
  }
  writes.push(...exportDefaultsPreferenceWrites(draft, baseline).writes);
  const io = ioPreferenceWrites(draft, baseline);
  if (io.error !== null) return { writes: [], error: io.error };
  writes.push(...io.writes);
  if (
    baseline.grid !== null
    && draft.grid !== null
    && draft.grid !== baseline.grid
  ) {
    writes.push({ field: GRID_SETTING, key: GRID_SETTING, value: draft.grid });
  }
  if (baseline.crosshairSize !== null && draft.crosshairSizeText !== null) {
    const crosshair = parseCrosshairSize(draft.crosshairSizeText);
    if (crosshair === null) return { writes: [], error: 'invalid_crosshair_size' };
    if (crosshair !== baseline.crosshairSize) {
      writes.push({
        field: CROSSHAIR_SIZE_SETTING,
        key: CROSSHAIR_SIZE_SETTING,
        value: crosshair,
      });
    }
  }
  if (baseline.pickboxSize !== null && draft.pickboxSizeText !== null) {
    const pickbox = parsePickboxSize(draft.pickboxSizeText);
    if (pickbox === null) return { writes: [], error: 'invalid_pickbox_size' };
    if (pickbox !== baseline.pickboxSize) {
      writes.push({
        field: PICKBOX_SIZE_SETTING,
        key: PICKBOX_SIZE_SETTING,
        value: pickbox,
      });
    }
  }
  if (
    baseline.navbarVisible !== null
    && draft.navbarVisible !== null
    && draft.navbarVisible !== baseline.navbarVisible
  ) {
    writes.push({
      field: NAVBAR_VISIBLE_SETTING,
      key: NAVBAR_VISIBLE_SETTING,
      value: draft.navbarVisible,
    });
  }
  if (
    baseline.viewCubeIn2d !== null
    && draft.viewCubeIn2d !== null
    && draft.viewCubeIn2d !== baseline.viewCubeIn2d
  ) {
    writes.push({
      field: VIEW_CUBE_IN_2D_SETTING,
      key: VIEW_CUBE_IN_2D_SETTING,
      value: draft.viewCubeIn2d,
    });
  }
  if (
    baseline.viewCubeIn3d !== null
    && draft.viewCubeIn3d !== null
    && draft.viewCubeIn3d !== baseline.viewCubeIn3d
  ) {
    writes.push({
      field: VIEW_CUBE_IN_3D_SETTING,
      key: VIEW_CUBE_IN_3D_SETTING,
      value: draft.viewCubeIn3d,
    });
  }
  if (
    baseline.wgpuBackend !== null
    && draft.wgpuBackend !== null
    && draft.wgpuBackend !== baseline.wgpuBackend
  ) {
    writes.push({
      field: WGPU_BACKEND_SETTING,
      key: WGPU_BACKEND_SETTING,
      value: draft.wgpuBackend,
    });
  }
  if (baseline.msaaMode !== null && draft.msaaMode !== null && draft.msaaMode !== baseline.msaaMode) {
    writes.push({
      field: MSAA_MODE_SETTING,
      key: MSAA_MODE_SETTING,
      value: draft.msaaMode,
    });
  }
  const gpuPlan = gpuPreferenceWrites(draft, baseline);
  if (gpuPlan.error !== null) return { writes: [], error: gpuPlan.error };
  writes.push(...gpuPlan.writes);
  const themeWrite = themePreferenceWrite(draft, baseline);
  if (themeWrite !== null) writes.push(themeWrite);
  if (baseline.axes !== null && draft.axes !== null && draft.axes !== baseline.axes) {
    writes.push({ field: AXES_SETTING, key: AXES_SETTING, value: draft.axes });
  }
  if (
    baseline.selectionHighlight !== null
    && draft.selectionHighlight !== null
    && draft.selectionHighlight !== baseline.selectionHighlight
  ) {
    writes.push({
      field: SELECTION_HIGHLIGHT_SETTING,
      key: SELECTION_HIGHLIGHT_SETTING,
      value: draft.selectionHighlight,
    });
  }
  if (
    baseline.snapHints !== null
    && draft.snapHints !== null
    && draft.snapHints !== baseline.snapHints
  ) {
    writes.push({ field: SNAP_HINTS_SETTING, key: SNAP_HINTS_SETTING, value: draft.snapHints });
  }
  if (
    baseline.snapEnabled !== null
    && draft.snapEnabled !== null
    && draft.snapEnabled !== baseline.snapEnabled
  ) {
    writes.push({
      field: SNAP_ENABLED_SETTING,
      key: SNAP_ENABLED_SETTING,
      value: draft.snapEnabled,
    });
  }
  if (
    baseline.hoverPreview !== null
    && draft.hoverPreview !== null
    && draft.hoverPreview !== baseline.hoverPreview
  ) {
    writes.push({
      field: HOVER_PREVIEW_SETTING,
      key: HOVER_PREVIEW_SETTING,
      value: draft.hoverPreview,
    });
  }
  if (baseline.apertureSize !== null && draft.apertureSizeText !== null) {
    const aperture = parseApertureSize(draft.apertureSizeText);
    if (aperture === null) return { writes: [], error: 'invalid_aperture_size' };
    if (aperture !== baseline.apertureSize) {
      writes.push({
        field: APERTURE_SIZE_SETTING,
        key: APERTURE_SIZE_SETTING,
        value: aperture,
      });
    }
  }
  if (baseline.gripSize !== null && draft.gripSizeText !== null) {
    const gripSize = parseGripSize(draft.gripSizeText);
    if (gripSize === null) return { writes: [], error: 'invalid_grip_size' };
    if (gripSize !== baseline.gripSize) {
      writes.push({
        field: GRIP_SIZE_SETTING,
        key: GRIP_SIZE_SETTING,
        value: gripSize,
      });
    }
  }
  if (baseline.gripObjLimit !== null && draft.gripObjLimitText !== null) {
    const gripLimit = parseGripObjLimit(draft.gripObjLimitText);
    if (gripLimit === null) return { writes: [], error: 'invalid_grip_obj_limit' };
    if (gripLimit !== baseline.gripObjLimit) {
      writes.push({
        field: GRIP_OBJ_LIMIT_SETTING,
        key: GRIP_OBJ_LIMIT_SETTING,
        value: gripLimit,
      });
    }
  }
  if (baseline.snapSpacing !== null && draft.snapSpacingText !== null) {
    const snapSpacing = parseSnapSpacing(draft.snapSpacingText);
    if (snapSpacing === null) return { writes: [], error: 'invalid_snap_spacing' };
    if (snapSpacing !== baseline.snapSpacing) {
      writes.push({
        field: SNAP_SPACING_SETTING,
        key: SNAP_SPACING_SETTING,
        value: snapSpacing,
      });
    }
  }
  if (
    baseline.leftDragPans !== null
    && draft.leftDragPans !== null
    && draft.leftDragPans !== baseline.leftDragPans
  ) {
    writes.push({
      field: LEFT_DRAG_PANS_SETTING,
      key: LEFT_DRAG_PANS_SETTING,
      value: draft.leftDragPans,
    });
  }
  if (baseline.orbitSensitivityPercent !== null && draft.orbitSensitivityText !== null) {
    const orbit = parseOrbitSensitivity(draft.orbitSensitivityText);
    if (orbit === null) return { writes: [], error: 'invalid_orbit_sensitivity' };
    if (orbit !== baseline.orbitSensitivityPercent) {
      writes.push({
        field: ORBIT_SENSITIVITY_SETTING,
        key: ORBIT_SENSITIVITY_SETTING,
        value: orbit,
      });
    }
  }
  if (
    baseline.orbitPoleMode !== null
    && draft.orbitPoleMode !== null
    && draft.orbitPoleMode !== baseline.orbitPoleMode
  ) {
    writes.push({
      field: ORBIT_POLE_MODE_SETTING,
      key: ORBIT_POLE_MODE_SETTING,
      value: draft.orbitPoleMode,
    });
  }
  if (baseline.pinchPanDeadzonePx !== null && draft.pinchPanDeadzoneText !== null) {
    const panDeadzone = parsePinchPanDeadzone(draft.pinchPanDeadzoneText);
    if (panDeadzone === null) return { writes: [], error: 'invalid_pinch_pan_deadzone' };
    if (panDeadzone !== baseline.pinchPanDeadzonePx) {
      writes.push({
        field: PINCH_PAN_DEADZONE_SETTING,
        key: PINCH_PAN_DEADZONE_SETTING,
        value: panDeadzone,
      });
    }
  }
  if (baseline.pinchZoomDeadzonePx !== null && draft.pinchZoomDeadzoneText !== null) {
    const zoomDeadzone = parsePinchZoomDeadzone(draft.pinchZoomDeadzoneText);
    if (zoomDeadzone === null) return { writes: [], error: 'invalid_pinch_zoom_deadzone' };
    if (zoomDeadzone !== baseline.pinchZoomDeadzonePx) {
      writes.push({
        field: PINCH_ZOOM_DEADZONE_SETTING,
        key: PINCH_ZOOM_DEADZONE_SETTING,
        value: zoomDeadzone,
      });
    }
  }
  if (
    baseline.pinchSwitchChannel !== null
    && draft.pinchSwitchChannel !== null
    && draft.pinchSwitchChannel !== baseline.pinchSwitchChannel
  ) {
    writes.push({
      field: PINCH_SWITCH_CHANNEL_SETTING,
      key: PINCH_SWITCH_CHANNEL_SETTING,
      value: draft.pinchSwitchChannel,
    });
  }
  // The background colours are written last, after the theme write above. The
  // host resets both backgrounds to the theme's colours when the theme changes,
  // so a later explicit background write wins and the read-back sees the
  // chosen colours; a theme-only change writes no background key and the
  // settled snapshot carries the host's reset values.
  const background = backgroundPreferenceWrites(draft, baseline);
  if (background.error !== null) return { writes: [], error: background.error };
  writes.push(...background.writes);
  return { writes, error: null };
}
