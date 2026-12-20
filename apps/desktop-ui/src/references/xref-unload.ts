// Pure helpers for the real XREF Unload action (References and classic panels).
//
// The host contract is `-XREF UNLOAD "<name>"`: the Rust command layer parses
// the quoted name, keeps the external-reference row, every owned block
// definition, every xref-dependent layer, every member entity and every INSERT
// instance row, and changes only the row's stored status to `unloaded` (one
// transaction / one undo step). The shared display rule then hides the
// instances of a non-loaded reference, and undo restores the previous status
// and display. The chrome only:
//
//   * decides which rows it may offer the action for (an open drawing, no busy
//     command, a directly attached reference with status `loaded`, and a name
//     the host grammar can quote);
//   * builds the exact quoted command line;
//   * watches the next host status/command answer to report success (the host's
//     freshly read `cad_status.references` row is still present with status
//     `unloaded`) or the host's refusal verbatim (the row stays exactly where
//     the host left it).
//
// Nothing here changes a row locally; the panel list is always the host's
// `referenceRows` projection.
import type { ReferenceRow } from './references.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { quoteXrefName, xrefActionTransition } from './xref-action.ts';
import type {
  XrefActionBaseline, XrefActionFailure, XrefActionTransition,
} from './xref-action.ts';

export { findReferenceRow, quoteXrefName } from './xref-action.ts';

/** Why the Unload action is unavailable for a row (catalog keys). */
export type UnloadRefusalKey =
  | 'references.unload.refusal.no_document'
  | 'references.unload.refusal.busy'
  | 'references.unload.refusal.nested'
  | 'references.unload.refusal.not_loaded'
  | 'references.unload.refusal.invalid_name'
  | 'references.unload.refusal.missing_row';

/** `-XREF UNLOAD "<name>"`, or `null` when the name cannot be quoted. */
export function unloadXrefCommand(name: string): string | null {
  const quoted = quoteXrefName(name);
  return quoted === null ? null : `-XREF UNLOAD ${quoted}`;
}

/** The row-independent reasons first, then nested/status/name reasons. */
export function xrefUnloadRefusalKey(
  row: Pick<ReferenceRow, 'name' | 'depth' | 'kind' | 'status'>,
  options: { readonly documentOpen: boolean; readonly busy?: boolean },
): UnloadRefusalKey | null {
  if (!options.documentOpen) return 'references.unload.refusal.no_document';
  if (options.busy === true) return 'references.unload.refusal.busy';
  // Nested references belong to their parent reference; the host refuses a
  // direct nested-name unload.
  if (row.depth > 0) return 'references.unload.refusal.nested';
  // Unloading only applies to a loaded direct reference; the host refuses an
  // already unloaded row, and the other closed states are not loaded content.
  if (row.status !== 'loaded') return 'references.unload.refusal.not_loaded';
  if (row.kind !== 'attached' && row.kind !== 'overlay') {
    return 'references.unload.refusal.invalid_name';
  }
  if (quoteXrefName(row.name) === null) return 'references.unload.refusal.invalid_name';
  return null;
}

/** A refusal the dialog can render: host words verbatim, or a catalog key. */
export type UnloadFailure = XrefActionFailure;

/** What the host showed when the submit started (for change comparison). */
export type UnloadBaseline = XrefActionBaseline;

/** What the next host update means for one in-flight unload. */
export type UnloadTransition = XrefActionTransition;

/**
 * Decide the next state from one fresh host snapshot/command answer.
 *
 * Success is reported only when the host's freshly read `references` block
 * still contains the target name with status `unloaded`. The host keeps the
 * row, so disappearance is not success. A host-side refusal is reported with
 * the host's own words; while the row is still loaded and no refusal is visible
 * the caller keeps waiting instead of guessing.
 */
export function xrefUnloadTransition(input: {
  readonly targetName: string;
  readonly baseline: UnloadBaseline;
  readonly status: Partial<CadStatus> | null | undefined;
  readonly commandResult: CadCommandResult | null;
}): UnloadTransition {
  return xrefActionTransition({
    ...input,
    succeeded: rows => rows.some(
      row => row.name === input.targetName && row.status === 'unloaded',
    ),
  });
}
