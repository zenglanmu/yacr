// The BIM curtain-by-face-tools panel's pure model: validation and command
// construction.
//
// The host owns the selected planar face, the curtain grid geometry, the frame
// naming and every refusal. These helpers only answer whether the typed field
// group has a usable shape and build the typed line:
//
//   `CURTAINBYFACE <spacing> <mullion> <depth>`
//   `CURTAINBYFACE <spacing> <mullion> <depth> PANEL <thickness>`
//   `CURTAINBYFACE <spacing> <mullion> <depth> <name>`
//   `CURTAINBYFACE <spacing> <mullion> <depth> PANEL <thickness> <name>`
//
// The spacing, mullion width and depth are finite positive decimals within
// `(0, 1_000_000]`, mirroring the command grammar's signed-decimal rule. The
// optional `PANEL <thickness>` tail follows the depth directly and takes the
// same positive-length rule; a blank or omitted panel keeps the historical
// shorter line. The optional name follows the panel tail (or the depth when
// there is no panel), is trimmed, has internal whitespace runs collapsed to one
// space, is bounded to 1..=64 code points and refuses control characters
// (C0/C1 plus U+2028/U+2029). A name whose first token is the `PANEL` keyword
// (ASCII case-insensitive) is refused as well: without a panel the host parser
// would read that token as the panel keyword instead of the name, and this
// panel keeps one naming rule whether or not a panel thickness is typed.
//
// No DOM, no React, no I/O, no local file access and no command-parser import.

/** The i18n key shown when the typed curtain-by-face group is unusable. */
export const CURTAIN_BY_FACE_TOOLS_INVALID_KEY = 'bim.curtainbyface.invalid';

/** Largest positive length the host accepts. */
export const CURTAIN_BY_FACE_TOOLS_MAX_EXTENT = 1_000_000;

/** Longest accepted curtain-by-face name, in code points (after trimming/collapsing). */
export const CURTAIN_BY_FACE_NAME_MAX_CHARS = 64;

/** One typed curtain-by-face field. */
export type CurtainByFaceFieldKey = 'spacing' | 'mullion' | 'depth' | 'panel' | 'name';

/** Whether a field is a positive length or a name. */
export type CurtainByFaceFieldKind = 'positive-length' | 'name';

/** One field shown in the panel, in command order. */
export interface CurtainByFaceField {
  readonly key: CurtainByFaceFieldKey;
  readonly labelKey: string;
  readonly kind: CurtainByFaceFieldKind;
  /** Whether a blank value is accepted (an optional command tail). */
  readonly optional?: boolean;
}

/**
 * The three required size fields followed by the optional panel thickness and
 * name fields, in command order, with their shared catalog labels.
 */
export const CURTAIN_BY_FACE_FIELDS: readonly CurtainByFaceField[] = Object.freeze<CurtainByFaceField[]>([
  { key: 'spacing', labelKey: 'bim.curtaingrid.spacing', kind: 'positive-length', optional: false },
  { key: 'mullion', labelKey: 'bim.mullion.width', kind: 'positive-length', optional: false },
  { key: 'depth', labelKey: 'bim.mullion.depth', kind: 'positive-length', optional: false },
  { key: 'panel', labelKey: 'bim.curtaingrid.panel', kind: 'positive-length', optional: true },
  { key: 'name', labelKey: 'bim.mullion.name', kind: 'name', optional: true },
]);

/** The curtain-by-face group's raw field text. */
export interface CurtainByFaceInput {
  readonly spacing: string;
  readonly mullion: string;
  readonly depth: string;
  readonly panel?: string;
  readonly name?: string;
}

const SIGNED_DECIMAL = /^[+-]?[0-9]+(\.[0-9]+)?$/;
const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f\u2028\u2029]/;
const PANEL_KEYWORD = /^[Pp][Aa][Nn][Ee][Ll]$/;

/**
 * Whether `text` is one finite signed decimal (`1`, `-2`, `+3.5`, `0.25`).
 *
 * Mirrors the command grammar's signed-decimal rule: no exponent, no bare
 * `.`/`1.`, no whitespace inside the token and no value that overflows to
 * `Infinity`. Callers trim the raw field first.
 */
export function isCurtainByFaceSignedDecimal(text: string): boolean {
  return typeof text === 'string' && SIGNED_DECIMAL.test(text) && Number.isFinite(Number(text));
}

function positiveLengthToken(text: string | undefined): string | null {
  if (typeof text !== 'string') return null;
  const trimmed = text.trim();
  if (!isCurtainByFaceSignedDecimal(trimmed)) return null;
  if (Math.abs(Number(trimmed)) > CURTAIN_BY_FACE_TOOLS_MAX_EXTENT) return null;
  return Number(trimmed) > 0 ? trimmed : null;
}

/**
 * Whether `text` is one finite signed decimal in `(0, 1_000_000]`. The raw
 * field is trimmed first.
 */
export function isCurtainByFacePositiveLength(text: string): boolean {
  return positiveLengthToken(text) !== null;
}

/**
 * Trimmed curtain-by-face name, or null when it violates the host's name
 * contract: 1..=64 code points without control characters (C0/C1 plus
 * U+2028/U+2029), and no first token equal to the `PANEL` keyword (ASCII
 * case-insensitive) because the host parser reads that token as the panel
 * keyword. Spaces are allowed inside the name; internal whitespace runs
 * collapse to one space so the panel emits the same single-space token join
 * the parser applies to the remaining tokens.
 */
export function curtainByFaceName(raw: string): string | null {
  if (typeof raw !== 'string') return null;
  const name = raw.trim();
  if (name === '') return null;
  if (CONTROL_CHARACTER.test(name)) return null;
  const collapsed = name.split(/\s+/u).join(' ');
  if ([...collapsed].length > CURTAIN_BY_FACE_NAME_MAX_CHARS) return null;
  if (PANEL_KEYWORD.test(collapsed.split(' ')[0])) return null;
  return collapsed;
}

/**
 * The optional `PANEL` tail token: null when the field is absent or blank
 * (omit the tail), undefined when it is present but invalid, otherwise the
 * trimmed positive-length token.
 */
function optionalPanelToken(text: string | undefined): string | null | undefined {
  if (text === undefined) return null;
  if (typeof text !== 'string') return undefined;
  if (text.trim() === '') return null;
  return positiveLengthToken(text) ?? undefined;
}

/**
 * The optional trailing name token: null when the field is absent or blank
 * (omit the tail), undefined when it is present but invalid, otherwise the
 * normalized name.
 */
function optionalNameToken(text: string | undefined): string | null | undefined {
  if (text === undefined) return null;
  if (typeof text !== 'string') return undefined;
  if (text.trim() === '') return null;
  return curtainByFaceName(text) ?? undefined;
}

/** Whether a field value satisfies its positive-length or name rule. */
export function curtainByFaceFieldValid(field: CurtainByFaceField, value: string): boolean {
  if (field.optional === true && typeof value === 'string' && value.trim() === '') {
    return true;
  }
  if (field.kind === 'name') {
    return curtainByFaceName(value) !== null;
  }
  return isCurtainByFacePositiveLength(value);
}

/**
 * `CURTAINBYFACE <spacing> <mullion> <depth>` with trailing
 * ` PANEL <thickness>` and ` <name>` tails for the non-blank optional fields
 * in that order (PANEL directly follows the depth; the name follows PANEL);
 * null when spacing, mullion or depth is not a finite decimal in
 * `(0, 1_000_000]`, the optional panel is present but not in `(0, 1_000_000]`,
 * or the optional name violates the 1..=64 code-point/control/PANEL-keyword
 * contract.
 */
export function curtainByFaceCommand(input: CurtainByFaceInput): string | null {
  if (input === null || typeof input !== 'object') return null;
  const spacing = positiveLengthToken(input.spacing);
  const mullion = positiveLengthToken(input.mullion);
  const depth = positiveLengthToken(input.depth);
  const panel = optionalPanelToken(input.panel);
  const name = optionalNameToken(input.name);
  if (
    spacing === null || mullion === null || depth === null
    || panel === undefined || name === undefined
  ) {
    return null;
  }
  let command = `CURTAINBYFACE ${spacing} ${mullion} ${depth}`;
  if (panel !== null) command += ` PANEL ${panel}`;
  if (name !== null) command += ` ${name}`;
  return command;
}

/**
 * The i18n key for an unusable curtain-by-face group: null while every field
 * (the three required sizes plus the optional panel and name) is empty (quiet
 * before typing) and null when the built command is valid. A partially typed
 * group or an invalid optional value alone reports the shared invalid key.
 */
export function curtainByFaceInputError(input: CurtainByFaceInput): string | null {
  if (input === null || typeof input !== 'object') return null;
  const values = CURTAIN_BY_FACE_FIELDS.map(field => input[field.key]);
  if (!values.some(value => typeof value === 'string' && value.trim() !== '')) return null;
  return curtainByFaceCommand(input) === null ? CURTAIN_BY_FACE_TOOLS_INVALID_KEY : null;
}
