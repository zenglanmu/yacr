// A reversible MTEXT formatting model and writer: the editable counterpart to
// the read-only decoder in `text-format.ts`. Pure: no React, host or catalog.
//
// **Model.** `parseMtextEdit` turns a stored MTEXT/TEXT string into items:
// styled characters (or stacks), paragraph breaks and zero-width codes. Every
// item keeps the source token's exact raw spelling, so escapes (`\{`, `\~`,
// `%%d`, `\U+XXXX`, `^I`) and breaks survive an edit verbatim. Each item's
// style snapshot mirrors the decoder's `MtextRun` fields; the writer re-emits
// the whole snapshot so editing one attribute never drops another. The editable
// surface is bold, italic, underline, overline, strike and colour (ACI or rgb).
//
// **Roundtrip.** `serializeMtextEdit` emits each same-style stretch inside its
// own `{}` group with the codes that rebuild its style from the initial state.
// Group scoping lets a cleared colour or flag return to "inherit" instead of
// leaking, independent of how the input nested braces. Re-decoding with
// `parseMtext` yields the same paragraphs and runs (the only possible
// difference is how many times an advisory stateful code such as `\A` is
// spelled out, never a run value).
//
// **Unknown and malformed codes.** An unrecognised code (`\Z`) stays an atomic
// text token, is re-emitted verbatim and decodes to the same literal text and
// `mtext.unknown_code` issue. Malformed markup is refused by `parseMtextEdit`
// with `malformed_markup`; other known codes (`\f`, `\H`, `\W`, `\Q`, `\A`,
// `\O`, `\K`, `\S`, `\T`, `\B`, `\p`) are carried through and re-emitted,
// never dropped.
//
// **Ranges.** A range addresses the decoded plain text in UTF-16 code units;
// a boundary inside an indivisible token (`\{`, `^I`, a stack, an unknown
// code, an astral `\U+…` escape) is refused with `split_atom`; an empty range
// is refused with `empty_selection`. `clearMtextFormatting` clears the six.
import { MTEXT_ISSUE, parseMtext, type MtextColor, type MtextHeight, type MtextIssue, type MtextStack } from './text-format.ts';
/** The style snapshot carried by one styled item; mirrors `MtextRun`. */
export interface MtextEditStyle {
  readonly font: string | null;
  readonly bold: boolean;
  readonly italic: boolean;
  readonly height: MtextHeight;
  readonly widthFactor: number;
  readonly obliqueDeg: number;
  readonly color: MtextColor | null;
  readonly lineAlign: number | null;
  readonly underline: boolean;
  readonly overline: boolean;
  readonly strike: boolean;
}
/** One literal/escaped piece of text; `raw` is its exact source spelling. */
export interface MtextTextItem {
  readonly kind: 'text';
  readonly raw: string;
  readonly text: string;
  readonly style: MtextEditStyle;
  /** `true` for an escape or unknown code that must not be split. */
  readonly atomic: boolean;
}
/** One `\S` stack, kept structured and tied to its exact raw spelling. */
export interface MtextStackItem {
  readonly kind: 'stack';
  readonly raw: string;
  /** `num<sep>den`, the projection `mtextRunText` returns for a stack. */
  readonly text: string;
  readonly stack: MtextStack;
  readonly style: MtextEditStyle;
}
/** One paragraph break (`\P`, `\p`, `\p;`, `^J`, `\N`, a raw newline). */
export interface MtextBreakItem {
  readonly kind: 'break';
  readonly raw: string;
}
/** A zero-width token with no style effect (`\X`, `\T`, `\B`, `\p…;`, `^M`). */
export interface MtextOpaqueItem {
  readonly kind: 'opaque';
  readonly raw: string;
}
export type MtextEditItem = MtextTextItem | MtextStackItem | MtextBreakItem | MtextOpaqueItem;
/** The reversible document: items in source order, no derived state. */
export interface MtextEditDocument {
  readonly kind: 'mtext-edit';
  readonly items: readonly MtextEditItem[];
}
/** A half-open range over the decoded plain text, in UTF-16 code units. */
export interface MtextEditRange {
  readonly start: number;
  readonly end: number;
}
/** Why a parse or edit was refused; stable, never presented as success. */
export type MtextEditReason =
  | 'malformed_markup' | 'empty_selection' | 'range_out_of_bounds'
  | 'split_atom' | 'no_text_in_range' | 'invalid_color';
export type MtextEditParseResult =
  | { readonly ok: true; readonly doc: MtextEditDocument }
  | { readonly ok: false; readonly reason: 'malformed_markup'; readonly issues: readonly MtextIssue[] };
export type MtextEditResult =
  | { readonly ok: true; readonly doc: MtextEditDocument; readonly changed: boolean }
  | { readonly ok: false; readonly reason: MtextEditReason; readonly doc: MtextEditDocument };

/** The edit requested on a range. `clear` clears the six character attributes. */
export type MtextFormatChange =
  | { readonly kind: 'toggle-emphasis'; readonly attr: 'bold' | 'italic' | 'underline' | 'overline' | 'strike' }
  | { readonly kind: 'toggle-color'; readonly color: MtextColor }
  | { readonly kind: 'set-color'; readonly color: MtextColor | null }
  | { readonly kind: 'clear' };

/** Internal parse state, mirroring the decoder's `RunState`. */
interface EditState {
  font: string | null;
  bold: boolean;
  italic: boolean;
  heightAbs: number | null;
  heightMul: number;
  widthFactor: number;
  obliqueDeg: number;
  color: MtextColor | null;
  lineAlign: number | null;
  underline: boolean;
  overline: boolean;
  strike: boolean;
}

const DECIMAL = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
const INTEGER = /^[+-]?\d+$/;

function initialState(): EditState {
  return {
    font: null,
    bold: false,
    italic: false,
    heightAbs: null,
    heightMul: 1,
    widthFactor: 1,
    obliqueDeg: 0,
    color: null,
    lineAlign: null,
    underline: false,
    overline: false,
    strike: false,
  };
}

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

function heightOf(state: EditState): MtextHeight {
  if (state.heightAbs !== null) return { kind: 'absolute', value: state.heightAbs };
  if (state.heightMul !== 1) return { kind: 'relative', factor: state.heightMul };
  return { kind: 'inherit' };
}

function styleOf(state: EditState): MtextEditStyle {
  return {
    font: state.font,
    bold: state.bold,
    italic: state.italic,
    height: heightOf(state),
    widthFactor: state.widthFactor,
    obliqueDeg: state.obliqueDeg,
    color: state.color
      ? state.color.kind === 'aci'
        ? { kind: 'aci', index: state.color.index }
        : {
            kind: 'rgb',
            red: state.color.red,
            green: state.color.green,
            blue: state.color.blue,
          }
      : null,
    lineAlign: state.lineAlign,
    underline: state.underline,
    overline: state.overline,
    strike: state.strike,
  };
}

function colorKey(color: MtextColor | null): string {
  if (!color) return '';
  return color.kind === 'aci'
    ? `aci:${color.index}`
    : `rgb:${color.red},${color.green},${color.blue}`;
}

function sameColor(a: MtextColor | null, b: MtextColor | null): boolean {
  return colorKey(a) === colorKey(b);
}

function sameHeight(a: MtextHeight, b: MtextHeight): boolean {
  if (a.kind !== b.kind) return false;
  if (a.kind === 'absolute' && b.kind === 'absolute') return a.value === b.value;
  if (a.kind === 'relative' && b.kind === 'relative') return a.factor === b.factor;
  return true;
}

function sameEditStyle(a: MtextEditStyle, b: MtextEditStyle): boolean {
  return (
    a.font === b.font &&
    a.bold === b.bold &&
    a.italic === b.italic &&
    sameHeight(a.height, b.height) &&
    a.widthFactor === b.widthFactor &&
    a.obliqueDeg === b.obliqueDeg &&
    a.lineAlign === b.lineAlign &&
    a.underline === b.underline &&
    a.overline === b.overline &&
    a.strike === b.strike &&
    sameColor(a.color, b.color)
  );
}

interface ScanResult {
  readonly items: MtextEditItem[];
  readonly malformed: boolean;
}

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

/** The codes that rebuild `style` from the initial state inside a new group. */
function styleCodes(style: MtextEditStyle): string {
  const codes: string[] = [];
  if (style.height.kind === 'absolute') {
    codes.push(`\\H${numberText(style.height.value)};`);
  } else if (style.height.kind === 'relative') {
    codes.push(`\\H${numberText(style.height.factor)}x;`);
  }
  if (style.widthFactor !== 1) codes.push(`\\W${numberText(style.widthFactor)};`);
  if (style.obliqueDeg !== 0 || Object.is(style.obliqueDeg, -0)) {
    codes.push(`\\Q${numberText(style.obliqueDeg)};`);
  }
  if (style.lineAlign !== null) codes.push(`\\A${style.lineAlign};`);
  if (style.font !== null || style.bold || style.italic) {
    let spec = style.font ?? '';
    if (style.bold) spec += '|b1';
    if (style.italic) spec += '|i1';
    codes.push(`\\f${spec};`);
  }
  if (style.color) {
    if (style.color.kind === 'aci') {
      codes.push(`\\C${style.color.index};`);
    } else {
      const packed =
        style.color.red | (style.color.green << 8) | (style.color.blue << 16);
      codes.push(`\\c${packed};`);
    }
  }
  if (style.underline) codes.push('\\L');
  if (style.overline) codes.push('\\O');
  if (style.strike) codes.push('\\K');
  return codes.join('');
}

/**
 * Serialize the model back to MTEXT markup.
 *
 * Each same-style stretch is emitted in its own `{}` group from the initial
 * state, so clearing an attribute pops back to "inherit" instead of leaking.
 * Raw token spellings, escape sequences, paragraph breaks and unknown codes
 * are emitted verbatim.
 */
export function serializeMtextEdit(doc: MtextEditDocument): string {
  let out = '';
  let openStyle: MtextEditStyle | null = null;
  let openCodes = '';
  let openContent = '';
  let openLastRaw = '';

  function appendContent(raw: string): void {
    if (openContent.length > 0 && needsBoundary(openLastRaw, raw)) openContent += '{}';
    openContent += raw;
    openLastRaw = raw;
  }

  function flush(): void {
    if (openStyle === null) return;
    out += openCodes ? `{${openCodes}${openContent}}` : openContent;
    openStyle = null;
    openCodes = '';
    openContent = '';
    openLastRaw = '';
  }

  for (const item of doc.items) {
    if (item.kind === 'text' || item.kind === 'stack') {
      if (openStyle !== null && sameEditStyle(openStyle, item.style)) {
        appendContent(normalizedRaw(item));
      } else {
        flush();
        openStyle = item.style;
        openCodes = styleCodes(item.style);
        openContent = '';
        openLastRaw = '';
        appendContent(normalizedRaw(item));
      }
    } else if (openStyle !== null) {
      appendContent(normalizedRaw(item));
    } else {
      out += normalizedRaw(item);
    }
  }
  flush();
  return out;
}

function validColor(color: MtextColor | null): boolean {
  if (color === null) return true;
  if (color.kind === 'aci') {
    return Number.isInteger(color.index) && color.index >= 0 && color.index <= 256;
  }
  return [color.red, color.green, color.blue].every(
    channel => Number.isInteger(channel) && channel >= 0 && channel <= 255,
  );
}

interface SliceResult {
  readonly before: MtextEditItem[];
  readonly middle: MtextEditItem[];
  readonly after: MtextEditItem[];
}

/**
 * Split items at a range boundary. A partial overlap of an atomic token is
 * refused, never cut.
 */
function sliceItems(
  items: readonly MtextEditItem[],
  range: MtextEditRange,
): SliceResult | 'split_atom' {
  const before: MtextEditItem[] = [];
  const middle: MtextEditItem[] = [];
  const after: MtextEditItem[] = [];
  let pos = 0;
  for (const item of items) {
    if (item.kind === 'opaque') {
      if (pos < range.start) before.push(item);
      else if (pos >= range.end) after.push(item);
      else middle.push(item);
      continue;
    }
    const length = item.kind === 'break' ? 1 : item.text.length;
    const start = pos;
    const end = pos + length;
    pos = end;
    if (end <= range.start) {
      before.push(item);
      continue;
    }
    if (start >= range.end) {
      after.push(item);
      continue;
    }
    if (start >= range.start && end <= range.end) {
      middle.push(item);
      continue;
    }
    return 'split_atom';
  }
  return { before, middle, after };
}

function validateRange(doc: MtextEditDocument, range: MtextEditRange): MtextEditReason | null {
  const length = mtextEditPlain(doc).length;
  if (!Number.isInteger(range.start) || !Number.isInteger(range.end)) {
    return 'range_out_of_bounds';
  }
  if (range.start < 0 || range.end > length || range.start > range.end) {
    return 'range_out_of_bounds';
  }
  if (range.start === range.end) return 'empty_selection';
  return null;
}

function applyChangeToStyle(
  style: MtextEditStyle,
  change: MtextFormatChange,
  targetFlag: boolean | null,
  targetColor: MtextColor | null,
): MtextEditStyle {
  switch (change.kind) {
    case 'toggle-emphasis': {
      const next = targetFlag === null ? !style[change.attr] : targetFlag;
      if (change.attr === 'bold') return { ...style, bold: next };
      if (change.attr === 'italic') return { ...style, italic: next };
      if (change.attr === 'underline') return { ...style, underline: next };
      if (change.attr === 'overline') return { ...style, overline: next };
      return { ...style, strike: next };
    }
    case 'toggle-color':
    case 'set-color':
      return { ...style, color: targetColor };
    case 'clear':
      return { ...style, bold: false, italic: false, underline: false,
        overline: false, strike: false, color: null };
  }
}

/**
 * Apply one formatting change to the decoded range.
 *
 * Toggles follow the usual rule: if every styled character in the range
 * already has the attribute (or the colour), it is turned off; otherwise it is
 * turned on. Paragraph breaks carry no style and are preserved untouched. A
 * range with no styled character (only breaks), an empty range, an invalid
 * colour or a boundary inside an indivisible token is refused with an explicit
 * reason and leaves the document unchanged.
 */
export function applyMtextFormat(
  doc: MtextEditDocument,
  range: MtextEditRange,
  change: MtextFormatChange,
): MtextEditResult {
  const invalid = validateRange(doc, range);
  if (invalid) return { ok: false, reason: invalid, doc };
  if (change.kind === 'toggle-color' || change.kind === 'set-color') {
    if (!validColor(change.color)) return { ok: false, reason: 'invalid_color', doc };
  }
  const sliced = sliceItems(doc.items, range);
  if (sliced === 'split_atom') return { ok: false, reason: 'split_atom', doc };
  const styled = sliced.middle.filter(
    (item): item is MtextTextItem | MtextStackItem =>
      item.kind === 'text' || item.kind === 'stack',
  );
  if (styled.length === 0) return { ok: false, reason: 'no_text_in_range', doc };

  let targetFlag: boolean | null = null;
  let targetColor: MtextColor | null = null;
  if (change.kind === 'toggle-emphasis') {
    targetFlag = !styled.every(item => item.style[change.attr]);
  } else if (change.kind === 'toggle-color') {
    targetColor = styled.every(item => sameColor(item.style.color, change.color))
      ? null
      : change.color;
  } else if (change.kind === 'set-color') {
    targetColor = change.color;
  }

  let changed = false;
  const middle = sliced.middle.map(item => {
    if (item.kind !== 'text' && item.kind !== 'stack') return item;
    const nextStyle = applyChangeToStyle(item.style, change, targetFlag, targetColor);
    if (sameEditStyle(item.style, nextStyle)) return item;
    changed = true;
    return { ...item, style: nextStyle };
  });
  if (!changed) return { ok: true, doc, changed: false };
  return {
    ok: true,
    changed: true,
    doc: { kind: 'mtext-edit', items: [...sliced.before, ...middle, ...sliced.after] },
  };
}

/** Toggle bold on the range. */
export function toggleMtextBold(
  doc: MtextEditDocument,
  range: MtextEditRange,
): MtextEditResult {
  return applyMtextFormat(doc, range, { kind: 'toggle-emphasis', attr: 'bold' });
}

/** Toggle italic on the range. */
export function toggleMtextItalic(
  doc: MtextEditDocument,
  range: MtextEditRange,
): MtextEditResult {
  return applyMtextFormat(doc, range, { kind: 'toggle-emphasis', attr: 'italic' });
}

/** Toggle underline on the range. */
export function toggleMtextUnderline(
  doc: MtextEditDocument,
  range: MtextEditRange,
): MtextEditResult {
  return applyMtextFormat(doc, range, { kind: 'toggle-emphasis', attr: 'underline' });
}

/** Set (or with `null`, clear) an ACI/true colour on the range. */
export function setMtextColor(
  doc: MtextEditDocument,
  range: MtextEditRange,
  color: MtextColor | null,
): MtextEditResult {
  return applyMtextFormat(doc, range, { kind: 'set-color', color });
}

/** Give the range `color`, or clear it when every styled character already has it. */
export function toggleMtextColor(
  doc: MtextEditDocument,
  range: MtextEditRange,
  color: MtextColor,
): MtextEditResult {
  return applyMtextFormat(doc, range, { kind: 'toggle-color', color });
}

/** Clear bold, italic, underline, overline, strike and colour; font and metrics stay. */
export function clearMtextFormatting(
  doc: MtextEditDocument,
  range: MtextEditRange,
): MtextEditResult {
  return applyMtextFormat(doc, range, { kind: 'clear' });
}
