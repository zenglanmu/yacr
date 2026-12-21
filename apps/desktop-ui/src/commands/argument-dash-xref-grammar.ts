// `-XREF DETACH|RELOAD|UNLOAD "<name>"...` and
// `-XREF PATH "<name>" "<newpath>"` local admission.
//
// Mirrors the host's quote-aware write shapes: `DETACH`/`RELOAD`/`UNLOAD` (or
// their `D`/`R`/`U` abbreviations) plus one or more non-empty names (a name with
// spaces is one `"quoted"` token), or `PATH`/`P` plus exactly a non-empty name
// and a non-empty new path (each one quoted token when it has spaces). The
// keywords are case-insensitive; semantics stay on the host: whether the name
// exists, whether it is nested, the detach cascade, the reload re-read/rollback,
// the unload status write, the change-path resolve/merge-first update and every
// refusal are the Rust lane's named answers. Bare `-XREF` keeps its existing
// report funnel and never reaches this predicate.
import { splitQuotedTokens } from './argument-extras-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';

export function isDashXrefArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed === '' || /[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return false;
  const parts = splitQuotedTokens(trimmed);
  if (parts === null || parts.length < 2) return false;
  const option = parts[0]?.toUpperCase();
  const isDetach = option === 'DETACH' || option === 'D';
  const isReload = option === 'RELOAD' || option === 'R';
  const isUnload = option === 'UNLOAD' || option === 'U';
  const isPath = option === 'PATH' || option === 'P';
  if (!isDetach && !isReload && !isUnload && !isPath) return false;
  const validToken = (token: string): boolean =>
    token.trim().length > 0 && !/["\u0000-\u001f\u007f-\u009f]/.test(token);
  // PATH takes exactly a name and a new path: missing or extra tokens are
  // outside the grammar and refused before IPC.
  if (isPath) {
    if (parts.length !== 3) return false;
    return validToken(parts[1]) && validToken(parts[2]);
  }
  return parts.slice(1).every(validToken);
}

/** The `-XREF` typed-argument row for `ARGUMENT_COMMANDS`. */
export const DASH_XREF_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> =
  Object.freeze({
    '-XREF': Object.freeze({ parse: isDashXrefArgument }),
  });
