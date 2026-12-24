// File I/O default helpers for Preferences > Files.
//
// `pdfIncludeLayers` (boolean) and `importMaxMeshEdges` (whole segments) are
// real root settings shared with the Options table: the same camelCase name is
// the `cad_settings` snapshot field and the `cad_set_setting` write key. The
// snapshot read is strict (a boolean, an integer inside the Options range); a
// missing or invalid value stays `null` and is never guessed. The write plan
// writes only a changed value, in the page's fixed order.
//
// This helper imports only the settings vocabulary, the Options import row and
// the snapshot type; it never reaches the shell, the host, storage or the
// draft module.
import { parseIntegerText } from '../../options/options.ts';
import type { SettingsSnapshot } from '../../options/options.ts';
import { IMPORT_FIELDS } from '../../options/import-fields.ts';
import {
  IMPORT_MAX_MESH_EDGES_SETTING,
  PDF_INCLUDE_LAYERS_SETTING,
  optionalNumberText,
  settingsBoundedInteger,
} from './preferences-draft-defaults.ts';
import type {
  ConceptPreferenceWrite,
  ConceptPreferencesDraft,
  ConceptPreferencesSettings,
  ConceptPreferencesStagedSettings,
} from './preferences-draft-defaults.ts';

function importMaxMeshEdgesRange(): { readonly min: number; readonly max: number } {
  const field = IMPORT_FIELDS.find(candidate => candidate.id === IMPORT_MAX_MESH_EDGES_SETTING);
  if (!field || field.kind !== 'number') {
    throw new Error('importMaxMeshEdges field is a number row');
  }
  return { min: field.min, max: field.max };
}

const IMPORT_MAX_MESH_EDGES_RANGE = importMaxMeshEdgesRange();

/** Import edge-segment budget in whole segments (the Options field's inclusive range). */
export const IMPORT_MAX_MESH_EDGES_MIN = IMPORT_MAX_MESH_EDGES_RANGE.min;
export const IMPORT_MAX_MESH_EDGES_MAX = IMPORT_MAX_MESH_EDGES_RANGE.max;

/** The two file I/O values read, seeded and written by the window. */
export interface ConceptPreferencesIoDefaultsSettings {
  readonly pdfIncludeLayers: boolean | null;
  readonly importMaxMeshEdges: number | null;
}

/** The two file I/O fields staged in the window draft. */
export interface ConceptPreferencesIoDefaultsDraft {
  readonly pdfIncludeLayers: boolean | null;
  readonly importMaxMeshEdgesText: string | null;
}

/** Read the two file I/O values strictly from a `cad_settings` snapshot. */
export function ioDefaultsSettingsFrom(
  snapshot: SettingsSnapshot | null | undefined,
): ConceptPreferencesIoDefaultsSettings {
  const pdfIncludeLayers = snapshot?.[PDF_INCLUDE_LAYERS_SETTING];
  return {
    pdfIncludeLayers: typeof pdfIncludeLayers === 'boolean' ? pdfIncludeLayers : null,
    importMaxMeshEdges: settingsBoundedInteger(
      snapshot?.[IMPORT_MAX_MESH_EDGES_SETTING],
      IMPORT_MAX_MESH_EDGES_MIN,
      IMPORT_MAX_MESH_EDGES_MAX,
    ),
  };
}

/** Seed the file I/O draft fields from real settings. */
export function ioDefaultsDraftFields(
  settings: ConceptPreferencesSettings,
): ConceptPreferencesIoDefaultsDraft {
  return {
    pdfIncludeLayers: settings.pdfIncludeLayers ?? null,
    importMaxMeshEdgesText: optionalNumberText(settings.importMaxMeshEdges),
  };
}

/** The file I/O fields kept across a Workspace reset. */
export function ioDefaultsKeepFields(
  keep: Partial<ConceptPreferencesStagedSettings>,
): ConceptPreferencesIoDefaultsDraft {
  return {
    pdfIncludeLayers: keep.pdfIncludeLayers ?? null,
    importMaxMeshEdgesText: keep.importMaxMeshEdgesText ?? null,
  };
}

/** Whether the draft already holds these file I/O fields. */
export function sameIoDefaultsDraftFields(
  draft: ConceptPreferencesDraft,
  fields: ConceptPreferencesIoDefaultsDraft,
): boolean {
  return draft.pdfIncludeLayers === fields.pdfIncludeLayers
    && draft.importMaxMeshEdgesText === fields.importMaxMeshEdgesText;
}

/** Parse the import budget text as a whole segment count inside the Options range. */
export function parseImportMaxMeshEdges(text: string): number | null {
  const value = parseIntegerText(text);
  if (value === null) return null;
  return value >= IMPORT_MAX_MESH_EDGES_MIN && value <= IMPORT_MAX_MESH_EDGES_MAX ? value : null;
}

/** Stage the PDF layer-info checkbox; unavailable stays untouched. */
export function withConceptPreferencesPdfIncludeLayers(
  draft: ConceptPreferencesDraft,
  value: boolean,
): ConceptPreferencesDraft {
  if (
    typeof value !== 'boolean'
    || draft.pdfIncludeLayers === null
    || draft.pdfIncludeLayers === value
  ) {
    return draft;
  }
  return Object.freeze({ ...draft, pdfIncludeLayers: value });
}

/** Stage the exact import edge-segment budget text; unavailable stays untouched. */
export function withConceptPreferencesImportMaxMeshEdgesText(
  draft: ConceptPreferencesDraft,
  value: string,
): ConceptPreferencesDraft {
  if (
    typeof value !== 'string'
    || draft.importMaxMeshEdgesText === null
    || draft.importMaxMeshEdgesText === value
  ) {
    return draft;
  }
  return Object.freeze({ ...draft, importMaxMeshEdgesText: value });
}

/**
 * The changed file I/O writes, PDF layer info then the import budget.
 *
 * An unreadable budget reports a local error so the caller sends no write at
 * all; a value equal to the baseline is skipped and an unavailable field is
 * never written.
 */
export function ioPreferenceWrites(
  draft: ConceptPreferencesDraft,
  baseline: ConceptPreferencesSettings,
): {
  readonly writes: readonly ConceptPreferenceWrite[];
  readonly error: 'invalid_import_max_mesh_edges' | null;
} {
  const writes: ConceptPreferenceWrite[] = [];
  if (
    baseline.pdfIncludeLayers !== null
    && draft.pdfIncludeLayers !== null
    && draft.pdfIncludeLayers !== baseline.pdfIncludeLayers
  ) {
    writes.push({
      field: PDF_INCLUDE_LAYERS_SETTING,
      key: PDF_INCLUDE_LAYERS_SETTING,
      value: draft.pdfIncludeLayers,
    });
  }
  if (
    baseline.importMaxMeshEdges !== null
    && draft.importMaxMeshEdgesText !== null
  ) {
    const edges = parseImportMaxMeshEdges(draft.importMaxMeshEdgesText);
    if (edges === null) return { writes: [], error: 'invalid_import_max_mesh_edges' };
    if (edges !== baseline.importMaxMeshEdges) {
      writes.push({
        field: IMPORT_MAX_MESH_EDGES_SETTING,
        key: IMPORT_MAX_MESH_EDGES_SETTING,
        value: edges,
      });
    }
  }
  return { writes, error: null };
}
