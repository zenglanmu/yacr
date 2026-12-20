// `-INSERT <name> <x> <y> [SCALE <s>] [ROTATE <deg>]` local admission.
//
// Mirrors the host's `parse_dash_insert_argument` token shape: a single-token
// block name, two decimal coordinates and the optional `SCALE` / `ROTATE`
// options (either order, at most once each, one decimal value each). Semantics
// stay on the host: block resolution, zero/negative/oversized scale, non-finite
// rotation and the single transaction/undo are its named refusals.
import { isSignedDecimal, tokens } from './argument-clip-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';

export function isDashInsertArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed === '' || trimmed.includes('\r') || trimmed.includes('\n')) return false;
  const parts = tokens(trimmed);
  if (parts.length < 3) return false;
  if (!isSignedDecimal(parts[1]) || !isSignedDecimal(parts[2])) return false;
  let scaleSeen = false;
  let rotationSeen = false;
  let index = 3;
  while (index < parts.length) {
    const option = parts[index].toUpperCase();
    const value = parts[index + 1];
    if (value === undefined || !isSignedDecimal(value)) return false;
    if (option === 'SCALE') {
      if (scaleSeen) return false;
      scaleSeen = true;
    } else if (option === 'ROTATE') {
      if (rotationSeen) return false;
      rotationSeen = true;
    } else {
      return false;
    }
    index += 2;
  }
  return true;
}

/** The `-INSERT` typed-argument row for `ARGUMENT_COMMANDS`. */
export const DASH_INSERT_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> =
  Object.freeze({
    '-INSERT': Object.freeze({ parse: isDashInsertArgument }),
  });
