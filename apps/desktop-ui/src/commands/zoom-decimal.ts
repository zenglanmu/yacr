// Split out of `argument-command-predicates.ts` (piece 2) to keep both files within the 500-line gate.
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
export { TABLEDIT_FORMAT_FIELDS, groupName, isCellCoordinate, isTableEditFormatFields, splitName, splitWord };
