// The selection-driven formatting state behind `TextEditDialog`.
//
// `text-format-edit.ts` owns the reversible model and writer; `text-format-map.ts`
// owns raw/plain offset translation. This module joins them for the dialog:
//
//   * given a draft, a view (`raw` markup or `plain` text), the selection on
//     that surface and the chosen colour (ACI or true colour), report whether
//     the Bold / Italic / Underline / Overline / Strike / Color buttons and
//     the Clear character/paragraph/all menu are live, and whether each
//     character attribute is on, off or mixed;
//   * apply one formatting change to that selection, returning the new raw
//     markup (plain text unchanged) plus where the selection goes back;
//   * map the shared colour chooser's wire spelling (`aci:N` / `#rrggbb`) to
//     and from the model's colour type;
//
// No selection means no formatting: the buttons stay disabled with an explicit
// "typing-state pending" hint rather than formatting a guessed caret span.
// Single-line text (TEXT) has no MTEXT formatting surface here and stays
// disabled. Malformed markup is refused by name. A range that starts or ends
// inside a control code, escape, stack, opaque token or surrogate pair is
// refused by the map, never expanded or shrunk. The resulting raw markup is
// still bounded by the dialog's 1024-character limit; a format that would
// exceed it is refused without touching the draft. Clear has three scopes:
// characters (the six attributes bold, italic, underline, overline, strike,
// color), paragraph (supported `\p...;` codes in the paragraphs the selection
// touches; unsupported codes stay opaque) and all (both). Font family,
// metrics, line alignment and the plain text/breaks are left alone by all
// three scopes.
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
import { clearMtextAllFormatting, clearMtextParagraphFormatting } from './text-format-paragraph.ts';
import { plainSelectionToRaw, rawSelectionToPlain, scanMtextSource } from './text-format-map.ts';
import type { MtextMapReason, MtextSourceMap } from './text-format-map.ts';
import type { MtextColor } from './text-format.ts';
import { textLength } from '../tools/text.ts';
import { MTEXT_COLOR_SYMBOLS, OFF_STATES, TEXT_FORMAT_DIALOG_KEYS, colorKey, colorState, editReasonToFailure, flagState, hexPair, mapReasonToFailure, mtextColorFromWire, mtextColorPayload, mtextColorWire, mtextFormatAciIndex, mtextFormatFailureHint, mtextFormatSelectionState, normalizeColorChoice, resolveTarget, restoreMtextSelection, safeRestore } from "./keys-target.ts";
import type { MtextFormatApplyOptions, MtextFormatApplyOutcome, MtextFormatButtonState, MtextFormatButtonStates, MtextFormatFailure, MtextFormatSelectionChange, MtextFormatSelectionRestore, MtextFormatSelectionState, MtextFormatTargetView, SelectionTarget, TargetResult } from "./keys-target.ts";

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
  change: MtextFormatSelectionChange,
  options: MtextFormatApplyOptions = {},
): MtextFormatApplyOutcome {
  const source = typeof draft === 'string' ? draft : '';
  const resolved = resolveTarget(source, multiline, view, selectionStart, selectionEnd);
  if (!resolved.ok) {
    const hint = mtextFormatFailureHint(resolved.reason);
    return { ok: false, reason: resolved.reason, hintKey: hint.hintKey };
  }
  const { target } = resolved;
  const edited =
    change.kind === 'clear-paragraph'
      ? clearMtextParagraphFormatting(target.doc, target.plainRange)
      : change.kind === 'clear-all'
        ? clearMtextAllFormatting(target.doc, target.plainRange)
        : applyMtextFormat(target.doc, target.plainRange, change);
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
export { MTEXT_COLOR_SYMBOLS, TEXT_FORMAT_DIALOG_KEYS, mtextColorFromWire, mtextColorPayload, mtextColorWire, mtextFormatAciIndex, mtextFormatFailureHint, mtextFormatSelectionState, restoreMtextSelection } from "./keys-target.ts";
export type { MtextFormatApplyOptions, MtextFormatApplyOutcome, MtextFormatButtonState, MtextFormatButtonStates, MtextFormatFailure, MtextFormatSelectionChange, MtextFormatSelectionRestore, MtextFormatSelectionState, MtextFormatTargetView } from "./keys-target.ts";
