// The BIM Properties palette's Type Properties model.
//
// The Type Properties section reads the selected element's `bim_type` row and
// resolves the matching loaded family type from the host's own
// `cad_status.bimFamilies` projection. It returns that type's real parameter
// rows (stored order; family identity, metadata and duplicate names dropped
// like the family edit helper) or `null` when the selection is empty, mixed or
// has no matching loaded type. It also builds the `FAMILYTYPEEDIT` line for
// one edited parameter value through the shared family edit quoting/validation
// helper and tracks transient user drafts by type and parameter name. No
// React, no DOM, no I/O and no local status writes.
import type {
  CadBimFamilyParameterStatus,
  CadBimFamilyStatus,
} from '../../cad/cad-status-drawing.ts';
import {
  FAMILY_EDIT_SKIPPED_GROUPS,
  familyTypeEditCommand,
} from './family-edit-model.ts';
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

/** The i18n key shown when a changed parameter value cannot form a command. */
export const TYPE_PARAMETER_INVALID_KEY = 'bim.dock.properties.type_value_invalid';

/** One parameter row's editable state derived from status and user drafts. */
export interface TypeParameterEdit {
  /** The input value: the user's draft, or the status value when untouched. */
  readonly value: string;
  /** The legal `FAMILYTYPEEDIT` line when changed and valid, else `null`. */
  readonly command: string | null;
  /** True when a changed value cannot form a legal command. */
  readonly invalid: boolean;
}

/**
 * Per-type transient drafts. `typeKey` scopes the map to the
 * `(family, type)` pair it was typed for, so switching the selected type never
 * applies an old draft to a same-named parameter.
 */
export interface TypeParameterDraftState {
  readonly typeKey: string;
  readonly values: Readonly<Record<string, string>>;
}

/** No drafts; also the initial state before the user types anything. */
export const EMPTY_TYPE_PARAMETER_DRAFTS: TypeParameterDraftState = Object.freeze({
  typeKey: '',
  values: Object.freeze({} as Record<string, string>),
});

const CONTROL_CHARS = /[\u0000-\u001f\u007f-\u009f]/;

const hasOwn = (values: Readonly<Record<string, string>>, key: string): boolean =>
  Object.prototype.hasOwnProperty.call(values, key);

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

/** A stable key for one loaded family type, unambiguous for names with `:`. */
export function typePropertyKey(info: TypePropertyInfo): string {
  return JSON.stringify([info.family, info.type]);
}

/**
 * The `FAMILYTYPEEDIT` line for one parameter value, only when it differs from
 * the host's current status value.
 *
 * Quoting and validation are exactly `familyTypeEditCommand`'s: whitespace,
 * `"` and `\` are quoted/escaped, an empty value is allowed, and control
 * characters are refused. Unchanged values never produce a command, so the
 * row's update action stays disabled until the user really edits it.
 */
export function typeParameterEditCommand(
  info: TypePropertyInfo,
  parameter: TypePropertyParameter,
  value: string,
): string | null {
  if (value === parameter.value) return null;
  return familyTypeEditCommand({
    family: info.family,
    typeName: info.type,
    parameter: parameter.name,
    value,
  });
}

/** The editable input/command facts of one parameter row. */
export function typeParameterEdit(
  info: TypePropertyInfo,
  parameter: TypePropertyParameter,
  draft: string | undefined,
): TypeParameterEdit {
  const value = draft === undefined ? parameter.value : draft;
  const command = typeParameterEditCommand(info, parameter, value);
  return {
    value,
    command,
    invalid: command === null && value !== parameter.value,
  };
}

/** The draft overriding `parameter` in this type scope, or `undefined`. */
export function typeParameterDraft(
  state: TypeParameterDraftState,
  typeKey: string,
  parameter: string,
): string | undefined {
  if (state.typeKey !== typeKey || !hasOwn(state.values, parameter)) return undefined;
  return state.values[parameter];
}

/**
 * Store the user's typed value for one parameter. Drafts from another selected
 * type are dropped, so the map always belongs to the current type scope.
 */
export function setTypeParameterDraft(
  state: TypeParameterDraftState,
  typeKey: string,
  parameter: string,
  value: string,
): TypeParameterDraftState {
  const values = state.typeKey === typeKey ? state.values : {};
  return { typeKey, values: { ...values, [parameter]: value } };
}

/**
 * The draft state after the user types `value` into one parameter row.
 *
 * Typing the host's current status value drops that row's draft instead of
 * storing a no-op override, so a later host push is not masked by a stale
 * draft that happens to equal the old status value. Any other typed value is
 * stored in the current type scope (dropping drafts of another type).
 */
export function typeParameterDraftInput(
  state: TypeParameterDraftState,
  typeKey: string,
  parameter: TypePropertyParameter,
  value: string,
): TypeParameterDraftState {
  return value === parameter.value
    ? clearTypeParameterDraft(state, typeKey, parameter.name)
    : setTypeParameterDraft(state, typeKey, parameter.name, value);
}

/**
 * Remove one parameter's draft after the command is dispatched, so the field
 * falls back to the next host status value. Other parameters keep their drafts.
 */
export function clearTypeParameterDraft(
  state: TypeParameterDraftState,
  typeKey: string,
  parameter: string,
): TypeParameterDraftState {
  if (state.typeKey !== typeKey || !hasOwn(state.values, parameter)) return state;
  const values = { ...state.values };
  delete values[parameter];
  return { typeKey, values };
}
