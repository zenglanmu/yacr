// Export-default draft helpers for Preferences > Files.
//
// `plotFormat`, `dxfVersion` and `acisVersion` are real root settings shared
// with the Options table: the same camelCase name is the `cad_settings`
// snapshot field and the `cad_set_setting` write key. Each read is a closed
// token set taken from the Options tables; a missing or invalid value stays
// `null` and is never guessed. The write plan writes only a changed token.
//
// This helper imports only the settings vocabulary and the snapshot type; it
// never reaches the shell, the host, storage or the draft module.
import type { SettingsSnapshot } from '../../options/options.ts';
import {
  ACIS_VERSION_SETTING,
  DXF_VERSION_SETTING,
  PLOT_FORMAT_SETTING,
  isAcisVersion,
  isDxfVersion,
  isPlotFormat,
} from './preferences-draft-defaults.ts';
import type {
  ConceptAcisVersion,
  ConceptDxfVersion,
  ConceptPlotFormat,
  ConceptPreferenceWrite,
  ConceptPreferencesDraft,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
} from './preferences-draft-defaults.ts';

/** The three export-default values read, seeded and written by the window. */
export interface ConceptPreferencesExportDefaultsSettings {
  readonly plotFormat: ConceptPlotFormat | null;
  readonly dxfVersion: ConceptDxfVersion | null;
  readonly acisVersion: ConceptAcisVersion | null;
}

/** The three export-default fields staged in the window draft. */
export interface ConceptPreferencesExportDefaultsDraft {
  readonly plotFormat: ConceptPlotFormat | null;
  readonly dxfVersion: ConceptDxfVersion | null;
  readonly acisVersion: ConceptAcisVersion | null;
}

/** Read the three export defaults strictly from a `cad_settings` snapshot. */
export function exportDefaultsSettingsFrom(
  snapshot: SettingsSnapshot | null | undefined,
): ConceptPreferencesExportDefaultsSettings {
  const plotFormat = snapshot?.[PLOT_FORMAT_SETTING];
  const dxfVersion = snapshot?.[DXF_VERSION_SETTING];
  const acisVersion = snapshot?.[ACIS_VERSION_SETTING];
  return {
    plotFormat: isPlotFormat(plotFormat) ? plotFormat : null,
    dxfVersion: isDxfVersion(dxfVersion) ? dxfVersion : null,
    acisVersion: isAcisVersion(acisVersion) ? acisVersion : null,
  };
}

/** Seed the export-default draft fields from real settings. */
export function exportDefaultsDraftFields(
  settings: ConceptPreferencesSettings,
): ConceptPreferencesExportDefaultsDraft {
  return {
    plotFormat: settings.plotFormat ?? null,
    dxfVersion: settings.dxfVersion ?? null,
    acisVersion: settings.acisVersion ?? null,
  };
}

/** The export-default fields kept across a Workspace reset. */
export function exportDefaultsKeepFields(
  keep: Partial<ConceptPreferencesStagedSettings>,
): ConceptPreferencesExportDefaultsDraft {
  return {
    plotFormat: keep.plotFormat ?? null,
    dxfVersion: keep.dxfVersion ?? null,
    acisVersion: keep.acisVersion ?? null,
  };
}

/** Whether the draft already holds these export-default fields. */
export function sameExportDefaultsDraftFields(
  draft: ConceptPreferencesDraft,
  fields: ConceptPreferencesExportDefaultsDraft,
): boolean {
  return draft.plotFormat === fields.plotFormat
    && draft.dxfVersion === fields.dxfVersion
    && draft.acisVersion === fields.acisVersion;
}

/** Stage the plot-format choice; unknown tokens and unavailable stay put. */
export function withConceptPreferencesPlotFormat(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.plotFormat === null || !isPlotFormat(value) || draft.plotFormat === value) return draft;
  return Object.freeze({ ...draft, plotFormat: value });
}

/** Stage the DXF-version choice; unknown tokens and unavailable stay put. */
export function withConceptPreferencesDxfVersion(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.dxfVersion === null || !isDxfVersion(value) || draft.dxfVersion === value) return draft;
  return Object.freeze({ ...draft, dxfVersion: value });
}

/** Stage the ACIS-version choice; unknown tokens and unavailable stay put. */
export function withConceptPreferencesAcisVersion(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (draft.acisVersion === null || !isAcisVersion(value) || draft.acisVersion === value) return draft;
  return Object.freeze({ ...draft, acisVersion: value });
}

/** The changed export-default writes, plot format then DXF then ACIS. */
export function exportDefaultsPreferenceWrites(
  draft: ConceptPreferencesDraft,
  baseline: ConceptPreferencesSettings,
): { readonly writes: readonly ConceptPreferenceWrite[] } {
  const writes: ConceptPreferenceWrite[] = [];
  if (
    baseline.plotFormat !== null
    && draft.plotFormat !== null
    && draft.plotFormat !== baseline.plotFormat
  ) {
    writes.push({
      field: PLOT_FORMAT_SETTING,
      key: PLOT_FORMAT_SETTING,
      value: draft.plotFormat,
    });
  }
  if (
    baseline.dxfVersion !== null
    && draft.dxfVersion !== null
    && draft.dxfVersion !== baseline.dxfVersion
  ) {
    writes.push({
      field: DXF_VERSION_SETTING,
      key: DXF_VERSION_SETTING,
      value: draft.dxfVersion,
    });
  }
  if (
    baseline.acisVersion !== null
    && draft.acisVersion !== null
    && draft.acisVersion !== baseline.acisVersion
  ) {
    writes.push({
      field: ACIS_VERSION_SETTING,
      key: ACIS_VERSION_SETTING,
      value: draft.acisVersion,
    });
  }
  return { writes };
}
