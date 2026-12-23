// The concept profile's plain-key shortcut resolution.
//
// The default table lives in `shortcut-defaults.ts`; user overrides live in
// `shortcut-overrides.ts` and take priority when a key has been rebound. Every
// resolved name still goes through `shell.canCommand` + `shell.submitCommand`,
// the same one funnel the band/menu use; this module never invents an
// acceptance.
//
// Space remains the Select state, Ctrl/Alt/Meta are never ours, and a text
// entry, open popup, terminal text step, grip drag or IME composition owns the
// keyboard. The table assigns Offset to **F** and Orbit to **O**. Shift+S is
// chrome-local (focus the title-bar search box) and never enters the bindable
// command table. F1 is likewise chrome-local: it opens the local Help Center
// and never enters the bindable command table.
import type { AcceleratorContext } from '../../commands/accelerators.ts';
import { shortcutCommandForKey, shortcutKeyFromEvent } from './shortcut-overrides.ts';

/** The default plain-key table, re-exported for existing readers. */
export { CONCEPT_SHORTCUTS, CONCEPT_SHIFTED_SHORTCUTS } from './shortcut-defaults.ts';
export { shortcutKeyFromEvent } from './shortcut-overrides.ts';

/**
 * The fields the concept table reads. It reuses the shared accelerator context
 * so the same typing/popup/text-step ownership rules apply.
 */
export interface ConceptShortcutEvent {
  readonly key?: string;
  readonly ctrlKey?: boolean;
  readonly shiftKey?: boolean;
  readonly metaKey?: boolean;
  readonly altKey?: boolean;
  readonly isComposing?: boolean;
  readonly keyCode?: number;
}

/**
 * One key press's concept-domain outcome.
 *
 * `'CANCEL'` is the Select state (Space): with a tool active it cancels the
 * capture, exactly like Escape; with no tool it is already the idle state, so
 * the press is consumed but sends nothing.
 */
export type ConceptShortcut =
  | { readonly kind: 'command'; readonly command: string }
  | { readonly kind: 'select' }
  | { readonly kind: 'search' }
  | { readonly kind: 'help' }
  | { readonly kind: 'none' };

/**
 * Whether this press is the concept-domain Help Center chord (F1).
 *
 * It requires the plain F1 key with no Ctrl/Alt/Meta modifier and declines
 * while IME composition is involved. Shift is irrelevant on a function key.
 * The caller still applies the shared typing/popup/text-step/grip-drag guards
 * before acting on it.
 */
export function isConceptHelpShortcut(event: ConceptShortcutEvent = {}): boolean {
  if (event.isComposing === true || event.keyCode === 229) return false;
  if (event.ctrlKey === true || event.metaKey === true || event.altKey === true) return false;
  return event.key === 'F1';
}

/**
 * Whether this press is the concept-domain search focus chord (Shift+S).
 *
 * It requires the Shift modifier and the letter S, and declines while
 * Ctrl/Alt/Meta or IME composition are involved. The caller still applies the
 * shared typing/popup/text-step/grip-drag guards before acting on it.
 */
export function isConceptSearchShortcut(event: ConceptShortcutEvent = {}): boolean {
  if (event.isComposing === true || event.keyCode === 229) return false;
  if (event.ctrlKey === true || event.metaKey === true || event.altKey === true) return false;
  if (event.shiftKey !== true) return false;
  return event.key === 'S' || event.key === 's';
}

/**
 * Resolve one press.
 *
 * Declines exactly where the shared table does: IME composition, a text entry,
 * an open popup, an armed grip drag, or a command's terminal text step. It does
 * **not** decline merely because a tool is active: plain letter keys switch
 * tools mid-capture, and the host owns whatever cancellation/restart the new
 * command needs. `meta`/`alt`/`ctrl` are never ours.
 */
export function conceptShortcut(
  event: ConceptShortcutEvent = {},
  context: AcceleratorContext = {},
): ConceptShortcut {
  if (event.isComposing === true || event.keyCode === 229) return { kind: 'none' };
  if (context.typing === true || context.popupOpen === true) return { kind: 'none' };
  if (context.textStep === true || context.gripDragActive === true) return { kind: 'none' };
  if (event.ctrlKey === true || event.metaKey === true || event.altKey === true) return { kind: 'none' };
  if (isConceptHelpShortcut(event)) return { kind: 'help' };
  if (isConceptSearchShortcut(event)) return { kind: 'search' };
  const key = typeof event.key === 'string' ? event.key : '';
  if (key === ' ') return { kind: 'select' };
  const chord = shortcutKeyFromEvent(event);
  if (chord === null) return { kind: 'none' };
  const command = shortcutCommandForKey(chord);
  return command ? { kind: 'command', command } : { kind: 'none' };
}
