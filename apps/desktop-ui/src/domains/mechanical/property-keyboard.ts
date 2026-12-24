// The pure keyboard contract for the mechanical PropertyManager feature edit.
//
// While a feature edit is live, Enter in one of the numeric edit fields submits
// through the same shared `submitFeatureEdit(t)` the green check button uses,
// and Escape cancels through the same shared `cancelFeatureEdit()` the red cross
// uses. This module only maps one key press to an action; the component owns
// the event's `preventDefault`/`stopPropagation` and the shared action calls.
//
// A busy submit ignores both keys, an IME composition (including the legacy
// `keyCode === 229`) or an already-handled event is never read as a command,
// and Enter only means submit when the target is a number input: a focused
// button keeps its own native Enter click (which already runs the same button
// handler), so the root never submits twice. Escape cancels from anywhere
// inside the edit root (field, button or container), like the red cross.
// This module adds no command name, no host call and no storage.

/** What one key press inside the feature-edit root means. */
export type PropertyKeyboardAction = 'submit' | 'cancel' | 'none';

/** The event fields the keyboard contract reads. */
export interface PropertyKeyboardInput {
  /** `KeyboardEvent.key` (`'Enter'` / `'Escape'` are the only handled keys). */
  readonly key: string;
  /** `KeyboardEvent.isComposing`: an IME composition owns the press. */
  readonly isComposing?: boolean;
  /** Legacy IME commit marker (`KeyboardEvent.keyCode === 229`). */
  readonly keyCode?: number;
  /** Whether an inner control already handled the press. */
  readonly defaultPrevented?: boolean;
  /** The event target; only an `INPUT` with `type="number"` submits. */
  readonly target?: unknown;
}

/** Whether the target is one of the numeric edit fields. */
function isNumberInput(target: unknown): boolean {
  if (target === null || typeof target !== 'object') return false;
  const element = target as { readonly tagName?: unknown; readonly type?: unknown };
  return typeof element.tagName === 'string'
    && element.tagName.toUpperCase() === 'INPUT'
    && typeof element.type === 'string'
    && element.type.toLowerCase() === 'number';
}

/**
 * Map one key press inside the feature-edit root to an action.
 *
 * Precedence: an already-handled event, an IME composition and a busy submit
 * all mean `'none'` so the press falls through to the inner control / platform.
 * Otherwise Escape is cancel and Enter in a number input is submit; every other
 * key (including Enter on a button or the root) is `'none'`.
 */
export function propertyKeyboardAction(
  event: PropertyKeyboardInput,
  busy: boolean,
): PropertyKeyboardAction {
  if (event.defaultPrevented === true) return 'none';
  if (event.isComposing === true || event.keyCode === 229) return 'none';
  if (busy) return 'none';
  if (event.key === 'Escape') return 'cancel';
  if (event.key === 'Enter' && isNumberInput(event.target)) return 'submit';
  return 'none';
}
