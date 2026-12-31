// The BIM curtain-grid-tools panel's pure model: validation and command
// construction.
//
// The host owns the curtain grid geometry, the frame naming and every refusal.
// These helpers only answer whether the typed field group has a usable shape
// and build the typed line:
//
//   `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`
//   `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth> PANEL <thickness>`
//   `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth> PANEL <thickness> XPOS <p1> <p2> ... ZPOS <p1> <p2> ...`
//   `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth> PANEL <thickness> XPOS <p1> <p2> ... ZPOS <p1> <p2> ... MATERIAL <material...>`
//   `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth> PANEL <thickness> XPOS <p1> <p2> ... ZPOS <p1> <p2> ... MATERIAL <material...> NAME <name>`
//
// The vertical XZ grid sits at fixed `y`, starts at `(x, y, z)`, spans
// `width` along X and `height` along Z, and carries mullions at `spacing`
// with rectangular `mullion` by `depth` sections. The optional `PANEL
// <thickness>` tail fills each grid cell with a panel of that thickness. The
// optional `XPOS`/`ZPOS` tails replace the host's even division on one axis
// with explicit local offsets from `x`/`z`; each is a strictly increasing
// list of at least two finite decimals inside `[0, width]`/`[0, height]`,
// typed with spaces or commas as separators. A blank or omitted optional
// field keeps the historical shorter command, and no tail invents hidden
// endpoint positions. The optional `MATERIAL <material>` tail follows ZPOS
// and precedes NAME; it is only emitted when a panel thickness is also
// present (`curtaingrid.material` requires `PANEL`). The material text is
// trimmed, internal whitespace runs collapse to one space, code-point length
// is bounded by 64 and control characters (C0/C1 plus U+2028/U+2029) are
// refused. A material token equal to the `NAME` keyword (ASCII
// case-insensitive) is refused too: the host parser treats that token as the
// start of the trailing group name, so it cannot stay inside the material.
// A blank or omitted material omits the tail. The optional trailing
// `NAME <name>` labels the whole group: the name is trimmed, internal
// whitespace runs collapse to one space, code-point length is bounded by 64
// and control characters (C0/C1 plus U+2028/U+2029) are refused, matching
// the mullion name contract. A blank or omitted name lets the host auto-name
// the frame.
//
// No DOM, no React, no I/O, no local file access and no command-parser import.

/** The i18n key shown when the typed curtain-grid group is unusable. */
export const CURTAIN_GRID_TOOLS_INVALID_KEY = 'bim.curtaingrid.invalid';

/** Largest absolute coordinate or positive length the host accepts. */
export const CURTAIN_GRID_TOOLS_MAX_EXTENT = 1_000_000;

/** Longest accepted curtain-grid group name, in code points (after trimming/collapsing). */
export const CURTAIN_GRID_NAME_MAX_CHARS = 64;

/** Longest accepted curtain-grid panel material, in code points (after trimming/collapsing). */
export const CURTAIN_GRID_MATERIAL_MAX_CHARS = 64;

/** One typed curtain-grid field. */
export type CurtainGridFieldKey =
  | 'x'
  | 'y'
  | 'z'
  | 'width'
  | 'height'
  | 'spacing'
  | 'mullion'
  | 'depth'
  | 'panel'
  | 'xpos'
  | 'zpos'
  | 'material'
  | 'name';

/** Whether a field is a signed origin coordinate, a positive size, a position list, a material or a name. */
export type CurtainGridFieldKind = 'coordinate' | 'positive-length' | 'positions' | 'material' | 'name';

/** One field shown in the panel, in command order. */
export interface CurtainGridField {
  readonly key: CurtainGridFieldKey;
  readonly labelKey: string;
  readonly kind: CurtainGridFieldKind;
  /** Whether a blank value is accepted (an optional command tail). */
  readonly optional?: boolean;
}

/**
 * The eight required fields followed by the optional panel, custom
 * grid-position, material and group-name fields, in command order, with
 * their shared catalog labels.
 */
export const CURTAIN_GRID_FIELDS: readonly CurtainGridField[] = Object.freeze<CurtainGridField[]>([
  { key: 'x', labelKey: 'bim.mullion.x', kind: 'coordinate', optional: false },
  { key: 'y', labelKey: 'bim.mullion.y', kind: 'coordinate', optional: false },
  { key: 'z', labelKey: 'bim.mullion.z', kind: 'coordinate', optional: false },
  { key: 'width', labelKey: 'bim.mullion.width', kind: 'positive-length', optional: false },
  { key: 'height', labelKey: 'bim.mullion.height', kind: 'positive-length', optional: false },
  { key: 'spacing', labelKey: 'bim.curtaingrid.spacing', kind: 'positive-length', optional: false },
  { key: 'mullion', labelKey: 'bim.mullion.title', kind: 'positive-length', optional: false },
  { key: 'depth', labelKey: 'bim.mullion.depth', kind: 'positive-length', optional: false },
  { key: 'panel', labelKey: 'bim.curtaingrid.panel', kind: 'positive-length', optional: true },
  { key: 'xpos', labelKey: 'bim.curtaingrid.xpos', kind: 'positions', optional: true },
  { key: 'zpos', labelKey: 'bim.curtaingrid.zpos', kind: 'positions', optional: true },
  { key: 'material', labelKey: 'bim.curtaingrid.material', kind: 'material', optional: true },
  { key: 'name', labelKey: 'bim.curtaingrid.name', kind: 'name', optional: true },
]);

/** The curtain-grid group's raw field text. */
export interface CurtainGridInput {
  readonly x: string;
  readonly y: string;
  readonly z: string;
  readonly width: string;
  readonly height: string;
  readonly spacing: string;
  readonly mullion: string;
  readonly depth: string;
  readonly panel?: string;
  readonly xpos?: string;
  readonly zpos?: string;
  readonly material?: string;
  readonly name?: string;
}

const SIGNED_DECIMAL = /^[+-]?[0-9]+(\.[0-9]+)?$/;
const CONTROL_CHARACTER = /[\u0000-\u001f\u007f-\u009f\u2028\u2029]/;

/**
 * Whether `text` is one finite signed decimal (`1`, `-2`, `+3.5`, `0.25`).
 *
 * Mirrors the command grammar's signed-decimal rule: no exponent, no bare
 * `.`/`1.`, no whitespace inside the token and no value that overflows to
 * `Infinity`. Callers trim the raw field first.
 */
export function isCurtainGridSignedDecimal(text: string): boolean {
  return typeof text === 'string' && SIGNED_DECIMAL.test(text) && Number.isFinite(Number(text));
}

function signedToken(text: string | undefined): string | null {
  if (typeof text !== 'string') return null;
  const trimmed = text.trim();
  return isCurtainGridSignedDecimal(trimmed) ? trimmed : null;
}

function boundedSignedToken(text: string | undefined): string | null {
  const token = signedToken(text);
  if (token === null) return null;
  return Math.abs(Number(token)) <= CURTAIN_GRID_TOOLS_MAX_EXTENT ? token : null;
}

function positiveLengthToken(text: string | undefined): string | null {
  const token = boundedSignedToken(text);
  if (token === null) return null;
  return Number(token) > 0 ? token : null;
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
 * Trimmed curtain-grid group name, or null when it violates the host's name
 * contract: 1..=64 code points without control characters (C0/C1 plus
 * U+2028/U+2029). Spaces are allowed inside the name; internal whitespace
 * runs collapse to one space so the panel emits the same `NAME <name>` token
 * join the host parser applies to the remaining tokens. Mirrors `mullionName`.
 */
export function curtainGridName(raw: string): string | null {
  if (typeof raw !== 'string') return null;
  const name = raw.trim();
  if (name === '') return null;
  if (CONTROL_CHARACTER.test(name)) return null;
  const collapsed = name.split(/\s+/u).join(' ');
  if ([...collapsed].length > CURTAIN_GRID_NAME_MAX_CHARS) return null;
  return collapsed;
}

/**
 * Trimmed curtain-grid panel material, or null when it violates the host's
 * material contract: 1..=64 code points without control characters (C0/C1
 * plus U+2028/U+2029), and no token equal to the `NAME` keyword (ASCII
 * case-insensitive) because the host parser treats that token as the start
 * of the trailing group name. Spaces are allowed inside the material;
 * internal whitespace runs collapse to one space so the panel emits the same
 * single-space token join the parser applies to the `MATERIAL` text.
 */
export function curtainGridMaterial(raw: string): string | null {
  if (typeof raw !== 'string') return null;
  const material = raw.trim();
  if (material === '') return null;
  if (CONTROL_CHARACTER.test(material)) return null;
  const collapsed = material.split(/\s+/u).join(' ');
  if ([...collapsed].length > CURTAIN_GRID_MATERIAL_MAX_CHARS) return null;
  if (collapsed.split(' ').some(token => /^[Nn][Aa][Mm][Ee]$/.test(token))) return null;
  return collapsed;
}

/**
 * The optional `MATERIAL` tail token: null when the field is absent or blank
 * (omit the tail), undefined when it is present but invalid, otherwise the
 * normalized material.
 */
function optionalMaterialToken(text: string | undefined): string | null | undefined {
  if (text === undefined) return null;
  if (typeof text !== 'string') return undefined;
  if (text.trim() === '') return null;
  return curtainGridMaterial(text) ?? undefined;
}

/**
 * The optional `NAME` tail token: null when the field is absent or blank
 * (omit the tail), undefined when it is present but invalid, otherwise the
 * normalized name.
 */
function optionalNameToken(text: string | undefined): string | null | undefined {
  if (text === undefined) return null;
  if (typeof text !== 'string') return undefined;
  if (text.trim() === '') return null;
  return curtainGridName(text) ?? undefined;
}

const POSITION_SEPARATOR = /[,\s]+/;
const EMPTY_POSITION_TOKEN = /,\s*,/;

/**
 * The optional custom-position tokens for one axis: null when the field is
 * absent or blank (divide the axis evenly, no implicit endpoints), undefined
 * when the list is malformed, otherwise the trimmed tokens in typed order.
 *
 * Tokens are separated by spaces, commas or a mix; an empty token such as
 * `0,,2` or a leading/trailing comma is refused. Every token must be a finite
 * signed decimal inside `[0, bound]` and the values must strictly increase,
 * with at least two tokens.
 */
function optionalPositionTokens(
  text: string | undefined,
  bound: number,
): string[] | null | undefined {
  if (text === undefined) return null;
  if (typeof text !== 'string') return undefined;
  const trimmed = text.trim();
  if (trimmed === '') return null;
  if (trimmed.startsWith(',') || trimmed.endsWith(',') || EMPTY_POSITION_TOKEN.test(trimmed)) {
    return undefined;
  }
  const tokens = trimmed.split(POSITION_SEPARATOR);
  if (tokens.length < 2) return undefined;
  let previous = -Infinity;
  for (const token of tokens) {
    if (!isCurtainGridSignedDecimal(token)) return undefined;
    const value = Number(token);
    if (value < 0 || value > bound) return undefined;
    if (value <= previous) return undefined;
    previous = value;
  }
  return tokens;
}

/**
 * Whether `text` is one finite signed decimal within the host's `±1_000_000`
 * architecture extent. The raw field is trimmed first.
 */
export function isCurtainGridCoordinate(text: string): boolean {
  return boundedSignedToken(text) !== null;
}

/** Whether `text` is one finite signed decimal in `(0, 1_000_000]`. */
export function isCurtainGridPositiveLength(text: string): boolean {
  return positiveLengthToken(text) !== null;
}

/** Whether one field value satisfies its coordinate or positive-size rule. */
export function curtainGridFieldValid(field: CurtainGridField, value: string): boolean {
  if (field.optional === true && typeof value === 'string' && value.trim() === '') {
    return true;
  }
  if (field.kind === 'positions') {
    return Array.isArray(optionalPositionTokens(value, CURTAIN_GRID_TOOLS_MAX_EXTENT));
  }
  if (field.kind === 'material') {
    return curtainGridMaterial(value) !== null;
  }
  if (field.kind === 'name') {
    return curtainGridName(value) !== null;
  }
  return field.kind === 'coordinate'
    ? isCurtainGridCoordinate(value)
    : isCurtainGridPositiveLength(value);
}

function anyTyped(values: readonly (string | undefined)[]): boolean {
  return values.some(value => typeof value === 'string' && value.trim() !== '');
}

/**
 * `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>`, with
 * trailing ` PANEL <thickness>`, ` XPOS <p...>`, ` ZPOS <p...>`, ` MATERIAL
 * <material>` and ` NAME <name>` tails for the non-blank optional fields in
 * that order (MATERIAL before NAME, NAME last); null when any origin
 * coordinate is not a finite signed decimal within `±1_000_000`, any of
 * width/height/spacing/mullion/depth is not in `(0, 1_000_000]`, the
 * optional panel is present but not in `(0, 1_000_000]`, an optional
 * position list is malformed, has fewer than two tokens, is not strictly
 * increasing, falls outside `[0, width]`/`[0, height]` or is not a finite
 * signed decimal, the optional material is present without a panel or
 * violates the 1..=64 code-point/control/NAME-keyword contract, the optional
 * name violates the 1..=64 code-point/control contract, or a required field
 * is missing.
 */
export function curtainGridCommand(input: CurtainGridInput): string | null {
  if (input === null || typeof input !== 'object') return null;
  const x = boundedSignedToken(input.x);
  const y = boundedSignedToken(input.y);
  const z = boundedSignedToken(input.z);
  const width = positiveLengthToken(input.width);
  const height = positiveLengthToken(input.height);
  const spacing = positiveLengthToken(input.spacing);
  const mullion = positiveLengthToken(input.mullion);
  const depth = positiveLengthToken(input.depth);
  const panel = optionalPanelToken(input.panel);
  const material = optionalMaterialToken(input.material);
  const name = optionalNameToken(input.name);
  if (
    x === null || y === null || z === null
    || width === null || height === null || spacing === null
    || mullion === null || depth === null || panel === undefined
    || material === undefined || name === undefined
  ) {
    return null;
  }
  if (material !== null && panel === null) return null;
  const xpos = optionalPositionTokens(input.xpos, Number(width));
  const zpos = optionalPositionTokens(input.zpos, Number(height));
  if (xpos === undefined || zpos === undefined) return null;
  let command = `CURTAINGRID ${x} ${y} ${z} ${width} ${height} ${spacing} ${mullion} ${depth}`;
  if (panel !== null) command += ` PANEL ${panel}`;
  if (xpos !== null) command += ` XPOS ${xpos.join(' ')}`;
  if (zpos !== null) command += ` ZPOS ${zpos.join(' ')}`;
  if (material !== null) command += ` MATERIAL ${material}`;
  if (name !== null) command += ` NAME ${name}`;
  return command;
}

/**
 * The i18n key for an unusable curtain-grid group: null while every field
 * (the eight required values plus the optional panel, XPOS, ZPOS, material
 * and name) is empty (quiet before typing) and null when the built command is
 * valid. An invalid optional value alone is enough to report the shared
 * invalid key.
 */
export function curtainGridInputError(input: CurtainGridInput): string | null {
  if (input === null || typeof input !== 'object') return null;
  const values = CURTAIN_GRID_FIELDS.map(field => input[field.key]);
  if (!anyTyped(values)) return null;
  return curtainGridCommand(input) === null ? CURTAIN_GRID_TOOLS_INVALID_KEY : null;
}
