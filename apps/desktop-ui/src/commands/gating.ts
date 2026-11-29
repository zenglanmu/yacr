// The chrome's declarative admission tables, split verbatim out of `commands.ts`
// (which owns the functions that read them) so neither module approaches the
// 1000-line code gate. Plain sibling module, not a barrel: importers name it
// directly.
//
// Nothing here decides anything by itself — these are the frozen data rows the
// admission functions consult: the typed-argument grammar, the host capability
// gates, the gesture-only and document-scoped sets, the selection preconditions
// and the selectors the chrome answers without the router. Empty or wrong data
// here can only ever refuse, never silently admit.
import { DOCUMENT_SCOPED_COMMANDS_HEAD } from './gating-document-scoped.ts';
import { DOCUMENT_SCOPED_COMMANDS_TAIL } from './gating-document-scoped-tail.ts';

export type { CapabilityGate, CommandStatusView } from './gating-types.ts';
export { CAPABILITY_GATES, GESTURE_ONLY_COMMANDS } from './gating-capabilities.ts';
export type { SelectionRequirement } from './gating-selection.ts';
export { SELECTION_REQUIREMENTS } from './gating-selection.ts';
export { LOCAL_CHROME_COMMANDS } from './gating-local-chrome.ts';

// The typed-argument grammar lives in its own module so this table file stays
// small. Importers keep reading it from here.
export { ARGUMENT_COMMANDS } from './argument-commands.ts';
export type { ArgumentSpec } from './argument-commands.ts';

/**
 * Router-admitted selectors that only mean something with a drawing open:
 * `SWITCH2D3D` frames the document's 3D bounds and `PROJECTION` flips the
 * projection of that same camera, so on the start page there is nothing to
 * frame. `MODEL` returns to the Model tab of the open drawing, and `PLAN` returns
 * the open drawing's view to the 2D plan (there is nothing to view without one).
 * `AUDIT` validates the open drawing's stored entities; with no drawing there is
 * nothing to check.
 * They are disabled there with the catalog's own "no drawing is open" sentence
 * instead of a misleading "not supported yet".
 *
 * `MATCHPROP` needs a drawing *and* a selection; it is deliberately **not** in
 * this list — a document is not its only precondition, and the set means exactly
 * "a drawing is the whole requirement" (see `SELECTION_REQUIREMENTS`, which
 * answers the no-document case for selection-gated commands itself).
 */
export const DOCUMENT_SCOPED_COMMANDS: readonly string[] = Object.freeze([
  ...DOCUMENT_SCOPED_COMMANDS_HEAD,
  ...DOCUMENT_SCOPED_COMMANDS_TAIL,
]);
