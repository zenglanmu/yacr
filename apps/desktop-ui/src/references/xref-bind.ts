// Pure helpers for the real XREF Bind action (References and classic panels).
//
// The host contract is `-XREF BIND "<name>"`: the Rust command layer resolves
// the quoted name, requires a loaded top-level reference with a materialized
// block, renames its namespaced blocks and xref-dependent layers to local
// names (a name already in use gets a `_<n>` suffix), removes the
// external-reference row, keeps the entities and placement in place, and
// records one transaction/undo step. Every semantic refusal stays the host's
// own words (nested, unloaded, opaque, dynamic block, locked or unresolved
// symbols). The chrome only:
//
//   * decides which rows may offer the action for (an open drawing, no busy
//     command, a loaded top-level reference and a name the host grammar can
//     quote);
//   * builds the exact quoted command line;
//   * watches the next host status/command answer to report success (the row
//     is gone from `cad_status.references`, i.e. the host rows were re-read)
//     or the host's refusal verbatim (the row stays exactly where the host
//     left it).
//
// Nothing here removes a row locally; the panel list is always the host's
// `referenceRows` projection.
import type { ReferenceRow } from './references.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { quoteXrefName, xrefActionTransition } from './xref-action.ts';
import type {
  XrefActionBaseline, XrefActionFailure, XrefActionTransition,
} from './xref-action.ts';

export { findReferenceRow, quoteXrefName } from './xref-action.ts';

/** Why the Bind action is unavailable for a row (catalog keys). */
export type BindRefusalKey =
  | 'references.bind.refusal.no_document'
  | 'references.bind.refusal.busy'
  | 'references.bind.refusal.nested'
  | 'references.bind.refusal.not_loaded'
  | 'references.bind.refusal.invalid_name'
  | 'references.bind.refusal.missing_row';

/** `-XREF BIND "<name>"`, or `null` when the name cannot be quoted. */
export function bindXrefCommand(name: string): string | null {
  const quoted = quoteXrefName(name);
  return quoted === null ? null : `-XREF BIND ${quoted}`;
}

/**
 * The row-independent reasons first, then the top-level / loaded / name
 * reasons. Semantic executability (opaque members, locked layers, dynamic
 * blocks, unresolved symbols) is judged by the host and shown verbatim.
 */
export function xrefBindRefusalKey(
  row: Pick<ReferenceRow, 'name' | 'depth' | 'status'>,
  options: { readonly documentOpen: boolean; readonly busy?: boolean },
): BindRefusalKey | null {
  if (!options.documentOpen) return 'references.bind.refusal.no_document';
  if (options.busy === true) return 'references.bind.refusal.busy';
  if (row.depth > 0) return 'references.bind.refusal.nested';
  if (row.status !== 'loaded') return 'references.bind.refusal.not_loaded';
  if (quoteXrefName(row.name) === null) return 'references.bind.refusal.invalid_name';
  return null;
}

/** A refusal the dialog can render: host words verbatim, or a catalog key. */
export type BindFailure = XrefActionFailure;

/** What the host showed when the submit started (for change comparison). */
export type BindBaseline = XrefActionBaseline;

/** What the next host update means for one in-flight bind. */
export type BindTransition = XrefActionTransition;

/**
 * Decide the next state from one fresh host snapshot/command answer.
 *
 * Success needs this command's accepted answer, a fresh host snapshot, and the
 * target row gone from the freshly read rows (Bind removes the
 * external-reference row and renames its symbols locally). A host-side refusal
 * (a queued command that was rejected, an admission failure, or a new
 * `cad_status.error`) is reported with the host's own words; while the row is
 * still present and no refusal is visible the caller keeps waiting instead of
 * guessing.
 */
export function xrefBindTransition(input: {
  readonly targetName: string;
  readonly baseline: BindBaseline;
  readonly status: Partial<CadStatus> | null | undefined;
  readonly commandResult: CadCommandResult | null;
}): BindTransition {
  return xrefActionTransition({
    ...input,
    requireFreshStatus: true,
    requireAccepted: true,
    succeeded: rows => !rows.some(row => row.name === input.targetName),
  });
}
