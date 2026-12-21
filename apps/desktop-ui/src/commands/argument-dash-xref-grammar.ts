// `-XREF DETACH|RELOAD|UNLOAD "<name>"...`,
// `-XREF PATH "<name>" "<newpath>"` and
// `-XREF ATTACH "<name>" "<path>" [ATTACH|OVERLAY] [SCALE s] [ROTATE deg]
// [INSERT x y]` local admission.
//
// Mirrors the host's quote-aware write shapes: `DETACH`/`RELOAD`/`UNLOAD` (or
// their `D`/`R`/`U` abbreviations) plus one or more non-empty names (a name with
// spaces is one `"quoted"` token), `PATH`/`P` plus exactly a non-empty name and
// a non-empty new path, or `ATTACH`/`A` plus a non-empty name, a non-empty path
// and the optional `ATTACH|OVERLAY` type, `SCALE` value, `ROTATE` value and
// `INSERT` x/y pair. The keywords are case-insensitive; semantics stay on the
// host: whether the name exists, whether it is nested, the detach cascade, the
// reload re-read/rollback, the unload status write, the change-path
// resolve/merge-first update, the attach read/merge and every refusal are the
// Rust lane's named answers. Bare `-XREF` keeps its existing report funnel and
// never reaches this predicate.
import { splitQuotedTokens } from './argument-extras-grammar.ts';
import type { ArgumentSpec } from './argument-spec.ts';

/**
 * Whether `text` is one finite number in the shape Rust's `f64` parser accepts:
 * an optional sign, digits with an optional fraction (a bare `.5` and a trailing
 * `5.` included), and an optional exponent. `inf`/`nan` are the host's own
 * `is_finite` refusal, so they are not this shape. Range stays the host's.
 */
function isFiniteNumber(text: string): boolean {
  if (!/^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$/.test(text)) return false;
  return Number.isFinite(Number(text));
}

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
  const isAttach = option === 'ATTACH' || option === 'A';
  if (!isDetach && !isReload && !isUnload && !isPath && !isAttach) return false;
  const validToken = (token: string): boolean =>
    token.trim().length > 0 && !/["\u0000-\u001f\u007f-\u009f]/.test(token);
  // PATH takes exactly a name and a new path: missing or extra tokens are
  // outside the grammar and refused before IPC.
  if (isPath) {
    if (parts.length !== 3) return false;
    return validToken(parts[1]) && validToken(parts[2]);
  }
  if (isAttach) {
    // ATTACH takes a name and a path, then optional type/scale/rotation/insert
    // options. Each option appears at most once; a missing value, an unknown
    // keyword, a duplicated option or a non-finite number is outside the
    // grammar. The host judges the scale/rotation range and everything else.
    if (parts.length < 3) return false;
    if (!validToken(parts[1]) || !validToken(parts[2])) return false;
    let typeSeen = false;
    let scaleSeen = false;
    let rotateSeen = false;
    let insertSeen = false;
    let index = 3;
    while (index < parts.length) {
      const keyword = parts[index]?.trim().toUpperCase() ?? '';
      if (keyword === 'ATTACH' || keyword === 'OVERLAY') {
        if (typeSeen) return false;
        typeSeen = true;
        index += 1;
      } else if (keyword === 'SCALE' || keyword === 'ROTATE') {
        const value = parts[index + 1];
        if (value === undefined || !isFiniteNumber(value.trim())) return false;
        if (keyword === 'SCALE') {
          if (scaleSeen) return false;
          scaleSeen = true;
        } else {
          if (rotateSeen) return false;
          rotateSeen = true;
        }
        index += 2;
      } else if (keyword === 'INSERT') {
        const x = parts[index + 1];
        const y = parts[index + 2];
        if (insertSeen || x === undefined || y === undefined) return false;
        if (!isFiniteNumber(x.trim()) || !isFiniteNumber(y.trim())) return false;
        insertSeen = true;
        index += 3;
      } else {
        return false;
      }
    }
    return true;
  }
  return parts.slice(1).every(validToken);
}

/** The `-XREF` typed-argument row for `ARGUMENT_COMMANDS`. */
export const DASH_XREF_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> =
  Object.freeze({
    '-XREF': Object.freeze({ parse: isDashXrefArgument }),
  });
