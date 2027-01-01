// The MULTILEADER / MLEDIT typed-argument grammars (`MLEDIT`, `-MLEDIT`,
// `MLEADERALIGN`, `MLEADEREDIT`, `TOLERANCE`), split out of
// `argument-commands.ts` when this batch pushed that table against the
// 1000-line code gate (the `argument-clip-grammar.ts` / `argument-hatchedit.ts`
// pattern).
//
// Every predicate mirrors the **host** parser in
// `crates/cad-ui-core/src/session/commands/mleader.rs` token for token, so the
// line the chrome admits is the line the host accepts:
//
//   * `MLEDIT MERGE|CLOSED|CROSS|TEE|OPEN <x> <y>` — one crossing pick;
//   * `MLEDIT BREAK <x1> <y1> <x2> <y2>` — the two band corners;
//   * `-MLEDIT …` — the same grammar under the command-line spelling;
//   * `MLEADERALIGN LEFT|L|RIGHT|R|CENTER|C [<spacing>]`,
//     `MLEADERALIGN DISTRIBUTE|D [<spacing>]` or
//     `MLEADERALIGN COLUMN|COL <count> <spacing>` — the optional spacing is a
//     plain positive decimal (the host's `parse_positive_decimal`, which
//     refuses any sign, so `+2` is outside the grammar); the column count is a
//     positive ASCII integer in the JS safe range (the host's `usize` parse
//     likewise refuses signs, fractions and overflow; values beyond the JS
//     safe range are outside this predicate's grammar). The modes are
//     alternatives of one invocation, never combinable;
//   * `MLEADEREDIT ADD <x> <y>` / `REMOVE <index>` / `ADDVERTEX <line> <index>
//     <x> <y>` / `REMOVEVERTEX <line> <index>` / `PATHTYPE <index>
//     LINE|SPLINE|INVISIBLE` / `ARROWSIZE <index> <size>` / `BYSTYLE <index>
//     PATH|ARROW` / `TEXT <text…>` — the indices are ASCII digits only
//     (`usize::from_str` behind a digit guard, so no sign); the `TEXT` tail is
//     the annotation string (content, forwarded with its typed case);
//   * `TOLERANCE <x> <y> [<text…>]` — two signed decimals, then free text.
//
// Nothing **semantic** is decided here and nothing is clamped, defaulted or
// repaired: the two selected lines (`mledit.*`), the selected MULTILEADERs and
// their line list (`mleaderalign.*` / `mleaderedit.*`), the frame's compartment
// text and the declared axis-aligned/≤6-compartment limits (`tolerance.*`) are
// all the command layer's named refusals. A malformed shape stays the chrome's
// existing `command.unsupported` sentence, never a new reason vocabulary.

import { isPositiveDecimal, isSignedDecimal, tokens } from './argument-clip-grammar.ts';
import { splitQuotedTokens } from './argument-extras-grammar.ts';

/** The five clean-up options that take one crossing pick. */
const MLEDIT_PICKS: ReadonlySet<string> = new Set(['MERGE', 'CLOSED', 'CROSS', 'TEE', 'OPEN']);

/** The three single-column `MLEADERALIGN` alignment modes and their single-letter forms. */
const MLEADER_ALIGN_MODES: ReadonlySet<string> = new Set([
  'LEFT', 'L', 'RIGHT', 'R', 'CENTER', 'C',
]);
/** The `MLEADERALIGN` distribute spellings. */
const MLEADER_ALIGN_DISTRIBUTE: ReadonlySet<string> = new Set(['DISTRIBUTE', 'D']);
/** The `MLEADERALIGN` column-grid spellings. */
const MLEADER_ALIGN_COLUMN: ReadonlySet<string> = new Set(['COLUMN', 'COL']);

/**
 * `MLEDIT <option> <x> <y>` / `MLEDIT BREAK <x1> <y1> <x2> <y2>`, and the
 * `-MLEDIT` spelling (one predicate for both rows: the host dispatches them to
 * the same parser and only the recorded selector differs).
 *
 * A clean-up option with four coordinate tokens or a `BREAK` with two is outside
 * the grammar and is refused locally; which two lines the pick addresses and
 * whether they are two independent LINEs is the host's call
 * (`mledit.selection` / `mledit.residual`).
 */
export function isMlEditArgument(argument: string): boolean {
  const parts = tokens(argument);
  const word = (parts[0] ?? '').toUpperCase();
  if (word === 'BREAK') {
    return parts.length === 5 && parts.slice(1).every(isSignedDecimal);
  }
  return MLEDIT_PICKS.has(word) && parts.length === 3 && parts.slice(1).every(isSignedDecimal);
}

/**
 * `MLEADERALIGN LEFT|L|RIGHT|R|CENTER|C [<spacing>]`,
 * `MLEADERALIGN DISTRIBUTE|D [<spacing>]` or
 * `MLEADERALIGN COLUMN|COL <count> <spacing>`.
 *
 * The spacing is the host's positive plain decimal, so a zero, a negative, a
 * `+2` or an exponent is outside the grammar. The column count is ASCII digits
 * only, strictly positive and a safe JS integer; `COLUMN` requires exactly one
 * count and one spacing. A mode word combined with another mode word is outside
 * the grammar (the host's single-choice alignment edit), and whether the count
 * exceeds the selection, whether the pitch is absent from a programmatic
 * payload, the selected leaders and the geometry of every mode stay the host's
 * named refusals (`mleaderalign.spacing` / `mleaderalign.column_count` /
 * `mleaderalign.*`).
 */
export function isMLeaderAlignArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const word = parts[0].toUpperCase();
  if (MLEADER_ALIGN_DISTRIBUTE.has(word)) {
    return parts.length === 1 || (parts.length === 2 && isPositiveDecimal(parts[1]));
  }
  if (MLEADER_ALIGN_COLUMN.has(word)) {
    if (parts.length !== 3 || !/^[0-9]+$/.test(parts[1])) return false;
    const count = Number(parts[1]);
    if (!Number.isSafeInteger(count) || count <= 0) return false;
    return isPositiveDecimal(parts[2]);
  }
  if (parts.length < 1 || parts.length > 2) return false;
  if (!MLEADER_ALIGN_MODES.has(word)) return false;
  return parts.length === 1 || isPositiveDecimal(parts[1]);
}

/**
 * `MLEADEREDIT ADD <x> <y>` / `REMOVE <index>` / `ADDVERTEX <line> <index> <x>
 * <y>` / `REMOVEVERTEX <line> <index>` / `PATHTYPE <index> <type>` /
 * `ARROWSIZE <index> <size>` / `BYSTYLE <index> <field>` / `TEXT <text…>`.
 *
 * The arrow / vertex coordinates are pairs of signed decimals on the flat work
 * plane; every index is ASCII digits only (0-based, `usize`), so a negative or
 * fractional index is refused here. `ADDVERTEX`'s `<index>` is the insertion
 * position and `REMOVEVERTEX`'s the removed vertex; both address one leader
 * line's vertex list (`ADD`/`REMOVE` address whole leader lines, unchanged).
 * The arrowhead size is the host's positive plain decimal (no sign/exponent),
 * the path types and override fields are the closed host sets. `TEXT` takes the
 * remainder as annotation content: an empty tail is inside the grammar so the
 * command layer answers with its own `mleaderedit.text` refusal (the
 * `TOLERANCE` policy), and its spelling is forwarded verbatim
 * (`CASE_PRESERVING_ARGUMENTS`). Whether the index addresses a line/vertex of
 * the selected leader, whether the endpoints may be removed, whether the vertex
 * run is degenerate/off-plane/over budget and whether the leader content is
 * replaceable text are all the host's (`mleaderedit.*`).
 */
export function isMLeaderEditArgument(argument: string): boolean {
  const parts = tokens(argument);
  const word = (parts[0] ?? '').toUpperCase();
  if (word === 'TEXT') {
    return /^\s*TEXT(?:[ \t]|$)/i.test(argument);
  }
  if (word === 'ADD') {
    return parts.length === 3 && isSignedDecimal(parts[1]) && isSignedDecimal(parts[2]);
  }
  if (word === 'ADDVERTEX') {
    return parts.length === 5
      && /^[0-9]+$/.test(parts[1])
      && /^[0-9]+$/.test(parts[2])
      && isSignedDecimal(parts[3])
      && isSignedDecimal(parts[4]);
  }
  if (word === 'REMOVEVERTEX') {
    return parts.length === 3 && /^[0-9]+$/.test(parts[1]) && /^[0-9]+$/.test(parts[2]);
  }
  if (word === 'PATHTYPE') {
    return parts.length === 3
      && /^[0-9]+$/.test(parts[1])
      && ['LINE', 'SPLINE', 'INVISIBLE'].includes(parts[2].toUpperCase());
  }
  if (word === 'ARROWSIZE') {
    return parts.length === 3 && /^[0-9]+$/.test(parts[1]) && isPositiveDecimal(parts[2]);
  }
  if (word === 'BYSTYLE') {
    return parts.length === 3
      && /^[0-9]+$/.test(parts[1])
      && ['PATH', 'ARROW'].includes(parts[2].toUpperCase());
  }
  return word === 'REMOVE' && parts.length === 2 && /^[0-9]+$/.test(parts[1]);
}

/**
 * `TOLERANCE <x> <y> [<text…>]`: the frame's lower-left corner plus its
 * `|`-separated compartment text.
 *
 * The host splits the two plain signed decimals off and keeps **everything after
 * them** as the text: `|` separators, internal spaces and every other token are
 * preserved verbatim. The text is therefore never tokenised,
 * counted or matched here — a `|` count, a compartment count and the declared
 * axis-aligned/estimated-width limits are `tolerance.*` refusals.
 *
 * An **empty** tail is inside the grammar: the host keeps it as an empty string
 * so the command layer can answer with its own `tolerance.text` refusal instead
 * of a grammar error. Refusing it here would mask that named sentence.
 *
 * The tail's spelling is load-bearing (it becomes TEXT entities), so admission
 * forwards it with the typed case — the selector is listed in `commands.ts`'s
 * case-preserving argument table exactly like `IMAGEATTACH`'s path.
 */
export function isToleranceArgument(argument: string): boolean {
  const match = /^\s*([^ \t]+)[ \t]+([^ \t]+)(?:[ \t]+[\s\S]*)?$/.exec(argument);
  if (match === null) return false;
  return isSignedDecimal(match[1]) && isSignedDecimal(match[2]);
}

/**
 * `MLEADERSTYLE` typed table forms: `?`/`LIST`, `NEW <name> [<base>]`,
 * `RENAME <old> <new>`, `DELETE <name>`, `SET <name>` and
 * `MODIFY <name> <field> <value> ...`. The bare word is the dialog selector;
 * names are quoted tokens, matching the host's `parse_style_op`.
 */
export function isMLeaderStyleArgument(argument: string): boolean {
  const parts = splitQuotedTokens(argument.trim());
  if (parts === null || parts.length === 0) return false;
  const word = parts[0].toUpperCase();
  if (word === '?' || word === 'LIST') return parts.length === 1;
  if (word === 'NEW') return parts.length === 2 || parts.length === 3;
  if (word === 'RENAME') return parts.length === 3;
  if (word === 'DELETE' || word === 'DEL') return parts.length === 2;
  if (word === 'SET') return parts.length === 2;
  if (word === 'MODIFY') return parts.length >= 4 && (parts.length - 2) % 2 === 0;
  return false;
}
