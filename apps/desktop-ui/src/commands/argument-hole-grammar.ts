// The mechanical `HOLE` token grammar, split out of `argument-commands.ts` so
// adding the optional `THREAD <nominal>` decoration does not push that table
// past the 1000-line code gate.
//
// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
// CSINK <diameter> <angle>] [THREAD <nominal>]`, `HOLE POINT <diameter>
// <depth|THROUGH> [...] [THREAD <nominal>]` and `HOLE FACE <diameter>
// <depth|THROUGH> [...] [THREAD <nominal|standard>]`. This is the local syntax
// gate only: the host owns the `(0, 180)` countersink angle, the selection,
// face/plane resolution, body bounds, the cross-value counterbore/countersink
// rules and (for `THREAD`) `nominal > main hole diameter` and the standard
// thread tap-drill diameter.
import { isPositiveDecimal, isSignedDecimal, tokens } from './argument-clip-grammar.ts';

function isFeatureKeyword(token: string): boolean {
  const upper = token.toUpperCase();
  return upper === 'CBORE' || upper === 'CSINK';
}

/** The standard metric coarse and fine thread designations (mirror of Rust). */
const METRIC_THREAD_NAMES = [
  'M3', 'M3x0.35', 'M4', 'M4x0.5', 'M5', 'M5x0.5', 'M6', 'M6x0.75', 'M8', 'M8x1',
  'M10', 'M10x1.25', 'M12', 'M12x1.25', 'M14x1.5', 'M16', 'M16x1.5', 'M18x1.5',
  'M20', 'M20x1.5', 'M24', 'M24x2', 'M30', 'M30x2', 'M36', 'M36x3',
];

/** The unified inch UNC/UNF thread designations, including numbered sizes (mirror of Rust). */
const INCH_THREAD_NAMES = [
  '#4-40', '#6-32', '#8-32', '#10-24', '#10-32',
  '1/4-20', '1/4-28', '5/16-18', '5/16-24', '3/8-16', '3/8-24',
  '7/16-14', '1/2-13', '1/2-20', '5/8-11', '3/4-10', '3/4-16',
  '7/8-9', '7/8-14', '1-8', '1-12', '1-1/4-7', '1-1/4-12',
];

/** The BSPP (ISO 228) parallel pipe thread designations (mirror of Rust). */
const PIPE_THREAD_NAMES = [
  'G1/8', 'G1/4', 'G3/8', 'G1/2', 'G3/4',
  'G1', 'G1-1/4', 'G1-1/2', 'G2',
];

/** The BSPT (ISO 7-1 / BS 21) taper pipe thread designations (mirror of Rust). */
const BSPT_THREAD_NAMES = [
  'R1/8', 'R1/4', 'R3/8', 'R1/2', 'R3/4',
  'R1', 'R1-1/4', 'R1-1/2', 'R2',
];

/** The NPT (ASME B1.20.1) taper pipe thread designations (mirror of Rust). */
const NPT_THREAD_NAMES = [
  'NPT1/8', 'NPT1/4', 'NPT3/8', 'NPT1/2', 'NPT3/4',
  'NPT1', 'NPT1-1/4', 'NPT1-1/2', 'NPT2',
];

/** A custom thread `<prefix><major>x<pitch>`: positive finite decimals, pitch < major. */
function isCustomPairThread(token: string, pattern: RegExp): boolean {
  const match = pattern.exec(token);
  if (match === null) return false;
  const major = Number(match[1]);
  const pitch = Number(match[2]);
  return Number.isFinite(major) && Number.isFinite(pitch)
    && major > 0 && pitch > 0 && pitch < major
    && major <= 1_000_000 && pitch <= 1_000_000;
}

/** A custom metric thread `M<major>x<pitch>`. */
function isCustomMetricThread(token: string): boolean {
  return isCustomPairThread(token, /^[Mm]([0-9]+(?:\.[0-9]+)?)[xX]([0-9]+(?:\.[0-9]+)?)$/);
}

/** A custom metric trapezoidal thread `Tr<major>x<pitch>` (`Tr`/`TR` case-insensitive). */
function isCustomTrapezoidalThread(token: string): boolean {
  return isCustomPairThread(token, /^[Tt][Rr]([0-9]+(?:\.[0-9]+)?)[xX]([0-9]+(?:\.[0-9]+)?)$/);
}

/** A `THREAD` value token: a standard designation, a custom thread or a positive decimal. */
function isThreadValue(token: string): boolean {
  const upper = token.toUpperCase();
  return METRIC_THREAD_NAMES.some(name => name.toUpperCase() === upper)
    || INCH_THREAD_NAMES.some(name => name.toUpperCase() === upper)
    || PIPE_THREAD_NAMES.some(name => name.toUpperCase() === upper)
    || BSPT_THREAD_NAMES.some(name => name.toUpperCase() === upper)
    || NPT_THREAD_NAMES.some(name => name.toUpperCase() === upper)
    || isCustomMetricThread(token)
    || isCustomTrapezoidalThread(token)
    || isPositiveDecimal(token);
}

/**
 * Whether `argument` is the `HOLE` syntax: the explicit four-token head
 * (`<x> <y> <diameter> <depth|THROUGH>`) or the `POINT`/`FACE` two-token head
 * (`<diameter> <depth|THROUGH>`), optionally followed by one `CBORE`/`CSINK`
 * keyword and two positive values, optionally followed by
 * `THREAD <nominal|standard>` (case-insensitive keyword; a positive decimal
 * nominal, a standard metric coarse or fine thread name (M3, M3x0.35, M4,
 * M4x0.5, M5, M5x0.5, M6, M6x0.75, M8, M8x1, M10, M10x1.25, M12, M12x1.25,
 * M14x1.5, M16, M16x1.5, M18x1.5, M20, M20x1.5, M24, M24x2, M30, M30x2,
 * M36, M36x3) or a unified inch UNC/UNF thread name (#4-40, #6-32, #8-32,
 * #10-24, #10-32, 1/4-20, 1/4-28, 5/16-18, 5/16-24, 3/8-16, 3/8-24, 7/16-14,
 * 1/2-13, 1/2-20, 5/8-11, 3/4-10, 3/4-16, 7/8-9, 7/8-14, 1-8, 1-12, 1-1/4-7,
 * 1-1/4-12), a BSPP parallel pipe thread name (G1/8, G1/4, G3/8, G1/2,
 * G3/4, G1, G1-1/4, G1-1/2, G2), a BSPT taper pipe thread name (R1/8,
 * R1/4, R3/8, R1/2, R3/4, R1, R1-1/4, R1-1/2, R2) or an NPT taper pipe thread
 * name (NPT1/8, NPT1/4, NPT3/8, NPT1/2, NPT3/4, NPT1, NPT1-1/4, NPT1-1/2,
 * NPT2), only the canonical spelling with an upper/lowercase `G`, `R` or
 * `NPT`; the three tables stay separate;
 * case-insensitive, a custom metric thread
 * `M<major>x<pitch>` or a custom metric trapezoidal thread
 * `Tr<major>x<pitch>` (prefix and `x`/`X` case-insensitive, both numbers
 * finite positive plain decimals, pitch smaller than the major diameter, both
 * at most 1e6). No keyword may repeat and `THREAD` must be last.
 */
export function isHoleArgument(argument: string): boolean {
  const parts = tokens(argument);
  const selected = parts[0]?.toUpperCase() === 'FACE' || parts[0]?.toUpperCase() === 'POINT';
  const head = selected ? parts.slice(1) : parts;
  const baseLength = selected ? 2 : 4;
  if (head.length < baseLength) return false;
  if (!selected && (!isSignedDecimal(head[0]) || !isSignedDecimal(head[1]))) return false;
  const diameterIndex = selected ? 0 : 2;
  if (!isPositiveDecimal(head[diameterIndex])) return false;
  const depthIndex = diameterIndex + 1;
  if (!(head[depthIndex].toUpperCase() === 'THROUGH' || isPositiveDecimal(head[depthIndex]))) {
    return false;
  }
  const rest = head.slice(baseLength);
  if (rest.length === 0) return true;
  if (rest.length === 2) {
    return rest[0].toUpperCase() === 'THREAD' && isThreadValue(rest[1]);
  }
  if (rest.length === 3) {
    return isFeatureKeyword(rest[0]) && isPositiveDecimal(rest[1]) && isPositiveDecimal(rest[2]);
  }
  if (rest.length === 5) {
    return isFeatureKeyword(rest[0])
      && isPositiveDecimal(rest[1])
      && isPositiveDecimal(rest[2])
      && rest[3].toUpperCase() === 'THREAD'
      && isThreadValue(rest[4]);
  }
  return false;
}
