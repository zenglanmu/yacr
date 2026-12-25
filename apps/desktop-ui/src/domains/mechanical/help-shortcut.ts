// The mechanical Help Center's F1 gate.
//
// F1 is chrome-local: it opens the already-mounted Help Center window and never
// enters the command table, the router or storage. The component's DOM listener
// only adapts browser events; the decision lives here so the plain-Node suite
// can pin every gate: the mechanical desktop profile only (never the viewer or
// the compact/mobile layout), plain F1 with no Ctrl/Alt/Meta, never while a
// text entry or host popup owns the keyboard, and never over another modal.
// `preventDefault` is requested so the WebView's own Help never opens over the
// CAD surface.
//
// While the Help Center itself is open, F1 is consumed to suppress the WebView
// default but never toggles, reopens or closes it: the dialog is the modal
// owner of the keyboard. A search field inside that dialog is still a text
// entry, so the press is left alone once it has focus.

/** The key-event fields the F1 gate reads. */
export interface MechanicalHelpShortcutEvent {
  readonly key?: string;
  readonly ctrlKey?: boolean;
  readonly shiftKey?: boolean;
  readonly metaKey?: boolean;
  readonly altKey?: boolean;
  readonly isComposing?: boolean;
  readonly keyCode?: number;
  readonly defaultPrevented?: boolean;
}

/** Live shell state the F1 gate needs (all values come from the actual render). */
export interface MechanicalHelpShortcutContext {
  readonly domain: string;
  readonly viewer: boolean;
  readonly mobile: boolean;
  readonly typing: boolean;
  readonly popupOpen: boolean;
  readonly modalOpen: boolean;
  readonly helpCenterOpen: boolean;
}

/** The outcome of one key press. */
export type MechanicalHelpShortcutOutcome =
  | { readonly kind: 'none'; readonly preventDefault: false }
  | { readonly kind: 'open'; readonly preventDefault: true }
  | { readonly kind: 'keep-open'; readonly preventDefault: true };

const NONE: MechanicalHelpShortcutOutcome = Object.freeze({ kind: 'none', preventDefault: false } as const);
const OPEN: MechanicalHelpShortcutOutcome = Object.freeze({ kind: 'open', preventDefault: true } as const);
const KEEP_OPEN: MechanicalHelpShortcutOutcome = Object.freeze({ kind: 'keep-open', preventDefault: true } as const);

/**
 * Resolve one key press for the mechanical Help Center.
 *
 * Shift is irrelevant on a function key (matching the concept F1). IME
 * composition, Ctrl/Alt/Meta, an already prevented event and every non-F1 key
 * decline without touching the browser default.
 */
export function mechanicalHelpShortcut(
  event: MechanicalHelpShortcutEvent,
  context: MechanicalHelpShortcutContext,
): MechanicalHelpShortcutOutcome {
  if (context.domain !== 'mechanical' || context.viewer || context.mobile) return NONE;
  if (event.defaultPrevented === true || event.isComposing === true || event.keyCode === 229) return NONE;
  if (event.key !== 'F1') return NONE;
  if (event.ctrlKey === true || event.metaKey === true || event.altKey === true) return NONE;
  if (context.typing || context.popupOpen) return NONE;
  if (context.helpCenterOpen) return KEEP_OPEN;
  if (context.modalOpen) return NONE;
  return OPEN;
}
