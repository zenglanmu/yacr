// Paragraph formatting for the reversible MTEXT model.
//
// `text-format-edit.ts` carries every `\p...;` code as an opaque, zero-width
// token: it preserves the exact source spelling so edits never rewrite what
// the host ignores. This module adds the missing paragraph half of Clear
// without changing that model:
//
//   * parse the supported official paragraph-property payloads into a
//     structured value (alignment `q`, first-line indent `i`, left/right
//     indent `l`/`r`, spacing before/after `b`/`a`, line spacing `s*`/`se`/
//     `sm`/`sa`, tab stops `t...`/`tz`, and the optional leading `x` control
//     prefix used by list paragraphs such as `\pxi-3,l3,t3;`);
//   * a `\p...;` payload with an unknown sub-code, a bad number or unexpected
//     text is **unsupported**: it stays opaque and is never removed or
//     rewritten (the parser never guesses a meaning for it);
//   * Clear Paragraph Formatting removes supported `\p...;` tokens in the
//     paragraphs touched by the selection, keeping character formatting,
//     text and paragraph breaks untouched;
//   * Clear All Formatting runs the existing six-attribute character clear
//     and the paragraph clear together; font family, height, width factor,
//     oblique angle and line alignment are still not editable here and stay.
//
// A bare `\p`/`\p;` is a paragraph break (owned by `text-format-edit.ts`), not
// a formatting code. Pure: no React, no host, no catalog text.
import { applyMtextFormat, mtextEditPlain } from './text-format-edit.ts';
import type {
  MtextEditDocument,
  MtextEditItem,
  MtextEditRange,
  MtextEditReason,
  MtextEditResult,
} from './text-format-edit.ts';

/** Paragraph alignment named by a `q` sub-code. */
export type MtextParagraphAlignment = 'left' | 'right' | 'center' | 'justified' | 'distributed';

/** One tab stop named by a `t` sub-code (`c`/`r`/`d` prefixes, default left). */
export interface MtextParagraphTabStop {
  readonly position: number;
  readonly align: 'left' | 'center' | 'right' | 'decimal';
}

/** Line spacing named by an `s*`/`se`/`sm`/`sa` sub-code. */
export type MtextParagraphLineSpacing =
  | { readonly kind: 'default' }
  | { readonly kind: 'exact'; readonly value: number }
  | { readonly kind: 'atLeast'; readonly value: number }
  | { readonly kind: 'multiple'; readonly value: number };

/** The structured values a supported `\p...;` payload declares. */
export interface MtextParagraphProperties {
  readonly alignment: MtextParagraphAlignment | null;
  readonly firstLineIndent: number | null;
  readonly leftIndent: number | null;
  readonly rightIndent: number | null;
  readonly spacingBefore: number | null;
  readonly spacingAfter: number | null;
  readonly lineSpacing: MtextParagraphLineSpacing | null;
  /** `null` when the code declares no tab stops; `[]` when `tz` clears them. */
  readonly tabStops: readonly MtextParagraphTabStop[] | null;
  /** `true` for the leading `x` list-paragraph prefix (e.g. `\pxi-3;`). */
  readonly listPrefix: boolean;
}

/** What one token is, for paragraph-clear purposes. */
export type MtextParagraphCodeParse =
  | { readonly kind: 'properties'; readonly properties: MtextParagraphProperties }
  | { readonly kind: 'unsupported' }
  | { readonly kind: 'not_properties' };

const NUMBER = /^[+-]?(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?$/;
const ALIGNMENTS: Readonly<Record<string, MtextParagraphAlignment>> = Object.freeze({
  l: 'left',
  r: 'right',
  c: 'center',
  j: 'justified',
  d: 'distributed',
});

function parseNumber(text: string): number | null {
  if (!NUMBER.test(text)) return null;
  const value = Number(text);
  return Number.isFinite(value) ? value : null;
}

function emptyProperties(listPrefix: boolean): {
  alignment: MtextParagraphAlignment | null;
  firstLineIndent: number | null;
  leftIndent: number | null;
  rightIndent: number | null;
  spacingBefore: number | null;
  spacingAfter: number | null;
  lineSpacing: MtextParagraphLineSpacing | null;
  tabStops: MtextParagraphTabStop[] | null;
  listPrefix: boolean;
} {
  return {
    alignment: null,
    firstLineIndent: null,
    leftIndent: null,
    rightIndent: null,
    spacingBefore: null,
    spacingAfter: null,
    lineSpacing: null,
    tabStops: null,
    listPrefix,
  };
}

/** Parse one tab stop (`10`, `c2`, `r4`, `d.5`); `null` when it is not one. */
function parseTabStop(segment: string): MtextParagraphTabStop | null {
  let rest = segment;
  let align: MtextParagraphTabStop['align'] = 'left';
  const prefix = rest[0];
  if (prefix === 'c' || prefix === 'C') {
    align = 'center';
    rest = rest.slice(1);
  } else if (prefix === 'r' || prefix === 'R') {
    align = 'right';
    rest = rest.slice(1);
  } else if (prefix === 'd' || prefix === 'D') {
    align = 'decimal';
    rest = rest.slice(1);
    if (rest.startsWith('.') || rest.startsWith(',')) rest = rest.slice(1);
  }
  if (rest.length === 0) return null;
  const position = parseNumber(rest);
  return position === null ? null : { position, align };
}

/**
 * Parse one token as an official paragraph-property code.
 *
 * `not_properties` means the token is not a `\p...;` property payload (it may
 * be a break or another opaque code). `unsupported` means it looks like one
 * but uses a sub-code/value this build does not understand; such a token is
 * left opaque and never guessed at.
 */
export function parseMtextParagraphCode(raw: unknown): MtextParagraphCodeParse {
  if (typeof raw !== 'string') return { kind: 'not_properties' };
  if (!raw.startsWith('\\p') || !raw.endsWith(';')) return { kind: 'not_properties' };
  const payload = raw.slice(2, -1);
  if (payload.length === 0) return { kind: 'not_properties' };
  const segments = payload.split(',');
  if (segments.some(segment => segment.length === 0 || /\s/.test(segment))) {
    return { kind: 'unsupported' };
  }
  const props = emptyProperties(false);
  let needsTab = false;
  let parsedAnything = false;
  for (let index = 0; index < segments.length; index += 1) {
    let segment = segments[index];
    if (index === 0 && segment.startsWith('x')) {
      if (segment.length === 1) return { kind: 'unsupported' };
      props.listPrefix = true;
      parsedAnything = true;
      segment = segment.slice(1);
    }
    if (needsTab && /^[0-9.+-]/.test(segment)) {
      const stop = parseTabStop(segment);
      if (stop === null) return { kind: 'unsupported' };
      (props.tabStops ??= []).push(stop);
      parsedAnything = true;
      continue;
    }
    needsTab = false;
    const head = segment[0];
    const rest = segment.slice(1);
    if (head === 'q') {
      const alignment = ALIGNMENTS[rest];
      if (rest.length !== 1 || alignment === undefined) return { kind: 'unsupported' };
      props.alignment = alignment;
      parsedAnything = true;
    } else if (head === 'i' || head === 'l' || head === 'r' || head === 'b' || head === 'a') {
      const value = parseNumber(rest);
      if (value === null) return { kind: 'unsupported' };
      if (head === 'i') props.firstLineIndent = value;
      else if (head === 'l') props.leftIndent = value;
      else if (head === 'r') props.rightIndent = value;
      else if (head === 'b') props.spacingBefore = value;
      else props.spacingAfter = value;
      parsedAnything = true;
    } else if (head === 's') {
      if (rest === '*') {
        props.lineSpacing = { kind: 'default' };
        parsedAnything = true;
      } else if (rest.startsWith('e') || rest.startsWith('m') || rest.startsWith('a')) {
        const value = parseNumber(rest.slice(1));
        if (value === null) return { kind: 'unsupported' };
        props.lineSpacing =
          rest[0] === 'e'
            ? { kind: 'exact', value }
            : rest[0] === 'm'
              ? { kind: 'multiple', value }
              : { kind: 'atLeast', value };
        parsedAnything = true;
      } else {
        return { kind: 'unsupported' };
      }
    } else if (head === 't') {
      if (rest === 'z') {
        props.tabStops = [];
        parsedAnything = true;
      } else {
        const stop = parseTabStop(rest);
        if (stop === null) return { kind: 'unsupported' };
        (props.tabStops ??= []).push(stop);
        parsedAnything = true;
        needsTab = true;
      }
    } else {
      return { kind: 'unsupported' };
    }
  }
  if (!parsedAnything) return { kind: 'unsupported' };
  return { kind: 'properties', properties: props };
}

/** Validate a plain-text range; mirrors `text-format-edit.ts`'s rules. */
function rangeReason(doc: MtextEditDocument, range: MtextEditRange): MtextEditReason | null {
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

/** `true` for a supported paragraph-format token; unsupported ones stay opaque. */
function isParagraphFormatToken(item: MtextEditItem): boolean {
  return item.kind === 'opaque' && parseMtextParagraphCode(item.raw).kind === 'properties';
}

/**
 * Remove supported paragraph-format codes from the paragraphs the selection
 * touches.
 *
 * A `\p...;` token belongs to the paragraph its stream position is in (after
 * the previous break, before the next). A selection clears that paragraph's
 * formatting whether or not the token itself falls inside the selected plain
 * characters, which is what paragraph-level clearing means. Only supported
 * paragraph codes are removed; unknown/unsupported codes, character codes,
 * text and paragraph breaks stay untouched.
 */
export function clearMtextParagraphFormatting(
  doc: MtextEditDocument,
  range: MtextEditRange,
): MtextEditResult {
  const invalid = rangeReason(doc, range);
  if (invalid) return { ok: false, reason: invalid, doc };

  const touched = new Set<number>();
  const tokenParagraphs: number[] = [];
  let paragraph = 0;
  let pos = 0;
  let hasText = false;
  for (let index = 0; index < doc.items.length; index += 1) {
    const item = doc.items[index];
    if (item.kind === 'opaque') {
      tokenParagraphs[index] = paragraph;
      continue;
    }
    const length = item.kind === 'break' ? 1 : item.text.length;
    const start = pos;
    const end = pos + length;
    pos = end;
    if (end > range.start && start < range.end) {
      touched.add(paragraph);
      if (item.kind === 'text' || item.kind === 'stack') hasText = true;
    }
    if (item.kind === 'break') paragraph += 1;
  }
  if (!hasText) return { ok: false, reason: 'no_text_in_range', doc };

  let changed = false;
  const items: MtextEditItem[] = [];
  for (let index = 0; index < doc.items.length; index += 1) {
    const item = doc.items[index];
    if (
      isParagraphFormatToken(item) &&
      touched.has(tokenParagraphs[index] ?? -1)
    ) {
      changed = true;
      continue;
    }
    items.push(item);
  }
  if (!changed) return { ok: true, doc, changed: false };
  return { ok: true, changed: true, doc: { kind: 'mtext-edit', items } };
}

/**
 * Clear all formatting this dialog can edit: the six character attributes on
 * the selected characters and the supported paragraph codes in the touched
 * paragraphs. Font family, height, width factor, oblique angle and line
 * alignment are not editable here and stay, as does all text and breaks.
 */
export function clearMtextAllFormatting(
  doc: MtextEditDocument,
  range: MtextEditRange,
): MtextEditResult {
  const characters = applyMtextFormat(doc, range, { kind: 'clear' });
  if (!characters.ok) return characters;
  const paragraphs = clearMtextParagraphFormatting(characters.doc, range);
  if (!paragraphs.ok) return paragraphs;
  if (!characters.changed && !paragraphs.changed) return { ok: true, doc, changed: false };
  return { ok: true, doc: paragraphs.doc, changed: true };
}
