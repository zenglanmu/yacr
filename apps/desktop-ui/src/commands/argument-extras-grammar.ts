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
import { BALLOON_SHAPES, isConfigDescriptionTail, isCoordinatePair, isDashParametersArgument, isLayoutArgument, isLinetypeArgument, isLinetypeCreate, isMlineArgument, isTableExportArgument, linetypeCreateCarriesDescription, parseVportsGrid, splitQuotedTokens, splitWord } from "./split-quoted.ts";
import type { SplitWord } from "./split-quoted.ts";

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
/**
 * The `LOADFAMILY <path.rfa|rft>` path tail: the whole trimmed argument,
 * non-empty, without control characters and ending in `.rfa` or `.rft`
 * (case-insensitive). Paths may contain spaces and keep their typed case
 * through `CASE_PRESERVING_ARGUMENTS`.
 */
export function isLoadFamilyPathArgument(argument: string): boolean {
  const path = argument.trim();
  if (path === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
  const lower = path.toLowerCase();
  return lower.endsWith('.rfa') || lower.endsWith('.rft');
}
/**
 * The `LOADFAMILYGEOM <path.rfa|rvt>` path tail: the whole trimmed argument,
 * non-empty, without control characters and ending in `.rfa` or `.rvt`
 * (case-insensitive). Paths may contain spaces and keep their typed case
 * through `CASE_PRESERVING_ARGUMENTS`.
 */
export function isLoadFamilyGeomPathArgument(argument: string): boolean {
  const path = argument.trim();
  if (path === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
  const lower = path.toLowerCase();
  return lower.endsWith('.rfa') || lower.endsWith('.rvt');
}
/**
 * The `LOADFAMILYTYPE <path.rfa|rft> <type-name>` grammar: the path ends at
 * the first whitespace boundary where the preceding text ends in `.rfa`/`.rft`
 * (so a path with spaces is legal), and the trimmed remainder is a non-empty
 * type name. The host owns the exact type match.
 */
export function isLoadFamilyTypeArgument(argument: string): boolean {
  const text = argument.trim();
  if (text === '' || /[\u0000-\u001f\u007f-\u009f]/.test(text)) return false;
  for (let index = 0; index < text.length; index += 1) {
    if (!/\s/.test(text[index])) continue;
    const path = text.slice(0, index).trimEnd();
    if (isLoadFamilyPathArgument(path)) return text.slice(index).trim() !== '';
  }
  return false;
}
/**
 * The `LINKIFC <path.ifc>` / `LINKIFCMODEL <path.ifc>` path tail: the whole
 * trimmed argument, non-empty, without control characters and ending in
 * `.ifc` (case-insensitive). The command accepts exactly one path (paths may
 * contain spaces and keep their typed case through `CASE_PRESERVING_ARGUMENTS`
 * ); nothing is split off as a second argument.
 */
export function isLinkIfcPathArgument(argument: string): boolean {
  const path = argument.trim();
  if (path === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
  return path.toLowerCase().endsWith('.ifc');
}

/**
 * The `LINKREVIT <path.rvt|rte>` / `LINKREVITMODEL <path.rvt|rte>` path tail:
 * the whole trimmed argument, non-empty, without control characters and ending
 * in `.rvt` or `.rte` (case-insensitive). One path only, spaces preserved.
 */
export function isLinkRevitPathArgument(argument: string): boolean {
  const path = argument.trim();
  if (path === '') return false;
  if (/[\u0000-\u001f\u007f-\u009f]/.test(path)) return false;
  const lower = path.toLowerCase();
  return lower.endsWith('.rvt') || lower.endsWith('.rte');
}

/**
 * Split the `FAMILYTYPEEDIT`/`SETTYPE` quoted-field grammar: whitespace-separated
 * fields, each an unquoted run of non-whitespace characters or a double-quoted
 * field (which may contain spaces; `\"` yields `"` and `\\` yields `\`,
 * every other backslash stays literal). A closing quote must be followed by
 * whitespace or the end, a raw control character returns null, and more than
 * `limit` fields returns null. An empty quoted field is preserved.
 */
function quotedFields(argument: string, limit: number): string[] | null {
  if (/[\u0000-\u001f\u007f-\u009f]/.test(argument)) return null;
  const chars = Array.from(argument);
  const isWhitespace = (ch: string) => /\s/.test(ch);
  const fields: string[] = [];
  let index = 0;
  while (true) {
    while (index < chars.length && isWhitespace(chars[index])) index += 1;
    if (index >= chars.length) break;
    let field = '';
    if (chars[index] === '"') {
      index += 1;
      let closed = false;
      while (index < chars.length) {
        const ch = chars[index];
        index += 1;
        if (ch === '\\') {
          const next = chars[index];
          if (next === '"') {
            index += 1;
            field += '"';
          } else if (next === '\\') {
            index += 1;
            field += '\\';
          } else {
            field += '\\';
          }
        } else if (ch === '"') {
          closed = true;
          break;
        } else {
          field += ch;
        }
      }
      if (!closed) return null;
      if (index < chars.length && !isWhitespace(chars[index])) return null;
    } else {
      while (index < chars.length && !isWhitespace(chars[index])) {
        field += chars[index];
        index += 1;
      }
    }
    fields.push(field);
    if (fields.length > limit) return null;
  }
  return fields;
}

/**
 * The `FAMILYTYPEEDIT <family> <type> <parameter> <value>` grammar: exactly
 * four whitespace-separated fields with the quoted/unquoted rules above; empty
 * / unterminated / extra / missing fields are refused. This mirrors
 * `cad_app::parse_family_type_edit_argument` so the local gate never accepts a
 * line the host parser rejects; an empty quoted field is still syntactically
 * valid here (the host owns the empty family/type/parameter refusals and allows
 * an empty value).
 */
export function isFamilyTypeEditArgument(argument: string): boolean {
  const fields = quotedFields(argument, 4);
  return fields !== null && fields.length === 4;
}

/**
 * `SETTYPE <family> <type>`: exactly two fields with the same quoted/unquoted
 * grammar as `FAMILYTYPEEDIT`; each trimmed field must be `1..=64` characters
 * without control characters (the host owns row lookup and selection).
 */
export function isSetTypeArgument(argument: string): boolean {
  const fields = quotedFields(argument, 2);
  if (fields === null || fields.length !== 2) return false;
  return fields.every(field => {
    const trimmed = field.trim();
    return trimmed.length > 0 && Array.from(trimmed).length <= 64;
  });
}

/**
 * `FAMILYTYPE DELETE <family> <type>` /
 * `FAMILYTYPE RENAME <family> <type> <new-type>`: the same quoted/unquoted
 * field rules as `FAMILYTYPEEDIT`. The action is matched case-insensitively
 * against `DELETE`/`RENAME`; `DELETE` takes two name fields and `RENAME` three,
 * each trimmed to `1..=64` characters (the host owns the row lookup, the
 * duplicate/in-use refusals and the definition-table write).
 */
export function isFamilyTypeArgument(argument: string): boolean {
  const fields = quotedFields(argument, 4);
  if (fields === null || fields.length === 0) return false;
  const action = fields[0].trim().toUpperCase();
  const expected = action === 'DELETE' ? 3 : action === 'RENAME' ? 4 : -1;
  if (fields.length !== expected) return false;
  return fields.slice(1).every(field => {
    const trimmed = field.trim();
    return trimmed.length > 0 && Array.from(trimmed).length <= 64;
  });
}

const PROJECT_INFO_FIELDS = new Set([
  'name', 'number', 'client', 'address', 'status', 'issue_date', 'author',
]);
const PROJECT_INFO_VALUE_MAX_CHARS = 256;

/**
 * `PROJECTINFO LIST` / `PROJECTINFO SET <field> <value...>` /
 * `PROJECTINFO CLEAR <field>`: whitespace-split tokens, with double quotes
 * treated as ordinary characters (neither delimiters nor swallowed), matching
 * the host parser. `LIST` takes no argument; `SET` takes one of the seven
 * fields (case-insensitive) plus at least one value token whose tokens join
 * with one space into `1..=256` characters; `CLEAR` takes exactly one of the
 * seven fields. The action is case-insensitive; a raw control character
 * refuses the line.
 */
export function isProjectInfoArgument(argument: string): boolean {
  if (/[\u0000-\u001f\u007f-\u009f]/.test(argument)) return false;
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const action = parts[0].toUpperCase();
  if (action === 'LIST') return parts.length === 1;
  if (action === 'CLEAR') {
    return parts.length === 2 && PROJECT_INFO_FIELDS.has(parts[1].toLowerCase());
  }
  if (action === 'SET') {
    if (parts.length < 3) return false;
    if (!PROJECT_INFO_FIELDS.has(parts[1].toLowerCase())) return false;
    const value = parts.slice(2).join(' ').trim();
    return value.length > 0 && Array.from(value).length <= PROJECT_INFO_VALUE_MAX_CHARS;
  }
  return false;
}

/**
 * `ASSEMBLY <name...>`: at least one token; the remaining tokens join with one
 * space and are trimmed into a `1..=64`-character name without control
 * characters. Case and inner spaces are preserved and double quotes are
 * ordinary characters, matching the host parser's whitespace split. The host
 * owns the semantic refusals (`assembly.name`, selection, duplicates, bounds).
 */
export function isAssemblyArgument(argument: string): boolean {
  const parts = tokens(argument);
  if (parts.length === 0) return false;
  const name = parts.join(' ').trim();
  if (name.length === 0 || Array.from(name).length > 64) return false;
  return !/[\u0000-\u001f\u007f-\u009f]/.test(name);
}

/**
 * `ASSEMBLYDELETE <name...>`: the same name grammar as `ASSEMBLY` (at least
 * one token; the tokens join with one space and trim to a `1..=64`-character
 * name without control characters; case and inner spaces preserved, quotes are
 * ordinary characters). The host owns the semantic refusals
 * (`assemblydelete.name`, lookup, payload).
 */
export function isAssemblyDeleteArgument(argument: string): boolean {
  return isAssemblyArgument(argument);
}

/**
 * `ASSEMBLYVIEW <name...>`: the same name grammar as `ASSEMBLY` (at least
 * one token; the tokens join with one space and trim to a `1..=64`-character
 * name without control characters; case and inner spaces preserved, quotes are
 * ordinary characters; keyword-looking words stay name text). The host owns
 * the semantic refusals (`assemblyview.name`/`assemblyview.payload`, lookup,
 * duplicate view and member decode).
 */
export function isAssemblyViewArgument(argument: string): boolean {
  return isAssemblyArgument(argument);
}

/**
 * `ASSEMBLYLIST`: a no-argument command; only an empty (or whitespace-only)
 * tail is admitted. A non-empty tail is refused locally as
 * `assemblylist.payload`.
 */
export function isAssemblyListArgument(argument: string): boolean {
  return argument.trim().length === 0;
}

/**
 * `ASSEMBLYRENAME <old> <new>`: exactly two whitespace-separated fields with
 * the same quoted/unquoted rules as `FAMILYTYPEEDIT` — an unquoted token (a
 * non-leading `"` stays literal) or a double-quoted field where `\"` yields `"`
 * and `\\` yields `\`, with a closing quote followed by whitespace or the end.
 * Raw control characters and a missing, empty or extra field are refused
 * locally; each trimmed field must be `1..=64` characters (the host owns the
 * row lookup, the duplicate/no-op rules and the write).
 */
export function isAssemblyRenameArgument(argument: string): boolean {
  const fields = quotedFields(argument, 2);
  if (fields === null || fields.length !== 2) return false;
  return fields.every(field => {
    const trimmed = field.trim();
    return trimmed.length > 0 && Array.from(trimmed).length <= 64;
  });
}

/**
 * `MULLION <x> <y> <z> <height> <width> <depth> [name...]`: six finite signed
 * decimals followed by an optional name (the remaining tokens join with one
 * space and trim to `1..=64` characters without control characters). Raw
 * control characters and a missing/short numeric prefix are refused locally;
 * the coordinate/size bounds and the name rules stay the host's
 * (`mullion.x`/`mullion.y`/`mullion.z`/`mullion.size`/`mullion.name`).
 */
export function isMullionArgument(argument: string): boolean {
  if (/[\u0000-\u001f\u007f-\u009f]/.test(argument)) return false;
  const parts = tokens(argument);
  if (parts.length < 6) return false;
  if (!parts.slice(0, 6).every(isSignedDecimal)) return false;
  if (parts.length === 6) return true;
  const name = parts.slice(6).join(' ').trim();
  return name.length > 0 && Array.from(name).length <= 64;
}

/**
 * `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`: the same local
 * shape as `MULLION` — six finite signed decimals plus an optional
 * `1..=64`-character name without control characters. The coordinate/size
 * bounds and the name rules stay the host's (`mullionh.*`).
 */
export function isMullionHArgument(argument: string): boolean {
  return isMullionArgument(argument);
}

/**
 * `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
 * [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>]
 * [NAME <name...>]`: eight finite signed decimals, optionally followed in that
 * fixed order by the ASCII case-insensitive `PANEL` keyword with one finite
 * positive decimal thickness (an explicit `+` sign is admitted; zero, negative,
 * exponent, bare `.`/`5.` and non-decimal tokens are refused locally), then
 * optional `XPOS` and `ZPOS` groups of one or more finite signed decimal
 * grid-line positions each, then the optional `MATERIAL` keyword whose tokens
 * collect until the `NAME` keyword or the end (at least one; tokens that look
 * like `PANEL`/`XPOS`/`ZPOS`/`MATERIAL` stay material text; the joined
 * material is refused locally when empty, containing control characters or
 * exceeding 64 code points; the host owns `curtaingrid.material`, and the
 * panel model validates it too), and finally the optional `NAME` keyword
 * whose remaining tokens (at least one) join with one space into the group
 * name. `XPOS`/`ZPOS` values keep their signed-decimal shape including zero
 * and negative values; the host (and the panel model) own the range, ordering
 * and count checks. Because `NAME` must be the last keyword, every token
 * after it is name text even when it looks like `PANEL`, `XPOS`, `ZPOS`,
 * `MATERIAL` or `NAME`; the joined name is refused locally when it is empty,
 * contains control characters or exceeds 64 code points (the host owns
 * `curtaingrid.name`, and the panel model validates it too). Raw control
 * characters, unknown/duplicate/out-of-order keywords, a keyword used as a
 * value, a missing or non-numeric value and extra tokens are refused locally;
 * the coordinate/positive-size bounds and the frame cap stay the host's
 * (`curtaingrid.x/y/z/size/panel/count`).
 */
export function isCurtainGridArgument(argument: string): boolean {
  if (/[\u0000-\u001f\u007f-\u009f]/.test(argument)) return false;
  const parts = tokens(argument);
  if (parts.length < 8) return false;
  if (!parts.slice(0, 8).every(isSignedDecimal)) return false;
  const keyword = (token: string): string => token.toUpperCase();
  let index = 8;
  let seenPanel = false;
  let seenXPos = false;
  let seenZPos = false;
  let seenMaterial = false;
  while (index < parts.length) {
    const word = keyword(parts[index]);
    if (word === 'NAME') {
      // NAME is the last keyword: every remaining token is name text, so a
      // name may contain words that look like PANEL/XPOS/ZPOS/MATERIAL/NAME.
      const name = parts.slice(index + 1).join(' ').trim();
      if (name.length === 0) return false;
      return Array.from(name).length <= 64;
    }
    if (word === 'PANEL') {
      if (seenPanel || seenXPos || seenZPos || seenMaterial) return false;
      seenPanel = true;
      index += 1;
      if (index >= parts.length) return false;
      if (!isSignedDecimal(parts[index]) || !(Number(parts[index]) > 0)) return false;
      index += 1;
      continue;
    }
    if (word === 'XPOS' || word === 'ZPOS') {
      if (word === 'XPOS') {
        if (seenXPos || seenZPos || seenMaterial) return false;
        seenXPos = true;
      } else {
        if (seenZPos || seenMaterial) return false;
        seenZPos = true;
      }
      index += 1;
      let count = 0;
      while (index < parts.length) {
        const head = keyword(parts[index]);
        if (
          head === 'PANEL' || head === 'XPOS' || head === 'ZPOS' ||
          head === 'MATERIAL' || head === 'NAME'
        ) break;
        if (!isSignedDecimal(parts[index])) return false;
        count += 1;
        index += 1;
      }
      if (count === 0) return false;
      continue;
    }
    if (word === 'MATERIAL') {
      if (seenMaterial) return false;
      seenMaterial = true;
      index += 1;
      const start = index;
      // MATERIAL tokens collect until a standalone NAME keyword or the end;
      // keyword-looking tokens stay material text.
      while (index < parts.length && keyword(parts[index]) !== 'NAME') {
        index += 1;
      }
      if (index === start) return false;
      const material = parts.slice(start, index).join(' ').trim();
      if (material.length === 0) return false;
      if (Array.from(material).length > 64) return false;
      continue;
    }
    return false;
  }
  return true;
}

/**
 * `CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name...]`:
 * three finite signed decimals, then either the legacy trailing name tokens
 * (all tokens after the depth join into the optional name) or an ASCII
 * case-insensitive `PANEL` keyword at the first position after the depth with
 * one finite positive signed decimal thickness (zero, negative, missing,
 * exponent, bare `.`/`5.` and non-decimal tokens are refused locally). With
 * `PANEL`, every token after the thickness is the optional name text. The
 * `PANEL` check reads only the first token after the depth: a `PANEL` token in
 * any later name position stays name text (including after a `PANEL
 * <thickness>` pair). Consequently a legacy name whose first token is `PANEL`
 * is reserved: without a valid thickness it is refused here just like the host
 * parser reads it as a missing/malformed `PANEL` thickness. Raw control
 * characters are refused for the whole line. The host owns every semantic
 * refusal (positive spacing/mullion/depth, the panel thickness bound and the
 * name rules).
 */
export function isCurtainByFaceArgument(argument: string): boolean {
  if (/[\u0000-\u001f\u007f-\u009f]/.test(argument)) return false;
  const parts = tokens(argument);
  if (parts.length < 3) return false;
  if (!parts.slice(0, 3).every(isSignedDecimal)) return false;
  if (parts.length === 3) return true;
  if (!/^[Pp][Aa][Nn][Ee][Ll]$/.test(parts[3])) return true;
  if (parts.length < 5) return false;
  return isSignedDecimal(parts[4]) && Number(parts[4]) > 0;
}
export { isDashParametersArgument, isLayoutArgument, isLinetypeArgument, isMlineArgument, isTableExportArgument, linetypeCreateCarriesDescription, parseVportsGrid, splitQuotedTokens } from "./split-quoted.ts";
