// Pure keyboard policy for the `SELECTIONCYCLING = 2` candidate dialog.
//
// The dialog never takes focus and never becomes a tab stop: the command line
// keeps the keyboard. While the dialog is open, Escape closes it locally
// (`close` — no input is sent, so the selection is unchanged) and Enter sends
// the same `cycle_selection` input `Shift+Space` sends (`cycle`). Enter is only
// claimed when the key is not going to a text-entry surface (the command line,
// a property field or an IME composition), so typing and submitting commands
// keep working while the dialog floats over the drawing area. A host popup owns
// every key and suppresses both actions.

/** What one key event means for the open dialog. */
export type SelectionCycleDialogKeyAction = 'close' | 'cycle' | null;

/** The key fields the policy reads (a DOM `KeyboardEvent` fits directly). */
export interface SelectionCycleDialogKeyEvent {
  readonly key: string;
  readonly ctrlKey?: boolean;
  readonly metaKey?: boolean;
  readonly altKey?: boolean;
  readonly isComposing?: boolean;
  readonly repeat?: boolean;
}

/** The surrounding state the policy depends on. */
export interface SelectionCycleDialogKeyContext {
  /** Whether the event target (or the active element) is a text-entry surface. */
  readonly typing: boolean;
  /** Whether a host popup currently owns the keyboard. */
  readonly popupOpen: boolean;
  /** Whether a real session input channel can accept `cycle_selection`. */
  readonly canCycle: boolean;
}

/**
 * Resolve one key event against the open dialog, or `null` when the key is not
 * the dialog's.
 *
 * Escape closes regardless of a focused field (it cancels, it never edits or
 * cycles) except during IME composition or under a popup. Enter is the cycle
 * step, and only for a non-typing target with a live input channel. Any
 * modifier chord belongs to the shell/browser, and auto-repeat is ignored.
 */
export function selectionCycleDialogKeyAction(
  event: SelectionCycleDialogKeyEvent,
  context: SelectionCycleDialogKeyContext,
): SelectionCycleDialogKeyAction {
  if (context.popupOpen || event.isComposing) return null;
  if (event.ctrlKey || event.metaKey || event.altKey) return null;
  if (event.key === 'Escape') return 'close';
  if (event.key !== 'Enter' || event.repeat) return null;
  if (context.typing || !context.canCycle) return null;
  return 'cycle';
}
