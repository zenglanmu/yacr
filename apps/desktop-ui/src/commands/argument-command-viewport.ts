// View/viewport, layout, page-setup and LINETYPE-family typed-argument table
// rows, split out of `argument-commands.ts` verbatim so the command-table host
// stays inside the code-size gate. Every predicate here is a local syntax aid;
// the host stays the authority for semantics.
import {
  isPositiveDecimal, isSignedDecimal, tokens,
} from './argument-clip-grammar.ts';
import {
  isLayoutArgument, isLinetypeArgument, parseVportsGrid,
} from './argument-extras-grammar.ts';
import {
  isPositiveSignedDecimal, parsePageSetupArgument,
} from './argument-command-predicates.ts';
import type { ArgumentSpec } from './argument-spec.ts';

/** Split a `PSETUPIN` line into quote-aware tokens; mirrors the host parser. */
function splitPsetupinTokens(text: string): { readonly text: string; readonly quoted: boolean }[] | null {
  const tokens: { text: string; quoted: boolean }[] = [];
  const source = text.trim();
  let index = 0;
  while (index < source.length) {
    const ch = source[index];
    if (/\s/.test(ch)) {
      index += 1;
      continue;
    }
    if (ch === '"') {
      const end = source.indexOf('"', index + 1);
      if (end < 0) return null;
      const value = source.slice(index + 1, end).trim();
      if (value.length === 0 || /[\u0000-\u001f\u007f]/.test(value)) return null;
      const next = source[end + 1];
      if (next !== undefined && !/\s/.test(next)) return null;
      tokens.push({ text: value, quoted: true });
      index = end + 1;
      continue;
    }
    let end = index;
    while (end < source.length && !/\s/.test(source[end])) {
      if (source[end] === '"') return null;
      end += 1;
    }
    const value = source.slice(index, end);
    if (value.length === 0 || /[\u0000-\u001f\u007f]/.test(value)) return null;
    tokens.push({ text: value, quoted: false });
    index = end;
  }
  return tokens;
}

/**
 * `PSETUPIN` admission: same-drawing copy (`<source> <target>`), source listing
 * (`LIST <path>`) or cross-drawing import (`FROM <path> <name>... [REDEFINE]`).
 */
function isPsetupinArgument(argument: string): boolean {
  const parts = splitPsetupinTokens(argument);
  if (parts === null || parts.length === 0) return false;
  const first = parts[0];
  if (!first.quoted && first.text.toUpperCase() === 'LIST') {
    return parts.length === 2;
  }
  if (!first.quoted && first.text.toUpperCase() === 'FROM') {
    if (parts.length < 3) return false;
    const last = parts[parts.length - 1];
    const flagged = !last.quoted && last.text.toUpperCase() === 'REDEFINE';
    if (flagged && parts.length === 3) return false;
    return true;
  }
  return parts.length === 2;
}

/**
 * Whether a `POLY` tail is coordinate tokens (`x y` pairs or `x,y` tokens).
 * Only the shape/finiteness is checked locally; the host validates the pair
 * count and the polygon geometry (`mview.invalid_polygon` /
 * `vpclip.invalid_polygon`, then `*.degenerate_polygon` / `*.self_intersecting`
 * / `*.non_coplanar`), so a malformed-but-numeric tail still reaches that
 * stable refusal.
 */
function isPolygonCoordinateTail(argument: string): boolean {
  return tokens(argument).every(token =>
    token.split(',').every(part => isSignedDecimal(part.trim())));
}

export const VIEWPORT_ARGUMENT_COMMANDS: Readonly<Record<string, ArgumentSpec>> = Object.freeze({
  // The 2026-11-07 extras batch. `-PAN` and `-LINETYPE` share their canonical
  // grammar so a typed dash form is not refused locally.
  PAN: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return (parts.length === 2 || parts.length === 4) && parts.every(isSignedDecimal);
    },
  }),
  '-PAN': Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return (parts.length === 2 || parts.length === 4) && parts.every(isSignedDecimal);
    },
  }),
  TRACE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      return parts.length === 5 && parts.every(isSignedDecimal) && isPositiveDecimal(parts[4]);
    },
  }),
  MOCORO: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      const word = (parts[0] ?? '').toUpperCase();
      if (word === 'MOVE' || word === 'COPY') {
        return parts.length === 3 && isSignedDecimal(parts[1]) && isSignedDecimal(parts[2]);
      }
      if (word === 'ROTATE') {
        return parts.length === 4
          && isSignedDecimal(parts[1]) && isSignedDecimal(parts[2])
          && isSignedDecimal(parts[3]);
      }
      return word === 'SCALE' && parts.length === 4
        && isSignedDecimal(parts[1]) && isSignedDecimal(parts[2])
        && isPositiveSignedDecimal(parts[3]);
    },
  }),
  VIEWRES: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length !== 1 || !/^[0-9]+$/.test(parts[0])) return false;
      const percent = Number(parts[0]);
      return percent >= 1 && percent <= 1000;
    },
  }),
  VSCURRENT: Object.freeze({
    // The host names every unsupported style, so the local gate admits the
    // shape (one word) and lets that refusal speak.
    parse: (argument: string) => tokens(argument).length === 1,
  }),
  /**
   * `LINETYPE LIST|SET <name>|DELETE <name>|CREATE <name> <dash>,<gap>,…
   * [DESCRIPTION <text>]`; `-LINETYPE` is the command-line spelling of the same
   * grammar (one predicate for both rows, exactly like `-PAGESETUP`). The
   * `CREATE` tail's `DESCRIPTION` text is content, so admission preserves the
   * typed case through `CASE_PRESERVING_ARGUMENTS` in `commands.ts`; whether the
   * name exists, whether the pattern is a valid dash/gap sequence and the table's
   * limits stay `linetype.*` refusals.
   */
  LINETYPE: Object.freeze({
    parse: isLinetypeArgument,
  }),
  '-LINETYPE': Object.freeze({
    parse: isLinetypeArgument,
  }),

  /**
   * `LAYOUT LIST|NEW|RENAME|DELETE|SET|COPY <source> <new-name>|TEMPLATE …`.
   * `TEMPLATE` stays admitted so the host can answer its own
   * `layout.template_not_implemented` instead of the chrome's generic refusal.
   */
  LAYOUT: Object.freeze({
    parse: isLayoutArgument,
  }),
  LAYOUTMERGE: Object.freeze({
    parse: (argument: string) => tokens(argument).length >= 2,
  }),
  LAYOUTWIZARD: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 1) return true;
      return parts.length === 4 && isPositiveDecimal(parts[2]) && isPositiveDecimal(parts[3]);
    },
  }),
  /**
   * `PAGESETUP <layout> <paper> <width> <height> [<num>:<den>] [0|90|180|270]`:
   * one authored page setup for an existing layout. `<layout>` and `<paper>` are
   * names — one token, or a double-quoted name when they contain spaces (the
   * host grammar's own name convention, so a printed paper name round-trips) —
   * the dimensions are positive decimals, the optional scale is two positive
   * decimal components and the optional rotation is exactly one of the four
   * quarter turns. `-PAGESETUP` is a distinct extended selector with the same
   * grammar, not an alias.
   *
   * The same selector carries the drawing's **named library** writes —
   * `APPLY <name> <layout>`, `MODIFY <name> <paper> <width> <height>
   * [<num>:<den>] [0|90|180|270]`, `SAVE <name> <layout>`,
   * `RENAME <old> <new>`, `DELETE <name>` — as its reserved unquoted first
   * word, so the one predicate admits every shape (a layout literally named
   * `SAVE` is quoted: `"SAVE" <paper> …`).
   */
  PAGESETUP: Object.freeze({
    parse: parsePageSetupArgument,
  }),
  '-PAGESETUP': Object.freeze({
    parse: parsePageSetupArgument,
  }),
  /**
   * `PSETUPIN` shares one selector across three forms: the same-drawing copy
   * `<source-layout> <target-layout>`, `LIST <path>` and
   * `FROM <path> <name>... [REDEFINE]`. Mirrors the host's quote-aware parser;
   * the host remains the authority for the file/archive semantics.
   */
  PSETUPIN: Object.freeze({
    parse: isPsetupinArgument,
  }),
  '-PSETUPIN': Object.freeze({
    parse: isPsetupinArgument,
  }),
  /**
   * `MVIEW <minx> <miny> <maxx> <maxy>` (one non-degenerate rectangle),
   * `MVIEW POLY <x> <y> ...` (polygonal boundary),
   * `MVIEW LOCK|UNLOCK [<index>]`, `MVIEW HIDEPLOT ON|OFF [<index>]` and
   * `MVIEW ON|OFF [<index>]` (viewport-row state). The named-refusal options
   * (`SHADEPLOT`, `FIT`, `RESTORE`, `LAyer`, `OBJECT`) are admitted by word
   * alone so the host's own `mview.*_not_implemented` refusal can speak.
   */
  MVIEW: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0) return false;
      const head = parts[0].toUpperCase();
      if (head === 'POLY' || head === 'POLYGONAL') {
        return isPolygonCoordinateTail(parts.slice(1).join(' '));
      }
      if (head === 'LOCK' || head === 'UNLOCK') {
        return parts.length === 1 || (parts.length === 2 && /^\d+$/.test(parts[1]));
      }
      if (head === 'HIDEPLOT') {
        const flag = (parts[1] ?? '').toUpperCase();
        if (flag !== 'ON' && flag !== 'OFF') return false;
        return parts.length === 2 || (parts.length === 3 && /^\d+$/.test(parts[2]));
      }
      if (head === 'ON' || head === 'OFF') {
        return parts.length === 1 || (parts.length === 2 && /^\d+$/.test(parts[1]));
      }
      if (['SHADEPLOT', 'SHADE', 'FIT', 'RESTORE', 'LAYER', 'LA', 'OBJECT'].includes(head)) {
        return true;
      }
      if (parts.length !== 4 || !parts.every(isSignedDecimal)) return false;
      return Number(parts[0]) < Number(parts[2]) && Number(parts[1]) < Number(parts[3]);
    },
  }),
  VPORTS: Object.freeze({
    parse: parseVportsGrid,
  }),
  VPCLIP: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length === 0) return false;
      const head = parts[0].toUpperCase();
      // `OBJECT` uses the selected boundary polyline; `DELETE` is a named host
      // refusal (`vpclip.delete_not_implemented`), admitted so it can speak.
      if (head === 'OBJECT' || head === 'DELETE') return parts.length === 1;
      if (head === 'POLY' || head === 'POLYGONAL') {
        return isPolygonCoordinateTail(parts.slice(1).join(' '));
      }
      // Any other option word with four numeric tokens is admitted so the
      // host's own `vpclip.unknown_option` / `vpclip.degenerate_rect` refusal
      // speaks instead of a generic chrome answer.
      return parts.length === 5 && parts.slice(1).every(isSignedDecimal);
    },
  }),
  VPSCALE: Object.freeze({
    parse: (argument: string) => {
      const parts = tokens(argument);
      if (parts.length !== 1) return false;
      if (!parts[0].includes(':')) return true;
      const ratio = parts[0].split(':');
      return ratio.length === 2 && ratio.every(isSignedDecimal);
    },
  }),
  LAYVPI: Object.freeze({
    parse: (argument: string) => {
      const parts = argument.split(',').map(part => part.trim());
      return parts.length > 0 && parts.every(part => part.length > 0);
    },
  }),
  // `-VPORTS` is an alias spelling; it shares the canonical grid grammar so a
  // typed `-VPORTS 2 3` is not refused locally before the host can normalize it.
  '-VPORTS': Object.freeze({
    parse: parseVportsGrid,
  }),
});
