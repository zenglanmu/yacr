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
import { DECIMAL, INTEGER, colorKey, heightOf, initialState, parseDecimal, sameColor, sameEditStyle, sameHeight, splitFraction, splitRelative, styleOf } from "./style-item.ts";
import type { EditState, MtextBreakItem, MtextEditDocument, MtextEditItem, MtextEditParseResult, MtextEditRange, MtextEditReason, MtextEditResult, MtextEditStyle, MtextFormatChange, MtextOpaqueItem, MtextStackItem, MtextTextItem, ScanResult } from "./style-item.ts";
import { mtextEditFullRange, mtextEditPlain, mtextEditSelectionRange, needsBoundary, normalizedRaw, numberText, parseMtextEdit, scan } from "./parse-plain.ts";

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
export type { MtextBreakItem, MtextEditDocument, MtextEditItem, MtextEditParseResult, MtextEditRange, MtextEditReason, MtextEditResult, MtextEditStyle, MtextFormatChange, MtextOpaqueItem, MtextStackItem, MtextTextItem } from "./style-item.ts";
export { mtextEditFullRange, mtextEditPlain, mtextEditSelectionRange, parseMtextEdit } from "./parse-plain.ts";
