// The mechanical `EXTRUDECUT [<depth>]` token grammar, split out of
// `argument-commands.ts` so the optional blind depth stays inside the 1000-line
// code gate.
//
// Bare `EXTRUDECUT` keeps the host's through-all cut. The typed form takes one
// plain decimal depth token mirroring the host `extrude_cut_grammar.rs` (which
// parses with `parse_signed_decimal`): an optional sign, digits and an optional
// `.digits` part (no exponent, comma, bare `.`/`5.` or second token), finite,
// strictly positive and at most 1,000,000. This is the local syntax gate only:
// the selection split, profile plane, target body side and kernel transaction
// stay the host's, and an argument outside the grammar is refused before IPC.
import { tokens } from './argument-clip-grammar.ts';

const PLAIN_DECIMAL = /^[+-]?[0-9]+(?:\.[0-9]+)?$/;
/** Largest accepted blind depth (the host's `EXTRUDECUT_MAX_DEPTH`). */
const MAX_DEPTH = 1_000_000;

/**
 * Whether `argument` is the `EXTRUDECUT` syntax: exactly one plain decimal
 * depth token inside the host's finite `(0, 1_000_000]` bound. Zero, negative,
 * non-finite, exponent, comma, bare-dot and multi-token tails are refused.
 */
export function isExtrudeCutArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 1) return false;
  const token = parts[0];
  if (!PLAIN_DECIMAL.test(token)) return false;
  const value = Number(token);
  return Number.isFinite(value) && value > 0 && value <= MAX_DEPTH;
}
