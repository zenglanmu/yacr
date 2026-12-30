// The BIM Properties palette's Type Selector model.
//
// The selector lists the loaded family types from the host's own
// `cad_status.bimFamilies` projection and, on pick, dispatches one
// `SETTYPE <family> <type>` line on the shell's single command funnel. The host
// owns matching, the type switch, undo and the next status push; this module
// only derives options, encodes the <select> value and validates/quotes the two
// command fields. No React, no DOM, no local status writes and no I/O.
import type { CadBimFamilyStatus } from '../../cad/cad-status-drawing.ts';
import {
  isRequiredFamilyEditField,
  quoteFamilyTypeEditField,
} from './family-edit-model.ts';

/** One selectable loaded family type, in `cad_status.bimFamilies` order. */
export interface TypeSelectorOption {
  readonly family: string;
  readonly type: string;
  /** The human-readable option text, `Family: Type`. */
  readonly label: string;
}

const CONTROL_CHARS = /[\u0000-\u001f\u007f-\u009f]/;

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === 'object' && !Array.isArray(value);
}

/** A real family or type name: non-blank text without control characters. */
function isSelectorField(value: unknown): value is string {
  return typeof value === 'string' && value.trim() !== '' && !CONTROL_CHARS.test(value);
}

/**
 * The stable value encoded into one `<option>`.
 *
 * `JSON.stringify([family, type])` keeps names that contain `:`, spaces,
 * quotes or empty text unambiguous. It is never the empty placeholder value,
 * which means "no matching current type".
 */
export function typeSelectorValue(family: string, type: string): string {
  return JSON.stringify([family, type]);
}

/**
 * The loaded options of `cad_status.bimFamilies`, preserving status order and
 * dropping empty/malformed rows and duplicate `(family, type)` pairs.
 */
export function typeSelectorOptions(
  families: readonly CadBimFamilyStatus[] | null | undefined,
): readonly TypeSelectorOption[] {
  const list: readonly unknown[] = Array.isArray(families) ? families : [];
  const options: TypeSelectorOption[] = [];
  const seen = new Set<string>();
  for (const rawFamily of list) {
    if (!isRecord(rawFamily)) continue;
    const familyName = rawFamily.name;
    if (!isSelectorField(familyName)) continue;
    const rawTypes = rawFamily.types;
    if (!Array.isArray(rawTypes)) continue;
    for (const rawType of rawTypes) {
      if (!isRecord(rawType)) continue;
      const typeName = rawType.name;
      if (!isSelectorField(typeName)) continue;
      const key = typeSelectorValue(familyName, typeName);
      if (seen.has(key)) continue;
      seen.add(key);
      options.push({
        family: familyName,
        type: typeName,
        label: `${familyName}: ${typeName}`,
      });
    }
  }
  return options;
}

/**
 * Decode one `<select>` value back to its option, or `null` for the empty
 * placeholder / malformed text / a pair that is not among the loaded options.
 */
export function typeSelectorSelection(
  value: string | null | undefined,
  options: readonly TypeSelectorOption[] | null | undefined,
): TypeSelectorOption | null {
  if (typeof value !== 'string' || value === '') return null;
  let parsed: unknown;
  try {
    parsed = JSON.parse(value);
  } catch {
    return null;
  }
  if (!Array.isArray(parsed) || parsed.length !== 2) return null;
  const family = parsed[0];
  const type = parsed[1];
  if (typeof family !== 'string' || typeof type !== 'string') return null;
  if (!isSelectorField(family) || !isSelectorField(type)) return null;
  const list = Array.isArray(options) ? options : [];
  for (const option of list) {
    if (option.family === family && option.type === type) return option;
  }
  return null;
}

/**
 * `SETTYPE <family> <type>`, or `null` when either field is unusable.
 *
 * The two fields follow the same quoting/validation rules as
 * `FAMILYTYPEEDIT` (and the host's `parse_family_type_edit_argument`):
 * whitespace, `"` or `\` wrap the field in double quotes with `\"`/`\\`
 * escapes; blank or control-character fields are refused.
 */
export function typeSelectorCommand(family: string, type: string): string | null {
  if (!isRequiredFamilyEditField(family) || !isRequiredFamilyEditField(type)) {
    return null;
  }
  const tail = [family, type].map(quoteFamilyTypeEditField).join(' ');
  return `SETTYPE ${tail}`;
}

/**
 * The encoded option value matching the host's current `bim_type` display
 * text, or `''` when no option matches.
 *
 * Matching accepts the exact type name (first matching option in status order)
 * as well as the option label `Family: Type` and the bare `Family:Type` form.
 */
export function typeSelectorCurrentValue(
  currentTypeLabel: string | null | undefined,
  options: readonly TypeSelectorOption[] | null | undefined,
): string {
  if (typeof currentTypeLabel !== 'string' || currentTypeLabel.trim() === '') return '';
  const list = Array.isArray(options) ? options : [];
  for (const option of list) {
    if (
      option.type === currentTypeLabel
      || option.label === currentTypeLabel
      || `${option.family}:${option.type}` === currentTypeLabel
    ) {
      return typeSelectorValue(option.family, option.type);
    }
  }
  return '';
}
