// The pure Extruded Cut command line used by the part panel.
//
// `EXTRUDECUT` is the host's selection-based command: it extrudes the selected
// closed planar profile into the selected exact solid and subtracts the cutter
// in one transaction. Bare `EXTRUDECUT` cuts through all; `EXTRUDECUT <depth>`
// cuts blind from the profile plane by that depth, with the direction taken
// from the target body's side of the plane; `EXTRUDECUT SYMMETRIC <total>` cuts
// blind with a total width centred about the profile plane.
//
// The depth grammar mirrors the host `extrude_cut_grammar.rs` (which parses one
// token with `parse_signed_decimal`): an optional sign, digits and an optional
// `.digits` part (no exponent, comma, bare `.`/`5.` or second token), finite,
// strictly positive and at most `EXTRUDE_CUT_MAX_DEPTH` (1,000,000). The
// validated token is kept trimmed exactly as typed because it is already in the
// host's plain-decimal shape; returning `null` lets the panel disable the button
// and name the bad input before IPC. Selection, profile plane, target side and
// the kernel transaction stay the host's decisions.

/** The three Extruded Cut modes the panel offers. */
export type ExtrudeCutMode = 'through' | 'blind' | 'symmetric';

/** Largest accepted blind depth (the host's `EXTRUDECUT_MAX_DEPTH`). */
export const EXTRUDE_CUT_MAX_DEPTH = 1_000_000;

/** One plain decimal token with an optional sign: `[+-]digits[.digits]`. */
const PLAIN_DECIMAL = /^[+-]?[0-9]+(?:\.[0-9]+)?$/;

/**
 * The host-accepted blind depth as its trimmed token, or `null`.
 *
 * Mirrors `parse_signed_decimal` plus the host's finite, `> 0` and
 * `<= 1_000_000` bounds. The token is never rewritten (e.g. `+0.5` stays
 * `+0.5`), so a line built here is exactly what the host grammar accepts.
 */
function blindDepthToken(depth: string): string | null {
  const token = depth.trim();
  if (!PLAIN_DECIMAL.test(token)) return null;
  const value = Number(token);
  if (!Number.isFinite(value) || value <= 0 || value > EXTRUDE_CUT_MAX_DEPTH) return null;
  return token;
}

/**
 * Build `EXTRUDECUT` (through-all), `EXTRUDECUT <depth>` (blind) or
 * `EXTRUDECUT SYMMETRIC <total>` (centred blind), or `null` when the depth text
 * is outside the host grammar. `through` ignores the depth text; the defaults
 * keep the old bare-command call `extrudeCutCommand()`.
 */
export function extrudeCutCommand(
  mode: ExtrudeCutMode = 'through',
  depth = '',
): string | null {
  if (mode === 'through') return 'EXTRUDECUT';
  if (mode !== 'blind' && mode !== 'symmetric') return null;
  const token = blindDepthToken(depth);
  if (token === null) return null;
  return mode === 'symmetric' ? `EXTRUDECUT SYMMETRIC ${token}` : `EXTRUDECUT ${token}`;
}
