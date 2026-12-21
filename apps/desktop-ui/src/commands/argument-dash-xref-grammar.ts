// `-XREF DETACH|RELOAD|UNLOAD "<name>"...` local admission.
//
// Mirrors the host's quote-aware write shapes: `DETACH`/`RELOAD`/`UNLOAD` (or
// their `D`/`R`/`U` abbreviations) plus one or more non-empty names (a name with
// spaces is one `"quoted"` token). Semantics stay on the host: whether the name
// exists, whether it is nested, the detach cascade, the reload re-read/rollback,
// the unload status write and every refusal are the Rust lane's named answers.
// Bare `-XREF` keeps its existing report funnel and never reaches this
// predicate.
import { splitQuotedTokens } from './argument-extras-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';

export function isDashXrefArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed === '' || /[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) return false;
  const parts = splitQuotedTokens(trimmed);
  if (parts === null || parts.length < 2) return false;
  const option = parts[0]?.toUpperCase();
  if (
    option !== 'DETACH' && option !== 'D'
    && option !== 'RELOAD' && option !== 'R'
    && option !== 'UNLOAD' && option !== 'U'
  ) return false;
  return parts.slice(1).every(name =>
    name.trim().length > 0 && !/["\u0000-\u001f\u007f-\u009f]/.test(name));
}

/** The `-XREF` typed-argument row for `ARGUMENT_COMMANDS`. */
export const DASH_XREF_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> =
  Object.freeze({
    '-XREF': Object.freeze({ parse: isDashXrefArgument }),
  });
