// Pure helpers for the real XREF Reload action (References and classic panels).
//
// The host contract is `-XREF RELOAD "<name>"`: the Rust command layer parses
// the quoted name, re-reads the saved source file, replaces a direct
// reference's content with the latest saved version and records one
// transaction / one undo step. The reference row, its block, its overlay flag
// and its stored path stay; `resolved_path`, `status` (`loaded`) and `reason`
// come from the fresh host read. Any read/parse/merge error rolls the whole
// reload back — the drawing, row, revision and undo stack stay untouched and
// the host reports its own refusal text. The chrome only:
//
//   * decides which rows it may offer the action for (an open drawing, no busy
//     command, a directly attached reference and a name the host grammar can
//     quote). The official palette keeps Reload available regardless of the
//     row status, and the host accepts a direct row in any status and refuses a
//     missing/unreadable source in its own words, so no status gate is
//     invented here;
//   * builds the exact quoted command line;
//   * watches the next host status/command answer: success needs this
//     command's accepted answer, a fresh host snapshot and the target row still
//     present with status `loaded` (a reload of an already `loaded` row must
//     not match the pre-submit rows); a host refusal is shown verbatim and the
//     row stays exactly where the host left it.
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

/** Why the Reload action is unavailable for a row (catalog keys). */
export type ReloadRefusalKey =
  | 'references.reload.refusal.no_document'
  | 'references.reload.refusal.busy'
  | 'references.reload.refusal.nested'
  | 'references.reload.refusal.invalid_name'
  | 'references.reload.refusal.missing_row';

/** `-XREF RELOAD "<name>"`, or `null` when the name cannot be quoted. */
export function reloadXrefCommand(name: string): string | null {
  const quoted = quoteXrefName(name);
  return quoted === null ? null : `-XREF RELOAD ${quoted}`;
}

/**
 * The row-independent reasons first, then the nested/name reasons.
 *
 * Status is deliberately not a reason: the official palette keeps Reload
 * available for every row status, and the host re-reads the stored path for a
 * direct row in any state (a missing or unreadable source is the host's named
 * refusal, with the row unchanged). A nested reference belongs to its parent
 * and is reloaded through it (`xref.reload_nested` on the host).
 */
export function xrefReloadRefusalKey(
  row: Pick<ReferenceRow, 'name' | 'depth' | 'kind'>,
  options: { readonly documentOpen: boolean; readonly busy?: boolean },
): ReloadRefusalKey | null {
  if (!options.documentOpen) return 'references.reload.refusal.no_document';
  if (options.busy === true) return 'references.reload.refusal.busy';
  if (row.depth > 0) return 'references.reload.refusal.nested';
  if (row.kind !== 'attached' && row.kind !== 'overlay') {
    return 'references.reload.refusal.invalid_name';
  }
  if (quoteXrefName(row.name) === null) return 'references.reload.refusal.invalid_name';
  return null;
}

/** A refusal the dialog can render: host words verbatim, or a catalog key. */
export type ReloadFailure = XrefActionFailure;

/** What the host showed when the submit started (for change comparison). */
export type ReloadBaseline = XrefActionBaseline;

/** What the next host update means for one in-flight reload. */
export type ReloadTransition = XrefActionTransition;

/**
 * Decide the next state from one fresh host snapshot/command answer.
 *
 * Success is reported only when this reload was accepted by the host funnel, a
 * fresh `cad_status` snapshot arrived, and its `references` block still lists
 * the target name with status `loaded` (the row is never removed by a reload).
 * Requiring a fresh snapshot and the accepted answer keeps a reload of an
 * already `loaded` row from reporting success against the pre-submit rows. A
 * host-side refusal is reported with the host's own words; while neither
 * success nor refusal is visible the caller keeps waiting instead of guessing.
 */
export function xrefReloadTransition(input: {
  readonly targetName: string;
  readonly baseline: ReloadBaseline;
  readonly status: Partial<CadStatus> | null | undefined;
  readonly commandResult: CadCommandResult | null;
}): ReloadTransition {
  return xrefActionTransition({
    ...input,
    requireFreshStatus: true,
    requireAccepted: true,
    succeeded: rows => rows.some(
      row => row.name === input.targetName && row.status === 'loaded',
    ),
  });
}
