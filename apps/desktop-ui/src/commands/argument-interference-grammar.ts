// The mechanical `INTERFERENCECHECK [IGNOREHIDDEN]` keyword grammar, split out
// of `argument-commands.ts` so the optional token stays inside the code gate.
//
// Bare `INTERFERENCECHECK` keeps its name-only path; the typed form takes
// exactly one case-insensitive `IGNOREHIDDEN` token. This is the local syntax
// gate only: the host owns the selection, the hidden definition (invisible
// layer or session hidden_entities) and the filtered 2..=8 limit.
import { tokens } from './argument-clip-grammar.ts';

/**
 * Whether `argument` is the `INTERFERENCECHECK` syntax: one `IGNOREHIDDEN`
 * token (case-insensitive). Any other tail is refused before IPC.
 */
export function isInterferenceCheckArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length === 1 && parts[0].toUpperCase() === 'IGNOREHIDDEN';
}
