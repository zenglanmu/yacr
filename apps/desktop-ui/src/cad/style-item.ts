// Split out of `text-format-edit.ts` (piece 2) to keep both files within the 500-line gate.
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
export { DECIMAL, INTEGER, colorKey, heightOf, initialState, parseDecimal, sameColor, sameEditStyle, sameHeight, splitFraction, splitRelative, styleOf };
export type { EditState, ScanResult };
