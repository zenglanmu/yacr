// Pointer and navigation draft helpers for Preferences > Drawing.
//
// Six real root settings (`leftDragPans`, `orbitSensitivityPercent`,
// `orbitPoleMode`, `pinchPanDeadzonePx`, `pinchZoomDeadzonePx` and
// `pinchSwitchChannel`) are read strictly from the `cad_settings` snapshot and
// staged as immutable draft fields. The keys, bounds, strict readers and text
// parsers live in
// `preferences-draft-defaults.ts`; this module owns the snapshot-to-settings
// mapping, the draft field helpers and the per-field staging transitions. It
// imports only the settings vocabulary types/helpers and never reaches the
// shell, the host, storage or the draft module.
import type { SettingsSnapshot } from '../../options/options.ts';
import {
  LEFT_DRAG_PANS_SETTING,
  ORBIT_POLE_MODE_SETTING,
  ORBIT_SENSITIVITY_SETTING,
  PINCH_PAN_DEADZONE_MAX,
  PINCH_PAN_DEADZONE_MIN,
  PINCH_PAN_DEADZONE_SETTING,
  PINCH_SWITCH_CHANNEL_SETTING,
  PINCH_ZOOM_DEADZONE_MAX,
  PINCH_ZOOM_DEADZONE_MIN,
  PINCH_ZOOM_DEADZONE_SETTING,
  optionalNumberText,
  isOrbitPoleMode,
  settingsBoundedInteger,
  settingsOrbitSensitivity,
} from './preferences-draft-defaults.ts';
import type {
  ConceptOrbitPoleMode,
  ConceptPreferencesDraft,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
} from './preferences-draft-defaults.ts';

/** The pointer/navigation values read, seeded and written by the window. */
export interface ConceptPreferencesPointerSettings {
  readonly leftDragPans: boolean | null;
  readonly orbitSensitivityPercent: number | null;
  readonly orbitPoleMode: ConceptOrbitPoleMode | null;
  readonly pinchPanDeadzonePx: number | null;
  readonly pinchZoomDeadzonePx: number | null;
  readonly pinchSwitchChannel: boolean | null;
}

/** The pointer/navigation fields staged in the window draft. */
export interface ConceptPreferencesPointerDraft {
  readonly leftDragPans: boolean | null;
  readonly orbitSensitivityText: string | null;
  readonly orbitPoleMode: ConceptOrbitPoleMode | null;
  readonly pinchPanDeadzoneText: string | null;
  readonly pinchZoomDeadzoneText: string | null;
  readonly pinchSwitchChannel: boolean | null;
}

/** Read the six pointer/navigation fields strictly from a snapshot. */
export function pointerSettingsFrom(
  snapshot: SettingsSnapshot | null | undefined,
): ConceptPreferencesPointerSettings {
  const leftDrag = snapshot?.[LEFT_DRAG_PANS_SETTING];
  const pinchSwitch = snapshot?.[PINCH_SWITCH_CHANNEL_SETTING];
  const orbitPole = snapshot?.[ORBIT_POLE_MODE_SETTING];
  return {
    leftDragPans: typeof leftDrag === 'boolean' ? leftDrag : null,
    orbitSensitivityPercent: settingsOrbitSensitivity(snapshot?.[ORBIT_SENSITIVITY_SETTING]),
    orbitPoleMode: isOrbitPoleMode(orbitPole) ? orbitPole : null,
    pinchPanDeadzonePx: settingsBoundedInteger(
      snapshot?.[PINCH_PAN_DEADZONE_SETTING],
      PINCH_PAN_DEADZONE_MIN,
      PINCH_PAN_DEADZONE_MAX,
    ),
    pinchZoomDeadzonePx: settingsBoundedInteger(
      snapshot?.[PINCH_ZOOM_DEADZONE_SETTING],
      PINCH_ZOOM_DEADZONE_MIN,
      PINCH_ZOOM_DEADZONE_MAX,
    ),
    pinchSwitchChannel: typeof pinchSwitch === 'boolean' ? pinchSwitch : null,
  };
}

/** Seed the pointer/navigation draft fields from real settings. */
export function pointerDraftFields(
  settings: ConceptPreferencesSettings,
): ConceptPreferencesPointerDraft {
  return {
    leftDragPans: settings.leftDragPans ?? null,
    orbitSensitivityText: optionalNumberText(settings.orbitSensitivityPercent),
    orbitPoleMode: settings.orbitPoleMode ?? null,
    pinchPanDeadzoneText: optionalNumberText(settings.pinchPanDeadzonePx),
    pinchZoomDeadzoneText: optionalNumberText(settings.pinchZoomDeadzonePx),
    pinchSwitchChannel: settings.pinchSwitchChannel ?? null,
  };
}

/** The pointer/navigation fields kept across a Workspace reset. */
export function pointerKeepFields(
  keep: Partial<ConceptPreferencesStagedSettings>,
): ConceptPreferencesPointerDraft {
  return {
    leftDragPans: keep.leftDragPans ?? null,
    orbitSensitivityText: keep.orbitSensitivityText ?? null,
    orbitPoleMode: keep.orbitPoleMode ?? null,
    pinchPanDeadzoneText: keep.pinchPanDeadzoneText ?? null,
    pinchZoomDeadzoneText: keep.pinchZoomDeadzoneText ?? null,
    pinchSwitchChannel: keep.pinchSwitchChannel ?? null,
  };
}

/** Whether the draft already holds these pointer/navigation fields. */
export function samePointerDraftFields(
  draft: ConceptPreferencesDraft,
  fields: ConceptPreferencesPointerDraft,
): boolean {
  return draft.leftDragPans === fields.leftDragPans
    && draft.orbitSensitivityText === fields.orbitSensitivityText
    && draft.orbitPoleMode === fields.orbitPoleMode
    && draft.pinchPanDeadzoneText === fields.pinchPanDeadzoneText
    && draft.pinchZoomDeadzoneText === fields.pinchZoomDeadzoneText
    && draft.pinchSwitchChannel === fields.pinchSwitchChannel;
}

/** Whether the draft already matches the real pointer/navigation settings. */
export function samePointerSettings(
  draft: ConceptPreferencesDraft,
  settings: ConceptPreferencesSettings,
): boolean {
  return samePointerDraftFields(draft, pointerDraftFields(settings));
}

/** Stage the left-drag-pans checkbox; unavailable stays untouched. */
export function withConceptPreferencesLeftDragPans(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.leftDragPans === null || draft.leftDragPans === value) return draft;
  return Object.freeze({ ...draft, leftDragPans: value });
}

/** Stage the exact orbit sensitivity text; unavailable stays untouched. */
export function withConceptPreferencesOrbitSensitivityText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.orbitSensitivityText === null || draft.orbitSensitivityText === value) return draft;
  return Object.freeze({ ...draft, orbitSensitivityText: value });
}

/** Stage the orbit pole-behaviour choice; unknown tokens and unavailable stay put. */
export function withConceptPreferencesOrbitPoleMode(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.orbitPoleMode === null || !isOrbitPoleMode(value) || draft.orbitPoleMode === value) {
    return draft;
  }
  return Object.freeze({ ...draft, orbitPoleMode: value });
}

/** Stage the exact two-finger pan deadzone text; unavailable stays untouched. */
export function withConceptPreferencesPinchPanDeadzoneText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.pinchPanDeadzoneText === null || draft.pinchPanDeadzoneText === value) return draft;
  return Object.freeze({ ...draft, pinchPanDeadzoneText: value });
}

/** Stage the exact two-finger zoom deadzone text; unavailable stays untouched. */
export function withConceptPreferencesPinchZoomDeadzoneText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.pinchZoomDeadzoneText === null || draft.pinchZoomDeadzoneText === value) return draft;
  return Object.freeze({ ...draft, pinchZoomDeadzoneText: value });
}

/** Stage the pinch switch-channel checkbox; unavailable stays untouched. */
export function withConceptPreferencesPinchSwitchChannel(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.pinchSwitchChannel === null || draft.pinchSwitchChannel === value) return draft;
  return Object.freeze({ ...draft, pinchSwitchChannel: value });
}
