// A source map for the reversible MTEXT model in `text-format-edit.ts`.
//
// `text-format-edit.ts` addresses the decoded plain text, but the dialog has two
// editable surfaces: the raw markup textarea and the read-only plain text
// textarea. A selection made on either surface has to be translated to the
// plain range the formatting writer understands, and a formatting edit has to
// put the selection back on the surface the person was using. This module owns
// that translation and nothing else.
//
// Every token records its UTF-16 start/end offsets on both sides and one kind:
//
//   * `text`    — one decoded literal character (1 or 2 UTF-16 units);
//   * `atomic`  — an escape or unknown code that decodes to fixed text
//                 (`\{`, `\~`, `%%d`, `\U+XXXX`, `^I`, `\Z`);
//   * `stack`   — one `\S…;` stack, whose plain text is `num<sep>den`;
//   * `break`   — one paragraph break (`\P`, `\p`, `\p;`, `\N`, `^J`, `\n`);
//   * `opaque`  — a zero-plain-width code (`\X`, `\T…;`, `\B…;`, `\p…;`, `^M`);
//   * `zero`    — a style/group token (`\L`, `\C…;`, `\f…;`, `{`, `}`).
//
// The grammar mirrors `text-format-edit.ts`'s scanner token for token so the
// two modules never disagree about where a token starts or ends. Malformed
// markup is reported, never guessed: a selection cannot be mapped through it.
//
// A selection that starts or ends inside a control code, an escape, a stack,
// an opaque token or a surrogate pair is refused with `split_atom` /
// `split_surrogate`; it is never expanded or shrunk to the nearest token. A
// selection with no plain text behind it is refused with `no_text_in_range`.
// Pure: no React, no host, no catalog.
import type { MtextStack } from './text-format.ts';

/** The kind of one scanned raw token. */
export type MtextMapTokenKind = 'text' | 'atomic' | 'stack' | 'break' | 'opaque' | 'zero';

/** One raw token and the plain span it produces (UTF-16 code units). */
export interface MtextMapToken {
  readonly kind: MtextMapTokenKind;
  readonly rawStart: number;
  readonly rawEnd: number;
  readonly plainStart: number;
  readonly plainEnd: number;
}

/** The whole scan: raw source, its plain projection, tokens and validity. */
export interface MtextSourceMap {
  readonly raw: string;
  readonly plain: string;
  readonly tokens: readonly MtextMapToken[];
  readonly malformed: boolean;
}

/** Why a selection could not be mapped; stable, never presented as success. */
export type MtextMapReason =
  | 'malformed_markup'
  | 'empty_selection'
  | 'range_out_of_bounds'
  | 'split_atom'
  | 'split_surrogate'
  | 'no_text_in_range';

/** A mapped range on the target side, in UTF-16 code units. */
export type MtextMapResult =
  | { readonly ok: true; readonly start: number; readonly end: number }
  | { readonly ok: false; readonly reason: MtextMapReason };

const DECIMAL = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
const INTEGER = /^[+-]?\d+$/;

function parseDecimal(text: string): number | null {
  const trimmed = text.trim();
  if (!DECIMAL.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isFinite(value) ? value : null;
}

function splitRelative(value: string): { number: string; relative: boolean } {
  return /[xX]$/.test(value)
    ? { number: value.slice(0, -1), relative: true } : { number: value, relative: false };
}

function splitFraction(value: string): MtextStack | null {
  const match = /[/#^]/.exec(value);
  if (!match || match.index === undefined) return null;
  const separator = match[0] as '/' | '#' | '^';
  const numerator = value.slice(0, match.index);
  let denominator = value.slice(match.index + 1);
  if (separator === '^') denominator = denominator.replace(/^ /, '');
  return { numerator, denominator, separator };
}

/**
 * Scan raw MTEXT markup into tokens with raw/plain UTF-16 offsets.
 *
 * Mirrors the grammar in `text-format-edit.ts` (and `text-format.ts`'s
 * decoder), including how malformed values are consumed. It never throws: a
 * malformed token is still recorded so offsets stay complete, and `malformed`
 * tells the caller no selection may be mapped through this scan.
 */
export function scanMtextSource(raw: string): MtextSourceMap {
  const chars = Array.from(raw);
  const offsets: number[] = new Array(chars.length + 1);
  let total = 0;
  for (let index = 0; index < chars.length; index += 1) {
    offsets[index] = total;
    total += chars[index].length;
  }
  offsets[chars.length] = total;

  let pos = 0;
  let plain = '';
  let malformed = false;
  const tokens: MtextMapToken[] = [];

  function pushToken(kind: MtextMapTokenKind, startChar: number, plainText: string): void {
    const rawStart = offsets[startChar];
    const rawEnd = offsets[pos];
    const plainStart = plain.length;
    plain += plainText;
    tokens.push({ kind, rawStart, rawEnd, plainStart, plainEnd: plain.length });
  }

  function readValue(): { value: string; terminated: boolean } {
    const start = pos;
    let end = start;
    while (end < chars.length && chars[end] !== ';') end += 1;
    const value = chars.slice(start, end).join('');
    const terminated = end < chars.length;
    pos = terminated ? end + 1 : end;
    return { value, terminated };
  }

  function consumeOptionalAciEnd(): void {
    const start = pos;
    let end = start;
    while (end < chars.length && /[0-9-]/.test(chars[end])) end += 1;
    if (end > start && chars[end] === ';') pos = end + 1;
  }

  function checkHeight(value: string, terminated: boolean): void {
    if (parseDecimal(splitRelative(value).number) === null) malformed = true;
    if (!terminated) malformed = true;
  }

  function checkWidth(value: string, terminated: boolean): void {
    if (parseDecimal(splitRelative(value).number) === null) malformed = true;
    if (!terminated) malformed = true;
  }

  function checkOblique(value: string, terminated: boolean): void {
    if (parseDecimal(value) === null) malformed = true;
    if (!terminated) malformed = true;
  }

  function checkAlign(value: string, terminated: boolean): void {
    const trimmed = value.trim();
    if (!INTEGER.test(trimmed) || !(Number(trimmed) >= 0 && Number(trimmed) <= 2)) malformed = true;
    if (!terminated) malformed = true;
  }

  function checkFont(terminated: boolean): void {
    if (!terminated) malformed = true;
  }

  function checkAci(value: string, terminated: boolean): void {
    const trimmed = value.trim();
    const index = INTEGER.test(trimmed) ? Number(trimmed) : NaN;
    if (!integerInRange(index, 0, 256)) malformed = true;
    if (!terminated) malformed = true;
  }

  function checkRgb(value: string, terminated: boolean): void {
    const trimmed = value.trim();
    const packed = /^\d+$/.test(trimmed) ? Number(trimmed) : NaN;
    if (!Number.isInteger(packed) || packed > 0xffffffff) malformed = true;
    if (!terminated) malformed = true;
  }

  function parseCode(): void {
    const codeStart = pos;
    const next = pos + 1;
    if (next >= chars.length) {
      malformed = true;
      pos += 1;
      pushToken('atomic', codeStart, '\\');
      return;
    }
    const code = chars[next];
    pos = next + 1;
    switch (code) {
      case '\\':
      case '{':
      case '}':
      case ';':
        pushToken('atomic', codeStart, code);
        return;
      case '~':
        pushToken('atomic', codeStart, '\u00a0');
        return;
      case 'P':
        pushToken('break', codeStart, '\n');
        return;
      case 'p': {
        const following = chars[pos];
        if (following === undefined || following === ';') {
          if (following === ';') pos += 1;
          pushToken('break', codeStart, '\n');
          return;
        }
        const { terminated } = readValue();
        if (!terminated) malformed = true;
        pushToken('opaque', codeStart, '');
        return;
      }
      case 'N':
        pushToken('break', codeStart, '\n');
        return;
      case 'X':
        pushToken('opaque', codeStart, '');
        return;
      case 'L':
      case 'l':
      case 'O':
      case 'o':
      case 'K':
      case 'k':
        pushToken('zero', codeStart, '');
        return;
      case 'C': {
        const { value, terminated } = readValue();
        checkAci(value, terminated);
        consumeOptionalAciEnd();
        pushToken('zero', codeStart, '');
        return;
      }
      case 'c': {
        const { value, terminated } = readValue();
        checkRgb(value, terminated);
        pushToken('zero', codeStart, '');
        return;
      }
      case 'f':
      case 'F': {
        const { terminated } = readValue();
        checkFont(terminated);
        pushToken('zero', codeStart, '');
        return;
      }
      case 'H': {
        const { value, terminated } = readValue();
        checkHeight(value, terminated);
        pushToken('zero', codeStart, '');
        return;
      }
      case 'W':
      case 'w': {
        const { value, terminated } = readValue();
        checkWidth(value, terminated);
        pushToken('zero', codeStart, '');
        return;
      }
      case 'Q': {
        const { value, terminated } = readValue();
        checkOblique(value, terminated);
        pushToken('zero', codeStart, '');
        return;
      }
      case 'A': {
        const { value, terminated } = readValue();
        checkAlign(value, terminated);
        pushToken('zero', codeStart, '');
        return;
      }
      case 'S':
      case 's': {
        const { value, terminated } = readValue();
        const stack = splitFraction(value);
        if (stack) {
          pushToken('stack', codeStart, `${stack.numerator}${stack.separator}${stack.denominator}`);
        } else {
          malformed = true;
          pushToken('opaque', codeStart, '');
        }
        if (!terminated) malformed = true;
        return;
      }
      case 'T': {
        const { terminated } = readValue();
        if (!terminated) malformed = true;
        pushToken('opaque', codeStart, '');
        return;
      }
      case 'B': {
        readValue();
        pushToken('opaque', codeStart, '');
        return;
      }
      case 'b': {
        const { value, terminated } = readValue();
        const trimmed = value.trim();
        if (trimmed !== '1' && trimmed !== '0') malformed = true;
        if (!terminated) malformed = true;
        pushToken('zero', codeStart, '');
        return;
      }
      case 'U': {
        if (chars[pos] === '+') {
          pos += 1;
          const start = pos;
          while (pos < chars.length && /[0-9A-Fa-f]/.test(chars[pos])) pos += 1;
          const hex = chars.slice(start, pos).join('');
          const codePoint = hex.length > 0 ? Number.parseInt(hex, 16) : NaN;
          const valid =
            Number.isFinite(codePoint) &&
            codePoint >= 0 &&
            codePoint <= 0x10ffff &&
            !(codePoint >= 0xd800 && codePoint <= 0xdfff);
          if (valid) {
            pushToken('atomic', codeStart, String.fromCodePoint(codePoint));
          } else {
            malformed = true;
            pushToken('opaque', codeStart, '');
          }
          return;
        }
        pushToken('atomic', codeStart, '\\U');
        return;
      }
      default:
        pushToken('atomic', codeStart, `\\${code}`);
    }
  }

  function specialChar(): void {
    const first = pos;
    if (chars[first + 1] !== '%') {
      pos = first + 1;
      pushToken('atomic', first, '%');
      return;
    }
    const codeIndex = first + 2;
    if (chars[codeIndex] === '%' && chars[codeIndex + 1] === '%') {
      pos = codeIndex + 2;
      pushToken('atomic', first, '%');
      return;
    }
    const code = chars[codeIndex];
    if (code !== undefined) {
      const lower = code.toLowerCase();
      if (lower === 'd') {
        pos = codeIndex + 1;
        pushToken('atomic', first, '\u00b0');
        return;
      }
      if (lower === 'p') {
        pos = codeIndex + 1;
        pushToken('atomic', first, '\u00b1');
        return;
      }
      if (lower === 'c') {
        pos = codeIndex + 1;
        pushToken('atomic', first, '\u2300');
        return;
      }
      if (/[0-9]/.test(code)) {
        let end = codeIndex;
        while (end < chars.length && /[0-9]/.test(chars[end])) end += 1;
        const point = Number.parseInt(chars.slice(codeIndex, end).join(''), 10);
        if (Number.isFinite(point) && point <= 0x10ffff) {
          pos = end;
          pushToken('atomic', first, String.fromCodePoint(point));
          return;
        }
      }
    }
    pos = first + 2;
    pushToken('atomic', first, '%%');
  }

  function caret(): void {
    const start = pos;
    const next = chars[pos + 1];
    if (next === 'I') {
      pos += 2;
      pushToken('atomic', start, '    ');
      return;
    }
    if (next === 'J') {
      pos += 2;
      pushToken('break', start, '\n');
      return;
    }
    if (next === 'M') {
      pos += 2;
      pushToken('opaque', start, '');
      return;
    }
    pos += 1;
    pushToken('atomic', start, '^');
  }

  while (pos < chars.length) {
    const start = pos;
    const ch = chars[pos];
    if (ch === '\\') {
      parseCode();
    } else if (ch === '{' || ch === '}') {
      pos += 1;
      pushToken('zero', start, '');
    } else if (ch === '\n') {
      pos += 1;
      pushToken('break', start, '\n');
    } else if (ch === '%') {
      specialChar();
    } else if (ch === '^') {
      caret();
    } else if (ch.codePointAt(0)! < 0x20) {
      pos += 1;
      pushToken('atomic', start, ' ');
    } else {
      pos += 1;
      pushToken('text', start, ch);
    }
  }
  return { raw, plain, tokens, malformed };
}

function integerInRange(value: number, min: number, max: number): boolean {
  return Number.isInteger(value) && value >= min && value <= max;
}

function validateSpan(length: number, start: number, end: number): MtextMapReason | null {
  if (!Number.isInteger(start) || !Number.isInteger(end)) return 'range_out_of_bounds';
  if (start < 0 || end > length || start > end) return 'range_out_of_bounds';
  if (start === end) return 'empty_selection';
  return null;
}

/**
 * Translate a selection on the raw markup into the plain range it covers.
 *
 * A raw boundary inside a zero/opaque token or an atomic/stack token is
 * refused with `split_atom`; a boundary inside a literal surrogate pair with
 * `split_surrogate`. Whole tokens may be included — they simply contribute
 * their decoded plain span.
 */
export function rawSelectionToPlain(map: MtextSourceMap, start: number, end: number): MtextMapResult {
  if (map.malformed) return { ok: false, reason: 'malformed_markup' };
  const invalid = validateSpan(map.raw.length, start, end);
  if (invalid) return { ok: false, reason: invalid };
  let first = -1;
  let last = -1;
  for (const token of map.tokens) {
    if (token.rawEnd <= start || token.rawStart >= end) continue;
    const full = start <= token.rawStart && token.rawEnd <= end;
    if (token.kind === 'zero' || token.kind === 'opaque') {
      if (!full) return { ok: false, reason: 'split_atom' };
      continue;
    }
    if (!full) {
      if (token.kind === 'text' && token.rawEnd - token.rawStart === 2) {
        return { ok: false, reason: 'split_surrogate' };
      }
      return { ok: false, reason: 'split_atom' };
    }
    if (token.plainEnd > token.plainStart) {
      if (first === -1) first = token.plainStart;
      last = token.plainEnd;
    }
  }
  if (first === -1) return { ok: false, reason: 'no_text_in_range' };
  return { ok: true, start: first, end: last };
}

/**
 * Translate a selection on the plain text into the raw markup it comes from.
 *
 * A boundary inside a stack, an escape's decoded span or a surrogate pair is
 * refused; a selection covering whole tokens returns the raw range from the
 * first token through the last, so zero-width codes between them travel with
 * the selection.
 */
export function plainSelectionToRaw(map: MtextSourceMap, start: number, end: number): MtextMapResult {
  if (map.malformed) return { ok: false, reason: 'malformed_markup' };
  const invalid = validateSpan(map.plain.length, start, end);
  if (invalid) return { ok: false, reason: invalid };
  let first = -1;
  let last = -1;
  for (const token of map.tokens) {
    if (token.plainEnd <= token.plainStart) continue;
    if (token.plainEnd <= start || token.plainStart >= end) continue;
    const full = start <= token.plainStart && token.plainEnd <= end;
    if (!full) {
      if (token.kind === 'text' && token.plainEnd - token.plainStart === 2) {
        return { ok: false, reason: 'split_surrogate' };
      }
      return { ok: false, reason: 'split_atom' };
    }
    if (first === -1) first = token.rawStart;
    last = token.rawEnd;
  }
  if (first === -1) return { ok: false, reason: 'no_text_in_range' };
  return { ok: true, start: first, end: last };
}
