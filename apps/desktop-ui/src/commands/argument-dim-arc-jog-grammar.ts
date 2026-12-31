// `DIMARC` / `DIMJOGGED` typed forms: the local syntax mirror only; the host
// (`cad-ui-core::session::dim_arc_jog` + `cad-app::app_drawing::dimension::arc_jog`)
// stays the authority for radius/sweep/selection refusals.
//
// * `DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>` — five plain
//   signed decimals; bare `DIMARC` is the selected-ARC form.
// * `DIMJOGGED <center_x> <center_y> <jog_x> <jog_y> [<angle_deg>]` — 4 or 5
//   decimals with one selected CIRCLE/ARC.
// * `DIMJOGGED <def_x> <def_y> <chord_x> <chord_y> <jog_x> <jog_y> <center_x>
//   <center_y> [<angle_deg>]` — 8 or 9 decimals, no selection.
import type { ArgumentSpec } from './argument-spec.ts';
import { isSignedDecimal, tokens } from './argument-clip-grammar.ts';

/** Whether the tail is one typed DIMARC argument. */
export function isDimArcArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length === 5 && parts.every(isSignedDecimal);
}

/** Whether the tail is one typed DIMJOGGED argument (selection or explicit). */
export function isDimJoggedArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (![4, 5, 8, 9].includes(parts.length)) return false;
  return parts.every(isSignedDecimal);
}

/** The `DIMARC` / `DIMJOGGED` rows spread into `ARGUMENT_COMMANDS`. */
export const DIM_ARC_JOG_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  DIMARC: Object.freeze({ parse: isDimArcArgument }),
  DIMJOGGED: Object.freeze({ parse: isDimJoggedArgument }),
});
