// The Preferences window's local draft and its commit/reset transitions.
//
// The window edits a copy of the real large-icon toolbar preference and the two
// real settings behind General and Compatibility (`recoveryInterval` in seconds
// and `zoomWheel` as a boolean). Toolbar visibility switches write the toolbar
// store directly from the Workspace page and are not part of this draft. The
// settings values are seeded from `cad_settings` and written one changed key at
// a time through `cad_set_setting`; OK writes
// only what differs from the baseline, while Cancel, the title-bar X and the
// backdrop discard the draft. Reset Workspace is an action rather than a draft
// edit: it immediately resets the real toolbar/tray stores and keeps the
// staged settings fields. Keeping these transitions here (pure imports, no
// React) lets the Node tests pin the exact OK/Cancel/Reset semantics.
//
// The recovery interval is shown in exact seconds because the host key is a
// whole-second value in 0..3600. Showing whole minutes would round a stored
// value such as 90 seconds; exact seconds keeps the displayed value and the
// persisted value identical.
import {
  conceptToolbarPrefsSnapshot,
  resetConceptToolbarVisibility,
  setConceptToolbarLargeIcons,
  setConceptToolbarTooltips,
} from './toolbar-prefs.ts';
import type { ConceptToolbarPrefs } from './toolbar-prefs.ts';
import { resetConceptTrayPanels } from './tray-layout.ts';
import type { SettingsSnapshot } from '../../options/options.ts';

/** The real settings keys this window reads and writes. */
export const RECOVERY_INTERVAL_SETTING = 'recoveryInterval';
export const ZOOM_WHEEL_SETTING = 'zoomWheel';

/** Recovery snapshot ceiling, in seconds (the host key's inclusive maximum). */
export const RECOVERY_SECONDS_MAX = 3600;

/** The interval staged when auto-save is checked while it is currently off. */
export const DEFAULT_RECOVERY_SECONDS = 300;

/** The real settings values the window seeds from `cad_settings`. */
export interface ConceptPreferencesSettings {
  /** `recoveryInterval` in seconds, 0..3600, or `null` when not reported. */
  readonly recoverySeconds: number | null;
  /** `zoomWheel` as a boolean, or `null` when not reported. */
  readonly zoomWheel: boolean | null;
}

/** One changed settings write, in the shape `cad_set_setting` accepts. */
export interface ConceptPreferenceWrite {
  readonly field: typeof RECOVERY_INTERVAL_SETTING | typeof ZOOM_WHEEL_SETTING;
  readonly key: typeof RECOVERY_INTERVAL_SETTING | typeof ZOOM_WHEEL_SETTING;
  readonly value: number | boolean;
}

/** The staged edits of one window session. */
export interface ConceptPreferencesDraft {
  readonly largeToolIcons: boolean;
  /** Exact seconds text, or `null` when the host did not report the key. */
  readonly recoverySecondsText: string | null;
  readonly zoomWheel: boolean | null;
}

/** The writes a draft implies, plus a local validation error if one exists. */
export interface ConceptPreferencesPlan {
  readonly writes: readonly ConceptPreferenceWrite[];
  readonly error: 'invalid_recovery_seconds' | null;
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

function settingsRecoverySeconds(value: unknown): number | null {
  if (typeof value === 'number') {
    if (!Number.isInteger(value) || value < 0 || value > RECOVERY_SECONDS_MAX) return null;
    return value;
  }
  if (typeof value === 'string') return parseRecoverySeconds(value);
  return null;
}

/** Map the `cad_settings` snapshot to the two real keys this window owns. */
export function conceptPreferencesSettingsFrom(
  snapshot: SettingsSnapshot | null | undefined,
): ConceptPreferencesSettings {
  const recoverySeconds = settingsRecoverySeconds(snapshot?.[RECOVERY_INTERVAL_SETTING]);
  const zoom = snapshot?.[ZOOM_WHEEL_SETTING];
  return Object.freeze({
    recoverySeconds,
    zoomWheel: typeof zoom === 'boolean' ? zoom : null,
  });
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
  if (draft.recoverySecondsText === recoverySecondsText && draft.zoomWheel === settings.zoomWheel) {
    return draft;
  }
  return Object.freeze({ ...draft, recoverySecondsText, zoomWheel: settings.zoomWheel });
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

/**
 * The changed real settings writes in commit order.
 *
 * A value equal to the baseline is skipped; an unavailable key is never
 * written; an unreadable recovery text reports a local error so the caller can
 * keep the dialog open without sending any write.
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
  keep: { readonly recoverySecondsText: string | null; readonly zoomWheel: boolean | null } = {
    recoverySecondsText: null,
    zoomWheel: null,
  },
): ConceptPreferencesDraft {
  resetConceptToolbarVisibility();
  setConceptToolbarLargeIcons(false);
  setConceptToolbarTooltips(true);
  resetConceptTrayPanels();
  return Object.freeze({
    largeToolIcons: conceptToolbarPrefsSnapshot().largeIcons,
    recoverySecondsText: keep.recoverySecondsText,
    zoomWheel: keep.zoomWheel,
  });
}
