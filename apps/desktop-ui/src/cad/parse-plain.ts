// Split out of `text-format-edit.ts` (piece 3) to keep both files within the 500-line gate.
import { MTEXT_ISSUE, parseMtext, type MtextColor, type MtextHeight, type MtextIssue, type MtextStack } from './text-format.ts';

import { DECIMAL, INTEGER, colorKey, heightOf, initialState, parseDecimal, sameColor, sameEditStyle, sameHeight, splitFraction, splitRelative, styleOf } from "./style-item.ts";
import type { EditState, MtextBreakItem, MtextEditDocument, MtextEditItem, MtextEditParseResult, MtextEditRange, MtextEditReason, MtextEditResult, MtextEditStyle, MtextFormatChange, MtextOpaqueItem, MtextStackItem, MtextTextItem, ScanResult } from "./style-item.ts";


/**
 * Tokenize raw markup into items, mirroring the decoder's grammar token for
 * token. Any token the decoder reports as malformed sets `malformed`.
 */
function scan(raw: string): ScanResult {
  const chars = Array.from(raw);
  let pos = 0;
  let current = initialState();
  const pushed: EditState[] = [];
  const items: MtextEditItem[] = [];
  let malformed = false;

  function pushText(tokenRaw: string, decodedText: string, atomic: boolean): void {
    if (decodedText.length === 0) return;
    items.push({
      kind: 'text',
      raw: tokenRaw,
      text: decodedText,
      style: styleOf(current),
      atomic,
    });
  }

  function pushOpaque(tokenRaw: string): void {
    if (tokenRaw.length === 0) return;
    items.push({ kind: 'opaque', raw: tokenRaw });
  }

  function pushBreak(tokenRaw: string): void {
    items.push({ kind: 'break', raw: tokenRaw });
  }

  function pushStack(tokenRaw: string, stack: MtextStack): void {
    items.push({
      kind: 'stack',
      raw: tokenRaw,
      text: `${stack.numerator}${stack.separator}${stack.denominator}`,
      stack,
      style: styleOf(current),
    });
  }

  function rawFrom(startIndex: number): string {
    return chars.slice(startIndex, pos).join('');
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

  function applyHeight(value: string, terminated: boolean): void {
    const { number, relative } = splitRelative(value);
    const factor = parseDecimal(number);
    if (factor === null) {
      malformed = true;
    } else {
      const magnitude = Math.abs(factor);
      if (relative) {
        if (current.heightAbs !== null) current.heightAbs *= magnitude;
        else current.heightMul *= magnitude;
      } else {
        current.heightAbs = magnitude;
      }
    }
    if (!terminated) malformed = true;
  }

  function applyWidth(value: string, terminated: boolean): void {
    const { number, relative } = splitRelative(value);
    const factor = parseDecimal(number);
    if (factor === null) {
      malformed = true;
    } else if (relative) {
      current.widthFactor *= Math.abs(factor);
    } else {
      current.widthFactor = Math.abs(factor);
    }
    if (!terminated) malformed = true;
  }

  function applyOblique(value: string, terminated: boolean): void {
    const angle = parseDecimal(value);
    if (angle === null) malformed = true;
    else current.obliqueDeg = angle;
    if (!terminated) malformed = true;
  }

  function applyAlign(value: string, terminated: boolean): void {
    const trimmed = value.trim();
    if (!INTEGER.test(trimmed) || !(Number(trimmed) >= 0 && Number(trimmed) <= 2)) {
      malformed = true;
    } else {
      current.lineAlign = Number(trimmed);
    }
    if (!terminated) malformed = true;
  }

  function applyFont(value: string, shapeSelection: boolean, terminated: boolean): void {
    let spec = value.trim();
    if (shapeSelection && spec.startsWith('N')) spec = spec.slice(1);
    const parts = spec.split(/[|,]/);
    const name = (parts[0] ?? '').trim();
    if (name.length > 0) current.font = name;
    for (const flag of parts.slice(1)) {
      const trimmed = flag.trim();
      if (trimmed === 'b1') current.bold = true;
      else if (trimmed === 'b0') current.bold = false;
      else if (trimmed === 'i1') current.italic = true;
      else if (trimmed === 'i0') current.italic = false;
    }
    if (!terminated) malformed = true;
  }

  function applyAci(value: string, terminated: boolean): void {
    const trimmed = value.trim();
    const index = INTEGER.test(trimmed) ? Number(trimmed) : NaN;
    if (Number.isInteger(index) && index >= 0 && index <= 256) {
      current.color = { kind: 'aci', index };
    } else {
      malformed = true;
    }
    if (!terminated) malformed = true;
  }

  function consumeOptionalAciEnd(): void {
    const start = pos;
    let end = start;
    while (end < chars.length && /[0-9-]/.test(chars[end])) end += 1;
    if (end > start && chars[end] === ';') pos = end + 1;
  }

  function applyRgb(value: string, terminated: boolean): void {
    const trimmed = value.trim();
    const packed = /^\d+$/.test(trimmed) ? Number(trimmed) : NaN;
    if (!Number.isInteger(packed) || packed > 0xffffffff) {
      malformed = true;
    } else {
      current.color = {
        kind: 'rgb',
        red: packed & 0xff,
        green: (packed >> 8) & 0xff,
        blue: (packed >> 16) & 0xff,
      };
    }
    if (!terminated) malformed = true;
  }

  function parseCode(): void {
    const codeStart = pos;
    const next = pos + 1;
    if (next >= chars.length) {
      malformed = true;
      pos += 1;
      pushText(rawFrom(codeStart), '\\', true);
      return;
    }
    const code = chars[next];
    pos = next + 1;
    switch (code) {
      case '\\':
      case '{':
      case '}':
      case ';':
        pushText(rawFrom(codeStart), code, true);
        return;
      case '~':
        pushText(rawFrom(codeStart), '\u00a0', true);
        return;
      case 'P':
        pushBreak(rawFrom(codeStart));
        return;
      case 'p': {
        const following = chars[pos];
        if (following === undefined || following === ';') {
          if (following === ';') pos += 1;
          pushBreak(rawFrom(codeStart));
          return;
        }
        const { terminated } = readValue();
        if (!terminated) malformed = true;
        pushOpaque(rawFrom(codeStart));
        return;
      }
      case 'N':
        pushBreak(rawFrom(codeStart));
        return;
      case 'X':
        pushOpaque(rawFrom(codeStart));
        return;
      case 'L':
        current.underline = true;
        return;
      case 'l':
        current.underline = false;
        return;
      case 'O':
        current.overline = true;
        return;
      case 'o':
        current.overline = false;
        return;
      case 'K':
        current.strike = true;
        return;
      case 'k':
        current.strike = false;
        return;
      case 'C': {
        const { value, terminated } = readValue();
        applyAci(value, terminated);
        consumeOptionalAciEnd();
        return;
      }
      case 'c': {
        const { value, terminated } = readValue();
        applyRgb(value, terminated);
        return;
      }
      case 'f': {
        const { value, terminated } = readValue();
        applyFont(value, false, terminated);
        return;
      }
      case 'F': {
        const { value, terminated } = readValue();
        applyFont(value, true, terminated);
        return;
      }
      case 'H': {
        const { value, terminated } = readValue();
        applyHeight(value, terminated);
        return;
      }
      case 'W':
      case 'w': {
        const { value, terminated } = readValue();
        applyWidth(value, terminated);
        return;
      }
      case 'Q': {
        const { value, terminated } = readValue();
        applyOblique(value, terminated);
        return;
      }
      case 'A': {
        const { value, terminated } = readValue();
        applyAlign(value, terminated);
        return;
      }
      case 'S':
      case 's': {
        const { value, terminated } = readValue();
        const stack = splitFraction(value);
        if (stack) {
          pushStack(rawFrom(codeStart), stack);
        } else {
          malformed = true;
        }
        if (!terminated) malformed = true;
        return;
      }
      case 'T': {
        const { terminated } = readValue();
        if (!terminated) malformed = true;
        pushOpaque(rawFrom(codeStart));
        return;
      }
      case 'B': {
        const { value, terminated } = readValue();
        pushOpaque(terminated ? rawFrom(codeStart) : `\\B${value};`);
        return;
      }
      case 'b': {
        const { value, terminated } = readValue();
        const trimmed = value.trim();
        if (trimmed === '1') current.strike = true;
        else if (trimmed === '0') current.strike = false;
        else malformed = true;
        if (!terminated) malformed = true;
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
            pushText(rawFrom(codeStart), String.fromCodePoint(codePoint), true);
          } else {
            malformed = true;
            pushOpaque(rawFrom(codeStart));
          }
          return;
        }
        pushText(rawFrom(codeStart), '\\U', true);
        return;
      }
      default:
        pushText(rawFrom(codeStart), `\\${code}`, true);
    }
  }

  function paragraphCode(): void {
    const first = pos;
    if (chars[first + 1] !== '%') {
      pos = first + 1;
      pushText('%', '%', true);
      return;
    }
    const codeIndex = first + 2;
    if (chars[codeIndex] === '%' && chars[codeIndex + 1] === '%') {
      pos = codeIndex + 2;
      pushText(rawFrom(first), '%', true);
      return;
    }
    const code = chars[codeIndex];
    if (code !== undefined) {
      const lower = code.toLowerCase();
      if (lower === 'd') {
        pos = codeIndex + 1;
        pushText(rawFrom(first), '\u00b0', true);
        return;
      }
      if (lower === 'p') {
        pos = codeIndex + 1;
        pushText(rawFrom(first), '\u00b1', true);
        return;
      }
      if (lower === 'c') {
        pos = codeIndex + 1;
        pushText(rawFrom(first), '\u2300', true);
        return;
      }
      if (/[0-9]/.test(code)) {
        let end = codeIndex;
        while (end < chars.length && /[0-9]/.test(chars[end])) end += 1;
        const point = Number.parseInt(chars.slice(codeIndex, end).join(''), 10);
        if (Number.isFinite(point) && point <= 0x10ffff) {
          pos = end;
          pushText(rawFrom(first), String.fromCodePoint(point), true);
          return;
        }
      }
    }
    pos = first + 2;
    pushText(rawFrom(first), '%%', true);
  }

  function caret(): void {
    const next = chars[pos + 1];
    if (next === 'I') {
      const start = pos;
      pos += 2;
      pushText(rawFrom(start), '    ', true);
      return;
    }
    if (next === 'J') {
      const start = pos;
      pos += 2;
      pushBreak(rawFrom(start));
      return;
    }
    if (next === 'M') {
      const start = pos;
      pos += 2;
      pushOpaque(rawFrom(start));
      return;
    }
    const start = pos;
    pos += 1;
    pushText(rawFrom(start), '^', true);
  }

  while (pos < chars.length) {
    const ch = chars[pos];
    if (ch === '\\') {
      parseCode();
    } else if (ch === '{') {
      pushed.push({ ...current });
      pos += 1;
    } else if (ch === '}') {
      const previous = pushed.pop();
      if (previous) current = previous;
      pos += 1;
    } else if (ch === '\n') {
      pushBreak('\n');
      pos += 1;
    } else if (ch === '%') {
      paragraphCode();
    } else if (ch === '^') {
      caret();
    } else if (ch.codePointAt(0)! < 0x20) {
      pos += 1;
      pushText(ch, ' ', true);
    } else {
      pos += 1;
      pushText(ch, ch, false);
    }
  }
  return { items, malformed };
}

/**
 * Decode raw MTEXT markup into the reversible model.
 *
 * Mirrors the read-only decoder's grammar; malformed markup is refused with
 * `malformed_markup` so an edit can never rewrite it silently.
 */
export function parseMtextEdit(raw: unknown): MtextEditParseResult {
  const source = typeof raw === 'string' ? raw : '';
  const scanned = scan(source);
  const parsed = parseMtext(source);
  const hasMalformed =
    scanned.malformed || parsed.issues.some(issue => issue.code === MTEXT_ISSUE.malformedCode);
  if (hasMalformed) {
    return { ok: false, reason: 'malformed_markup', issues: parsed.issues };
  }
  return { ok: true, doc: { kind: 'mtext-edit', items: scanned.items } };
}

/** The decoded plain text the model addresses, paragraphs joined with `\n`. */
export function mtextEditPlain(doc: MtextEditDocument): string {
  let out = '';
  for (const item of doc.items) {
    if (item.kind === 'text' || item.kind === 'stack') out += item.text;
    else if (item.kind === 'break') out += '\n';
  }
  return out;
}

/** The whole document as a range; empty when the plain text is empty. */
export function mtextEditFullRange(doc: MtextEditDocument): MtextEditRange {
  return { start: 0, end: mtextEditPlain(doc).length };
}

/**
 * Turn a textarea selection into a range, or `null` when nothing is selected.
 *
 * `null` is the caller's signal not to submit anything: this round never
 * fabricates a selection for a control that has none.
 */
export function mtextEditSelectionRange(
  selectionStart: unknown,
  selectionEnd: unknown,
): MtextEditRange | null {
  if (typeof selectionStart !== 'number' || typeof selectionEnd !== 'number') return null;
  if (!Number.isInteger(selectionStart) || !Number.isInteger(selectionEnd)) return null;
  if (selectionStart < 0 || selectionEnd <= selectionStart) return null;
  return { start: selectionStart, end: selectionEnd };
}

function numberText(value: number): string {
  if (Object.is(value, -0)) return '-0';
  return String(value);
}

/** A bare `\p` at the end becomes `\p;` so a closing group cannot swallow it. */
function normalizedRaw(item: MtextEditItem): string {
  return item.kind === 'break' && item.raw === '\\p' ? '\\p;' : item.raw;
}

/**
 * Whether two raw chunks need an empty `{}` between them: dropping state codes
 * can put a `^` next to `I`/`J`/`M`, a `%` next to a percent code, or `\U`
 * next to `+`, which the decoder would read as one new control sequence.
 */
function needsBoundary(previous: string, next: string): boolean {
  if (previous === '^' && /^[IJM]/.test(next)) return true;
  if (previous === '%' && next.startsWith('%')) return true;
  if (previous === '%%' && /^[%0-9dDpPcC]/.test(next)) return true;
  return previous === '\\U' && next.startsWith('+');
}
export { needsBoundary, normalizedRaw, numberText, scan };
