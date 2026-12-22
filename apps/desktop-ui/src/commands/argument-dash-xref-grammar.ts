// `-XREF DETACH|RELOAD|UNLOAD|BIND|INSERT "<name>"...`,
// `-XREF PATH "<name>" "<newpath>"` and
// `-XREF ATTACH "<name>" "<path>" [ATTACH|OVERLAY] [SCALE s | SCALE sx sy sz]
// [ROTATE deg] [INSERT x y [z]] [PATHTYPE FULL|RELATIVE|NONE]` local admission.
//
// Mirrors the host's quote-aware write shapes: `DETACH`/`RELOAD`/`UNLOAD`/`BIND`/`INSERT`
// (or their `D`/`R`/`U`/`B`/`I` abbreviations) plus one or more non-empty names (a
// name with spaces is one `"quoted"` token), `PATH`/`P` plus exactly a non-empty
// name and a non-empty new path, or `ATTACH`/`A` plus a non-empty name, a
// non-empty path and the optional `ATTACH|OVERLAY` type, `SCALE` value (one
// uniform value or three per-axis values), `ROTATE` value and `INSERT` x/y
// pair with an optional Z. The keywords are case-insensitive; semantics stay on
// the host: whether the name exists, whether it is nested, the detach cascade,
// the reload re-read/rollback, the unload status write, the bind rename/row
// removal, the change-path resolve/merge-first update, the attach read/merge
// and every refusal are the Rust lane's named answers. Bare `-XREF` keeps its
// existing report funnel and never reaches this predicate.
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
  const isBind = option === 'BIND' || option === 'B';
  const isInsert = option === 'INSERT' || option === 'I';
  const isPath = option === 'PATH' || option === 'P';
  const isAttach = option === 'ATTACH' || option === 'A';
  if (!isDetach && !isReload && !isUnload && !isBind && !isInsert && !isPath && !isAttach) {
    return false;
  }
  const validToken = (token: string): boolean =>
    token.trim().length > 0 && !/["\u0000-\u001f\u007f-\u009f]/.test(token);
  // PATH takes exactly a name and a new path: missing or extra tokens are
  // outside the grammar and refused before IPC.
  if (isPath) {
    if (parts.length !== 3 && parts.length !== 5) return false;
    if (!validToken(parts[1]) || !validToken(parts[2])) return false;
    if (parts.length === 5) {
      const keyword = parts[3]?.trim().toUpperCase();
      const token = parts[4]?.trim().toUpperCase();
      if (keyword !== 'PATHTYPE') return false;
      if (token !== 'FULL' && token !== 'RELATIVE' && token !== 'NONE') return false;
    }
    return true;
  }
  if (isAttach) {
    // ATTACH takes a name and a path, then optional type/scale/rotation/insert
    // options. Each option appears at most once; a missing value, an unknown
    // keyword, a duplicated option, a two-value SCALE (neither the uniform one
    // value form nor the per-axis three value form) or a non-finite number is
    // outside the grammar. The host judges the scale/rotation range and
    // everything else.
    if (parts.length < 3) return false;
    if (!validToken(parts[1]) || !validToken(parts[2])) return false;
    let typeSeen = false;
    let scaleSeen = false;
    let rotateSeen = false;
    let insertSeen = false;
    let pathTypeSeen = false;
    let index = 3;
    while (index < parts.length) {
      const keyword = parts[index]?.trim().toUpperCase() ?? '';
      if (keyword === 'ATTACH' || keyword === 'OVERLAY') {
        if (typeSeen) return false;
        typeSeen = true;
        index += 1;
      } else if (keyword === 'SCALE') {
        if (scaleSeen) return false;
        const first = parts[index + 1];
        if (first === undefined || !isFiniteNumber(first.trim())) return false;
        let values = 1;
        while (values < 3) {
          const next = parts[index + 1 + values];
          if (next === undefined || !isFiniteNumber(next.trim())) break;
          values += 1;
        }
        if (values === 2) return false;
        scaleSeen = true;
        index += 1 + values;
      } else if (keyword === 'ROTATE') {
        if (rotateSeen) return false;
        const value = parts[index + 1];
        if (value === undefined || !isFiniteNumber(value.trim())) return false;
        rotateSeen = true;
        index += 2;
      } else if (keyword === 'INSERT') {
        const x = parts[index + 1];
        const y = parts[index + 2];
        if (insertSeen || x === undefined || y === undefined) return false;
        if (!isFiniteNumber(x.trim()) || !isFiniteNumber(y.trim())) return false;
        // The optional third value is Z; a non-numeric token after the pair is
        // the next option keyword, not a Z value.
        const z = parts[index + 3];
        const hasZ = z !== undefined && isFiniteNumber(z.trim());
        insertSeen = true;
        index += hasZ ? 4 : 3;
      } else if (keyword === 'PATHTYPE') {
        if (pathTypeSeen) return false;
        const token = parts[index + 1]?.trim().toUpperCase();
        if (token !== 'FULL' && token !== 'RELATIVE' && token !== 'NONE') return false;
        pathTypeSeen = true;
        index += 2;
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
