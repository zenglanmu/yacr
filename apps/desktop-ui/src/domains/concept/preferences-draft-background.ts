// Model-space and paper-space background colours for Preferences > Workspace.
//
// `backgroundModel` and `backgroundPaper` are real root settings in the Options
// field table (`kind: 'color'`): the host stores a canonical lowercase
// `#rrggbb` string. The snapshot is read under the Options draft's strict rule
// (the raw string itself must match the hex pattern, otherwise the field is
// unavailable, never guessed). The draft stages the editable hex text; the
// write plan validates it, trims it and lowercases it before writing, so an
// invalid text reports a neutral local error and sends nothing.
//
// This helper imports only the settings vocabulary, the Options snapshot type
// and the shared hex pattern; it never reaches the shell, the host, storage or
// the draft module.
import type { SettingsSnapshot } from '../../options/options.ts';
import { HEX_COLOUR } from '../../options/options-tables.ts';
import {
  BACKGROUND_MODEL_SETTING,
  BACKGROUND_PAPER_SETTING,
} from './preferences-draft-defaults.ts';
import type {
  ConceptPreferenceWrite,
  ConceptPreferencesDraft,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
} from './preferences-draft-defaults.ts';

/** The two background colour values read, seeded and written by the window. */
export interface ConceptPreferencesBackgroundSettings {
  readonly backgroundModel: string | null;
  readonly backgroundPaper: string | null;
}

/** The two background colour fields staged in the window draft. */
export interface ConceptPreferencesBackgroundDraft {
  readonly backgroundModelText: string | null;
  readonly backgroundPaperText: string | null;
}

/** Read one real colour setting strictly as the Options draft does. */
export function backgroundColourSettingFrom(value: unknown): string | null {
  return typeof value === 'string' && HEX_COLOUR.test(value)
    ? value.trim().toLowerCase()
    : null;
}

/** Canonicalize editable hex text for a write: trimmed and lowercase. */
export function canonicalBackgroundColour(text: string): string | null {
  const trimmed = text.trim();
  return HEX_COLOUR.test(trimmed) ? trimmed.toLowerCase() : null;
}

/** Read the two background colours from a `cad_settings` snapshot. */
export function backgroundSettingsFrom(
  snapshot: SettingsSnapshot | null | undefined,
): ConceptPreferencesBackgroundSettings {
  return {
    backgroundModel: backgroundColourSettingFrom(snapshot?.[BACKGROUND_MODEL_SETTING]),
    backgroundPaper: backgroundColourSettingFrom(snapshot?.[BACKGROUND_PAPER_SETTING]),
  };
}

/** Seed the background draft fields from real settings. */
export function backgroundDraftFields(
  settings: ConceptPreferencesSettings,
): ConceptPreferencesBackgroundDraft {
  return {
    backgroundModelText: settings.backgroundModel ?? null,
    backgroundPaperText: settings.backgroundPaper ?? null,
  };
}

/** The background fields kept across a Workspace reset. */
export function backgroundKeepFields(
  keep: Partial<ConceptPreferencesStagedSettings>,
): ConceptPreferencesBackgroundDraft {
  return {
    backgroundModelText: keep.backgroundModelText ?? null,
    backgroundPaperText: keep.backgroundPaperText ?? null,
  };
}

/** Whether the draft already holds these background fields. */
export function sameBackgroundDraftFields(
  draft: ConceptPreferencesDraft,
  fields: ConceptPreferencesBackgroundDraft,
): boolean {
  return draft.backgroundModelText === fields.backgroundModelText
    && draft.backgroundPaperText === fields.backgroundPaperText;
}

/** Stage the model-background hex text; unavailable stays untouched. */
export function withConceptPreferencesBackgroundModelText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.backgroundModelText === null || draft.backgroundModelText === value) return draft;
  return Object.freeze({ ...draft, backgroundModelText: value });
}

/** Stage the paper-background hex text; unavailable stays untouched. */
export function withConceptPreferencesBackgroundPaperText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.backgroundPaperText === null || draft.backgroundPaperText === value) return draft;
  return Object.freeze({ ...draft, backgroundPaperText: value });
}

/**
 * The changed background colour writes, in model-then-paper order.
 *
 * A text that does not parse as `#rrggbb` reports a local error so the caller
 * keeps the dialog open without sending any write. A value equal to the
 * canonical baseline (case-insensitively) is skipped.
 */
export function backgroundPreferenceWrites(
  draft: ConceptPreferencesDraft,
  baseline: ConceptPreferencesSettings,
): {
  readonly writes: readonly ConceptPreferenceWrite[];
  readonly error: 'invalid_background_model' | 'invalid_background_paper' | null;
} {
  const writes: ConceptPreferenceWrite[] = [];
  if (baseline.backgroundModel !== null && draft.backgroundModelText !== null) {
    const model = canonicalBackgroundColour(draft.backgroundModelText);
    if (model === null) return { writes: [], error: 'invalid_background_model' };
    if (model !== baseline.backgroundModel) {
      writes.push({
        field: BACKGROUND_MODEL_SETTING,
        key: BACKGROUND_MODEL_SETTING,
        value: model,
      });
    }
  }
  if (baseline.backgroundPaper !== null && draft.backgroundPaperText !== null) {
    const paper = canonicalBackgroundColour(draft.backgroundPaperText);
    if (paper === null) return { writes: [], error: 'invalid_background_paper' };
    if (paper !== baseline.backgroundPaper) {
      writes.push({
        field: BACKGROUND_PAPER_SETTING,
        key: BACKGROUND_PAPER_SETTING,
        value: paper,
      });
    }
  }
  return { writes, error: null };
}

/**
 * Whether a read-back snapshot carries the written colour under the Options
 * normalisation (trimmed, case-insensitive); an invalid or absent value is
 * never a confirmed write.
 */
export function backgroundPreferenceWriteVisible(
  snapshotValue: unknown,
  expected: string,
): boolean {
  if (typeof snapshotValue !== 'string') return false;
  const canonical = canonicalBackgroundColour(snapshotValue);
  return canonical !== null && canonical === expected;
}
