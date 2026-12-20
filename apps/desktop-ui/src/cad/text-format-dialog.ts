// The selection-driven formatting state behind `TextEditDialog`.
//
// `text-format-edit.ts` owns the reversible model and writer; `text-format-map.ts`
// owns raw/plain offset translation. This module joins them for the dialog:
//
//   * given a draft, a view (`raw` markup or `plain` text), the selection on
//     that surface and the chosen ACI index, report whether the Bold / Italic /
//     Underline / Color / Clear buttons are live, and whether each attribute is
//     on, off or mixed across the selection;
//   * apply one formatting change to that selection, returning the new raw
//     markup (plain text unchanged) plus where the selection goes back.
//
// No selection means no formatting: the buttons stay disabled with an explicit
// "typing-state pending" hint rather than formatting a guessed caret span.
// Single-line text (TEXT) has no MTEXT formatting surface here and stays
// disabled. Malformed markup is refused by name. A range that starts or ends
// inside a control code, escape, stack, opaque token or surrogate pair is
// refused by the map, never expanded or shrunk. The resulting raw markup is
// still bounded by the dialog's 1024-character limit; a format that would
// exceed it is refused without touching the draft.
//
// Pure: no React, no host, no catalog text.
import { applyMtextFormat, mtextEditPlain, parseMtextEdit, serializeMtextEdit } from './text-format-edit.ts';
import type {
  MtextEditDocument,
  MtextEditRange,
  MtextEditReason,
  MtextFormatChange,
  MtextStackItem,
  MtextTextItem,
} from './text-format-edit.ts';
import { plainSelectionToRaw, rawSelectionToPlain, scanMtextSource } from './text-format-map.ts';
import type { MtextMapReason, MtextSourceMap } from './text-format-map.ts';
import type { MtextColor } from './text-format.ts';
import { textLength } from '../tools/text.ts';

/** Every catalog key the formatting toolbar renders. */
export const TEXT_FORMAT_DIALOG_KEYS = Object.freeze({
  group: 'dialog.textedit.format.group',
  bold: 'dialog.textedit.format.bold',
  italic: 'dialog.textedit.format.italic',
  underline: 'dialog.textedit.format.underline',
  color: 'dialog.textedit.format.color',
  aci: 'dialog.textedit.format.aci',
  aciLabel: 'dialog.textedit.format.aci_label',
  clear: 'dialog.textedit.format.clear',
  mixed: 'dialog.textedit.format.mixed',
  hintReady: 'dialog.textedit.format.hint_ready',
  blockSingleLine: 'dialog.textedit.format.block.single_line',
  blockMalformed: 'dialog.textedit.format.block.malformed',
  blockNoSelection: 'dialog.textedit.format.block.no_selection',
  blockSplitAtom: 'dialog.textedit.format.block.split_atom',
  blockSplitSurrogate: 'dialog.textedit.format.block.split_surrogate',
  blockNoMapping: 'dialog.textedit.format.block.no_mapping',
  blockNoText: 'dialog.textedit.format.block.no_text',
  blockInvalidColor: 'dialog.textedit.format.block.invalid_color',
  blockTooLong: 'dialog.textedit.format.block.too_long',
});

/** Which surface the selection came from. */
export type MtextFormatTargetView = 'raw' | 'plain';

/** Why formatting cannot run on the current state. */
export type MtextFormatFailure =
  | 'single_line'
  | 'malformed_markup'
  | 'no_selection'
  | 'range_out_of_bounds'
  | 'split_atom'
  | 'split_surrogate'
  | 'no_text_in_range'
  | 'no_mapping'
  | 'invalid_color'
  | 'too_long';

/** One attribute's state across the selection. */
export type MtextFormatButtonState = 'on' | 'off' | 'mixed';

export interface MtextFormatButtonStates {
  readonly bold: MtextFormatButtonState;
  readonly italic: MtextFormatButtonState;
  readonly underline: MtextFormatButtonState;
  readonly color: MtextFormatButtonState;
}

/** What the toolbar needs to know for the current draft and selection. */
export interface MtextFormatSelectionState {
  readonly ready: boolean;
  readonly reason: MtextFormatFailure | null;
  readonly hintKey: string;
  readonly hintParams?: Readonly<Record<string, string | number>>;
  readonly states: MtextFormatButtonStates;
  readonly plainRange: MtextEditRange | null;
  readonly rawRange: MtextEditRange | null;
}

/** Where the selection goes after a formatting edit. */
export interface MtextFormatSelectionRestore {
  readonly view: MtextFormatTargetView;
  readonly start: number;
  readonly end: number;
  /** `true` when the original range could not be mapped and was cleared. */
  readonly cleared: boolean;
}

/** The outcome of applying one formatting change to a selection. */
export type MtextFormatApplyOutcome =
  | {
      readonly ok: true;
      readonly raw: string;
      readonly changed: boolean;
      readonly selection: MtextFormatSelectionRestore;
    }
  | {
      readonly ok: false;
      readonly reason: MtextFormatFailure;
      readonly hintKey: string;
      readonly hintParams?: Readonly<Record<string, string | number>>;
    };

const OFF_STATES: MtextFormatButtonStates = Object.freeze({
  bold: 'off',
  italic: 'off',
  underline: 'off',
  color: 'off',
});

/** The catalog key for one failure reason, with its parameters if any. */
export function mtextFormatFailureHint(
  reason: MtextFormatFailure,
  max?: number,
): { hintKey: string; hintParams?: Readonly<Record<string, string | number>> } {
  switch (reason) {
    case 'single_line':
      return { hintKey: TEXT_FORMAT_DIALOG_KEYS.blockSingleLine };
    case 'malformed_markup':
      return { hintKey: TEXT_FORMAT_DIALOG_KEYS.blockMalformed };
    case 'no_selection':
      return { hintKey: TEXT_FORMAT_DIALOG_KEYS.blockNoSelection };
    case 'split_atom':
      return { hintKey: TEXT_FORMAT_DIALOG_KEYS.blockSplitAtom };
    case 'split_surrogate':
      return { hintKey: TEXT_FORMAT_DIALOG_KEYS.blockSplitSurrogate };
    case 'no_text_in_range':
      return { hintKey: TEXT_FORMAT_DIALOG_KEYS.blockNoText };
    case 'invalid_color':
      return { hintKey: TEXT_FORMAT_DIALOG_KEYS.blockInvalidColor };
    case 'too_long':
      return {
        hintKey: TEXT_FORMAT_DIALOG_KEYS.blockTooLong,
        hintParams: { max: typeof max === 'number' ? max : 0 },
      };
    case 'range_out_of_bounds':
    case 'no_mapping':
      return { hintKey: TEXT_FORMAT_DIALOG_KEYS.blockNoMapping };
  }
}

/** Parse the ACI index input; `null` when it is not an integer in 0..256. */
export function mtextFormatAciIndex(text: unknown): number | null {
  if (typeof text !== 'string') return null;
  const trimmed = text.trim();
  if (!/^\d+$/.test(trimmed)) return null;
  const value = Number(trimmed);
  return Number.isInteger(value) && value >= 0 && value <= 256 ? value : null;
}

function colorKey(color: MtextColor | null): string {
  if (!color) return '';
  return color.kind === 'aci'
    ? `aci:${color.index}`
    : `rgb:${color.red},${color.green},${color.blue}`;
}

function mapReasonToFailure(reason: MtextMapReason): MtextFormatFailure {
  return reason === 'empty_selection' ? 'no_selection' : reason;
}

function editReasonToFailure(reason: MtextEditReason): MtextFormatFailure {
  switch (reason) {
    case 'empty_selection':
      return 'no_selection';
    case 'malformed_markup':
      return 'malformed_markup';
    case 'range_out_of_bounds':
      return 'range_out_of_bounds';
    case 'split_atom':
      return 'split_atom';
    case 'no_text_in_range':
      return 'no_text_in_range';
    case 'invalid_color':
      return 'invalid_color';
  }
}

interface SelectionTarget {
  readonly doc: MtextEditDocument;
  readonly plainRange: MtextEditRange;
  readonly rawRange: MtextEditRange;
  readonly styled: readonly (MtextTextItem | MtextStackItem)[];
}

type TargetResult =
  | { readonly ok: true; readonly target: SelectionTarget }
  | { readonly ok: false; readonly reason: MtextFormatFailure };

/** Validate the selection and resolve both surfaces' ranges and styled items. */
function resolveTarget(
  draft: string,
  multiline: boolean,
  view: MtextFormatTargetView,
  selectionStart: unknown,
  selectionEnd: unknown,
): TargetResult {
  if (multiline !== true) return { ok: false, reason: 'single_line' };
  const map = scanMtextSource(draft);
  const parsed = parseMtextEdit(draft);
  if (map.malformed || !parsed.ok) return { ok: false, reason: 'malformed_markup' };
  if (
    typeof selectionStart !== 'number' ||
    typeof selectionEnd !== 'number' ||
    !Number.isInteger(selectionStart) ||
    !Number.isInteger(selectionEnd) ||
    selectionStart === selectionEnd
  ) {
    return { ok: false, reason: 'no_selection' };
  }
  let plainRange: MtextEditRange;
  let rawRange: MtextEditRange;
  if (view === 'raw') {
    const mapped = rawSelectionToPlain(map, selectionStart, selectionEnd);
    if (!mapped.ok) return { ok: false, reason: mapReasonToFailure(mapped.reason) };
    rawRange = { start: selectionStart, end: selectionEnd };
    plainRange = { start: mapped.start, end: mapped.end };
  } else {
    const mapped = plainSelectionToRaw(map, selectionStart, selectionEnd);
    if (!mapped.ok) return { ok: false, reason: mapReasonToFailure(mapped.reason) };
    plainRange = { start: selectionStart, end: selectionEnd };
    rawRange = { start: mapped.start, end: mapped.end };
  }

  const styled: (MtextTextItem | MtextStackItem)[] = [];
  let pos = 0;
  for (const item of parsed.doc.items) {
    if (item.kind === 'opaque') continue;
    const length = item.kind === 'break' ? 1 : item.text.length;
    const start = pos;
    const end = pos + length;
    pos = end;
    if (end <= plainRange.start || start >= plainRange.end) continue;
    if (item.kind === 'text' || item.kind === 'stack') {
      if (start < plainRange.start || end > plainRange.end) {
        return { ok: false, reason: 'split_atom' };
      }
      styled.push(item);
    }
  }
  if (styled.length === 0) return { ok: false, reason: 'no_text_in_range' };
  return { ok: true, target: { doc: parsed.doc, plainRange, rawRange, styled } };
}

function flagState(
  styled: readonly (MtextTextItem | MtextStackItem)[],
  attr: 'bold' | 'italic' | 'underline',
): MtextFormatButtonState {
  if (styled.every(item => item.style[attr])) return 'on';
  if (styled.some(item => item.style[attr])) return 'mixed';
  return 'off';
}

function colorState(
  styled: readonly (MtextTextItem | MtextStackItem)[],
  aci: number | null,
): MtextFormatButtonState {
  const keys = new Set(styled.map(item => colorKey(item.style.color)));
  if (keys.size > 1) return 'mixed';
  const only = styled[0].style.color;
  if (aci === null || only === null) return 'off';
  return only.kind === 'aci' && only.index === aci ? 'on' : 'off';
}

/**
 * The toolbar state for one draft/selection/ACI triple.
 *
 * A blocked state carries the stable hint key that the dialog shows next to
 * the disabled buttons; a ready state reports per-attribute on/off/mixed.
 */
export function mtextFormatSelectionState(
  draft: unknown,
  multiline: boolean,
  view: MtextFormatTargetView,
  selectionStart: unknown,
  selectionEnd: unknown,
  aci: number | null,
): MtextFormatSelectionState {
  const source = typeof draft === 'string' ? draft : '';
  const resolved = resolveTarget(source, multiline, view, selectionStart, selectionEnd);
  if (!resolved.ok) {
    const hint = mtextFormatFailureHint(resolved.reason);
    return {
      ready: false,
      reason: resolved.reason,
      hintKey: hint.hintKey,
      ...(hint.hintParams ? { hintParams: hint.hintParams } : {}),
      states: OFF_STATES,
      plainRange: null,
      rawRange: null,
    };
  }
  const { target } = resolved;
  const states: MtextFormatButtonStates = Object.freeze({
    bold: flagState(target.styled, 'bold'),
    italic: flagState(target.styled, 'italic'),
    underline: flagState(target.styled, 'underline'),
    color: colorState(target.styled, aci),
  });
  return {
    ready: true,
    reason: null,
    hintKey: TEXT_FORMAT_DIALOG_KEYS.hintReady,
    states,
    plainRange: target.plainRange,
    rawRange: target.rawRange,
  };
}

function safeRestore(newMap: MtextSourceMap, view: MtextFormatTargetView, newRaw: string): MtextFormatSelectionRestore {
  const end = view === 'plain' ? newMap.plain.length : newRaw.length;
  return { view, start: end, end, cleared: true };
}

/**
 * Put a plain range back onto the surface a formatting edit was made from.
 *
 * The plain range is mapped through the new raw markup. When that mapping
 * fails (malformed new markup or a range with no surviving tokens), the
 * selection is cleared and a caret is placed at a safe end boundary; no stale
 * or guessed selection is ever returned.
 */
export function restoreMtextSelection(
  raw: unknown,
  view: MtextFormatTargetView,
  plainStart: number,
  plainEnd: number,
): MtextFormatSelectionRestore {
  const source = typeof raw === 'string' ? raw : '';
  const newMap = scanMtextSource(source);
  if (newMap.malformed) return safeRestore(newMap, view, source);
  const mapped = plainSelectionToRaw(newMap, plainStart, plainEnd);
  if (!mapped.ok) return safeRestore(newMap, view, source);
  if (view === 'plain') {
    return { view, start: plainStart, end: plainEnd, cleared: false };
  }
  return { view, start: mapped.start, end: mapped.end, cleared: false };
}

/** The options one formatting apply takes. */
export interface MtextFormatApplyOptions {
  /** The dialog's bound on the raw draft (Unicode scalar values). */
  readonly limit?: number;
}

/**
 * Apply one formatting change to the current selection.
 *
 * On success the new raw markup preserves the plain text (checked before it is
 * returned) and the selection is restored in the caller's view. Refusals leave
 * the draft untouched and name the reason; a format that would exceed
 * `limit` is refused with `too_long`.
 */
export function applyMtextFormatAtSelection(
  draft: unknown,
  multiline: boolean,
  view: MtextFormatTargetView,
  selectionStart: unknown,
  selectionEnd: unknown,
  change: MtextFormatChange,
  options: MtextFormatApplyOptions = {},
): MtextFormatApplyOutcome {
  const source = typeof draft === 'string' ? draft : '';
  const resolved = resolveTarget(source, multiline, view, selectionStart, selectionEnd);
  if (!resolved.ok) {
    const hint = mtextFormatFailureHint(resolved.reason);
    return { ok: false, reason: resolved.reason, hintKey: hint.hintKey };
  }
  const { target } = resolved;
  const edited = applyMtextFormat(target.doc, target.plainRange, change);
  if (!edited.ok) {
    const reason = editReasonToFailure(edited.reason);
    const hint = mtextFormatFailureHint(reason);
    return { ok: false, reason, hintKey: hint.hintKey };
  }
  if (!edited.changed) {
    return {
      ok: true,
      raw: source,
      changed: false,
      selection: {
        view,
        start: selectionStart as number,
        end: selectionEnd as number,
        cleared: false,
      },
    };
  }
  const newRaw = serializeMtextEdit(edited.doc);
  if (mtextEditPlain(edited.doc) !== mtextEditPlain(target.doc)) {
    const hint = mtextFormatFailureHint('no_mapping');
    return { ok: false, reason: 'no_mapping', hintKey: hint.hintKey };
  }
  const limit = options.limit;
  if (typeof limit === 'number' && textLength(newRaw) > limit) {
    const hint = mtextFormatFailureHint('too_long', limit);
    return {
      ok: false,
      reason: 'too_long',
      hintKey: hint.hintKey,
      ...(hint.hintParams ? { hintParams: hint.hintParams } : {}),
    };
  }
  return {
    ok: true,
    raw: newRaw,
    changed: true,
    selection: restoreMtextSelection(newRaw, view, target.plainRange.start, target.plainRange.end),
  };
}
