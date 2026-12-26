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

/** The standard metric coarse thread designations (mirror of Rust). */
const METRIC_THREAD_NAMES = ['M3', 'M4', 'M5', 'M6', 'M8', 'M10', 'M12', 'M16', 'M20'];

/** A `THREAD` value token: a standard designation or a positive decimal. */
function isThreadValue(token: string): boolean {
  return METRIC_THREAD_NAMES.includes(token.toUpperCase()) || isPositiveDecimal(token);
}

/**
 * Whether `argument` is the `HOLE` syntax: the explicit four-token head
 * (`<x> <y> <diameter> <depth|THROUGH>`) or the `POINT`/`FACE` two-token head
 * (`<diameter> <depth|THROUGH>`), optionally followed by one `CBORE`/`CSINK`
 * keyword and two positive values, optionally followed by
 * `THREAD <nominal|standard>` (case-insensitive keyword; a positive decimal
 * nominal or a standard metric coarse thread name M3, M4, M5, M6, M8, M10,
 * M12, M16 or M20, case-insensitive). No keyword may repeat and `THREAD` must
 * be last.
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
