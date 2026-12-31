// `SPLINEDIT <option>` typed NURBS edits: the local syntax mirror only; the host
// (`cad-ui-core::session::splinedit` + `cad-app::app_splinedit`) stays the
// authority for selection, space, index, knot-span and closure refusals.
//
// * `MOVE <index> <x> <y> [<z>]` — move one control point;
// * `ADD <index>` / `ADD <index> <x> <y> [<z>]` — insert a control point (with
//   coordinates the inserted point is placed there);
// * `DELETE <index>` — delete one control point;
// * `CLOSE` / `OPEN` / `REVERSE` — closure and direction;
// * `WEIGHT <index> <w>` — set one control-point weight;
// * `ELEVATE [<new_degree>]` — exact degree elevation; the optional target
//   degree is an integer in 2..=8 and a bare `ELEVATE` raises the current
//   degree by one (whether the target exceeds the selected spline's degree is
//   the host's `splinedit.degree` call);
// * `FIT ...` — admitted so the host can name the unimplemented option as
//   `splinedit.unsupported`.
import type { ArgumentSpec } from './argument-spec.ts';
import { isSignedDecimal, tokens } from './argument-clip-grammar.ts';

function isIndexToken(text: string): boolean {
  return /^[0-9]+$/.test(text);
}

function isPoint(values: readonly string[]): boolean {
  return (values.length === 2 || values.length === 3) && values.every(isSignedDecimal);
}

/** The target-degree range mirrored from `cad-app`'s `SPLINE_ELEVATE_*` bounds. */
const ELEVATE_MIN_DEGREE = 2;
const ELEVATE_MAX_DEGREE = 8;

function isElevateTarget(text: string): boolean {
  if (!isIndexToken(text)) return false;
  const degree = Number(text);
  return Number.isSafeInteger(degree) && degree >= ELEVATE_MIN_DEGREE && degree <= ELEVATE_MAX_DEGREE;
}

/** Whether the tail is one typed SPLINEDIT argument. */
export function isSplineEditArgument(argument: string): boolean {
  const parts = tokens(argument);
  const head = parts[0]?.toUpperCase();
  if (!head) return false;
  const args = parts.slice(1);
  switch (head) {
    case 'MOVE':
      return args.length >= 3 && args.length <= 4 && isIndexToken(args[0]) && isPoint(args.slice(1));
    case 'ADD':
      if (args.length === 1) return isIndexToken(args[0]);
      return args.length >= 3 && args.length <= 4 && isIndexToken(args[0]) && isPoint(args.slice(1));
    case 'DELETE':
      return args.length === 1 && isIndexToken(args[0]);
    case 'CLOSE':
    case 'OPEN':
    case 'REVERSE':
      return args.length === 0;
    case 'WEIGHT':
      return args.length === 2 && isIndexToken(args[0]) && isSignedDecimal(args[1]);
    case 'ELEVATE':
      return args.length === 0 || (args.length === 1 && isElevateTarget(args[0]));
    case 'FIT':
      return true;
    default:
      return false;
  }
}

/** The `SPLINEDIT` row spread into `ARGUMENT_COMMANDS`. */
export const SPLINEDIT_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  SPLINEDIT: Object.freeze({ parse: isSplineEditArgument }),
});
