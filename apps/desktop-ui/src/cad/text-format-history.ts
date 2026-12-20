// Session-local undo/redo for the text-edit dialog's draft.
//
// Formatting and typing both rewrite the single raw draft string, so one
// history over that string covers content and formatting together. This is
// purely local: nothing here calls the host or the drawing's undo stack, and
// closing the dialog discards it. Pure: no React, no host, no catalog copy.
//
// Coalescing: consecutive typing edits inside MTEXT_HISTORY_MERGE_MS collapse
// into one undo step; an IME composition burst collapses into one step however
// long it takes; a formatting change is always its own step. The past is bounded
// to MTEXT_HISTORY_LIMIT entries and a new edit clears the redo future.

export type MtextHistoryKind = 'typing' | 'composition' | 'format';

/** How many undo steps the dialog keeps. */
export const MTEXT_HISTORY_LIMIT = 100;

/** Consecutive typing edits closer than this are one undo step. */
export const MTEXT_HISTORY_MERGE_MS = 1000;

/** One dialog's history: past versions, the current draft, and the redo future. */
export interface MtextDraftHistory {
  readonly past: readonly string[];
  readonly present: string;
  readonly future: readonly string[];
  readonly lastKind: MtextHistoryKind | null;
  readonly lastAt: number;
}

/** The outcome of one undo or redo: the new history and the draft to show. */
export interface MtextHistoryResult {
  readonly history: MtextDraftHistory;
  readonly raw: string;
  readonly changed: boolean;
}

/** The key facts a textarea keydown reports, including the native IME flag. */
export interface MtextHistoryKeyEvent {
  readonly key?: string;
  readonly ctrlKey?: boolean;
  readonly metaKey?: boolean;
  readonly shiftKey?: boolean;
  readonly altKey?: boolean;
  readonly isComposing?: boolean;
  readonly keyCode?: number;
  readonly nativeEvent?: {
    readonly isComposing?: boolean;
    readonly keyCode?: number;
  };
}

/** What one key press means for the dialog-local history. */
export type MtextHistoryKeyAction = 'undo' | 'redo' | 'none';

function isTextKind(kind: MtextHistoryKind | null): boolean {
  return kind === 'typing' || kind === 'composition';
}

function capPast(past: readonly string[], limit: number): readonly string[] {
  if (!Number.isInteger(limit) || limit <= 0) return [];
  return past.length > limit ? past.slice(past.length - limit) : past;
}

/** A fresh, empty history for one dialog open (the reset point). */
export function createMtextDraftHistory(initial: unknown): MtextDraftHistory {
  return {
    past: [],
    present: typeof initial === 'string' ? initial : '',
    future: [],
    lastKind: null,
    lastAt: 0,
  };
}

/** Drop every undo/redo step and keep `current` as the new baseline. */
export function resetMtextDraftHistory(current: unknown): MtextDraftHistory {
  return createMtextDraftHistory(current);
}

/**
 * Record one draft change.
 *
 * `kind` selects the coalescing rule: typing merges within the time window,
 * composition merges across a whole IME burst, and a format change always
 * starts its own step. An unchanged draft records nothing, and any new edit
 * clears the redo future.
 */
export function recordMtextDraftHistory(
  history: MtextDraftHistory,
  next: unknown,
  kind: MtextHistoryKind = 'typing',
  now: number = Date.now(),
  limit: number = MTEXT_HISTORY_LIMIT,
): MtextDraftHistory {
  if (typeof next !== 'string' || next === history.present) return history;
  const at = Number.isFinite(now) ? now : 0;
  const merge =
    isTextKind(history.lastKind) &&
    isTextKind(kind) &&
    ((kind === 'composition' && history.lastKind === 'composition') ||
      at - history.lastAt <= MTEXT_HISTORY_MERGE_MS);
  if (merge) {
    return { ...history, present: next, future: [], lastKind: kind, lastAt: at };
  }
  return {
    past: capPast([...history.past, history.present], limit),
    present: next,
    future: [],
    lastKind: kind,
    lastAt: at,
  };
}

/** Step back one snapshot; an empty past is a no-op that reports `changed: false`. */
export function undoMtextDraftHistory(history: MtextDraftHistory): MtextHistoryResult {
  const previous = history.past[history.past.length - 1];
  if (previous === undefined) return { history, raw: history.present, changed: false };
  return {
    history: {
      past: history.past.slice(0, -1),
      present: previous,
      future: [history.present, ...history.future],
      lastKind: null,
      lastAt: 0,
    },
    raw: previous,
    changed: true,
  };
}

/** Step forward one snapshot; an empty future is a no-op that reports `changed: false`. */
export function redoMtextDraftHistory(history: MtextDraftHistory): MtextHistoryResult {
  const next = history.future[0];
  if (next === undefined) return { history, raw: history.present, changed: false };
  return {
    history: {
      past: [...history.past, history.present],
      present: next,
      future: history.future.slice(1),
      lastKind: null,
      lastAt: 0,
    },
    raw: next,
    changed: true,
  };
}

/** Whether there is a snapshot to step back to. */
export function mtextHistoryCanUndo(history: MtextDraftHistory): boolean {
  return history.past.length > 0;
}

/** Whether there is a snapshot to step forward to. */
export function mtextHistoryCanRedo(history: MtextDraftHistory): boolean {
  return history.future.length > 0;
}

/**
 * What one key press in the raw or plain draft surface means for the local
 * history, or `'none'`. An IME composition owns every key it reports, so its
 * Ctrl+Z / Ctrl+Y (and legacy keyCode 229) stay with the IME. Only the primary
 * modifier is accepted: Ctrl+Alt/AltGr and bare presses stay with the field.
 * Ctrl/Cmd+Z is undo, Ctrl/Cmd+Shift+Z and Ctrl/Cmd+Y are redo.
 */
export function textEditHistoryKeyAction(
  event: MtextHistoryKeyEvent | null | undefined,
): MtextHistoryKeyAction {
  if (!event || typeof event !== 'object') return 'none';
  const composing =
    event.isComposing === true ||
    event.nativeEvent?.isComposing === true ||
    event.keyCode === 229 ||
    event.nativeEvent?.keyCode === 229;
  if (composing) return 'none';
  if (!(event.ctrlKey === true || event.metaKey === true) || event.altKey === true) return 'none';
  const key = typeof event.key === 'string' ? event.key.toLowerCase() : '';
  if (key === 'z') return event.shiftKey === true ? 'redo' : 'undo';
  if (key === 'y' && event.shiftKey !== true) return 'redo';
  return 'none';
}
