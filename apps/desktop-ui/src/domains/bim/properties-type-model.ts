// The BIM Properties palette's Type Properties model.
//
// The Type Properties section reads the selected element's `bim_type` row and
// resolves the matching loaded family type from the host's own
// `cad_status.bimFamilies` projection. It returns that type's real parameter
// rows (stored order; family identity, metadata and duplicate names dropped
// like the family edit helper) or `null` when the selection is empty, mixed or
// has no matching loaded type. No React, no DOM, no I/O and no local status
// writes.
import type {
  CadBimFamilyParameterStatus,
  CadBimFamilyStatus,
} from '../../cad/cad-status-drawing.ts';
import { FAMILY_EDIT_SKIPPED_GROUPS } from './family-edit-model.ts';
import {
  typeSelectorCurrentValue,
  typeSelectorOptions,
  typeSelectorSelection,
} from './type-selector-model.ts';

/** One displayed type parameter row, exactly as the host projected it. */
export interface TypePropertyParameter {
  readonly group: string;
  readonly name: string;
  readonly value: string;
}

/** The selected type's identity and real parameter rows. */
export interface TypePropertyInfo {
  readonly family: string;
  readonly type: string;
  readonly parameters: readonly TypePropertyParameter[];
}

/** The selection facts the Type Properties section depends on. */
export interface TypePropertySelectionState {
  /** Nothing is selected. */
  readonly empty?: boolean;
  /** The selected elements disagree on `bim_type`. */
  readonly mixed?: boolean;
}

const CONTROL_CHARS = /[\u0000-\u001f\u007f-\u009f]/;

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

/**
 * The visible type parameter rows of one family type.
 *
 * Preserves the host's stored order. Skips the family identity and metadata
 * groups, blank or control-character names and duplicate names (first row
 * wins), matching `editableFamilyParameterNames` and
 * `familyParameterCurrentValue`. Malformed entries are dropped; no row is
 * invented.
 */
export function typeParametersOf(
  parameters: readonly CadBimFamilyParameterStatus[] | null | undefined,
): readonly TypePropertyParameter[] {
  const list: readonly unknown[] = Array.isArray(parameters) ? parameters : [];
  const rows: TypePropertyParameter[] = [];
  const seen = new Set<string>();
  for (const raw of list) {
    if (!isRecord(raw)) continue;
    const group = raw.group;
    const name = raw.name;
    const value = raw.value;
    if (typeof group !== 'string' || typeof name !== 'string' || typeof value !== 'string') {
      continue;
    }
    if (FAMILY_EDIT_SKIPPED_GROUPS.includes(group)) continue;
    if (name.trim() === '' || CONTROL_CHARS.test(name)) continue;
    if (seen.has(name)) continue;
    seen.add(name);
    rows.push({ group, name, value });
  }
  return rows;
}

/**
 * The loaded family type selected by the current `bim_type` text, or `null`.
 *
 * Empty and mixed selections return `null` before any lookup. Matching reuses
 * the Type Selector model: an exact type name, or the `Family: Type` /
 * `Family:Type` label, first match in `cad_status.bimFamilies` order. A type
 * name shared by several families therefore resolves to the first family the
 * host reported, the same option the Type Selector shows as current.
 */
export function typePropertyInfo(
  families: readonly CadBimFamilyStatus[] | null | undefined,
  typeValue: string | null | undefined,
  selection: TypePropertySelectionState | null | undefined,
): TypePropertyInfo | null {
  if (selection === null || selection === undefined) return null;
  if (selection.empty === true || selection.mixed === true) return null;
  if (typeof typeValue !== 'string' || typeValue.trim() === '') return null;
  const options = typeSelectorOptions(families);
  const encoded = typeSelectorCurrentValue(typeValue, options);
  if (encoded === '') return null;
  const chosen = typeSelectorSelection(encoded, options);
  if (chosen === null) return null;
  const list: readonly unknown[] = Array.isArray(families) ? families : [];
  for (const rawFamily of list) {
    if (!isRecord(rawFamily)) continue;
    if (rawFamily.name !== chosen.family) continue;
    const rawTypes = rawFamily.types;
    if (!Array.isArray(rawTypes)) continue;
    for (const rawType of rawTypes) {
      if (!isRecord(rawType)) continue;
      if (rawType.name !== chosen.type) continue;
      return {
        family: chosen.family,
        type: chosen.type,
        parameters: typeParametersOf(
          rawType.parameters as readonly CadBimFamilyParameterStatus[] | null | undefined,
        ),
      };
    }
  }
  return null;
}
