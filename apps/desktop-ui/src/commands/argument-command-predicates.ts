// The local syntax predicates behind `ARGUMENT_COMMANDS`, split verbatim into a
// sibling module when the table pushed its parent past the size gate. They stay
// pure local admission aids: the host remains the authority for semantics.
import { isPositiveDecimal, isSignedDecimal, tokens } from './argument-clip-grammar.ts';
import { splitQuotedTokens } from './argument-extras-grammar.ts';
import { FILTER_PROPERTIES, STRUCTURED_FILTER_OPERATORS, STRUCTURED_FILTER_PROPERTIES, TABLEDIT_FORMAT_FIELDS, groupName, isCellCoordinate, isCoordinatePair, isDecimalNumber, isDimEditArgument, isDimStyleArgument, isDimTextEditArgument, isGroupArgument, isGroupEditArgument, isGroupNameArgument, isImageAdjustArgument, isMatchCellArgument, isOneName, isPositiveSignedDecimal, isPropertyFilter, isQSelectArgument, isTableCreateArgument, isTableEditArgument, isTableEditFormatFields, isZoomArgument, splitName, splitWord } from "./zoom-decimal.ts";

export { parsePageSetupArgument } from './page-setup-argument.ts';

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
export { FILTER_PROPERTIES, STRUCTURED_FILTER_OPERATORS, STRUCTURED_FILTER_PROPERTIES, isCoordinatePair, isDecimalNumber, isDimEditArgument, isDimStyleArgument, isDimTextEditArgument, isGroupArgument, isGroupEditArgument, isGroupNameArgument, isImageAdjustArgument, isMatchCellArgument, isOneName, isPositiveSignedDecimal, isPropertyFilter, isQSelectArgument, isTableCreateArgument, isTableEditArgument, isZoomArgument } from "./zoom-decimal.ts";
