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
// The recovery interval is shown in exact seconds because the host key is a
// whole-second value in 0..3600. Showing whole minutes would round a stored
// value such as 90 seconds; exact seconds keeps the displayed value and the
// persisted value identical.
//
// The Drawing page edits three real drawing-aid settings: `grid` (boolean),
// `crosshairSize` (whole percent, 1..100) and `pickboxSize` (whole pixels,
// 1..50). `cad_settings` reports the crosshair value under the read field
// `crosshairPercent`, while `cad_set_setting` accepts it under the write key
// `crosshairSize`; the draft stores the text the user sees and the plan writes
// the write keys only.
//
// The Workspace page also edits three real root navigation booleans:
// `navbarVisible`, `viewCubeIn2d` and `viewCubeIn3d`. The `cad_settings`
// snapshot reports those same camelCase keys; the page never touches the
// derived ViewCube display bitmask directly. They are staged in this draft
// like the other settings and Reset Workspace leaves them untouched.
//
// The Graphics page edits one real root setting: `wgpu_backend` (both the
// snapshot field and the write key, never camelCased). The Options table owns
// the closed token list (`auto`, `vulkan`, `dx12`); a missing or unknown value
// stays `null` and is never folded back onto `auto`. The host applies the
// choice when it builds the next presenter, so the page states that the change
// takes effect on the next start.
//
// The Files page edits the saved fonts directory (`fontsDirOverride` in the
// snapshot, written through the `fontsDir` key). An absent override is the
// documented "nothing saved" value (`''`) when the host names a local fonts
// directory; a carrier without one leaves the draft `null` so the row stays
// disabled. The effective directory (`fontsDir`) and the host's own
// `fontsDirMissing` verdict travel with the draft only for display.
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
  supportPathsPayload,
} from '../../options/options-files.ts';
import { fontsDirKnown, fontsDirMissing } from '../../options/fonts-dir.ts';
import { addConceptSupportPath, supportPathsSettingFrom } from './preferences-files.ts';
import {
  CROSSHAIR_PERCENT_FIELD,
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  CROSSHAIR_SIZE_SETTING,
  DEFAULT_RECOVERY_SECONDS,
  FONTS_DIR_OVERRIDE_FIELD,
  FONTS_DIR_SETTING,
  GRID_SETTING,
  MSAA_MODE_CHOICES,
  MSAA_MODE_SETTING,
  NAVBAR_VISIBLE_SETTING,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  PICKBOX_SIZE_SETTING,
  RECOVERY_INTERVAL_SETTING,
  RECOVERY_SECONDS_MAX,
  VIEW_CUBE_IN_2D_SETTING,
  VIEW_CUBE_IN_3D_SETTING,
  WGPU_BACKEND_SETTING,
  ZOOM_WHEEL_SETTING,
  frozenSupportPaths,
  isMsaaMode,
  isWgpuBackend,
  optionalSupportPathsEqual,
  parseCrosshairSize,
  parsePickboxSize,
  parseRecoverySeconds,
  settingsBoundedInteger,
  settingsRecoverySeconds,
} from './preferences-draft-defaults.ts';
import type {
  ConceptMsaaMode,
  ConceptPreferenceWrite,
  ConceptPreferencesDraft,
  ConceptPreferencesPathAddResult,
  ConceptPreferencesPlan,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
  ConceptWgpuBackend,
} from './preferences-draft-defaults.ts';

export { FORMAT_NOTICE_SETTING };
export { SUPPORT_FILE_SEARCH_PATHS_KEY };

export {
  CROSSHAIR_PERCENT_FIELD,
  CROSSHAIR_SIZE_MAX,
  CROSSHAIR_SIZE_MIN,
  CROSSHAIR_SIZE_SETTING,
  DEFAULT_RECOVERY_SECONDS,
  FONTS_DIR_OVERRIDE_FIELD,
  FONTS_DIR_SETTING,
  GRID_SETTING,
  MSAA_MODE_CHOICES,
  MSAA_MODE_SETTING,
  NAVBAR_VISIBLE_SETTING,
  PICKBOX_SIZE_MAX,
  PICKBOX_SIZE_MIN,
  PICKBOX_SIZE_SETTING,
  RECOVERY_INTERVAL_SETTING,
  RECOVERY_SECONDS_MAX,
  VIEW_CUBE_IN_2D_SETTING,
  VIEW_CUBE_IN_3D_SETTING,
  WGPU_BACKEND_CHOICES,
  WGPU_BACKEND_SETTING,
  ZOOM_WHEEL_SETTING,
  isMsaaMode,
  isWgpuBackend,
  parseCrosshairSize,
  parsePickboxSize,
  parseRecoverySeconds,
} from './preferences-draft-defaults.ts';
export type {
  ConceptMsaaMode,
  ConceptPreferenceWrite,
  ConceptPreferencesDraft,
  ConceptPreferencesPathAddResult,
  ConceptPreferencesPlan,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
  ConceptWgpuBackend,
} from './preferences-draft-defaults.ts';

/** Map the `cad_settings` snapshot to the real keys this window owns. */
export function conceptPreferencesSettingsFrom(
  snapshot: SettingsSnapshot | null | undefined,
): ConceptPreferencesSettings {
  const recoverySeconds = settingsRecoverySeconds(snapshot?.[RECOVERY_INTERVAL_SETTING]);
  const zoom = snapshot?.[ZOOM_WHEEL_SETTING];
  const notice = snapshot?.[FORMAT_NOTICE_SETTING];
  const grid = snapshot?.[GRID_SETTING];
  const crosshair = snapshot?.[CROSSHAIR_PERCENT_FIELD];
  const pickbox = snapshot?.[PICKBOX_SIZE_SETTING];
  const navbar = snapshot?.[NAVBAR_VISIBLE_SETTING];
  const viewCubeIn2d = snapshot?.[VIEW_CUBE_IN_2D_SETTING];
  const viewCubeIn3d = snapshot?.[VIEW_CUBE_IN_3D_SETTING];
  const wgpuBackend = snapshot?.[WGPU_BACKEND_SETTING];
  const msaaMode = snapshot?.[MSAA_MODE_SETTING];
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
    crosshairSize: settingsBoundedInteger(
      crosshair,
      CROSSHAIR_SIZE_MIN,
      CROSSHAIR_SIZE_MAX,
    ),
    pickboxSize: settingsBoundedInteger(pickbox, PICKBOX_SIZE_MIN, PICKBOX_SIZE_MAX),
    navbarVisible: typeof navbar === 'boolean' ? navbar : null,
    viewCubeIn2d: typeof viewCubeIn2d === 'boolean' ? viewCubeIn2d : null,
    viewCubeIn3d: typeof viewCubeIn3d === 'boolean' ? viewCubeIn3d : null,
    wgpuBackend: isWgpuBackend(wgpuBackend) ? wgpuBackend : null,
    msaaMode: isMsaaMode(msaaMode) ? msaaMode : null,
    fontsDir,
    fontsDirOverride,
    fontsDirMissing: fontsDirMissing(snapshot),
  });
}

function draftFontsDirOverride(settings: ConceptPreferencesSettings): string | null {
  if (!fontsDirKnown({ fontsDir: settings.fontsDir })) return null;
  const saved = settings.fontsDirOverride;
  return typeof saved === 'string' ? saved.trim() : '';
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
    crosshairSizeText: settings.crosshairSize === null || settings.crosshairSize === undefined
      ? null
      : String(settings.crosshairSize),
    pickboxSizeText: settings.pickboxSize === null || settings.pickboxSize === undefined
      ? null
      : String(settings.pickboxSize),
    navbarVisible: settings.navbarVisible ?? null,
    viewCubeIn2d: settings.viewCubeIn2d ?? null,
    viewCubeIn3d: settings.viewCubeIn3d ?? null,
    wgpuBackend: settings.wgpuBackend ?? null,
    msaaMode: settings.msaaMode ?? null,
    fontsDirOverride: draftFontsDirOverride(settings),
    fontsDirEffective: draftFontsDirEffective(settings),
    fontsDirMissing: settings.fontsDirMissing === true,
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
  const wgpuBackend = settings.wgpuBackend ?? null;
  const msaaMode = settings.msaaMode ?? null;
  const fontsDirOverride = draftFontsDirOverride(settings);
  const fontsDirEffective = draftFontsDirEffective(settings);
  const fontsDirMissing = settings.fontsDirMissing === true;
  if (
    draft.recoverySecondsText === recoverySecondsText
    && draft.zoomWheel === settings.zoomWheel
    && draft.formatNoticeEnabled === settings.formatNoticeEnabled
    && optionalSupportPathsEqual(draft.supportPaths, settings.supportPaths)
    && draft.grid === grid
    && draft.crosshairSizeText === crosshairSizeText
    && draft.pickboxSizeText === pickboxSizeText
    && draft.navbarVisible === settings.navbarVisible
    && draft.viewCubeIn2d === settings.viewCubeIn2d
    && draft.viewCubeIn3d === settings.viewCubeIn3d
    && draft.wgpuBackend === wgpuBackend
    && draft.msaaMode === msaaMode
    && draft.fontsDirOverride === fontsDirOverride
    && draft.fontsDirEffective === fontsDirEffective
    && draft.fontsDirMissing === fontsDirMissing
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
    crosshairSizeText,
    pickboxSizeText,
    navbarVisible: settings.navbarVisible,
    viewCubeIn2d: settings.viewCubeIn2d,
    viewCubeIn3d: settings.viewCubeIn3d,
    wgpuBackend,
    msaaMode,
    fontsDirOverride,
    fontsDirEffective,
    fontsDirMissing,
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
  if (seconds !== null) return seconds > 0;
  return text.trim() !== '';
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
export function withConceptPreferencesWgpuBackend(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.wgpuBackend === null || !isWgpuBackend(value)) return draft;
  if (draft.wgpuBackend === value) return draft;
  return Object.freeze({ ...draft, wgpuBackend: value });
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
  return { writes, error: null };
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
    crosshairSizeText: keep.crosshairSizeText ?? null,
    pickboxSizeText: keep.pickboxSizeText ?? null,
    navbarVisible: keep.navbarVisible ?? null,
    viewCubeIn2d: keep.viewCubeIn2d ?? null,
    viewCubeIn3d: keep.viewCubeIn3d ?? null,
    wgpuBackend: keep.wgpuBackend ?? null,
    msaaMode: keep.msaaMode ?? null,
    fontsDirOverride: keep.fontsDirOverride ?? null,
    fontsDirEffective: keep.fontsDirEffective ?? null,
    fontsDirMissing: keep.fontsDirMissing ?? false,
  });
}
