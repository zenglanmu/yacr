// Split out of `argument-bom-grammar.ts` (piece 2) to keep both files within the 500-line gate.
import { tokens } from './argument-clip-grammar.ts';
import { splitQuotedTokens } from './argument-extras-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';


const U32_MAX = 4294967295n;
const U64_MAX = 18446744073709551615n;
/** Shared `SWEEP` twist range (`cad_app::draw_tool::SWEEP_TWIST_MAX_DEGREES`). */
const SWEEP_TWIST_MAX_DEGREES = 3600;

/** Rust `char::is_control` over the C0/C1 ranges. */
const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;

/**
 * The plain finite decimal shape Rust's `f64::from_str` accepts here: an
 * optional sign, digits with an optional fraction (or a leading-dot fraction),
 * and an optional exponent. Hexadecimal, whitespace and `inf`/`nan` spellings
 * are rejected; the magnitude is the host's range check.
 */
function isFiniteDecimal(text: string): boolean {
  if (!/^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$/.test(text)) return false;
  return Number.isFinite(Number(text));
}

/** Whether `text` is one finite decimal strictly greater than zero. */
function isPositiveFiniteDecimal(text: string): boolean {
  return isFiniteDecimal(text) && Number(text) > 0;
}

/**
 * Parse one unsigned integer token the way Rust's `u32`/`u64` `FromStr` does:
 * an optional leading `+`, decimal digits, and a value within the type's
 * range. Returns `null` for anything else.
 */
function parseUnsigned(text: string, max: bigint): bigint | null {
  if (!/^\+?[0-9]+$/.test(text)) return null;
  try {
    const digits = text.startsWith('+') ? text.slice(1) : text;
    const value = BigInt(digits);
    return value <= max ? value : null;
  } catch {
    return null;
  }
}

/** One positive `u32` item (`> 0`), the BOM row/item selector. */
function isPositiveItem(text: string): boolean {
  const value = parseUnsigned(text, U32_MAX);
  return value !== null && value > 0n;
}

/** UTF-8 byte length, matching Rust `str::len()` for the BOM byte budgets. */
function byteLength(text: string): number {
  return new TextEncoder().encode(text).length;
}

/**
 * One BOM column key: 1..=16 ASCII uppercase letters/digits/underscores after
 * the host's `to_ascii_uppercase` (the frontend normal form is already
 * upper-cased, and a direct predicate call accepts lower case the same way).
 */
function isBomKey(text: string): boolean {
  const upper = text.toUpperCase();
  return /^[A-Z0-9_]{1,16}$/.test(upper);
}

/**
 * Split `word <rest>` on whitespace characters like Rust's
 * `str::splitn(count, char::is_whitespace)`: each whitespace character is one
 * separator and consecutive separators produce empty parts (they are not
 * collapsed, which is how the host distinguishes `1  MATERIAL x`).
 */
function splitWhitespaceLimit(text: string, count: number): string[] {
  const parts: string[] = [];
  let start = 0;
  let index = 0;
  while (index < text.length && parts.length < count - 1) {
    if (/\s/.test(text[index])) {
      parts.push(text.slice(start, index));
      start = index + 1;
    }
    index += 1;
  }
  parts.push(text.slice(start));
  return parts;
}

/**
 * `BOMSET <item> QTY <n>` / `BOMSET <item> PART <name>` /
 * `BOMSET <item> <KEY> [<value>]`: mirrors
 * `drawing_arguments/drawtitle_argument.rs::parse_bomset_argument`.
 *
 * A two-token line clears an extra column and is admitted only for an extra
 * column key (`QTY`/`PART`/an empty field still need their operand). The item
 * is a positive `u32`; `QTY` needs a `u64`; `PART` and an extra column accept
 * an empty value (the pipeline trims a trailing blank to the two-token clear
 * form); a third part exists as soon as the field is followed by a whitespace
 * character, so `1  MATERIAL x` has an empty field and is refused. Whether the
 * item/column exists is the host's decision.
 */
export function isBomSetArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed === '') return false;
  const parts = splitWhitespaceLimit(trimmed, 3);
  if (parts.length < 2) return false;
  if (!isPositiveItem(parts[0])) return false;
  const field = parts[1].toUpperCase();
  if (parts.length === 2) {
    if (field === '' || field === 'QTY' || field === 'PART') return false;
    return isBomKey(field);
  }
  const value = parts[2].trim();
  if (field === 'QTY') return parseUnsigned(value, U64_MAX) !== null;
  if (field === 'PART') return true;
  return isBomKey(field);
}

/** `BOMDELETE <item>`: one positive `u32` item. */
export function isBomDeleteArgument(argument: string): boolean {
  return isPositiveItem(argument.trim());
}

/**
 * `BOMINSERT <part> [<qty>]`: one quoted or bare part token plus an optional
 * `u64` quantity. The part must be non-empty after trimming, at most 128 UTF-8
 * bytes and control-free; an unbalanced quote and more than two tokens are
 * outside the grammar. Mirrors `drawtitle_argument.rs::bominsert_argument`.
 */
export function isBomInsertArgument(argument: string): boolean {
  const parts = splitQuotedTokens(argument.trim());
  if (parts === null || parts.length === 0 || parts.length > 2) return false;
  const part = parts[0];
  if (part.trim() === '' || byteLength(part) > 128 || CONTROL.test(part)) return false;
  if (parts.length === 2 && parseUnsigned(parts[1], U64_MAX) === null) return false;
  return true;
}

/**
 * `BOMCOPY <item> [<qty>]`: one positive `u32` item and an optional `u64`
 * quantity override; the tokenizer is quote-aware like the host.
 */
export function isBomCopyArgument(argument: string): boolean {
  const parts = splitQuotedTokens(argument.trim());
  if (parts === null || parts.length === 0 || parts.length > 2) return false;
  if (!isPositiveItem(parts[0])) return false;
  if (parts.length === 2 && parseUnsigned(parts[1], U64_MAX) === null) return false;
  return true;
}

/** `BOMMOVEUP <item>` / `BOMMOVEDOWN <item>`: one positive `u32` item. */
export function isBomMoveArgument(argument: string): boolean {
  const parts = splitQuotedTokens(argument.trim());
  if (parts === null || parts.length !== 1) return false;
  return isPositiveItem(parts[0]);
}

/** `BOMSORT PART|QTY`: one case-insensitive order key. */
export function isBomSortArgument(argument: string): boolean {
  const parts = splitQuotedTokens(argument.trim());
  if (parts === null || parts.length !== 1) return false;
  const field = parts[0].toUpperCase();
  return field === 'PART' || field === 'QTY';
}

/**
 * `BOMTEMPLATE HEADER <slot> <text>` / `WIDTH <slot> <value>` /
 * `HEIGHT <value>` / `RESET`. `HEADER`/`WIDTH` need at least three tokens and
 * the slot is exactly `ITEM`/`PART`/`QTY`; `HEIGHT` needs a second token;
 * `RESET` takes no further words. The host parses the numeric/header value
 * (`drawing.bom_width` / `.bom_header` / `.bom_text_height`), so the tail beyond
 * the slot is left to it exactly like the session parser.
 */
export function isBomTemplateArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const field = parts[0].toUpperCase();
  if (field === 'RESET') return parts.length === 1;
  if (field === 'HEADER' || field === 'WIDTH') {
    if (parts.length < 3) return false;
    return ['ITEM', 'PART', 'QTY'].includes(parts[1].toUpperCase());
  }
  if (field === 'HEIGHT') return parts.length >= 2;
  return false;
}

/**
 * `BOMCOLUMN ADD <KEY> [HEADER]` / `BOMCOLUMN DELETE <KEY>`: the action word
 * plus an extra-column key (the host's 1..=16 uppercase letters/digits/
 * underscores shape); `ADD` takes an optional multi-word header tail and
 * `DELETE` takes exactly one key. Whether the column exists/duplicates is the
 * host's decision.
 */
export function isBomColumnArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const action = parts[0].toUpperCase();
  if (action === 'ADD') {
    return parts.length >= 2 && isBomKey(parts[1]);
  }
  if (action === 'DELETE') {
    return parts.length === 2 && isBomKey(parts[1]);
  }
  return false;
}

/**
 * `BOMDERIVED ADD <KEY> <HEADER> <SOURCE>` / `BOMDERIVED DELETE <KEY>`: `ADD`
 * needs at least key + header + source tokens (the source is the last token and
 * the header is the multi-token middle); both keys are extra-column-shaped and
 * `DELETE` takes exactly one key. Whether the source column exists and whether
 * the key is free are the host's decisions.
 */
export function isBomDerivedArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const action = parts[0].toUpperCase();
  if (action === 'ADD') {
    if (parts.length < 4) return false;
    return isBomKey(parts[1]) && isBomKey(parts[parts.length - 1]);
  }
  if (action === 'DELETE') {
    return parts.length === 2 && isBomKey(parts[1]);
  }
  return false;
}

/**
 * `BOMTEMPLATESAVE <name>` / `BOMTEMPLATEAPPLY <name>` /
 * `BOMTEMPLATEDELETE <name>`: one whitespace-free non-empty name without
 * control characters. The host's name shape/existence and its
 * `drawing.bom_template_*` refusals stay the host's.
 */
export function isBomTemplatePresetArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed === '' || CONTROL.test(trimmed)) return false;
  return tokens(trimmed).length === 1;
}

/**
 * `DATUMPLANE <X|Y|Z> <offset> [name]` and
 * `DATUMAXIS <X|Y|Z> <offset> [name]`: one axis word, a finite offset of at
 * most 1,000,000 in magnitude and an optional free-form name (the remainder).
 * Mirrors `datumplane_argument.rs` / `datumaxis_argument.rs`.
 */
export function isDatumArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 2) return false;
  if (!['X', 'Y', 'Z'].includes(parts[0].toUpperCase())) return false;
  if (!isFiniteDecimal(parts[1])) return false;
  return Math.abs(Number(parts[1])) <= 1_000_000;
}

/** `DRAFTCHECK <X|Y|Z> [<min-deg>]`: axis plus an optional [0, 90] angle. */
export function isDraftCheckArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0 || parts.length > 2) return false;
  if (!['X', 'Y', 'Z'].includes(parts[0].toUpperCase())) return false;
  if (parts.length === 1) return true;
  if (!isFiniteDecimal(parts[1])) return false;
  const angle = Number(parts[1]);
  return angle >= 0 && angle <= 90;
}

/**
 * `THICKEN <distance>`: one positive finite wall thickness in
 * `(0, 1000000]`. Mirrors `thicken_argument.rs`.
 */
export function isThickenArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 1 || !isFiniteDecimal(parts[0])) return false;
  const distance = Number(parts[0]);
  return distance > 0 && distance <= 1_000_000;
}

/**
 * `DRAWTITLE <title|sheet|scale> <text>`: one of the three title-block field
 * words and the trimmed text tail (256 UTF-8 bytes at most, empty allowed).
 * Mirrors `drawtitle_argument.rs::drawtitle_argument` plus the host's
 * `DrawingTitleField::from_token` word set.
 */
export function isDrawTitleArgument(argument: string): boolean {
  const trimmed = argument.trimStart();
  if (trimmed === '') return false;
  const separated = trimmed.search(/\s/);
  const field = (separated < 0 ? trimmed : trimmed.slice(0, separated)).toUpperCase();
  if (field !== 'TITLE' && field !== 'SHEET' && field !== 'SCALE') return false;
  const value = separated < 0 ? '' : trimmed.slice(separated).trim();
  return byteLength(value) <= 256;
}

/**
 * `DRAWDIM <x1> <y1> <x2> <y2>`: four finite paper coordinates naming two
 * distinct points. Mirrors `drawtitle_argument.rs::drawdim_argument`.
 */
export function isDrawDimArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 4) return false;
  if (!parts.every(isFiniteDecimal)) return false;
  const values = parts.map(Number);
  return values[0] !== values[2] || values[1] !== values[3];
}

/**
 * `DRAWVIEW <DIRECTION> [SCALE <factor>] [ROTATE <deg>] [HIDDEN]`: one of the nine
 * supported direction words (`FRONT|RIGHT|LEFT|BACK|BOTTOM|ISO|DIMETRIC|TRIMETRIC|STANDARD`)
 * followed by at most one finite scale in `(0, 1000]` and at most one finite
 * rotation in degrees, in either order, and an optional standalone `HIDDEN`
 * token (any position, at most once). `HIDDEN` is accepted for the five
 * orthographic and three axonometric directions; `STANDARD` with `ROTATE` and
 * `STANDARD` with `HIDDEN` stay syntactically accepted here; the host refuses
 * them by `drawing.view_rotate` / `drawing.view_hidden`. Mirrors
 * `drawtitle_argument.rs::drawview_argument`.
 */
export function isDrawViewArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const direction = parts[0].toUpperCase();
  const directions = [
    'FRONT',
    'RIGHT',
    'LEFT',
    'BACK',
    'BOTTOM',
    'ISO',
    'DIMETRIC',
    'TRIMETRIC',
    'STANDARD',
  ];
  if (!directions.includes(direction)) return false;
  let seenScale = false;
  let seenRotate = false;
  let seenHidden = false;
  for (let index = 1; index < parts.length; ) {
    const keyword = parts[index].toUpperCase();
    if (keyword === 'HIDDEN') {
      if (seenHidden) return false;
      seenHidden = true;
      index += 1;
      continue;
    }
    if (index + 1 >= parts.length) return false;
    const valueText = parts[index + 1];
    if (keyword === 'SCALE') {
      if (seenScale || !isFiniteDecimal(valueText)) return false;
      seenScale = true;
      const scale = Number(valueText);
      if (!(scale > 0 && scale <= 1000)) return false;
    } else if (keyword === 'ROTATE') {
      if (seenRotate || !isFiniteDecimal(valueText)) return false;
      seenRotate = true;
    } else {
      return false;
    }
    index += 2;
  }
  return true;
}

const SOURCE_VIEW_DIRECTIONS: readonly string[] = [
  'FRONT',
  'BACK',
  'LEFT',
  'RIGHT',
  'TOP',
  'BOTTOM',
  'ISO',
  'DIMETRIC',
  'TRIMETRIC',
];

function isSourceViewArgument(argument: string, directions: readonly string[]): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  // The direction and the options may appear in any order; the direction token
  // must appear exactly once.
  const directionIndex = parts.findIndex(part => directions.includes(part.toUpperCase()));
  if (directionIndex < 0) return false;
  if (parts.some((part, index) =>
    index !== directionIndex && directions.includes(part.toUpperCase()))) return false;
  let seenScale = false;
  let seenHidden = false;
  for (let index = 0; index < parts.length; ) {
    if (index === directionIndex) {
      index += 1;
      continue;
    }
    const keyword = parts[index].toUpperCase();
    if (keyword === 'HIDDEN') {
      if (seenHidden) return false;
      seenHidden = true;
      index += 1;
      continue;
    }
    if (index + 1 >= parts.length) return false;
    const valueText = parts[index + 1];
    if (keyword !== 'SCALE' || seenScale || !isFiniteDecimal(valueText)) return false;
    seenScale = true;
    const scale = Number(valueText);
    if (!(scale > 0 && scale <= 1000)) return false;
    index += 2;
  }
  return true;
}

/**
 * `VIEWBASE <DIRECTION> [SCALE <factor>] [HIDDEN]`: one of the nine source-view
 * directions (`FRONT|BACK|LEFT|RIGHT|TOP|BOTTOM|ISO|DIMETRIC|TRIMETRIC`),
 * optional finite `SCALE` in `(0, 1000]` and an optional standalone `HIDDEN`
 * token, each at most once in any order. The host owns the selection, layout,
 * exact-body and budget refusals. Mirrors
 * `drawtitle_argument_drawdim.rs::parse_source_view_argument`.
 */
export function isViewBaseArgument(argument: string): boolean {
  return isSourceViewArgument(argument, SOURCE_VIEW_DIRECTIONS);
}

/**
 * `VIEWPROJ <DIRECTION> [SCALE <factor>] [HIDDEN]`: the same direction/scale/
 * hidden grammar as `VIEWBASE`; the host owns the parent-view, source and
 * budget refusals. Mirrors
 * `drawtitle_argument_drawdim.rs::parse_source_view_argument`.
 */
export function isViewProjArgument(argument: string): boolean {
  return isSourceViewArgument(argument, SOURCE_VIEW_DIRECTIONS);
}

function isDerivedViewArgument(argument: string, coordinates: number, allowAngle: boolean): boolean {
  const parts = tokens(argument);
  if (parts.length < coordinates) return false;
  for (const word of parts.slice(0, coordinates)) {
    if (!isFiniteDecimal(word)) return false;
  }
  let seenScale = false;
  let seenHidden = false;
  let seenAngle = false;
  let index = coordinates;
  while (index < parts.length) {
    const keyword = parts[index].toUpperCase();
    if (keyword === 'HIDDEN') {
      if (seenHidden) return false;
      seenHidden = true;
      index += 1;
      continue;
    }
    if (index + 1 >= parts.length) return false;
    const valueText = parts[index + 1];
    if (keyword === 'SCALE') {
      if (seenScale || !isFiniteDecimal(valueText)) return false;
      seenScale = true;
      const scale = Number(valueText);
      if (!(scale > 0 && scale <= 1000)) return false;
    } else if (allowAngle && keyword === 'ANGLE') {
      if (seenAngle || !isFiniteDecimal(valueText)) return false;
      seenAngle = true;
    } else {
      return false;
    }
    index += 2;
  }
  return true;
}

/**
 * `VIEWDETAIL <x> <y> <radius> [SCALE <factor>] [HIDDEN]`: three finite
 * parent-view coordinates followed by optional `SCALE` in `(0, 1000]` and an
 * optional standalone `HIDDEN` token, each at most once in any order. The host
 * owns the radius range, the parent-view lookup and the empty/budget refusals.
 * Mirrors `drawtitle_argument_drawdim.rs::parse_viewdetail_argument`.
 */
export function isViewDetailArgument(argument: string): boolean {
  return isDerivedViewArgument(argument, 3, false);
}

/**
 * `VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE <deg>] [SCALE <factor>] [HIDDEN]`:
 * four finite parent-view cut-line coordinates followed by optional finite
 * `ANGLE`, `SCALE` in `(0, 1000]` and a standalone `HIDDEN` token, each at most
 * once in any order. Mirrors
 * `drawtitle_argument_drawdim.rs::parse_viewsection_argument`.
 */
export function isViewSectionArgument(argument: string): boolean {
  return isDerivedViewArgument(argument, 4, true);
}

/**
 * `SECTIONVIEW x1 y1 x2 y2 [ANGLE <deg>] [SCALE <factor>]
 * [VIEWSCALE <factor>] [PATTERN ANSI31|ANSI32|ANSI37]`: four finite model
 * coordinates (even token count) and optional keyword/value pairs in any
 * order, each keyword at most once. `ANGLE` is any finite value; `SCALE` and
 * `VIEWSCALE` are finite in `(0, 1000]`; `PATTERN` is one of the three ANSI
 * pattern names (case-insensitive). Mirrors
 * `drawtitle_argument.rs::parse_sectionview_argument`.
 */
export function isSectionViewArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 4 || parts.length % 2 !== 0) return false;
  if (!parts.slice(0, 4).every(isFiniteDecimal)) return false;
  const seen = new Set<string>();
  for (let index = 4; index < parts.length; index += 2) {
    const keyword = parts[index].toUpperCase();
    const valueText = parts[index + 1];
    if (seen.has(keyword)) return false;
    if (keyword === 'ANGLE') {
      if (!isFiniteDecimal(valueText)) return false;
    } else if (keyword === 'SCALE' || keyword === 'VIEWSCALE') {
      if (!isFiniteDecimal(valueText)) return false;
      const value = Number(valueText);
      if (!(value > 0 && value <= 1000)) return false;
    } else if (keyword === 'PATTERN') {
      const pattern = valueText.toUpperCase();
      if (pattern !== 'ANSI31' && pattern !== 'ANSI32' && pattern !== 'ANSI37') return false;
    } else {
      return false;
    }
    seen.add(keyword);
  }
  return true;
}

/** Split the optional trailing `SCALE <factor>` from a `DETAILVIEW` boundary. */
function detailBoundaryWithScale(words: readonly string[]): readonly string[] | null {
  const position = words.findIndex(word => word.toUpperCase() === 'SCALE');
  if (position < 0) return words;
  const tail = words.slice(position + 1);
  if (tail.length !== 1 || !isFiniteDecimal(tail[0])) return null;
  const scale = Number(tail[0]);
  if (!(scale > 0 && scale <= 1000)) return null;
  return words.slice(0, position);
}

/**
 * `DETAILVIEW cx cy r` / `DETAILVIEW RECT x1 y1 x2 y2` /
 * `DETAILVIEW POLY x1 y1 x2 y2 ...` / `DETAILVIEW ELLIPSE cx cy rx ry
 * [angle-deg]`, each with an optional `SCALE <factor>` in `(0, 1000]`.
 * Mirrors `drawtitle_argument.rs::parse_detailview_argument` and the
 * `detail_poly_argument.rs` / `detail_ellipse_argument.rs` siblings: `POLY`
 * needs an even list of at least six finite values, `ELLIPSE` four or five
 * finite values with positive semi-axes, `RECT` exactly four finite values and
 * the circle form exactly three; the circle radius is not range-checked here
 * (the session parser leaves that to the host).
 */
export function isDetailViewArgument(argument: string): boolean {
  const words = tokens(argument);
  if (words.length === 0) return false;
  const first = words[0].toUpperCase();
  if (first === 'POLY' || first === 'ELLIPSE' || first === 'RECT') {
    const boundary = detailBoundaryWithScale(words);
    if (boundary === null) return false;
    const values = boundary.slice(1);
    if (first === 'RECT') {
      return values.length === 4 && values.every(isFiniteDecimal);
    }
    if (first === 'POLY') {
      return values.length >= 6 && values.length % 2 === 0 && values.every(isFiniteDecimal);
    }
    if (values.length !== 4 && values.length !== 5) return false;
    if (!values.every(isFiniteDecimal)) return false;
    return Number(values[2]) > 0 && Number(values[3]) > 0;
  }
  const boundary = detailBoundaryWithScale(words);
  if (boundary === null || boundary.length !== 3) return false;
  return boundary.every(isFiniteDecimal);
}
export { CONTROL, SWEEP_TWIST_MAX_DEGREES, U32_MAX, U64_MAX, byteLength, detailBoundaryWithScale, isBomKey, isFiniteDecimal, isPositiveFiniteDecimal, isPositiveItem, isViewDetailArgument, isViewSectionArgument, parseUnsigned, splitWhitespaceLimit };
