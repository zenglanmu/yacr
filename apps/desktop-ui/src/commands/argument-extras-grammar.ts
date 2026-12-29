// The typed-argument grammars this wave added to the command line: `LINETYPE` /
// `-LINETYPE`, `MLINE`, `LAYOUT` and `TABLEEXPORT`, plus the quote-aware
// tokenizer those predicates share with `argument-commands.ts`'s `RENAME`. They
// live here because the batch tables filled that file to the 1000-line code gate.
//
// Nothing here decides anything by itself: every predicate mirrors the **token
// shape** of its host parser and nothing else
// (`session/commands/extras.rs::parse_linetype_argument`,
// `commands/draw2.rs::parse_mline_argument`,
// `commands/layout.rs::parse_layout_argument`,
// `session/table_export.rs::parse_tableexport_argument`). The host keeps every
// semantic refusal **by name** — `linetype.exists` / `linetype.bad_pattern`,
// `mline.point_count`, `layout.template_not_implemented`, `tableexport.path` /
// `.no_selection` / `.empty` / `unsupported-runtime: table-export` — so no line
// whose shape is admitted may be refused here. A line outside the grammar keeps
// the chrome's existing `command.unsupported`; nothing here invents a reason.
//
// This module imports only the shared token helpers, so the dependency stays
// one-way: `argument-commands.ts` imports from here, never the reverse.

import { isPositiveDecimal, isSignedDecimal, tokens } from './argument-clip-grammar.ts';

/** One leading option word and the whole remainder (trimmed at both ends). */
interface SplitWord {
  readonly word: string;
  readonly rest: string;
}

/**
 * Split `word <rest>` like the host's `split_word`: the first whitespace-delimited
 * run, then everything after it with only its leading whitespace dropped.
 *
 * Returns `null` for an empty argument. The remainder keeps its internal spacing
 * because `LINETYPE SET`/`DELETE` and `LAYOUT`/`TABLEEXPORT` treat it as one name
 * or one path.
 */
function splitWord(argument: string): SplitWord | null {
  const trimmed = argument.trim();
  if (trimmed.length === 0) return null;
  const separated = trimmed.search(/\s/);
  if (separated < 0) return { word: trimmed, rest: '' };
  return {
    word: trimmed.slice(0, separated),
    rest: trimmed.slice(separated).trim(),
  };
}

/**
 * Split whitespace-separated tokens while keeping double-quoted runs together.
 * Returns `null` for an unbalanced quote. Unquoted empty runs are ignored.
 *
 * The same tokenizer the host's `split_quoted_tokens` uses for `RENAME` and
 * `LINETYPE CREATE`: a quoted run is one token whose quotes are dropped, so a
 * name with a space has one unambiguous boundary.
 */
export function splitQuotedTokens(text: string): string[] | null {
  const parts: string[] = [];
  let current = '';
  let quoted = false;
  let started = false;
  for (const ch of text.trim()) {
    if (ch === '"') {
      quoted = !quoted;
      started = true;
    } else if (/\s/.test(ch) && !quoted) {
      if (started || current.length > 0) {
        parts.push(current);
        current = '';
        started = false;
      }
    } else {
      current += ch;
      started = true;
    }
  }
  if (quoted) return null;
  if (started || current.length > 0) parts.push(current);
  return parts;
}

/**
 * The `CREATE` half of the `LINETYPE` grammar: `CREATE <name> <pattern>
 * [DESCRIPTION <text>]`.
 *
 * `<name>` is one token or one `"quoted"` run. `<pattern>` is **one** token of
 * comma-separated signed decimals (`2,-1`, `3,-1,1,-3`): an empty entry, a
 * non-decimal entry and a missing entry are outside the grammar. A trailing
 * `DESCRIPTION` takes at least one word. The pattern's dash/gap ordering, a name
 * that already exists and the definition table's limits are the host's named
 * refusals (`linetype.bad_pattern` / `linetype.exists`), never decided here.
 */
function isLinetypeCreate(rest: string): boolean {
  const parts = splitQuotedTokens(rest);
  if (parts === null || parts.length < 2) return false;
  const [name, pattern, ...remaining] = parts;
  if (name.trim().length === 0) return false;
  const entries = pattern.split(',').map(entry => entry.trim());
  if (entries.length === 0) return false;
  if (!entries.every(entry => entry.length > 0 && isSignedDecimal(entry))) return false;
  if (remaining.length === 0) return true;
  return remaining[0].toUpperCase() === 'DESCRIPTION' && remaining.length > 1;
}

/**
 * `LINETYPE LIST`, `LINETYPE SET <name>`, `LINETYPE DELETE <name>` or
 * `LINETYPE CREATE <name> <pattern> [DESCRIPTION <text>]` (and the `-LINETYPE`
 * spelling, which the host dispatches to the same parser).
 *
 * `SET`/`DELETE` take the whole non-empty remainder as the name, exactly like the
 * host, so a name with a space is not refused locally. `CREATE` uses the
 * quote-aware shape above. Whether the name exists, whether the pattern is a
 * valid dash/gap sequence and whether the table has room are `linetype.*`
 * refusals and stay the host's.
 */
export function isLinetypeArgument(argument: string): boolean {
  const split = splitWord(argument);
  if (split === null) return false;
  const word = split.word.toUpperCase();
  if (word === 'LIST') return split.rest.length === 0;
  if (word === 'SET' || word === 'DELETE') return split.rest.length > 0;
  return word === 'CREATE' && isLinetypeCreate(split.rest);
}

/**
 * Whether this `LINETYPE` line is a `CREATE … DESCRIPTION <text>` form, whose
 * description is **stored content**.
 *
 * The description becomes the linetype's description, so its spelling is content
 * and admission forwards the tail with the typed case (the
 * `CASE_PRESERVING_ARGUMENTS` mechanism `TOLERANCE` uses). Only the `DESCRIPTION`
 * form qualifies: `SET`/`DELETE` tails are names the host matches, and a
 * `CREATE` without a description has no content tail at all.
 */
export function linetypeCreateCarriesDescription(argument: string): boolean {
  const split = splitWord(argument);
  if (split === null || split.word.toUpperCase() !== 'CREATE') return false;
  const parts = splitQuotedTokens(split.rest);
  if (parts === null || parts.length < 3) return false;
  return parts[2].toUpperCase() === 'DESCRIPTION';
}

/** Whether `text` is one `x,y` pair of plain signed decimals. */
function isCoordinatePair(text: string): boolean {
  const parts = text.split(',');
  return parts.length === 2 && parts.every(isSignedDecimal);
}

/**
 * `MLINE <spacing> <offset> <x1,y1> <x2,y2> [<x3,y3> …]`.
 *
 * A positive spacing, a signed offset, then **every** remaining token must be one
 * `x,y` pair; at least two vertices are required, which is exactly the host
 * parser's `tokens.len() < 4` cut. The vertex count is deliberately unbounded
 * here: the command layer owns the declared `2..=1024` bound and answers
 * `mline.point_count` by name, so imposing it locally would mask that sentence.
 */
export function isMlineArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 4) return false;
  if (!isPositiveDecimal(parts[0]) || !isSignedDecimal(parts[1])) return false;
  return parts.slice(2).every(isCoordinatePair);
}

/**
 * `LAYOUT LIST|NEW <name>|RENAME <old> <new>|DELETE <name>|SET <name>|
 * COPY <source> <new-name>|TEMPLATE [<file>]`.
 *
 * `TEMPLATE` is admitted on purpose even though this build has no cross-drawing
 * template import: the host answers `layout.template_not_implemented`, and
 * pre-empting it here would replace that named sentence with the chrome's
 * generic `command.unsupported`. `COPY`/`RENAME` need two non-empty names (the
 * host's second word takes the rest of the line, so a spaced name is legal);
 * `NEW`/`DELETE`/`SET` take a non-empty remainder.
 */
export function isLayoutArgument(argument: string): boolean {
  const split = splitWord(argument);
  if (split === null) return false;
  const word = split.word.toUpperCase();
  if (word === 'LIST') return split.rest.length === 0;
  if (word === 'NEW' || word === 'DELETE' || word === 'SET') return split.rest.length > 0;
  if (word === 'TEMPLATE') return true;
  if (word === 'COPY' || word === 'RENAME') return tokens(split.rest).length >= 2;
  return false;
}

/**
 * `TABLEEXPORT <path.csv>`: one non-empty destination path.
 *
 * The host takes the whole trimmed remainder as the path (so a path with spaces
 * is legal) and requires a `.csv` extension. The extension check is the host's
 * `tableexport.path` refusal and the writer is the host's
 * `unsupported-runtime: table-export` / `tableexport.write_failed` path, so
 * nothing is resolved, stat'ed or extension-checked here. Admission only refuses
 * the empty destination, which is outside the grammar.
 */
export function isTableExportArgument(argument: string): boolean {
  return argument.trim().length > 0;
}


/**
 * `-PARAMETERS ?|LIST|NEW|SET|RENAME|DELETE|CONFIG|CONFIGNEW|CONFIGRENAME|
 * CONFIGDELETE|CONFIGDESC|CONFIGSET|CONFIGUNSET|CONFIGSUPPRESS|CONFIGUNSUPPRESS|
 * CONFIGPARENT …`:
 * the command-line Parameter Manager's **shape** only.
 *
 * The host grammar owns the names, kinds and expressions (`NEW <name> <kind>
 * <expr>`, `SET <target> <expr>`, `RENAME <target> <name>`, `DELETE <target>`,
 * `CONFIG [<name>]`, `CONFIGNEW <name> [PARENT <parent>]`,
 * `CONFIGRENAME <name> <new-name>`, `CONFIGDELETE <name>`,
 * `CONFIGDESC <name> [<description...>]`, `CONFIGSET <config> <target> <expr>`,
 * `CONFIGUNSET <config> <target>`, `CONFIGSUPPRESS <config> <target>`,
 * `CONFIGUNSUPPRESS <config> <target>`, `CONFIGPARENT <config> <parent|NONE>`),
 * including every `param.*` refusal.
 * A control character anywhere in the line is refused (the host's CONFIGDESC
 * grammar refuses it too). This predicate only refuses a line that cannot be one of
 * those forms, so a malformed line is the shared `command.unsupported` refusal
 * before IPC rather than a fabricated command. Quoted names with spaces are
 * tokenised like the host's own `take_token`.
 */
export function isDashParametersArgument(argument: string): boolean {
  if (/[\u0000-\u001f\u007f-\u009f]/.test(argument)) return false;
  const leading = splitWord(argument);
  if (leading === null) return false;
  if (leading.word.toUpperCase() === 'CONFIGDESC') {
    return isConfigDescriptionTail(leading.rest);
  }
  const parts = splitQuotedTokens(argument);
  if (parts === null || parts.length === 0) return false;
  const option = parts[0].toUpperCase();
  if (option === '?' || option === 'LIST') return parts.length === 1;
  if (option === 'DELETE' || option === 'D') return parts.length === 2;
  if (option === 'SET' || option === 'S') return parts.length >= 3;
  if (option === 'RENAME' || option === 'R') return parts.length >= 3;
  if (option === 'NEW' || option === 'N') return parts.length >= 4;
  // Activation takes an optional configuration name.
  if (option === 'CONFIG') return parts.length === 1 || parts.length === 2;
  // Creation takes a name and an optional `PARENT <parent>` pair.
  if (option === 'CONFIGNEW') {
    return parts.length === 2
      || (parts.length === 4 && parts[2].toUpperCase() === 'PARENT');
  }
  if (option === 'CONFIGRENAME') return parts.length === 3;
  if (option === 'CONFIGDELETE') return parts.length === 2;
  // The expression may be several tokens; the host parses the whole tail.
  if (option === 'CONFIGSET') return parts.length >= 4;
  if (option === 'CONFIGUNSET') return parts.length === 3;
  if (option === 'CONFIGSUPPRESS') return parts.length === 3;
  if (option === 'CONFIGUNSUPPRESS') return parts.length === 3;
  // Exactly a configuration name and a parent name or NONE; whether NONE was
  // quoted is the host's semantic call (bare clears, quoted names the config).
  if (option === 'CONFIGPARENT') return parts.length === 3;
  return false;
}

/**
 * `CONFIGDESC <name> [<description...>]`: one name token or one double-quoted
 * name, then a free-form description tail.
 *
 * The description is the raw remainder (the host takes it verbatim), so its
 * double quotes are literal and are not balanced like tokens.
 */
function isConfigDescriptionTail(rest: string): boolean {
  const text = rest.trimStart();
  if (text === '') return false;
  if (text.startsWith('"')) {
    const close = text.indexOf('"', 1);
    return close > 1;
  }
  return true;
}

/**
 * `VPORTS` / `-VPORTS`: the explicit `<rows> <cols>` grid or a documented
 * Standard configuration spelling.
 *
 * Mirrors `commands/layout.rs::parse_vports_argument`. The asymmetric Standard
 * spellings (`Three:Left`, `Four:Below`, …) and the named options
 * (`SAVE`/`RESTORE`/`DELETE`/`JOIN`) are admitted on purpose so the host's own
 * `vports.asymmetric_configuration_not_implemented` /
 * `vports.named_configuration_not_implemented` refusals can speak. A bare
 * `2`/`3` stays incomplete: the host requires an orientation.
 */
export function parseVportsGrid(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 2
      && /^[0-9]+$/.test(parts[0]) && /^[0-9]+$/.test(parts[1])
      && Number(parts[0]) >= 1 && Number(parts[1]) >= 1) {
    return true;
  }
  const normalized = argument.toUpperCase().replace(/[\s:_\-/]/g, '');
  const symmetric = new Set([
    'SINGLE',
    'TWOVERTICAL', '2VERTICAL',
    'TWOHORIZONTAL', '2HORIZONTAL',
    'THREEVERTICAL', '3VERTICAL',
    'THREEHORIZONTAL', '3HORIZONTAL',
    'FOUR', 'FOUREQUAL', '4', '4EQUAL',
  ]);
  if (symmetric.has(normalized)) return true;
  const asymmetric = new Set([
    'THREELEFT', '3LEFT', 'THREERIGHT', '3RIGHT',
    'THREEABOVE', '3ABOVE', 'THREEBELOW', '3BELOW',
    'FOURLEFT', '4LEFT', 'FOURRIGHT', '4RIGHT',
    'FOURABOVE', '4ABOVE', 'FOURBELOW', '4BELOW',
  ]);
  if (asymmetric.has(normalized)) return true;
  const first = (parts[0] ?? '').toUpperCase();
  return ['SAVE', 'RESTORE', 'DELETE', 'JOIN'].includes(first);
}

const BALLOON_SHAPES = new Set([
  'CIRCLE',
  'SQUARE',
  'TRIANGLE',
  'HEXAGON',
  'DIAMOND',
  'FLAG',
  'PENTAGON',
  'FLAG_TRIANGLE',
  'CIRCULAR_SPLIT_LINE',
  'BOX',
  'SQUARE_SPLIT_LINE',
  'NONE',
  'UNDERLINE',
  'SQUARE_CIRCLE_INSPECTION',
]);

/**
 * `BALLOON <item> <x> <y> [LEADER <tx> <ty>] [SHAPE CIRCLE|SQUARE|TRIANGLE|HEXAGON|DIAMOND|FLAG|PENTAGON|FLAG_TRIANGLE|CIRCULAR_SPLIT_LINE|BOX|SQUARE_SPLIT_LINE|NONE|UNDERLINE|SQUARE_CIRCLE_INSPECTION] [SIZE TIGHT|<mm>]`:
 * one positive BOM item, two finite paper coordinates, and optional
 * case-insensitive `LEADER` (two finite paper coordinates) and `SHAPE` (one of
 * the fourteen style words) and `SIZE` (case-insensitive `TIGHT` or a finite
 * `0 < size <= 1000` millimetre diameter) tails in any order, each at most
 * once. Mirrors `drawing_arguments/symbols_argument.rs`; the host owns the
 * no-sheet/layer/no-write refusals.
 */
export function isBalloonArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 3) return false;
  if (!/^[0-9]+$/.test(parts[0]) || Number(parts[0]) <= 0) return false;
  if (!parts.slice(1, 3).every(isFiniteDecimal)) return false;
  let hasLeader = false;
  let hasShape = false;
  let hasSize = false;
  let index = 3;
  while (index < parts.length) {
    const keyword = parts[index].toUpperCase();
    if (keyword === 'LEADER') {
      if (hasLeader || index + 2 >= parts.length) return false;
      if (!parts.slice(index + 1, index + 3).every(isFiniteDecimal)) return false;
      hasLeader = true;
      index += 3;
    } else if (keyword === 'SHAPE') {
      if (hasShape || index + 1 >= parts.length) return false;
      if (!BALLOON_SHAPES.has(parts[index + 1].toUpperCase())) return false;
      hasShape = true;
      index += 2;
    } else if (keyword === 'SIZE') {
      if (hasSize || index + 1 >= parts.length) return false;
      const value = parts[index + 1];
      if (value.toUpperCase() !== 'TIGHT') {
        if (!isFiniteDecimal(value)) return false;
        const size = Number(value);
        if (size <= 0 || size > 1000) return false;
      }
      hasSize = true;
      index += 2;
    } else {
      return false;
    }
  }
  return true;
}

const BALLOON_STACK_KEYWORDS = new Set(['DIRECTION', 'SPACING', 'SHAPE', 'SIZE', 'LEADER']);
const BALLOON_STACK_DIRECTIONS = new Set(['UP', 'DOWN', 'LEFT', 'RIGHT']);
const BALLOON_STACK_MAX_ITEMS = 64;
const BALLOON_STACK_MAX_SPACING = 1000;

/**
 * `BALLOONSTACK <x> <y> <item> [<item> ...] [DIRECTION UP|DOWN|LEFT|RIGHT] [SPACING <mm>] [SHAPE ...] [SIZE TIGHT|<mm>] [LEADER <tx> <ty> ...]`:
 * two finite paper coordinates, 1..64 positive integer items, and optional
 * case-insensitive keywords (each at most once) in any order. `SPACING` is a
 * finite `0 <= spacing <= 1000` millimetre gap, `SHAPE` one of the same
 * fourteen words as `BALLOON`, `SIZE` `TIGHT` or a finite `0 < size <= 1000`
 * diameter, and `LEADER` exactly `2 * items.length` finite targets. Mirrors
 * `drawing_arguments/symbols_argument.rs`; the host owns the
 * no-sheet/layer/no-write refusals.
 */
export function isBalloonStackArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 3) return false;
  if (!parts.slice(0, 2).every(isFiniteDecimal)) return false;
  const keyword = (token: string) => BALLOON_STACK_KEYWORDS.has(token.toUpperCase());
  let index = 2;
  const items: number[] = [];
  while (index < parts.length && !keyword(parts[index])) {
    if (!/^[0-9]+$/.test(parts[index]) || Number(parts[index]) <= 0) return false;
    items.push(Number(parts[index]));
    if (items.length > BALLOON_STACK_MAX_ITEMS) return false;
    index += 1;
  }
  if (items.length === 0) return false;
  const seen = new Set<string>();
  while (index < parts.length) {
    const keywordWord = parts[index].toUpperCase();
    if (!BALLOON_STACK_KEYWORDS.has(keywordWord) || seen.has(keywordWord)) return false;
    seen.add(keywordWord);
    if (keywordWord === 'DIRECTION') {
      if (index + 1 >= parts.length) return false;
      if (!BALLOON_STACK_DIRECTIONS.has(parts[index + 1].toUpperCase())) return false;
      index += 2;
    } else if (keywordWord === 'SPACING') {
      if (index + 1 >= parts.length || keyword(parts[index + 1])) return false;
      const token = parts[index + 1];
      if (!isFiniteDecimal(token)) return false;
      const spacing = Number(token);
      if (spacing < 0 || spacing > BALLOON_STACK_MAX_SPACING) return false;
      index += 2;
    } else if (keywordWord === 'SHAPE') {
      if (index + 1 >= parts.length || keyword(parts[index + 1])) return false;
      if (!BALLOON_SHAPES.has(parts[index + 1].toUpperCase())) return false;
      index += 2;
    } else if (keywordWord === 'SIZE') {
      if (index + 1 >= parts.length || keyword(parts[index + 1])) return false;
      const value = parts[index + 1];
      if (value.toUpperCase() !== 'TIGHT') {
        if (!isFiniteDecimal(value)) return false;
        const size = Number(value);
        if (size <= 0 || size > 1000) return false;
      }
      index += 2;
    } else if (keywordWord === 'LEADER') {
      const need = items.length * 2;
      if (index + 1 + need > parts.length) return false;
      if (!parts.slice(index + 1, index + 1 + need).every(isFiniteDecimal)) return false;
      index += 1 + need;
    } else {
      return false;
    }
  }
  return true;
}

/**
 * `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`: one or two ASCII
 * uppercase letters/digits, two finite paper coordinates and an optional
 * case-insensitive `LEADER` keyword with two more finite paper coordinates.
 * Mirrors `drawing_arguments/symbols_argument.rs`; the host owns the
 * no-sheet/layer/no-write refusals.
 */
export function isDatumFeatureArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length !== 3 && parts.length !== 6) return false;
  if (!/^[A-Z0-9]{1,2}$/.test(parts[0])) return false;
  if (!parts.slice(1, 3).every(isFiniteDecimal)) return false;
  if (parts.length === 3) return true;
  if (parts[3].toUpperCase() !== 'LEADER') return false;
  return parts.slice(4, 6).every(isFiniteDecimal);
}

/**
 * `GEOMTOL <x> <y> [LEADER <tx> <ty>] <text>`: two finite paper coordinates
 * and a non-empty text tail (spaces allowed). A leading `LEADER` with two
 * finite numbers and more text is the optional leader; every other tail is
 * free text, exactly as the host grammar falls back (so a text starting with
 * `LEADER` stays valid). The host trims and caps the text; this predicate only
 * mirrors the token shape.
 */
export function isGeomTolArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 3) return false;
  if (!parts.slice(0, 2).every(isFiniteDecimal)) return false;
  const tail = parts.slice(2);
  if (tail[0].toUpperCase() === 'LEADER' && tail.length >= 4
      && tail.slice(1, 3).every(isFiniteDecimal)) {
    return tail.slice(3).join(' ').trim().length > 0;
  }
  return tail.join(' ').trim().length > 0;
}

/**
 * `SURFACEFINISH <x> <y> [LEADER <tx> <ty>] <text>`: two finite paper
 * coordinates and a non-empty text tail (spaces allowed). A leading `LEADER`
 * with two finite numbers and more text is the optional leader; every other
 * tail is free text, exactly as the host grammar falls back (so a text
 * starting with `LEADER` stays valid). The host trims, bounds and quotes the
 * text; this predicate only mirrors the token shape.
 */
export function isSurfaceFinishArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 3) return false;
  if (!parts.slice(0, 2).every(isFiniteDecimal)) return false;
  const tail = parts.slice(2);
  if (tail[0].toUpperCase() === 'LEADER' && tail.length >= 4
      && tail.slice(1, 3).every(isFiniteDecimal)) {
    return tail.slice(3).join(' ').trim().length > 0;
  }
  return tail.join(' ').trim().length > 0;
}

/**
 * `HOLECALLOUT <x> <y> [LEADER <tx> <ty>] <text>`: two finite paper
 * coordinates and a non-empty text tail (spaces allowed). A leading `LEADER`
 * with two finite numbers and more text is the optional leader; every other
 * tail is free text, exactly as the host grammar falls back (so a text
 * starting with `LEADER` stays valid). The host trims, bounds and quotes the
 * text; this predicate only mirrors the token shape.
 */
export function isHoleCalloutArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length < 3) return false;
  if (!parts.slice(0, 2).every(isFiniteDecimal)) return false;
  const tail = parts.slice(2);
  if (tail[0].toUpperCase() === 'LEADER' && tail.length >= 4
      && tail.slice(1, 3).every(isFiniteDecimal)) {
    return tail.slice(3).join(' ').trim().length > 0;
  }
  return tail.join(' ').trim().length > 0;
}

const REVISION_CONTROL = /[\u0000-\u001f\u007f-\u009f]/;

/**
 * `REVISION ADD <description> [DATE <token>] [APPROVED <token>]` /
 * `REVISION DELETE <label>` / `REVISION CLEAR`: mirrors
 * `session/drawing_arguments/revision_argument.rs`. `ADD` strips at most one
 * trailing `DATE <value>` pair and one `APPROVED <value>` pair (either order)
 * from the end; only a keyword directly followed by a value token is stripped,
 * everything else stays description text. An empty description after stripping
 * is refused locally; the host owns token length and semantic refusals.
 */
export function isRevisionArgument(argument: string): boolean {
  const trimmed = argument.trimStart();
  const match = /^(\S+)(?:\s+([\s\S]*))?$/.exec(trimmed);
  if (match === null) return false;
  const action = match[1].toUpperCase();
  const rest = (match[2] ?? '').trim();
  if (action === 'ADD') {
    if (REVISION_CONTROL.test(rest)) return false;
    let body = rest;
    let date = false;
    let approved = false;
    for (;;) {
      const parts = body.split(/\s+/).filter(part => part !== '');
      if (parts.length < 2) break;
      const keyword = parts[parts.length - 2].toUpperCase();
      if (keyword === 'DATE' && !date) {
        date = true;
        body = parts.slice(0, -2).join(' ');
        continue;
      }
      if (keyword === 'APPROVED' && !approved) {
        approved = true;
        body = parts.slice(0, -2).join(' ');
        continue;
      }
      break;
    }
    return body.trim() !== '';
  }
  if (action === 'DELETE') {
    return rest !== '' && !/\s/.test(rest) && !REVISION_CONTROL.test(rest);
  }
  if (action === 'CLEAR') return rest === '';
  return false;
}

/**
 * The decimal shape Rust's `f64` parser accepts here, without the hexadecimal
 * and whitespace forms JS `Number()` would also allow. Range is the host's.
 */
function isFiniteDecimal(text: string): boolean {
  return /^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$/.test(text)
    && Number.isFinite(Number(text));
}

/**
 * The single design-table CSV path tail shared by `DESIGNTABLEEXPORT` and
 * `DESIGNTABLEIMPORT`: the whole trimmed argument, non-empty, without control
 * characters and ending in `.csv` (case-insensitive). Paths may contain spaces
 * and keep their typed case through `CASE_PRESERVING_ARGUMENTS`.
 */
export function isDesignTablePathArgument(argument: string): boolean {
  const path = argument.trim();
  if (path === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
  return path.toLowerCase().endsWith('.csv');
}
