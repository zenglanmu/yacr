// GPU storage and memory-budget draft helpers for Preferences > Graphics.
//
// `gpuStorageDisabled` (boolean) and `gpuBudgetPercent` (whole percent 10..80)
// are real root settings shared with the Options table: the same camelCase
// name is the `cad_settings` snapshot field and the `cad_set_setting` write
// key. The snapshot read is strict (a boolean, an integer number in range);
// a missing or invalid value stays `null` and is never guessed. The Options
// table's own `fieldVisible` rule hides the budget row while GPU storage is
// disabled, so the page, the write plan and the dialog share one rule.
//
// This helper imports only the settings vocabulary, the Options GPU row
// helpers and the snapshot type; it never reaches the shell, the host,
// storage or the draft module.
import type { SettingsSnapshot } from '../../options/options.ts';
import { GPU_FIELDS, fieldVisible } from '../../options/gpu-fields.ts';
import {
  GPU_BUDGET_PERCENT_MAX,
  GPU_BUDGET_PERCENT_MIN,
  GPU_BUDGET_PERCENT_SETTING,
  GPU_STORAGE_DISABLED_SETTING,
  optionalNumberText,
  parseGpuBudgetPercent,
  settingsBoundedInteger,
} from './preferences-draft-defaults.ts';
import type {
  ConceptPreferenceWrite,
  ConceptPreferencesDraft,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
} from './preferences-draft-defaults.ts';

/** The two GPU values read, seeded and written by the window. */
export interface ConceptPreferencesGpuSettings {
  readonly gpuStorageDisabled: boolean | null;
  readonly gpuBudgetPercent: number | null;
}

/** The two GPU fields staged in the window draft. */
export interface ConceptPreferencesGpuDraft {
  readonly gpuStorageDisabled: boolean | null;
  readonly gpuBudgetPercentText: string | null;
}

const GPU_BUDGET_FIELD = GPU_FIELDS.find(field => field.id === GPU_BUDGET_PERCENT_SETTING);

/** Whether the budget row is shown, using the Options table's own rule. */
export function gpuBudgetRowVisible(
  draft: { readonly gpuStorageDisabled?: boolean | null } | null | undefined,
): boolean {
  if (GPU_BUDGET_FIELD === undefined) return true;
  return fieldVisible(GPU_BUDGET_FIELD, { gpuStorageDisabled: draft?.gpuStorageDisabled });
}

/** Read the two GPU values strictly from a `cad_settings` snapshot. */
export function gpuSettingsFrom(
  snapshot: SettingsSnapshot | null | undefined,
): ConceptPreferencesGpuSettings {
  const disabled = snapshot?.[GPU_STORAGE_DISABLED_SETTING];
  return {
    gpuStorageDisabled: typeof disabled === 'boolean' ? disabled : null,
    gpuBudgetPercent: settingsBoundedInteger(
      snapshot?.[GPU_BUDGET_PERCENT_SETTING],
      GPU_BUDGET_PERCENT_MIN,
      GPU_BUDGET_PERCENT_MAX,
    ),
  };
}

/** Seed the GPU draft fields from real settings. */
export function gpuDraftFields(
  settings: ConceptPreferencesSettings,
): ConceptPreferencesGpuDraft {
  return {
    gpuStorageDisabled: settings.gpuStorageDisabled ?? null,
    gpuBudgetPercentText: optionalNumberText(settings.gpuBudgetPercent),
  };
}

/** The GPU fields kept across a Workspace reset. */
export function gpuKeepFields(
  keep: Partial<ConceptPreferencesStagedSettings>,
): ConceptPreferencesGpuDraft {
  return {
    gpuStorageDisabled: keep.gpuStorageDisabled ?? null,
    gpuBudgetPercentText: keep.gpuBudgetPercentText ?? null,
  };
}

/** Whether the draft already holds these GPU fields. */
export function sameGpuDraftFields(
  draft: ConceptPreferencesDraft,
  fields: ConceptPreferencesGpuDraft,
): boolean {
  return draft.gpuStorageDisabled === fields.gpuStorageDisabled
    && draft.gpuBudgetPercentText === fields.gpuBudgetPercentText;
}

/** Stage the GPU-storage opt-out; unavailable stays untouched. */
export function withConceptPreferencesGpuStorageDisabled(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (draft.gpuStorageDisabled === null || draft.gpuStorageDisabled === value) return draft;
  return Object.freeze({ ...draft, gpuStorageDisabled: value });
}

/** Stage the exact GPU memory-budget text; unavailable stays untouched. */
export function withConceptPreferencesGpuBudgetPercentText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.gpuBudgetPercentText === null || draft.gpuBudgetPercentText === value) return draft;
  return Object.freeze({ ...draft, gpuBudgetPercentText: value });
}

/**
 * The changed GPU writes, storage first then budget.
 *
 * The budget row follows the Options visibility rule: while the staged switch
 * disables GPU storage the hidden row is neither validated nor written. An
 * unreadable budget reports a local error so the caller sends no write at all;
 * a value equal to the baseline is skipped.
 */
export function gpuPreferenceWrites(
  draft: ConceptPreferencesDraft,
  baseline: ConceptPreferencesSettings,
): {
  readonly writes: readonly ConceptPreferenceWrite[];
  readonly error: 'invalid_gpu_budget_percent' | null;
} {
  const writes: ConceptPreferenceWrite[] = [];
  if (
    baseline.gpuStorageDisabled !== null
    && draft.gpuStorageDisabled !== null
    && draft.gpuStorageDisabled !== baseline.gpuStorageDisabled
  ) {
    writes.push({
      field: GPU_STORAGE_DISABLED_SETTING,
      key: GPU_STORAGE_DISABLED_SETTING,
      value: draft.gpuStorageDisabled,
    });
  }
  if (
    gpuBudgetRowVisible(draft)
    && baseline.gpuBudgetPercent !== null
    && draft.gpuBudgetPercentText !== null
  ) {
    const budget = parseGpuBudgetPercent(draft.gpuBudgetPercentText);
    if (budget === null) return { writes: [], error: 'invalid_gpu_budget_percent' };
    if (budget !== baseline.gpuBudgetPercent) {
      writes.push({
        field: GPU_BUDGET_PERCENT_SETTING,
        key: GPU_BUDGET_PERCENT_SETTING,
        value: budget,
      });
    }
  }
  return { writes, error: null };
}
