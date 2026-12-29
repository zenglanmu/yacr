// The typed drawing-symbol write lines used by the Symbols panel and its tests.
//
// These are static paper annotations: the host places a balloon, a datum
// feature, a geometric-tolerance frame, a surface-finish marker or a hole
// callout from paper coordinates and text. The builders return `null` for
// anything the host's argument grammar cannot carry, so the panel reports the
// invalid input before any IPC. Coordinates are numbers, never quoted strings;
// the text stays the last (free-form) token. The byte caps mirror the host:
// GEOMTOL and HOLECALLOUT take up to 128 UTF-8 bytes, SURFACEFINISH up to 64.
//
// `WELDSYMBOL <kind> <length> <angle> [LEADER <x> <y>]` is the one symbol
// write that takes no paper coordinates for the symbol itself: the host
// attaches the symbol to the single selected weld bead and prints it on the
// first drawing sheet. An optional paper-space leader target adds the
// `LEADER <x> <y>` tail. Its kind list mirrors `WeldSymbol::KINDS` in
// `crates/cad-app/src/app_weldment/weldment_member.rs` (order and spelling),
// and its bounds mirror `WeldSymbol::validate`: 0 < length <= 1000 and
// 0 <= angle <= 90.
const CONTROL = /[\u0000-\u001f\u007f-\u009f]/;

function coordinate(value: string | number): number | null {
  const number = typeof value === 'number' ? value : Number(value);
  return Number.isFinite(number) ? number : null;
}

/** A finite number written in plain decimal notation (no hex or exponent). */
function decimal(value: string | number): number | null {
  if (typeof value === 'number') return Number.isFinite(value) ? value : null;
  const trimmed = value.trim();
  if (!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)$/.test(trimmed)) return null;
  const number = Number(trimmed);
  return Number.isFinite(number) ? number : null;
}

function position(x: string | number, y: string | number): [number, number] | null {
  const px = coordinate(x);
  const py = coordinate(y);
  if (px === null || py === null) return null;
  return [px, py];
}

/** A positive integer item number, normalised from a number or digit string. */
function itemNumber(value: string | number): number | null {
  if (typeof value === 'number') {
    return Number.isSafeInteger(value) && value > 0 ? value : null;
  }
  const trimmed = value.trim();
  if (!/^[0-9]+$/.test(trimmed)) return null;
  const number = Number(trimmed);
  return Number.isSafeInteger(number) && number > 0 ? number : null;
}

/** Trimmed, non-empty, control-free text within the host's UTF-8 byte cap. */
function annotationText(text: string, maxBytes: number): string | null {
  const label = text.trim();
  if (label === '' || CONTROL.test(label)) return null;
  if (new TextEncoder().encode(label).length > maxBytes) return null;
  return label;
}

/** The four stacked-balloon directions, in `BalloonStackDirection::from_token` order. */
export const BALLOON_STACK_DIRECTIONS = ['UP', 'DOWN', 'LEFT', 'RIGHT'] as const;

/** One stacked-balloon direction; `UP` is the default. */
export type BalloonStackDirection = (typeof BALLOON_STACK_DIRECTIONS)[number];

/** The host accepts one to 64 positive integer items in one stack. */
export const BALLOON_STACK_MAX_ITEMS = 64;

/**
 * The stack command's input fields. `items` and `leaders` accept the comma or
 * whitespace separated text the Symbols panel binds to, or an explicit list.
 * Empty optional fields omit their keyword so the host's own defaults stay in
 * force (UP, 2 mm, CIRCLE, no SIZE, no LEADER).
 */
export interface BalloonStackInput {
  readonly x: string | number;
  readonly y: string | number;
  readonly items: string | readonly (string | number)[];
  readonly direction?: string;
  readonly spacing?: string | number;
  readonly shape?: BalloonShape | string;
  readonly size?: string | number;
  readonly leaders?: string | readonly (string | number)[];
}

/** A finite number written as a plain decimal or exponent (no hex/NaN/inf). */
function finiteDecimal(value: string | number): number | null {
  if (typeof value === 'number') return Number.isFinite(value) ? value : null;
  const trimmed = value.trim();
  if (!/^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(trimmed)) return null;
  const number = Number(trimmed);
  return Number.isFinite(number) ? number : null;
}

/** Split a comma/whitespace separated list; an empty list stays empty. */
function listTokens(value: string | readonly (string | number)[]): string[] {
  if (typeof value === 'string') {
    const trimmed = value.trim();
    return trimmed === '' ? [] : trimmed.split(/[\s,]+/);
  }
  return value.map(entry => String(entry).trim());
}

/**
 * `BALLOONSTACK <x> <y> <item> [<item> ...] [DIRECTION UP|DOWN|LEFT|RIGHT]
 * [SPACING <mm>] [SHAPE ...] [SIZE TIGHT|<mm>] [LEADER <tx> <ty> ...]`: the
 * stacked form of `BALLOON`, with 1..64 positive integer items, finite paper
 * coordinates and optional keywords emitted in the documented canonical order.
 * The thirteen other shapes mirror `BALLOON_SHAPES`; `CIRCLE` is the default
 * and omits `SHAPE`, matching `balloonCommand`. `spacing` must be a finite
 * `0 <= spacing <= 1000`; `size` is `TIGHT` (case-insensitive) or finite
 * `0 < size <= 1000`; `leaders` must carry exactly `2 * items` finite targets
 * (or be empty). Any malformed input returns `null` so the panel never sends
 * a command the host grammar refuses.
 */
export function balloonStackCommand(input: BalloonStackInput): string | null {
  const px = finiteDecimal(input.x);
  const py = finiteDecimal(input.y);
  if (px === null || py === null) return null;
  const itemTokens = listTokens(input.items);
  if (itemTokens.length === 0 || itemTokens.length > BALLOON_STACK_MAX_ITEMS) return null;
  const items: number[] = [];
  for (const token of itemTokens) {
    const item = itemNumber(token);
    if (item === null) return null;
    items.push(item);
  }
  const direction = (input.direction ?? '').trim().toUpperCase();
  if (direction !== '' && !(BALLOON_STACK_DIRECTIONS as readonly string[]).includes(direction)) {
    return null;
  }
  const spacingText = input.spacing === undefined ? '' : String(input.spacing).trim();
  let spacing: number | null = null;
  if (spacingText !== '') {
    spacing = finiteDecimal(input.spacing as string | number);
    if (spacing === null || spacing < 0 || spacing > 1000) return null;
  }
  const shapeText = String(input.shape ?? '').trim().toUpperCase();
  const shapeToken = shapeText === '' ? 'CIRCLE' : shapeText;
  if (!(BALLOON_SHAPES as readonly string[]).includes(shapeToken)) return null;
  const sizeText = input.size === undefined ? '' : String(input.size).trim();
  let size: string | null = null;
  if (sizeText !== '') {
    if (sizeText.toUpperCase() === 'TIGHT') {
      size = 'TIGHT';
    } else {
      const value = finiteDecimal(input.size as string | number);
      if (value === null || value <= 0 || value > 1000) return null;
      size = String(value);
    }
  }
  const leaderTokens = listTokens(input.leaders ?? '');
  let leaderTail = '';
  if (leaderTokens.length > 0) {
    if (leaderTokens.length !== items.length * 2) return null;
    const targets: number[] = [];
    for (const token of leaderTokens) {
      const target = finiteDecimal(token);
      if (target === null) return null;
      targets.push(target);
    }
    leaderTail = ` LEADER ${targets.join(' ')}`;
  }
  let command = `BALLOONSTACK ${px} ${py} ${items.join(' ')}`;
  if (direction !== '') command = `${command} DIRECTION ${direction}`;
  if (spacing !== null) command = `${command} SPACING ${spacing}`;
  if (shapeToken !== 'CIRCLE') command = `${command} SHAPE ${shapeToken}`;
  if (size !== null) command = `${command} SIZE ${size}`;
  return `${command}${leaderTail}`;
}

/** The fourteen static balloon style tokens, in `SHAPE` token order. */
export const BALLOON_SHAPES = ['CIRCLE', 'SQUARE', 'TRIANGLE', 'HEXAGON', 'DIAMOND', 'FLAG', 'PENTAGON', 'FLAG_TRIANGLE', 'CIRCULAR_SPLIT_LINE', 'BOX', 'SQUARE_SPLIT_LINE', 'NONE', 'UNDERLINE', 'SQUARE_CIRCLE_INSPECTION'] as const;

/** One static paper balloon style; `CIRCLE` is the default. */
export type BalloonShape = (typeof BALLOON_SHAPES)[number];

/**
 * `BALLOON <n> <x> <y> [LEADER <tx> <ty>] [SHAPE ...] [SIZE TIGHT|<mm>]`: one
 * positive integer item at paper x/y, plus an optional paper leader target, a
 * static paper shape and an optional outline size. Both leader targets empty
 * leaves the old three-token form; filling only one or a non-finite target
 * returns `null`. The default `CIRCLE` keeps the old command text with no
 * `SHAPE` tail; any other shape appends `SHAPE <token>` after the optional
 * leader. `size` empty/blank omits `SIZE` and keeps every legacy output
 * verbatim; `TIGHT` (case-insensitive) or a finite number `0 < size <= 1000`
 * appends `SIZE TIGHT` or the canonical `SIZE <number>` after the shape.
 */
export function balloonCommand(
  item: string | number,
  x: string | number,
  y: string | number,
  leaderX: string | number = '',
  leaderY: string | number = '',
  shape: BalloonShape = 'CIRCLE',
  size: string | number = '',
): string | null {
  const number = itemNumber(item);
  const at = position(x, y);
  if (number === null || at === null) return null;
  const token = shape.trim().toUpperCase();
  if (!(BALLOON_SHAPES as readonly string[]).includes(token)) return null;
  const base = `BALLOON ${number} ${at[0]} ${at[1]}`;
  const hasLeaderX = !(typeof leaderX === 'string' && leaderX.trim() === '');
  const hasLeaderY = !(typeof leaderY === 'string' && leaderY.trim() === '');
  let command = base;
  if (hasLeaderX || hasLeaderY) {
    if (!hasLeaderX || !hasLeaderY) return null;
    const targetX = coordinate(leaderX);
    const targetY = coordinate(leaderY);
    if (targetX === null || targetY === null) return null;
    command = `${base} LEADER ${targetX} ${targetY}`;
  }
  if (token !== 'CIRCLE') command = `${command} SHAPE ${token}`;
  const hasSize = !(typeof size === 'string' && size.trim() === '');
  if (hasSize) {
    const text = typeof size === 'string' ? size.trim() : String(size);
    if (text.toUpperCase() === 'TIGHT') {
      command = `${command} SIZE TIGHT`;
    } else {
      const decimalSize = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(text);
      const value = typeof size === 'number' ? size : decimalSize ? Number(text) : Number.NaN;
      if (!Number.isFinite(value) || value <= 0 || value > 1000) return null;
      command = `${command} SIZE ${value}`;
    }
  }
  return command;
}

/**
 * `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`: one 1–2 character ASCII
 * datum label at paper x/y, plus an optional paper leader target. Both leader
 * targets empty leaves the old three-token form; filling only one or a
 * non-finite target returns `null`.
 */
export function datumFeatureCommand(
  letter: string,
  x: string | number,
  y: string | number,
  leaderX: string | number = '',
  leaderY: string | number = '',
): string | null {
  const label = letter.trim();
  if (!/^[A-Z0-9]{1,2}$/.test(label)) return null;
  const at = position(x, y);
  if (at === null) return null;
  const base = `DATUMFEATURE ${label} ${at[0]} ${at[1]}`;
  const hasLeaderX = !(typeof leaderX === 'string' && leaderX.trim() === '');
  const hasLeaderY = !(typeof leaderY === 'string' && leaderY.trim() === '');
  if (!hasLeaderX && !hasLeaderY) return base;
  if (!hasLeaderX || !hasLeaderY) return null;
  const targetX = coordinate(leaderX);
  const targetY = coordinate(leaderY);
  if (targetX === null || targetY === null) return null;
  return `${base} LEADER ${targetX} ${targetY}`;
}

/**
 * `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`: one non-empty, control-free
 * text of ≤128 bytes at paper x/y, plus an optional paper leader target. Both
 * leader targets empty leaves the old three-token form; filling only one or a
 * non-finite target returns `null`. The leader sits between the coordinates
 * and the free text.
 */
export function geomTolCommand(
  x: string | number,
  y: string | number,
  text: string,
  leaderX: string | number = '',
  leaderY: string | number = '',
): string | null {
  const at = position(x, y);
  if (at === null) return null;
  const label = annotationText(text, 128);
  if (label === null) return null;
  const base = `GEOMTOL ${at[0]} ${at[1]}`;
  const hasLeaderX = !(typeof leaderX === 'string' && leaderX.trim() === '');
  const hasLeaderY = !(typeof leaderY === 'string' && leaderY.trim() === '');
  if (!hasLeaderX && !hasLeaderY) return `${base} ${label}`;
  if (!hasLeaderX || !hasLeaderY) return null;
  const targetX = coordinate(leaderX);
  const targetY = coordinate(leaderY);
  if (targetX === null || targetY === null) return null;
  return `${base} LEADER ${targetX} ${targetY} ${label}`;
}

/**
 * `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>`: one non-empty,
 * control-free text of ≤64 bytes at paper x/y, plus an optional paper leader
 * target. Both leader targets empty leaves the old three-token form; filling
 * only one or a non-finite target returns `null`. The leader sits between the
 * coordinates and the free text.
 */
export function surfaceFinishCommand(
  x: string | number,
  y: string | number,
  text: string,
  leaderX: string | number = '',
  leaderY: string | number = '',
): string | null {
  const at = position(x, y);
  if (at === null) return null;
  const label = annotationText(text, 64);
  if (label === null) return null;
  const base = `SURFACEFINISH ${at[0]} ${at[1]}`;
  const hasLeaderX = !(typeof leaderX === 'string' && leaderX.trim() === '');
  const hasLeaderY = !(typeof leaderY === 'string' && leaderY.trim() === '');
  if (!hasLeaderX && !hasLeaderY) return `${base} ${label}`;
  if (!hasLeaderX || !hasLeaderY) return null;
  const targetX = coordinate(leaderX);
  const targetY = coordinate(leaderY);
  if (targetX === null || targetY === null) return null;
  return `${base} LEADER ${targetX} ${targetY} ${label}`;
}

/**
 * `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`: one non-empty,
 * control-free text of ≤128 bytes at paper x/y, plus an optional paper leader
 * target. Both leader targets empty leaves the old three-token form; filling
 * only one or a non-finite target returns `null`. The leader sits between the
 * coordinates and the free text.
 */
export function holeCalloutCommand(
  x: string | number,
  y: string | number,
  text: string,
  leaderX: string | number = '',
  leaderY: string | number = '',
): string | null {
  const at = position(x, y);
  if (at === null) return null;
  const label = annotationText(text, 128);
  if (label === null) return null;
  const base = `HOLECALLOUT ${at[0]} ${at[1]}`;
  const hasLeaderX = !(typeof leaderX === 'string' && leaderX.trim() === '');
  const hasLeaderY = !(typeof leaderY === 'string' && leaderY.trim() === '');
  if (!hasLeaderX && !hasLeaderY) return `${base} ${label}`;
  if (!hasLeaderX || !hasLeaderY) return null;
  const targetX = coordinate(leaderX);
  const targetY = coordinate(leaderY);
  if (targetX === null || targetY === null) return null;
  return `${base} LEADER ${targetX} ${targetY} ${label}`;
}

/**
 * The six weld-symbol kinds the host accepts, in `WeldSymbol::KINDS` order.
 * Source: `crates/cad-app/src/app_weldment/weldment_member.rs`.
 */
export const WELD_SYMBOL_KINDS = ['FILLET', 'SQUARE', 'V', 'BEVEL', 'U', 'J'] as const;

/**
 * `WELDSYMBOL <kind> <length> <angle> [LEADER <x> <y>]` for the selected weld
 * bead: one of the six kinds (input case is normalised to upper case), a plain
 * decimal length in `(0, 1000]` and a plain decimal angle in `[0, 90]`.
 * Both leader targets empty leaves the old three-token form; filling only one
 * or a non-finite/non-decimal target returns `null`.
 */
export function weldSymbolCommand(
  kind: string,
  lengthText: string | number,
  angleText: string | number,
  leaderX: string | number = '',
  leaderY: string | number = '',
): string | null {
  const token = kind.trim().toUpperCase();
  if (!(WELD_SYMBOL_KINDS as readonly string[]).includes(token)) return null;
  const length = decimal(lengthText);
  if (length === null || length <= 0 || length > 1000) return null;
  const angle = decimal(angleText);
  if (angle === null || angle < 0 || angle > 90) return null;
  const base = `WELDSYMBOL ${token} ${length} ${angle}`;
  const hasLeaderX = !(typeof leaderX === 'string' && leaderX.trim() === '');
  const hasLeaderY = !(typeof leaderY === 'string' && leaderY.trim() === '');
  if (!hasLeaderX && !hasLeaderY) return base;
  if (!hasLeaderX || !hasLeaderY) return null;
  const targetX = decimal(leaderX);
  const targetY = decimal(leaderY);
  if (targetX === null || targetY === null) return null;
  return `${base} LEADER ${targetX} ${targetY}`;
}
