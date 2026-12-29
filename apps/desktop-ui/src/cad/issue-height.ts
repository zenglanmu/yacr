// Split out of `text-format.ts` (piece 2) to keep both files within the 500-line gate.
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
export { DECIMAL, INTEGER, TAB_STEP, colorKey, heightOf, initialState, makeRun, parseDecimal, sameStyle, splitFraction, splitRelative };
export type { RunState };
