// A read-only decoder for the MTEXT/TEXT control content the host stores:
// `\P`, `{}`, `\f`, `\H`, `\C`/`\c`, `\L`/`\l`, `\O`/`\o`, `\K`/`\k`, `\S`,
// `\T`, `\A`, `\p`, `\N`, `\~`, `%%d`, `\U+XXXX` and the literal escapes.
//
// **Why this exists.** `TextEditDialog` edits the entity's stored string
// verbatim (ADR 0021 D4): the dialog shows `{\fArial|b1;…}` and never converts
// anything, because the host owns the line-break mapping and writes the same
// string back. A person who does not already know the codes cannot read that.
// The dialog's plain view is the readable side of the same string, and this
// module is the parser behind it. Nothing here writes: the raw field stays the
// only editable surface, and no formatting run is ever sent to the host.
//
// **Parity.** The host's renderer parses the same grammar in
// `cad_representation::text::parse_mtext` (crates/cad-representation/src/text/).
// This is a mirror of that tokenizer, code for code, so the plain view cannot
// claim a `\C` the host ignores or drop a `\S` it keeps. Two deliberate
// differences, both in the honest direction:
//
//   * `\f`-style flags (`\fArial|b1|i1;`) are read into `bold`/`italic` here so
//     the summary can *report what the markup declares*. The host's `apply_font`
//     reads only the family name (the `|b`/`|i` bits are not applied to any run
//     yet), so the summary presents them as declared values, never as applied
//     styling — see `TEXT_FORMAT_NOTE_KEY` in `text-format-summary.ts`.
//   * heights are not resolved to world units. The dialog has no entity height,
//     so a run reports `{kind:'absolute'}` for a `\H` absolute value,
//     `{kind:'relative'}` for a `\H…x` factor and `{kind:'inherit'}` when the
//     run simply follows the text style. Multiplying by the entity's em height
//     stays the host's job.
//
// Unrecognised or malformed codes never throw: an unknown `\X` is reported under
// its stable `mtext.*` reason code and rendered literally, exactly like the
// host, and a code with a bad value is consumed and reported.
//
// The parser is deliberately allocation-light and pure: no React, no host, no
// catalog. `text-format-summary.ts` turns its output into the view rows.

/** Stable reason codes, identical to `cad_representation::text::text_issue`. */
export const MTEXT_ISSUE = Object.freeze({
  unknownCode: 'mtext.unknown_code',
  malformedCode: 'mtext.malformed_code',
  stackedFractionFlat: 'mtext.stacked_fraction_flat',
  trackingNotApplied: 'mtext.tracking_not_applied',
  paragraphProperties: 'mtext.paragraph_properties',
  columnBreak: 'mtext.column_break',
  lineAlignmentNotApplied: 'mtext.line_alignment_not_applied',
  backgroundMask: 'mtext.background_mask_not_applied',
} as const);

/**
 * A run's height as the markup declares it.
 *
 * `inherit` means no `\H` applies: the run follows the text style's fixed height
 * or the session `TEXTSIZE`, which only the host can resolve.
 */
export type MtextHeight =
  | { readonly kind: 'inherit' }
  | { readonly kind: 'absolute'; readonly value: number }
  | { readonly kind: 'relative'; readonly factor: number };

/** An inline colour override (`\C` ACI index or `\c` packed true colour). */
export type MtextColor =
  | { readonly kind: 'aci'; readonly index: number }
  | { readonly kind: 'rgb'; readonly red: number; readonly green: number; readonly blue: number };

/** One `\S` stack, kept structured (the host draws it inline as `num<sep>den`). */
export interface MtextStack {
  readonly numerator: string;
  readonly denominator: string;
  readonly separator: '/' | '#' | '^';
}

/** One run of characters sharing an effective style. */
export interface MtextRun {
  /** Literal characters; empty for a `\S` stack run. */
  readonly text: string;
  /** The stack this run carries, or `null` for literal text. */
  readonly stack: MtextStack | null;
  /** `\f`/`\F` family name; `null` follows the text style. */
  readonly font: string | null;
  readonly height: MtextHeight;
  /** `\W` width factor; `1` is normal. */
  readonly widthFactor: number;
  /** `\Q` oblique angle in degrees (signed); `0` is upright. */
  readonly obliqueDeg: number;
  readonly color: MtextColor | null;
  /** `\A` line alignment (0 = bottom, 1 = centre, 2 = top); `null` = baseline. */
  readonly lineAlign: number | null;
  readonly underline: boolean;
  readonly overline: boolean;
  readonly strike: boolean;
  /** `\f…|b1;` — declared bold. Not applied by this build's draw path. */
  readonly bold: boolean;
  /** `\f…|i1;` — declared italic. Not applied by this build's draw path. */
  readonly italic: boolean;
}

/** One paragraph (line) of runs. Always at least one, possibly empty. */
export interface MtextParagraph {
  readonly runs: readonly MtextRun[];
}

/** One distinct reason code and how many times the markup hit it. */
export interface MtextIssue {
  readonly code: string;
  readonly count: number;
}

/** The decoder's answer: paragraphs in reading order plus its honest issues. */
export interface MtextParse {
  readonly paragraphs: readonly MtextParagraph[];
  readonly issues: readonly MtextIssue[];
}

/** The active span style; `{`/`}` push and pop a copy, like the host. */
interface RunState {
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

/** Spaces a `^I` tab expands to — the host's fixed `TAB_STEP`. */
const TAB_STEP = 4;

/** A plain decimal, the shape the host's `str::parse::<f64>` accepts. */
const DECIMAL = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
const INTEGER = /^[+-]?\d+$/;

function parseDecimal(text: string): number | null {
  const trimmed = text.trim();
  if (!DECIMAL.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isFinite(value) ? value : null;
}

function initialState(): RunState {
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

/** A comparable key for a colour override (the objects are not identity-equal). */
function colorKey(color: MtextColor | null): string {
  if (!color) return '';
  return color.kind === 'aci'
    ? `aci:${color.index}`
    : `rgb:${color.red},${color.green},${color.blue}`;
}

function sameStyle(a: RunState, b: RunState): boolean {
  return (
    a.font === b.font &&
    a.bold === b.bold &&
    a.italic === b.italic &&
    a.heightAbs === b.heightAbs &&
    a.heightMul === b.heightMul &&
    a.widthFactor === b.widthFactor &&
    a.obliqueDeg === b.obliqueDeg &&
    a.lineAlign === b.lineAlign &&
    a.underline === b.underline &&
    a.overline === b.overline &&
    a.strike === b.strike &&
    colorKey(a.color) === colorKey(b.color)
  );
}

/** Split a `\H`/`\W` value into its number text and whether it was relative. */
function splitRelative(value: string): { number: string; relative: boolean } {
  return /[xX]$/.test(value)
    ? { number: value.slice(0, -1), relative: true }
    : { number: value, relative: false };
}

/** Split a `\S` payload at its first `/`, `#` or `^` separator. */
function splitFraction(value: string): MtextStack | null {
  const match = /[/#^]/.exec(value);
  if (!match || match.index === undefined) return null;
  const separator = match[0] as '/' | '#' | '^';
  const numerator = value.slice(0, match.index);
  let denominator = value.slice(match.index + 1);
  // `\S1^ 2;` — the host drops one leading space after a caret separator.
  if (separator === '^') denominator = denominator.replace(/^ /, '');
  return { numerator, denominator, separator };
}

function heightOf(state: RunState): MtextHeight {
  if (state.heightAbs !== null) return { kind: 'absolute', value: state.heightAbs };
  if (state.heightMul !== 1) return { kind: 'relative', factor: state.heightMul };
  return { kind: 'inherit' };
}

function makeRun(text: string, stack: MtextStack | null, state: RunState): MtextRun {
  return {
    text,
    stack,
    font: state.font,
    height: heightOf(state),
    widthFactor: state.widthFactor,
    obliqueDeg: state.obliqueDeg,
    color: state.color,
    lineAlign: state.lineAlign,
    underline: state.underline,
    overline: state.overline,
    strike: state.strike,
    bold: state.bold,
    italic: state.italic,
  };
}

/**
 * Decode MTEXT/TEXT control content into paragraphs of runs.
 *
 * A non-string or empty input yields one empty paragraph, the same shape the
 * host produces for an empty string, so the view never has to special-case it.
 */
export function parseMtext(raw: unknown): MtextParse {
  const source = typeof raw === 'string' ? raw : '';
  const chars = Array.from(source);
  let pos = 0;
  let current = initialState();
  const pushed: RunState[] = [];
  const paragraphs: MtextRun[][] = [];
  let runs: MtextRun[] = [];
  let buffer = '';
  const issueCounts = new Map<string, number>();

  function note(code: string): void {
    issueCounts.set(code, (issueCounts.get(code) ?? 0) + 1);
  }

  function flushRun(): void {
    if (buffer.length === 0) return;
    const text = buffer;
    buffer = '';
    pushRun(makeRun(text, null, current));
  }

  function pushRun(run: MtextRun): void {
    if (run.stack === null) {
      const last = runs[runs.length - 1];
      if (last && last.stack === null && last.text.length > 0 && sameStyleRun(last, run)) {
        runs[runs.length - 1] = { ...last, text: last.text + run.text };
        return;
      }
    }
    runs.push(run);
  }

  /** Whether two runs share a style (their text does not participate). */
  function sameStyleRun(a: MtextRun, b: MtextRun): boolean {
    return (
      a.font === b.font &&
      a.bold === b.bold &&
      a.italic === b.italic &&
      a.widthFactor === b.widthFactor &&
      a.obliqueDeg === b.obliqueDeg &&
      a.lineAlign === b.lineAlign &&
      a.underline === b.underline &&
      a.overline === b.overline &&
      a.strike === b.strike &&
      colorKey(a.color) === colorKey(b.color) &&
      a.height.kind === b.height.kind &&
      (a.height.kind === 'inherit' ||
        (a.height.kind === 'absolute' &&
          b.height.kind === 'absolute' &&
          a.height.value === b.height.value) ||
        (a.height.kind === 'relative' &&
          b.height.kind === 'relative' &&
          a.height.factor === b.height.factor))
    );
  }

  function emit(ch: string): void {
    buffer += ch;
  }

  function emitCodeLiterally(code: string): void {
    emit('\\');
    emit(code);
  }

  function paragraph(): void {
    flushRun();
    paragraphs.push(runs);
    runs = [];
  }

  /** Read a `;`-terminated value; `terminated` says whether the `;` was there. */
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
      note(MTEXT_ISSUE.malformedCode);
    } else {
      const magnitude = Math.abs(factor);
      if (relative) {
        if (current.heightAbs !== null) current.heightAbs *= magnitude;
        else current.heightMul *= magnitude;
      } else {
        current.heightAbs = magnitude;
      }
    }
    if (!terminated) note(MTEXT_ISSUE.malformedCode);
  }

  function applyWidth(value: string, terminated: boolean): void {
    const { number, relative } = splitRelative(value);
    const factor = parseDecimal(number);
    if (factor === null) {
      note(MTEXT_ISSUE.malformedCode);
    } else if (relative) {
      current.widthFactor *= Math.abs(factor);
    } else {
      current.widthFactor = Math.abs(factor);
    }
    if (!terminated) note(MTEXT_ISSUE.malformedCode);
  }

  function applyOblique(value: string, terminated: boolean): void {
    const angle = parseDecimal(value);
    if (angle === null) note(MTEXT_ISSUE.malformedCode);
    // Signed on purpose: a negative angle leans left.
    else current.obliqueDeg = angle;
    if (!terminated) note(MTEXT_ISSUE.malformedCode);
  }

  function applyAlign(value: string, terminated: boolean): void {
    const trimmed = value.trim();
    if (!INTEGER.test(trimmed) || !(Number(trimmed) >= 0 && Number(trimmed) <= 2)) {
      note(MTEXT_ISSUE.malformedCode);
    } else {
      current.lineAlign = Number(trimmed);
    }
    // The host parses `\A` and then reports that it does not apply it.
    note(MTEXT_ISSUE.lineAlignmentNotApplied);
    if (!terminated) note(MTEXT_ISSUE.malformedCode);
  }

  function applyFont(value: string, shapeSelection: boolean, terminated: boolean): void {
    let spec = value.trim();
    // `\FN{name}.shx;` selects a compiled shape font.
    if (shapeSelection && spec.startsWith('N')) spec = spec.slice(1);
    const parts = spec.split(/[|,]/);
    const name = (parts[0] ?? '').trim();
    if (name.length > 0) current.font = name;
    // Declared style flags; the family name is all the host applies.
    for (const flag of parts.slice(1)) {
      const trimmed = flag.trim();
      if (trimmed === 'b1') current.bold = true;
      else if (trimmed === 'b0') current.bold = false;
      else if (trimmed === 'i1') current.italic = true;
      else if (trimmed === 'i0') current.italic = false;
    }
    if (!terminated) note(MTEXT_ISSUE.malformedCode);
  }

  function applyAci(value: string, terminated: boolean): void {
    const trimmed = value.trim();
    const index = INTEGER.test(trimmed) ? Number(trimmed) : NaN;
    if (Number.isInteger(index) && index >= 0 && index <= 256) {
      current.color = { kind: 'aci', index };
    } else {
      note(MTEXT_ISSUE.malformedCode);
    }
    if (!terminated) note(MTEXT_ISSUE.malformedCode);
  }

  /** Consume an optional second numeric field of `\C1;2;` (unused here). */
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
      note(MTEXT_ISSUE.malformedCode);
    } else {
      // MTEXT true colour is byte-reversed: the low byte is red.
      current.color = {
        kind: 'rgb',
        red: packed & 0xff,
        green: (packed >> 8) & 0xff,
        blue: (packed >> 16) & 0xff,
      };
    }
    if (!terminated) note(MTEXT_ISSUE.malformedCode);
  }

  function applyFraction(value: string, terminated: boolean): void {
    const stack = splitFraction(value);
    if (stack) {
      runs.push(makeRun('', stack, current));
      note(MTEXT_ISSUE.stackedFractionFlat);
    } else {
      note(MTEXT_ISSUE.malformedCode);
      buffer += value;
    }
    if (!terminated) note(MTEXT_ISSUE.malformedCode);
  }

  function unicodeEscape(): void {
    // `pos` sits on the '+' that follows `\U`.
    pos += 1;
    const start = pos;
    while (pos < chars.length && /[0-9A-Fa-f]/.test(chars[pos])) pos += 1;
    const hex = chars.slice(start, pos).join('');
    const code = hex.length > 0 ? Number.parseInt(hex, 16) : NaN;
    const valid =
      Number.isFinite(code) &&
      code >= 0 &&
      code <= 0x10ffff &&
      !(code >= 0xd800 && code <= 0xdfff);
    if (valid) emit(String.fromCodePoint(code));
    else note(MTEXT_ISSUE.malformedCode);
  }

  /** `\p`: bare `\p`/`\p;` is a paragraph break; `\p…;` holds properties. */
  function paragraphCode(): void {
    const next = chars[pos];
    if (next === undefined || next === ';') {
      if (next === ';') pos += 1;
      paragraph();
      return;
    }
    const { terminated } = readValue();
    note(MTEXT_ISSUE.paragraphProperties);
    if (!terminated) note(MTEXT_ISSUE.malformedCode);
  }

  function caret(): void {
    const next = chars[pos + 1];
    if (next === 'I') {
      pos += 2;
      for (let step = 0; step < TAB_STEP; step += 1) emit(' ');
      return;
    }
    if (next === 'J') {
      pos += 2;
      paragraph();
      return;
    }
    if (next === 'M') {
      pos += 2;
      return;
    }
    pos += 1;
    emit('^');
  }

  /** `%%d`/`%%p`/`%%c`, `%%%%`, `%%<digits>` and unknown `%%x`. */
  function specialChar(): void {
    const first = pos;
    if (chars[first + 1] !== '%') {
      pos = first + 1;
      emit('%');
      return;
    }
    const codeIndex = first + 2;
    if (chars[codeIndex] === '%' && chars[codeIndex + 1] === '%') {
      pos = codeIndex + 2;
      emit('%');
      return;
    }
    const code = chars[codeIndex];
    if (code !== undefined) {
      const lower = code.toLowerCase();
      if (lower === 'd') {
        pos = codeIndex + 1;
        emit('\u00b0');
        return;
      }
      if (lower === 'p') {
        pos = codeIndex + 1;
        emit('\u00b1');
        return;
      }
      if (lower === 'c') {
        pos = codeIndex + 1;
        emit('\u2300');
        return;
      }
      if (/[0-9]/.test(code)) {
        let end = codeIndex;
        while (end < chars.length && /[0-9]/.test(chars[end])) end += 1;
        const point = Number.parseInt(chars.slice(codeIndex, end).join(''), 10);
        if (Number.isFinite(point) && point <= 0x10ffff) {
          pos = end;
          emit(String.fromCodePoint(point));
          return;
        }
      }
    }
    // Unknown `%%x`: both percent signs stay literal, the code falls through.
    pos = first + 2;
    emit('%%');
  }

  function parseCode(): void {
    const next = pos + 1;
    if (next >= chars.length) {
      note(MTEXT_ISSUE.malformedCode);
      pos += 1;
      emit('\\');
      return;
    }
    const code = chars[next];
    pos = next + 1;
    switch (code) {
      case '\\':
      case '{':
      case '}':
      case ';':
        emit(code);
        return;
      case '~':
        emit('\u00a0');
        return;
      case 'P':
        paragraph();
        return;
      case 'p':
        paragraphCode();
        return;
      case 'N':
        note(MTEXT_ISSUE.columnBreak);
        paragraph();
        return;
      case 'X':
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
        applyFraction(value, terminated);
        return;
      }
      case 'T': {
        const { terminated } = readValue();
        note(MTEXT_ISSUE.trackingNotApplied);
        if (!terminated) note(MTEXT_ISSUE.malformedCode);
        return;
      }
      case 'B': {
        readValue();
        note(MTEXT_ISSUE.backgroundMask);
        return;
      }
      case 'b': {
        const { value, terminated } = readValue();
        const trimmed = value.trim();
        if (trimmed === '1') current.strike = true;
        else if (trimmed === '0') current.strike = false;
        else note(MTEXT_ISSUE.malformedCode);
        if (!terminated) note(MTEXT_ISSUE.malformedCode);
        return;
      }
      case 'U':
        if (chars[pos] === '+') {
          unicodeEscape();
          return;
        }
        emitCodeLiterally(code);
        note(MTEXT_ISSUE.unknownCode);
        return;
      default:
        emitCodeLiterally(code);
        note(MTEXT_ISSUE.unknownCode);
    }
  }

  while (pos < chars.length) {
    const ch = chars[pos];
    if (ch === '\\') {
      flushRun();
      parseCode();
    } else if (ch === '{') {
      pushed.push({ ...current });
      pos += 1;
    } else if (ch === '}') {
      flushRun();
      const previous = pushed.pop();
      if (previous) current = previous;
      pos += 1;
    } else if (ch === '\n') {
      pos += 1;
      paragraph();
    } else if (ch === '%') {
      specialChar();
    } else if (ch === '^') {
      caret();
    } else if (ch.codePointAt(0)! < 0x20) {
      // Any other control character reads as a space, like the host.
      pos += 1;
      emit(' ');
    } else {
      pos += 1;
      emit(ch);
    }
  }
  flushRun();
  // The host always terminates the current paragraph, even when it is empty.
  paragraphs.push(runs);

  const issues: MtextIssue[] = [];
  for (const [code, count] of issueCounts) issues.push({ code, count });
  return { paragraphs: paragraphs.map(line => ({ runs: line })), issues };
}

/** The text a run draws: its literal text, or `num<sep>den` for a stack. */
export function mtextRunText(run: MtextRun): string {
  if (!run.stack) return run.text;
  return `${run.stack.numerator}${run.stack.separator}${run.stack.denominator}`;
}

/**
 * The plain text the markup draws, paragraphs joined with `\n`.
 *
 * This is the same projection the host's `mtext_projection` produces, without
 * its per-character byte ranges (this client has no editing feature that needs
 * them yet). A trailing `\P` therefore leaves no empty last line.
 */
export function mtextPlainText(raw: unknown): string {
  const { paragraphs } = parseMtext(raw);
  return paragraphs.map(line => line.runs.map(mtextRunText).join('')).join('\n');
}
