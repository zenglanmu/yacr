// The local syntax predicates behind `ARGUMENT_COMMANDS`, split verbatim into a
// sibling module when the table pushed its parent past the size gate. They stay
// pure local admission aids: the host remains the authority for semantics.
import { isPositiveDecimal, isSignedDecimal, tokens } from './argument-clip-grammar.ts';
import { splitQuotedTokens } from './argument-extras-grammar.ts';

export function isZoomArgument(text: string): boolean {
  const key = text.trim();
  const upper = key.toUpperCase();
  if (['ALL', 'EXTENTS', 'WINDOW', 'PREVIOUS', 'OBJECT'].includes(upper)) return true;
  if (isPositiveDecimal(key)) return true;
  if (upper.endsWith('XP')) {
    const body = key.slice(0, -2);
    const ratio = body.split(/[/:]/);
    return ratio.length === 1
      ? isPositiveDecimal(ratio[0])
      : ratio.length === 2 && isPositiveDecimal(ratio[0]) && isPositiveDecimal(ratio[1]);
  }
  if (upper.endsWith('X')) return isPositiveDecimal(key.slice(0, -1));
  return false;
}
/**
 * Whether `text` is a plain decimal number, sign and zero included (`3`, `2.5`,
 * `0`, `-5`).
 *
 * The point-style sysvars need the signed form where `SNAPUNIT` does not:
 * `PDMODE 0` is the DWG default (dot) and `PDSIZE 0` is the "size from the
 * viewport" default, so a positive-only gate would refuse the drawing's own
 * defaults; a negative `PDSIZE` is a percentage of the viewport height in the
 * DWG model, and the renderer reads the sign. The value is still a **single**
 * plain decimal (`5.`, `.5`, `1e3`, `+5` and `2 3` are not one) — the same
 * literal shape the other sysvar uses, so one grammar is typed either way.
 */
export function isDecimalNumber(text: string): boolean {
  if (!/^-?[0-9]+(\.[0-9]+)?$/.test(text)) return false;
  return Number.isFinite(Number(text));
}

/**
 * Whether `text` is a finite decimal with an optional sign that is **greater
 * than zero** (`2`, `0.5`, `+3`; never `0`, `-1`).
 *
 * `MOCORO SCALE` needs this shape: the host's grammar is the same plain decimal
 * plus the strict positivity rule, so a zero/negative factor is refused locally
 * instead of reaching the router.
 */
export function isPositiveSignedDecimal(text: string): boolean {
  if (!/^\+?[0-9]+(\.[0-9]+)?$/.test(text)) return false;
  const value = Number(text);
  return Number.isFinite(value) && value > 0;
}
/**
 * `DIMSTYLE`/`-DIMSTYLE`: `LIST`, `CURRENT`, `SET <name>` (rest of line), or the
 * quoted-token forms `NEW <name> [<base>]`, `RENAME <old> <new>`,
 * `DELETE <name>` and `MODIFY <name> <field> <value> …`.
 */
export function isDimStyleArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed.length === 0) return false;
  // SET keeps the rest of the line as the name (spaces included), exactly like
  // the host's dedicated SET branch.
  if (/^SET\s/i.test(trimmed)) return trimmed.slice(4).trim().length > 0;
  const parts = splitQuotedTokens(trimmed);
  if (parts === null || parts.length === 0) return false;
  const word = parts[0].toUpperCase();
  if (word === 'LIST' || word === 'CURRENT') return parts.length === 1;
  if (word === 'NEW') return parts.length === 2 || parts.length === 3;
  if (word === 'RENAME') return parts.length === 3;
  if (word === 'DELETE' || word === 'DEL') return parts.length === 2;
  if (word === 'MODIFY' || word === 'SETVAR') {
    return parts.length >= 4 && (parts.length - 2) % 2 === 0;
  }
  return false;
}

/**
 * `DIMTEDIT`: `MOVE <x> <y>`, `LEFT`, `RIGHT`, `CENTER`, `HOME`,
 * `ANGLE <degrees>` or `OBLIQUE <degrees>`.
 *
 * Mirrors the host's `parse_dimtedit_argument`: the option word plus its exact
 * token count picks the form, so a trailing extra token is outside the grammar.
 * `ROTATE`/`RESET` are **not** `DIMTEDIT` options — `DIMEDIT` carries the
 * rotation, and this command's position reset is `HOME` — so they stay refused
 * here instead of reaching a host that can only answer `dimtedit.payload`.
 * `OBLIQUE <degrees>` is admitted although the host then refuses it by name
 * (`dimtedit.oblique_unsupported`): that sentence states the real capability
 * gap (no glyph-level slant is stored for any text), which a local
 * "bad argument" answer would hide.
 */
export function isDimTextEditArgument(argument: string): boolean {
  const parts = tokens(argument);
  const word = (parts[0] ?? '').toUpperCase();
  // The four payload-free options justify the text or restore its derived
  // placement; they take no value at all.
  if (word === 'LEFT' || word === 'RIGHT' || word === 'CENTER' || word === 'HOME') {
    return parts.length === 1;
  }
  if (word === 'MOVE') {
    return parts.length === 3 && isSignedDecimal(parts[1]) && isSignedDecimal(parts[2]);
  }
  if (word === 'ANGLE' || word === 'OBLIQUE') {
    return parts.length === 2 && isSignedDecimal(parts[1]);
  }
  return false;
}

/**
 * `DIMEDIT`: `TEXT <override>`, `RESET`, `HOME`, `ROTATE <degrees>` or
 * `OBLIQUE <degrees>`.
 *
 * Mirrors the host's `parse_dimedit_argument`: `TEXT` keeps the whole trimmed
 * remainder as the override (spaces allowed, `<>` is the measurement
 * placeholder), `RESET`/`HOME` admit no second token, and `ROTATE`/`OBLIQUE`
 * take exactly one signed decimal. `ROTATE` belongs to this command (`DIMTEDIT`
 * spells the same thing `ANGLE`); `OBLIQUE` is admitted so the host can refuse
 * it by name (`dimedit.oblique_unsupported`) instead of the option reading as
 * malformed.
 */
export function isDimEditArgument(argument: string): boolean {
  const parts = tokens(argument);
  const word = (parts[0] ?? '').toUpperCase();
  if (word === 'RESET' || word === 'HOME') return parts.length === 1;
  if (word === 'TEXT') return parts.length >= 2;
  if (word === 'ROTATE' || word === 'OBLIQUE') {
    return parts.length === 2 && isSignedDecimal(parts[1]);
  }
  return false;
}

/** Split the first whitespace-delimited word from the rest of the line. */
function splitWord(text: string): readonly [string, string] {
  const trimmed = text.trim();
  const index = trimmed.search(/[ \t]/);
  return index < 0
    ? [trimmed, '']
    : [trimmed.slice(0, index), trimmed.slice(index).trim()];
}

/**
 * One group name, exactly as `annot_arguments::group_name` accepts it.
 *
 * A double-quoted name may contain spaces (`"Walls 2"`); an unquoted name is one
 * token. Empty names, a missing closing quote and trailing text after the quote
 * are outside the grammar.
 */
function groupName(text: string): string | null {
  const trimmed = text.trim();
  if (trimmed.startsWith('"')) {
    const end = trimmed.indexOf('"', 1);
    if (end < 0) return null;
    const name = trimmed.slice(1, end).trim();
    const tail = trimmed.slice(end + 1).trim();
    return name !== '' && tail === '' ? name : null;
  }
  return trimmed !== '' && !/\s/.test(trimmed) ? trimmed : null;
}

/**
 * Split an optional quoted group name from the rest of a `GROUPEDIT` line,
 * mirroring the host's `split_name`: the quoted form is scanned first, then the
 * line falls back to one whitespace-delimited token.
 */
function splitName(text: string): readonly [string, string] {
  const trimmed = text.trim();
  if (trimmed.startsWith('"')) {
    const end = trimmed.indexOf('"', 1);
    if (end >= 0) {
      return [trimmed.slice(0, end + 1), trimmed.slice(end + 1).trim()];
    }
  }
  return splitWord(trimmed);
}

/** `GROUP`: bare `CREATE <name>`, `LIST`, `DELETE <name>`. */
export function isGroupArgument(argument: string): boolean {
  const [word, rest] = splitWord(argument);
  const keyword = word.toUpperCase();
  if (keyword === 'LIST') return rest === '';
  return (keyword === 'CREATE' || keyword === 'DELETE') && groupName(rest) !== null;
}

/**
 * `UNGROUP <name>` (and any other selector whose only argument is one name).
 *
 * Names use the same double-quoted-or-single-token grammar as `GROUP`.
 */
export function isGroupNameArgument(argument: string): boolean {
  return groupName(argument) !== null;
}

/** One non-empty, whitespace-free name (`UNDEFINE`/`REDEFINE`). */
export function isOneName(argument: string): boolean {
  return tokens(argument).length === 1;
}

/**
 * `GROUPEDIT <name> ADD|REMOVE [ids]|RENAME <name>`.
 *
 * The name is the host's quoted-or-single-token group name; the id tail is
 * comma- or whitespace-separated decimals (an empty tail is the host's empty
 * list, and the command layer owns the refusal). A quoted `RENAME` target may
 * contain spaces, so `GROUPEDIT "Walls" RENAME "Walls 2"` is one name, not three
 * tokens.
 */
export function isGroupEditArgument(argument: string): boolean {
  const [nameToken, rest] = splitName(argument);
  if (groupName(nameToken) === null || rest === '') return false;
  const [verb, tail] = splitWord(rest);
  const keyword = verb.toUpperCase();
  if (keyword === 'RENAME') return groupName(tail) !== null;
  if (keyword !== 'ADD' && keyword !== 'REMOVE') return false;
  const ids = tail.split(/[,\s]+/).filter(part => part.length > 0);
  return ids.every(id => /^\d+$/.test(id));
}



/**
 * `PAGESETUP`/`-PAGESETUP`: `<layout> <paper> <width> <height> [<num>:<den>]
 * [0|90|180|270]`, plus the named-library forms (`APPLY`, `MODIFY`, `SAVE`,
 * `RENAME`, `DELETE`; see the host grammar in `page-setup-binding.ts`).
 *
 * Mirrors the host parser: both names are one token, or a double-quoted name
 * when it contains spaces (a printed paper name such as
 * `"ISO A4 (210.00 x 297.00 MM)"` round-trips through this form), then positive
 * paper dimensions, two positive scale components and four typed rotations. The
 * optional tail is classified by the presence of `:` (a scale) or by being one
 * of the four rotation words; a second occurrence of either is refused locally.
 *
 * `APPLY`/`MODIFY`/`SAVE`/`RENAME`/`DELETE` are the host's reserved library
 * verbs, only as an **unquoted** first word: a layout literally named `SAVE` is
 * still written in the record form as `"SAVE" <paper> …`.
 */
export function parsePageSetupArgument(argument: string): boolean {
  const [headToken, afterHead] = splitName(argument);
  if (!headToken.startsWith('"')) {
    const verb = headToken.toUpperCase();
    if (verb === 'APPLY' || verb === 'SAVE' || verb === 'RENAME') return isTwoPageSetupNames(afterHead);
    if (verb === 'DELETE') return bareOrQuotedName(afterHead) !== null;
    if (verb === 'MODIFY') {
      const [name, afterName] = splitName(afterHead);
      const [paper, afterPaper] = splitName(afterName);
      return bareOrQuotedName(name) !== null && bareOrQuotedName(paper) !== null
        && isPageSetupNumberTail(afterPaper);
    }
  }
  const [layoutToken, afterLayout] = splitName(argument);
  if (bareOrQuotedName(layoutToken) === null) return false;
  const [paperToken, afterPaper] = splitName(afterLayout);
  return bareOrQuotedName(paperToken) !== null && isPageSetupNumberTail(afterPaper);
}

function isPageSetupNumberTail(afterPaper: string): boolean {
  const parts = afterPaper === '' ? [] : afterPaper.split(/\s+/);
  if (parts.length < 2 || parts.length > 4) return false;
  if (!isPositiveDecimal(parts[0]) || !isPositiveDecimal(parts[1])) return false;
  let scale = false;
  let rotation = false;
  for (const part of parts.slice(2)) {
    if (part.includes(':')) {
      if (scale) return false;
      const ratio = part.split(':');
      if (ratio.length !== 2 || !ratio.every(isPositiveDecimal)) return false;
      scale = true;
    } else {
      if (rotation || !['0', '90', '180', '270'].includes(part)) return false;
      rotation = true;
    }
  }
  return true;
}

/**
 * One name token: a closed, non-empty quoted name, or one non-empty token.
 *
 * The mirror of the host's `parse_name` — a `"` inside a name is not
 * representable, so such a name is refused instead of being written ambiguously.
 */
function bareOrQuotedName(token: string): string | null {
  const text = token.trim();
  if (text.startsWith('"')) {
    if (!text.endsWith('"') || text.length < 3) return null;
    const name = text.slice(1, -1).trim();
    return name !== '' && !name.includes('"') ? name : null;
  }
  return text !== '' && !/\s/.test(text) ? text : null;
}

/**
 * Exactly two `PAGESETUP` name tokens and nothing left over — the host's
 * `PAGESETUP SAVE <name> <layout>` / `PAGESETUP RENAME <old> <new>` shape.
 *
 * Each name keeps the same quoted-or-single-token rule as the record form, so
 * `PAGESETUP SAVE "Plot A3" "Sheet One"` is one operation and a third token (or
 * an unclosed quote) is refused instead of reaching the host half-parsed.
 */
function isTwoPageSetupNames(text: string): boolean {
  const [first, rest] = splitName(text);
  const [second, tail] = splitName(rest);
  return tail === '' && bareOrQuotedName(first) !== null && bareOrQuotedName(second) !== null;
}

/** Whether `text` is one `x,y` pair of finite signed decimals. */
export function isCoordinatePair(text: string): boolean {
  const parts = text.split(',');
  return parts.length === 2 && parts.every(isSignedDecimal);
}

/**
 * `TABLE`/`-TABLE`: positive integer counts, positive cell sizes and a signed
 * origin pair. This is the six-token shape the host grammar admits; the caps
 * and every semantic refusal belong to the command layer.
 */
export function isTableCreateArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length === 6
    && /^[0-9]+$/.test(parts[0]) && /^[0-9]+$/.test(parts[1])
    && Number(parts[0]) > 0 && Number(parts[1]) > 0
    && isPositiveDecimal(parts[2]) && isPositiveDecimal(parts[3])
    && isSignedDecimal(parts[4]) && isSignedDecimal(parts[5]);
}

/** A positive whole-number cell coordinate (`1`, `2`, …), never `0` or a fraction. */
function isCellCoordinate(text: string | undefined): boolean {
  return text !== undefined && /^[0-9]+$/.test(text) && Number(text) > 0;
}

/**
 * The `TABLEDIT FORMAT <row> <col> <field> …` field words and the arity of each
 * field's values.
 *
 * The host parser (`parse_tabledit_format`) owns the real value sets; this table
 * only says how many tokens a recognised field word consumes, so the local
 * grammar admits exactly the spellings the host can parse and never a partial
 * line. `MARGIN` takes either the symbolic `INHERIT` or four lengths, and
 * `BORDER` may carry the optional `ALL` scope word plus an optional spacing.
 */
const TABLEDIT_FORMAT_FIELDS: Readonly<Record<string, number>> = Object.freeze({
  ALIGN: 1,
  ROTATION: 1,
  COLOR: 1,
  COLOUR: 1,
  FILL: 1,
  LINEWEIGHT: 1,
  BORDERCOLOR: 1,
  BORDERCOLOUR: 1,
  BORDER: 1,
  MARGIN: 1,
  DATATYPE: 1,
  UNIT: 1,
  FMT: 0,
});

/**
 * Whether `parts` is one `TABLEDIT FORMAT` field list (`<field> <value> …`,
 * at least one field, every value present and nothing left over).
 */
function isTableEditFormatFields(parts: readonly string[]): boolean {
  if (parts.length === 0) return false;
  let index = 0;
  while (index < parts.length) {
    const word = parts[index].toUpperCase();
    const arity = TABLEDIT_FORMAT_FIELDS[word];
    if (arity === undefined) return false;
    index += 1;
    if (word === 'MARGIN') {
      // `MARGIN INHERIT` or `MARGIN <left> <top> <right> <bottom>`.
      if (parts[index]?.toUpperCase() === 'INHERIT') {
        index += 1;
        continue;
      }
      const corners = parts.slice(index, index + 4);
      if (corners.length !== 4 || !corners.every(isSignedDecimal)) return false;
      index += 4;
      continue;
    }
    if (word === 'BORDER') {
      // `BORDER [ALL] <ON|OFF|SINGLE|DOUBLE> [<spacing>]`.
      if (parts[index]?.toUpperCase() === 'ALL') index += 1;
      const state = parts[index]?.toUpperCase();
      if (state !== 'ON' && state !== 'OFF' && state !== 'SINGLE' && state !== 'DOUBLE') {
        return false;
      }
      index += 1;
      // A `SINGLE`/`DOUBLE` may be followed by the double-line spacing.
      if (isSignedDecimal(parts[index] ?? '')) index += 1;
      continue;
    }
    if (word === 'DATATYPE') {
      if (parts[index] === undefined) return false;
      const first = parts[index].toUpperCase();
      index += 1;
      // The two canonical names `Decimal Number` / `Whole Number` carry a
      // second word; `DecimalNumber` / `WholeNumber` are one token.
      if ((first === 'DECIMAL' || first === 'WHOLE') && parts[index]?.toUpperCase() === 'NUMBER') {
        index += 1;
      }
      continue;
    }
    if (word === 'UNIT') {
      if (parts[index] === undefined) return false;
      const first = parts[index].toUpperCase();
      index += 1;
      if (first === 'NO' && parts[index]?.toUpperCase() === 'UNITS') index += 1;
      continue;
    }
    if (word === 'FMT') {
      // `FMT` takes the rest of the line verbatim (including spaces and an
      // empty format string), so nothing after it is a field token.
      return true;
    }
    const value = parts[index];
    if (value === undefined) return false;
    index += 1;
  }
  return true;
}

/**
 * `TABLEDIT <row> <col> [text...]` (the cell-text write), plus the three
 * address-first edit forms the same selector carries:
 *
 * * `TABLEDIT MERGE <row> <col> <height> <width>`;
 * * `TABLEDIT UNMERGE <row> <col>`;
 * * `TABLEDIT FORMAT <row> <col> <field> <value> …` (see
 *   [`isTableEditFormatFields`] for the field words).
 * * `TABLEDIT INSERTROW ABOVE|BELOW` / `TABLEDIT DELETEROW`;
 * * `TABLEDIT INSERTCOL LEFT|RIGHT` / `TABLEDIT DELETECOL` — the current-cell
 *   row/column edits (the host anchors them on `cad_status.tableCell`, so no
 *   address is typed here).
 *
 * The cell-text form consumes the whole rest of the line as its text (spaces
 * included, never re-tokenised here — the host preserves it verbatim). The three
 * edit forms are structural only: the host owns every range, merge and value
 * refusal, so nothing is clamped or guessed here.
 */
export function isTableEditArgument(argument: string): boolean {
  const text = argument.trim();
  const parts = tokens(text);
  const head = parts[0]?.toUpperCase();
  if (head === 'INSERTROW') {
    if (parts.length !== 2) return false;
    const direction = parts[1].toUpperCase();
    return direction === 'ABOVE' || direction === 'BELOW';
  }
  if (head === 'DELETEROW') return parts.length === 1;
  if (head === 'INSERTCOL') {
    if (parts.length !== 2) return false;
    const side = parts[1].toUpperCase();
    return side === 'LEFT' || side === 'RIGHT';
  }
  if (head === 'DELETECOL') return parts.length === 1;
  if (head === 'MERGE') {
    return parts.length === 5 && parts.slice(1).every(isCellCoordinate);
  }
  if (head === 'UNMERGE') {
    return parts.length === 3 && parts.slice(1).every(isCellCoordinate);
  }
  if (head === 'FORMAT') {
    return parts.length >= 4
      && isCellCoordinate(parts[1]) && isCellCoordinate(parts[2])
      && isTableEditFormatFields(parts.slice(3));
  }
  if (head === 'LOCK' || head === 'UNLOCK') {
    if (parts.length !== 3 && parts.length !== 4) return false;
    if (!isCellCoordinate(parts[1]) || !isCellCoordinate(parts[2])) return false;
    if (parts.length === 4) {
      const scope = parts[3].toUpperCase();
      if (scope !== 'CONTENT' && scope !== 'FORMAT' && scope !== 'ALL') return false;
    }
    return true;
  }
  // The cell-text form: the address, then the (optional) text remainder.
  const match = /^\s*([0-9]+)[ \t]+([0-9]+)(?:[ \t]+[\s\S]*)?$/.exec(argument);
  if (match === null) return false;
  return Number(match[1]) > 0 && Number(match[2]) > 0;
}

/**
 * `MATCHCELL <src_row> <src_col> <dst_row> <dst_col> …`: one 1-based source cell
 * followed by at least one 1-based destination cell (pairs of positive whole
 * numbers, so the token count is even and at least four).
 *
 * The host owns the selection rule and every range refusal (`matchcell.*`); this
 * predicate only refuses a line that could not be parsed at all.
 */
export function isMatchCellArgument(argument: string): boolean {
  const parts = tokens(argument);
  return parts.length >= 4 && parts.length % 2 === 0 && parts.every(isCellCoordinate);
}

/**
 * `IMAGEADJUST <brightness> <contrast> <fade> [MONO|COLOR]` or
 * `IMAGEADJUST RESET` (and the `-IMAGEADJUST` spelling).
 *
 * The three percentages are plain non-negative integers in `u8` shape
 * (`0..=255`); the host owns the real `0..=100` range and refuses an overshoot
 * with `imageadjust.invalid_value`, so nothing is clamped or range-checked here.
 * The optional fourth token is the case-insensitive `MONO`/`COLOR` word, and
 * omitting it keeps the image's current monochrome state.
 */
export function isImageAdjustArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 1) return parts[0].toUpperCase() === 'RESET';
  if (parts.length !== 3 && parts.length !== 4) return false;
  const percentage = (text: string): boolean =>
    /^[0-9]+$/.test(text) && Number(text) <= 255;
  if (!percentage(parts[0]) || !percentage(parts[1]) || !percentage(parts[2])) return false;
  if (parts.length === 3) return true;
  const word = parts[3].toUpperCase();
  return word === 'MONO' || word === 'COLOR';
}

/** The four legacy property words `QSELECT`/`FILTER` accept. */
export const FILTER_PROPERTIES: readonly string[] = Object.freeze(['TYPE', 'LAYER', 'COLOR', 'LINETYPE']);

/** The full structured property vocabulary (host `SelectionProperty::parse`). */
export const STRUCTURED_FILTER_PROPERTIES: readonly string[] = Object.freeze([
  'TYPE', 'LAYER', 'COLOR', 'LINETYPE', 'LINEWEIGHT',
  'LINETYPESCALE', 'TRANSPARENCY', 'SPACE', 'TEXT', 'NAME',
]);

/** The structured comparison operators (host `parse_selection_operator`). */
export const STRUCTURED_FILTER_OPERATORS: readonly string[] = Object.freeze([
  '=', '==', '!=', '<>', '>', '<', '>=', '<=', '~', '*',
]);

/**
 * Whether `argument` is one admitted `QSELECT` argument.
 *
 * Accepts the legacy `<PROPERTY> <value>` form (unchanged) and the structured
 * `<PROPERTY> <OP> <VALUE> [APPEND|EXCLUDE] [SELECTION]` form. Quoted values
 * keep the host's tokenizer rule (double quotes, no escape); duplicate or
 * unknown trailing tokens are refused so the host never sees a malformed
 * structured line. Semantics (unknown layer, arity) stay the host's answer.
 */
export function isQSelectArgument(argument: string): boolean {
  const parts = splitQuotedTokens(argument);
  const structuredShape = parts !== null && parts.length >= 3
    && STRUCTURED_FILTER_PROPERTIES.includes(parts[0].toUpperCase())
    && STRUCTURED_FILTER_OPERATORS.includes(parts[1]);
  // A structured-looking line is judged by the structured rules only: it must
  // not fall back to the legacy "property + arbitrary tail" form (the host's
  // `looks_like_structured_query` makes the same distinction).
  if (!structuredShape) return isPropertyFilter(argument);
  if (parts[2].trim().length === 0) return false;
  let applySeen = false;
  let scopeSeen = false;
  for (const token of parts.slice(3)) {
    const upper = token.toUpperCase();
    if (upper === 'APPEND' || upper === 'EXCLUDE') {
      if (applySeen) return false;
      applySeen = true;
    } else if (upper === 'SELECTION') {
      if (scopeSeen) return false;
      scopeSeen = true;
    } else {
      return false;
    }
  }
  return true;
}

/**
 * `<PROPERTY> <value>` with a non-empty trimmed value (spaces allowed).
 *
 * Mirrors the host grammar: the property word is one of `FILTER_PROPERTIES` and
 * the value is the whole remainder, so a layer/linetype name with a space is not
 * rejected locally. `allowed` narrows the set for `GETSEL` (`LAYER`/`TYPE`).
 */
export function isPropertyFilter(argument: string, allowed: readonly string[] = FILTER_PROPERTIES): boolean {
  const match = /^([^ \t]+)[ \t]+(.+)$/.exec(argument.trim());
  return match !== null && allowed.includes(match[1].toUpperCase()) && match[2].trim().length > 0;
}

/**
 * Split one `FILTER` argument exactly like the host's `split_tokens`
 * (`cad-ui-core/src/session/commands/modify/parse_qselect_request.rs`).
 *
 * Double quotes keep spaces **and** parentheses in one token, `(` and `)` outside
 * quotes are standalone tokens, and an unbalanced quote returns `null`. There is
 * no escape sequence: `\"` is the closing quote plus a backslash-prefixed run,
 * so a value cannot embed a double quote. The tokens drop their quotes, exactly
 * like the host (a `"Walls 2"` value becomes the one token `Walls 2`).
 */
export function splitFilterTokens(text: string): string[] | null {
  const tokens: string[] = [];
  let current = '';
  let quoted = false;
  let started = false;
  for (const ch of text.trim()) {
    if (ch === '"') {
      quoted = !quoted;
      started = true;
    } else if ((ch === '(' || ch === ')') && !quoted) {
      if (started || current.length > 0) {
        tokens.push(current);
        current = '';
        started = false;
      }
      tokens.push(ch);
    } else if (/\s/.test(ch) && !quoted) {
      if (started || current.length > 0) {
        tokens.push(current);
        current = '';
        started = false;
      }
    } else {
      current += ch;
      started = true;
    }
  }
  if (quoted) return null;
  if (started || current.length > 0) tokens.push(current);
  return tokens;
}

/**
 * Parse one expression at `start`, mirroring the host's
 * `parse_filter_expression` and returning the index after it (or `null`).
 *
 * `(expr)` is a parenthesised expression; `AND`/`OR` consume one or more members
 * up to `)` or the end of the tokens; `XOR` consumes exactly two; `NOT` exactly
 * one; anything else is a `PROPERTY OP VALUE` term whose value must be a
 * non-empty token. The host requires every token to be consumed, which the
 * caller checks.
 */
function parseFilterExpressionAt(tokens: readonly string[], start: number): number | null {
  if (start >= tokens.length) return null;
  const token = tokens[start];
  if (token === '(') {
    const inner = parseFilterExpressionAt(tokens, start + 1);
    if (inner === null || tokens[inner] !== ')') return null;
    return inner + 1;
  }
  const keyword = token.toUpperCase();
  if (keyword === 'AND' || keyword === 'OR') {
    let index = start + 1;
    let members = 0;
    while (index < tokens.length && tokens[index] !== ')') {
      const next = parseFilterExpressionAt(tokens, index);
      if (next === null) return null;
      index = next;
      members += 1;
    }
    return members === 0 ? null : index;
  }
  if (keyword === 'XOR') {
    const first = parseFilterExpressionAt(tokens, start + 1);
    if (first === null) return null;
    return parseFilterExpressionAt(tokens, first);
  }
  if (keyword === 'NOT') return parseFilterExpressionAt(tokens, start + 1);
  if (start + 2 >= tokens.length) return null;
  if (!STRUCTURED_FILTER_PROPERTIES.includes(token.toUpperCase())) return null;
  if (!STRUCTURED_FILTER_OPERATORS.includes(tokens[start + 1])) return null;
  return tokens[start + 2].length === 0 ? null : start + 3;
}

/**
 * Whether `argument` is a complete structured prefix expression accepted by the
 * host's `parse_filter_request`: one expression that consumes every token.
 */
function isStructuredFilterExpression(argument: string): boolean {
  const parts = splitFilterTokens(argument);
  if (parts === null || parts.length === 0) return false;
  const next = parseFilterExpressionAt(parts, 0);
  return next !== null && next === parts.length;
}

/**
 * Whether `argument` is an admitted `FILTER` argument.
 *
 * Two forms are accepted, matching the host selector's own order:
 *
 * * the structured prefix expression `parse_filter_request` owns — `AND`/`OR`
 *   (one or more members), `XOR` (exactly two), `NOT` (exactly one), parentheses
 *   around any expression, and `PROPERTY OP VALUE` terms using the 10 canonical
 *   properties and the 10 host operators; every token must be consumed, values
 *   are never empty and an unbalanced quote or dangling parenthesis is refused;
 * * the legacy `<PROPERTY> <VALUE>` line, unchanged (`FILTER_PROPERTIES`, the
 *   same four words `isPropertyFilter` already admits).
 *
 * The host also accepts property aliases (`OBJECTTYPE`, `COLOUR`, `LTSCALE`,
 * `CONTENT`, `BLOCKNAME`) and `SPACE` in the legacy form; like the existing
 * `QSELECT` predicate this chrome admits the declared canonical vocabulary only,
 * so those lines are refused locally with the shared `command.unsupported`.
 * Semantic refusals (unknown name, empty trimmed value, non-numeric relative
 * compare, the `*` value being ignored) stay the host's named answers.
 */
export function isFilterArgument(argument: string): boolean {
  if (isStructuredFilterExpression(argument)) return true;
  return isPropertyFilter(argument);
}

/**
 * `<needle>` or `<needle> => <replacement>` with a non-empty needle.
 *
 * `-FIND` is report-only, so its spec below additionally refuses the arrow. The
 * replacement may be empty (an explicit delete) — the marker is what makes it
 * intentional.
 */
export function isFindArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (!trimmed) return false;
  const marker = trimmed.indexOf('=>');
  return marker === -1 ? true : trimmed.slice(0, marker).trim().length > 0;
}

/**
 * `PAINT <material>`: the rest of the line is one material name (trimmed,
 * non-empty). The host resolves it against the document table and then the
 * built-in palette; an unknown name is the host's `paint.unknown_material`
 * refusal, never something this predicate may pre-empt.
 */
export function isPaintArgument(argument: string): boolean {
  return argument.trim().length > 0;
}

/**
 * `MATERIAL <name> RENAME <new>|COLOR <r> <g> <b>|TRANSPARENCY <0..1>|
 * TEXTURE <key|NONE>|DELETE|NEW <r> <g> <b> [<transparency>]|COPY <new>`.
 *
 * Mirrors the host grammar's shape only: a single-token or double-quoted name
 * followed by one of the seven verbs. The row's existence, the colour and
 * transparency ranges, the texture key and its lower-case form are all the
 * command layer's refusals; this predicate only decides whether the line looks
 * like the typed argument form.
 */
export function isMaterialArgument(argument: string): boolean {
  const text = argument.trim();
  const name = /^(?:"[^"]+"|[^\s"]+)/.exec(text);
  if (name === null) return false;
  const rest = text.slice(name[0].length).trim();
  return /^(RENAME|COLOR|TRANSPARENCY|TEXTURE|DELETE|NEW|COPY)(?:\s|$)/i.test(rest);
}

/**
 * `RENAME <kind> <old> <new>` with quote-aware tokens.
 *
 * The kind is one of the four named-object words; names containing spaces must be
 * double-quoted so the old/new boundary is unambiguous. This mirrors the host
 * parser; the host still owns the actual name grammar.
 */
export function isRenameArgument(argument: string): boolean {
  const tokens = splitQuotedTokens(argument);
  if (tokens === null || tokens.length !== 3) return false;
  if (!['LAYER', 'BLOCK', 'STYLE', 'LINETYPE'].includes(tokens[0].toUpperCase())) return false;
  return tokens[1].length > 0 && tokens[2].length > 0;
}

/**
 * `STYLE`/`-STYLE` typed table forms: `?`/`LIST`, `NEW <name> [<base>]`,
 * `RENAME <old> <new>`, `DELETE <name>` and `SET|MODIFY <name> <field> <value> ...`
 * (FONT / KEYS / ADDKEY / REMOVEKEY / NAME). The bare word is the dialog selector.
 */
export function isTextStyleArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed.length === 0) return false;
  const parts = splitQuotedTokens(trimmed);
  if (parts === null || parts.length === 0) return false;
  const word = parts[0].toUpperCase();
  if (word === '?' || word === 'LIST') return parts.length === 1;
  if (word === 'NEW') return parts.length === 2 || parts.length === 3;
  if (word === 'RENAME') return parts.length === 3;
  if (word === 'DELETE' || word === 'DEL') return parts.length === 2;
  if (word === 'SET' || word === 'MODIFY') {
    return parts.length >= 4 && (parts.length - 2) % 2 === 0;
  }
  return false;
}

/**
 * `SCALELISTEDIT`/`-SCALELISTEDIT`: `?` (report), `ADD <name> <paper> <drawing>`,
 * `RENAME <old> <new>`, `DELETE <name>` or `RESET` (admitted so the host's
 * named refusal speaks). Mirrors the host's strict quote tokenizer: a quote may
 * open or close a quoted run, never appear inside an unquoted token, so the
 * AutoCAD inch spelling `1" = 1'-0"` is refused here (the typed grammar has no
 * escape; the dialog names that boundary).
 */
export function isScaleListArgument(argument: string): boolean {
  const text = argument.trim();
  if (text === '?') return true;
  const tokens = splitScaleTokens(text);
  if (tokens === null || tokens.length === 0) return false;
  const [verb, ...rest] = tokens;
  const word = verb.toUpperCase();
  const decimal = (value: string): boolean => /^[+-]?\d+(?:\.\d+)?$/.test(value);
  if (word === 'ADD') {
    return rest.length === 3 && rest[0].trim().length > 0
      && decimal(rest[1]) && decimal(rest[2]);
  }
  if (word === 'RENAME') {
    return rest.length === 2 && rest[0].trim().length > 0 && rest[1].trim().length > 0;
  }
  if (word === 'DELETE') return rest.length === 1 && rest[0].trim().length > 0;
  if (word === 'RESET') return rest.length === 0;
  return false;
}

/** The host `split_scale_tokens` shape: quote-aware, refusing a mid-token quote. */
function splitScaleTokens(text: string): string[] | null {
  const parts: string[] = [];
  let current = '';
  let quoted = false;
  let started = false;
  for (const ch of text) {
    if (ch === '"') {
      if (!quoted && current.length > 0) return null;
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
 * `UNITS`/`-UNITS` typed grammar: `<unit> <precision>`,
 * `LENGTH <format>`, `ANGLE <format> <precision>` and
 * `ANGLE DIRECTION <east|north|west|south|other> [<degrees>] [CW|CCW]`.
 * Mirrors the host parser's tokens; the host remains the write authority.
 */
export function isUnitsArgument(argument: string): boolean {
  const tokens = argument.trim().split(/\s+/).filter(part => part.length > 0);
  if (tokens.length === 0) return false;
  const first = tokens[0].toLowerCase();
  if (first === 'length') {
    return tokens.length === 2
      && ['scientific', 'decimal', 'engineering', 'architectural', 'fractional']
        .includes(tokens[1].toLowerCase());
  }
  if (first === 'angle') return isUnitsAngleArgument(tokens.slice(1));
  const unit = [
    'drawing', 'unitless', 'mm', 'millimeter', 'millimetre', 'cm', 'centimeter',
    'centimetre', 'm', 'meter', 'metre', 'in', 'inch', 'ft', 'foot', 'feet',
  ].includes(first);
  return unit && tokens.length === 2 && /^\d+$/.test(tokens[1]) && Number(tokens[1]) <= 8;
}

function isUnitsAngleArgument(tokens: string[]): boolean {
  if ((tokens[0] ?? '').toLowerCase() === 'direction') {
    const rest = tokens.slice(1);
    const preset = (rest[0] ?? '').toLowerCase();
    let base: number | null;
    if (preset === 'east') base = 0;
    else if (preset === 'north') base = 90;
    else if (preset === 'west') base = 180;
    else if (preset === 'south') base = 270;
    else if (preset === 'other') base = null;
    else return false;
    let clockwise: boolean | null = null;
    for (const token of rest.slice(1)) {
      const word = token.toLowerCase();
      if (word === 'cw' || word === 'clockwise') {
        if (clockwise !== null) return false;
        clockwise = true;
      } else if (word === 'ccw' || word === 'counterclockwise' || word === 'counter-clockwise') {
        if (clockwise !== null) return false;
        clockwise = false;
      } else if (base === null && /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/.test(token)) {
        const value = Number(token);
        if (!Number.isFinite(value)) return false;
        base = value;
      } else {
        return false;
      }
    }
    return base !== null;
  }
  if (tokens.length !== 2) return false;
  const format = [
    'decimal_degrees', 'decimal', 'degrees', 'degrees_minutes_seconds', 'dms',
    'gradians', 'grad', 'radians', 'rad', 'surveyors_units', 'surveyor',
  ].includes(tokens[0].toLowerCase());
  return format && /^\d+$/.test(tokens[1]) && Number(tokens[1]) <= 8;
}

/**
 * `SYSVDLG` typed grammar: `<name>` (read), `<name> <value…>` (edit) or
 * `SAVE|RESTORE <file.json>`. Mirrors the host parser's token shape; the
 * modelled name set, value validation and `.json` extension belong to the host.
 */
export function isSysvdlgArgument(argument: string): boolean {
  const trimmed = argument.trim();
  if (trimmed.length === 0) return false;
  const tokens = splitQuotedTokens(trimmed);
  if (tokens === null || tokens.length === 0) return false;
  const first = tokens[0].toUpperCase();
  if (first === 'SAVE' || first === 'RESTORE') {
    return tokens.length === 2 && tokens[1].trim().length > 0;
  }
  return tokens[0].trim().length > 0;
}

/**
 * `TABLESTYLE [<name>] [DESC <text>] [MARGIN <h> <v>] [ROW <DATA|TITLE|HEADER>]
 * [HEIGHT <h>] [TEXTSTYLE <name>] [ALIGN <code>] ...`: local token-shape mirror
 * of the host parser. Semantic validation stays on the host.
 */
export function isTableStyleArgument(argument: string): boolean {
  const tokens = argument.trim().split(/\s+/).filter(part => part.length > 0);
  if (tokens.length === 0) return false;
  const fields = [
    'DESC', 'MARGIN', 'ROW', 'HEIGHT', 'TEXTSTYLE', 'ALIGN', 'COLOR', 'COLOUR', 'FILL',
    'LINEWEIGHT', 'BORDERCOLOR', 'BORDERCOLOUR', 'BORDER', 'TITLE', 'HEADER',
  ];
  const isField = (token: string): boolean => fields.includes(token.toUpperCase());
  const isNumberish = (token: string): boolean => /^[0-9]/.test(token);
  const nonNegative = (token: string | undefined): boolean => {
    if (token === undefined || !/^[+-]?\d+(?:\.\d+)?$/.test(token)) return false;
    return Number(token) >= 0;
  };
  const positive = (token: string | undefined): boolean => {
    if (token === undefined || !/^[+-]?\d+(?:\.\d+)?$/.test(token)) return false;
    return Number(token) > 0;
  };
  let index = 0;
  const first = tokens[0];
  if (!isField(first) && !first.startsWith('-') && !first.startsWith('+')
    && !first.startsWith('.') && !isNumberish(first)) {
    index = 1;
  }
  while (index < tokens.length) {
    const word = tokens[index++].toUpperCase();
    if (word === 'DESC') return index < tokens.length;
    if (word === 'MARGIN') {
      if (!nonNegative(tokens[index]) || !nonNegative(tokens[index + 1])) return false;
      index += 2;
      continue;
    }
    if (word === 'ROW') {
      if (!['DATA', 'TITLE', 'HEADER'].includes((tokens[index] ?? '').toUpperCase())) return false;
      index += 1;
      continue;
    }
    if (word === 'TITLE' || word === 'HEADER') {
      if (!['ON', 'OFF', '1', '0'].includes((tokens[index] ?? '').toUpperCase())) return false;
      index += 1;
      continue;
    }
    if (word === 'HEIGHT') {
      if (!positive(tokens[index])) return false;
      index += 1;
      continue;
    }
    if (word === 'TEXTSTYLE') {
      if (tokens[index] === undefined) return false;
      index += 1;
      continue;
    }
    if (word === 'ALIGN') {
      if (!['TL', 'TC', 'TR', 'ML', 'MC', 'MR', 'BL', 'BC', 'BR']
        .includes((tokens[index] ?? '').toUpperCase())) return false;
      index += 1;
      continue;
    }
    if (['COLOR', 'COLOUR', 'BORDERCOLOR', 'BORDERCOLOUR', 'FILL'].includes(word)) {
      const token = tokens[index];
      if (token === undefined) return false;
      if (!/^(BYLAYER|NONE|\d+)$/i.test(token)) return false;
      index += 1;
      continue;
    }
    if (word === 'LINEWEIGHT') {
      const token = tokens[index];
      if (token === undefined) return false;
      if (!/^(BYLAYER|\d+(?:\.\d+)?)$/i.test(token)) return false;
      index += 1;
      continue;
    }
    if (word === 'BORDER') {
      if (!['TOP', 'RIGHT', 'BOTTOM', 'LEFT', 'ALL'].includes((tokens[index] ?? '').toUpperCase())) return false;
      index += 1;
      const state = (tokens[index] ?? '').toUpperCase();
      if (!['ON', 'OFF', 'SINGLE', 'DOUBLE'].includes(state)) return false;
      index += 1;
      const next = tokens[index];
      if (state === 'DOUBLE' && next !== undefined && !isField(next)) {
        if (!nonNegative(next)) return false;
        index += 1;
      } else if (state === 'SINGLE' && next !== undefined && !isField(next)) {
        return false;
      }
      continue;
    }
    return false;
  }
  return true;
}
