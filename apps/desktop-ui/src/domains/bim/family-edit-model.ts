// The BIM family type parameter edit model.
//
// The panel dispatches the four-field `FAMILYTYPEEDIT <family> <type>
// <parameter> <value>` line on the shell's one command funnel. The host owns
// matching, the definition-table write, undo and the next `cad_status.bimFamilies`
// projection; this module only validates the typed fields, quotes them so the
// host's `parse_family_type_edit_argument` reads them back unchanged, and picks
// the current status value for prefill. No DOM, no React, no I/O, no cache.
import type { CadBimFamilyParameterStatus } from '../../cad/cad-status-drawing.ts';
import {
  isFamilyTypeEditArgument,
  isSetTypeArgument,
} from '../../commands/argument-extras-grammar.ts';
import type { FamilyTypeView } from './family-model.ts';

/** The four raw text fields of one `FAMILYTYPEEDIT` line. */
export interface FamilyTypeEditInput {
  readonly family: string;
  readonly typeName: string;
  readonly parameter: string;
  readonly value: string;
}

/** The i18n key shown when the four fields do not form a usable edit. */
export const FAMILY_EDIT_INVALID_KEY = 'bim.family.edit.invalid';

/** Group names whose properties are not editable type parameters. */
export const FAMILY_EDIT_SKIPPED_GROUPS: readonly string[] = Object.freeze([
  'Family',
  'Revit Type Parameter Metadata',
]);

/** Longest family/type/new-type name accepted by the manage commands. */
export const FAMILY_TYPE_MANAGE_MAX_NAME = 64;

const CONTROL_CHARS = /[\u0000-\u001f\u007f-\u009f]/;
const NEEDS_QUOTES = /[\s"\\]/;

/** True when one field can be an unquoted token (non-empty, no space/quote/backslash). */
function isBareFamilyField(field: string): boolean {
  return field !== '' && !NEEDS_QUOTES.test(field);
}

/**
 * Quote one field for `parse_family_type_edit_argument`.
 *
 * A field containing whitespace, `"` or `\` (or the empty value) is wrapped in
 * double quotes; inside the quotes `"` becomes `\"` and `\` becomes `\\`, the
 * only two escapes the host grammar defines. Everything else stays literal.
 */
export function quoteFamilyTypeEditField(field: string): string {
  if (isBareFamilyField(field)) return field;
  let quoted = '"';
  for (const ch of field) {
    if (ch === '"' || ch === '\\') quoted += `\\${ch}`;
    else quoted += ch;
  }
  return `${quoted}"`;
}

/** Family, type and parameter are required non-blank and control-character free. */
export function isRequiredFamilyEditField(field: string): boolean {
  return field.trim() !== '' && !CONTROL_CHARS.test(field);
}

/** The value may be empty, but it must not carry control characters. */
export function isFamilyEditValue(value: string): boolean {
  return !CONTROL_CHARS.test(value);
}

/**
 * The i18n key for an unusable edit, or null when all four fields are usable.
 *
 * The host still owns semantic refusals (missing family/type, missing parameter,
 * table write failure); this only mirrors the host's field-shape checks.
 */
export function familyTypeEditError(input: FamilyTypeEditInput): string | null {
  if (
    !isRequiredFamilyEditField(input.family)
    || !isRequiredFamilyEditField(input.typeName)
    || !isRequiredFamilyEditField(input.parameter)
  ) {
    return FAMILY_EDIT_INVALID_KEY;
  }
  return isFamilyEditValue(input.value) ? null : FAMILY_EDIT_INVALID_KEY;
}

/**
 * `FAMILYTYPEEDIT <family> <type> <parameter> <value>`, or null when a field is
 * unusable. The tail is checked with the same four-field grammar the command
 * line accepts, so the panel never dispatches a line the host parser refuses.
 */
export function familyTypeEditCommand(input: FamilyTypeEditInput): string | null {
  if (familyTypeEditError(input) !== null) return null;
  const tail = [
    input.family,
    input.typeName,
    input.parameter,
    input.value,
  ].map(quoteFamilyTypeEditField).join(' ');
  if (!isFamilyTypeEditArgument(tail)) return null;
  return `FAMILYTYPEEDIT ${tail}`;
}

/** The raw text fields of one `FAMILYTYPE DELETE` line. */
export interface FamilyTypeDeleteInput {
  readonly family: string;
  readonly typeName: string;
}

/** The raw text fields of one `FAMILYTYPE RENAME` line. */
export interface FamilyTypeRenameInput {
  readonly family: string;
  readonly typeName: string;
  readonly newName: string;
}

/**
 * A family/type/new-type name: trimmed length `1..=64` code points, no control
 * characters. Reuses the edit field's non-blank/control check and adds the
 * manage commands' length bound.
 */
export function isFamilyTypeManageField(field: string): boolean {
  if (!isRequiredFamilyEditField(field)) return false;
  return Array.from(field.trim()).length <= FAMILY_TYPE_MANAGE_MAX_NAME;
}

/**
 * `FAMILYTYPE DELETE <family> <type>`, or null when either field is unusable.
 * Quoting/escaping matches `FAMILYTYPEEDIT`, and the tail is checked with the
 * two-field `SETTYPE` grammar the host parser shares.
 */
export function familyTypeDeleteCommand(input: FamilyTypeDeleteInput): string | null {
  if (
    !isFamilyTypeManageField(input.family)
    || !isFamilyTypeManageField(input.typeName)
  ) {
    return null;
  }
  const tail = [input.family, input.typeName].map(quoteFamilyTypeEditField).join(' ');
  if (!isSetTypeArgument(tail)) return null;
  return `FAMILYTYPE DELETE ${tail}`;
}

/**
 * `FAMILYTYPE RENAME <family> <type> <new-type>`, or null when any field is
 * unusable. Quoting/escaping matches `FAMILYTYPEEDIT`; the three-field tail is
 * checked with the same grammar by appending an empty placeholder field. A new
 * name equal to the current type is syntactically valid here; the panel
 * disables that no-op button instead of refusing the command.
 */
export function familyTypeRenameCommand(input: FamilyTypeRenameInput): string | null {
  if (
    !isFamilyTypeManageField(input.family)
    || !isFamilyTypeManageField(input.typeName)
    || !isFamilyTypeManageField(input.newName)
  ) {
    return null;
  }
  const tail = [
    input.family,
    input.typeName,
    input.newName,
  ].map(quoteFamilyTypeEditField).join(' ');
  if (!isFamilyTypeEditArgument(`${tail} ""`)) return null;
  return `FAMILYTYPE RENAME ${tail}`;
}

/**
 * The editable parameter rows of one type, first-seen order, duplicate names
 * dropped.
 *
 * This mirrors the host's editable scope: the `Family` identity set and the
 * `Revit Type Parameter Metadata` set are not edit targets, and blank or
 * control-character names are not addressable by `FAMILYTYPEEDIT`. Keeping one
 * helper for both the offered names and the current value means the panel
 * never prefills a value from a set the host will not edit.
 */
function editableFamilyParameters(
  parameters: readonly CadBimFamilyParameterStatus[] | null | undefined,
): readonly CadBimFamilyParameterStatus[] {
  const list = Array.isArray(parameters) ? parameters : [];
  const rows: CadBimFamilyParameterStatus[] = [];
  const seen = new Set<string>();
  for (const parameter of list) {
    if (FAMILY_EDIT_SKIPPED_GROUPS.includes(parameter.group)) continue;
    if (parameter.name.trim() === '' || CONTROL_CHARS.test(parameter.name)) continue;
    if (seen.has(parameter.name)) continue;
    seen.add(parameter.name);
    rows.push(parameter);
  }
  return rows;
}

/** Editable parameter names of one type, first-seen order, duplicates dropped. */
export function editableFamilyParameterNames(
  parameters: readonly CadBimFamilyParameterStatus[] | null | undefined,
): readonly string[] {
  return editableFamilyParameters(parameters).map(parameter => parameter.name);
}

/**
 * The status display value of the editable `parameter` row, or null when the
 * type has no such editable row. Identity and metadata rows are skipped like
 * the host's lookup, so a metadata row with the same name never becomes the
 * shown current value.
 */
export function familyParameterCurrentValue(
  parameters: readonly CadBimFamilyParameterStatus[] | null | undefined,
  parameter: string,
): string | null {
  const match = editableFamilyParameters(parameters)
    .find(entry => entry.name === parameter);
  return match ? match.value : null;
}

/**
 * Find the browsed family type whose family and type names equal the typed
 * fields. Used to offer its parameters and current value while still letting
 * the user override the family/type text.
 */
export function findFamilyTypeView(
  families: readonly { readonly name: string; readonly types: readonly FamilyTypeView[] }[],
  familyName: string,
  typeName: string,
): FamilyTypeView | null {
  for (const family of families) {
    if (family.name !== familyName) continue;
    for (const type of family.types) {
      if (type.name === typeName) return type;
    }
  }
  return null;
}

/**
 * The fields auto-filled when the user picks a type in the family list: the
 * family and type names plus the first editable parameter and its current
 * status value. The component keeps the value live from the status projection
 * (no stored copy), so this is only the initial selection.
 */
export function familyTypeEditSelection(
  familyName: string,
  type: FamilyTypeView,
): FamilyTypeEditInput {
  const parameter = editableFamilyParameterNames(type.parameters)[0] ?? '';
  const value = parameter === ''
    ? ''
    : familyParameterCurrentValue(type.parameters, parameter) ?? '';
  return { family: familyName, typeName: type.name, parameter, value };
}
