// The mechanical `LOFT [CLOSED]` token grammar, split out of `argument-commands.ts`
// so the optional `CLOSED` token stays inside the 1000-line code gate.
//
// Bare `LOFT` keeps the zero-point tool (open loft); the typed form takes exactly
// one case-insensitive `CLOSED` token. This is the local syntax gate only: the
// host owns the selected-profile rules, the minimum of three sections
// (`loft.closed_sections`) and every other semantic refusal.
import { tokens } from './argument-clip-grammar.ts';

/**
 * Whether `argument` is the `LOFT` syntax: one `CLOSED` token (case-insensitive).
 * Any other tail — including `OPEN` and multi-token lines — is refused before IPC.
 */
export function isLoftArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length === 1 && parts[0].toUpperCase() === 'CLOSED';
}
