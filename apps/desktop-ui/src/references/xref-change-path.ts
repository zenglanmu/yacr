// Pure helpers for the real XREF Change Path action (References and classic
// panels).
//
// The host contract is `-XREF PATH "<name>" "<newpath>"`: the Rust command layer
// parses the quoted name and new path, validates the new path, reads, parses
// and merges the referenced drawing first, and only after all of that succeeds
// replaces the merged content and updates the row's raw path, resolved path and
// status in one transaction / one undo step. Any refusal (missing source,
// refused path, cycle, depth, budget, unreadable, nested, unknown name, ...)
// leaves the old path, content and status untouched and reports its own words.
// The chrome only:
//
//   * decides which rows it may offer the action for (an open drawing, no busy
//     command, a direct reference and a name the host grammar can quote). Status
//     is deliberately not a gate: the host validates and reads the new path and
//     refuses any row state in its own words;
//   * validates the typed new path before sending (empty, control characters
//     and a double quote cannot be sent as one unambiguous quoted token),
//     trimming the token the same way the host parser does and keeping letter
//     case and inner spaces;
//   * builds the exact quoted command line;
//   * watches the next host status/command answer: success needs this command's
//     accepted answer, a fresh host snapshot, and the target row still present
//     with status `loaded` and its raw path equal to the trimmed new path. A
//     host refusal is shown verbatim and the row keeps its old values.
//
// Nothing here changes a row locally; the panel list is always the host's
// `referenceRows` projection, and the refreshed resolved path/status come from
// the host's own rows.
import type { ReferenceRow } from './references.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import { quoteXrefName, xrefActionTransition } from './xref-action.ts';
import type {
  XrefActionBaseline, XrefActionFailure, XrefActionTransition,
} from './xref-action.ts';

export { findReferenceRow, quoteXrefName } from './xref-action.ts';

/** Why Change Path is unavailable for a row (catalog keys). */
export type ChangePathRefusalKey =
  | 'references.change_path.refusal.no_document'
  | 'references.change_path.refusal.busy'
  | 'references.change_path.refusal.nested'
  | 'references.change_path.refusal.invalid_name'
  | 'references.change_path.refusal.missing_row';

/** Why the typed new path is refused locally (catalog keys). */
export type ChangePathInputRefusalKey =
  | 'references.change_path.refusal.empty_path'
  | 'references.change_path.refusal.control_path'
  | 'references.change_path.refusal.unquotable_path';

/**
 * Why the new path cannot be sent, or `null` when it can.
 *
 * The host's quote-aware tokenizer has no escape sequence, so a path with a
 * quote or a control character cannot be sent as one unambiguous token. A path
 * that is empty or whitespace-only is refused here rather than sent. The host
 * trims the token, so this validation trims for the emptiness check too; letter
 * case and inner spaces are kept verbatim.
 */
export function changePathInputRefusalKey(rawPath: string): ChangePathInputRefusalKey | null {
  const trimmed = rawPath.trim();
  if (trimmed.length === 0) return 'references.change_path.refusal.empty_path';
  if (/[\u0000-\u001f\u007f-\u009f]/.test(trimmed)) {
    return 'references.change_path.refusal.control_path';
  }
  if (trimmed.includes('"')) return 'references.change_path.refusal.unquotable_path';
  return null;
}

/** The trimmed new path, or `null` when it is refused locally. */
export function normalizeChangePath(rawPath: string): string | null {
  return changePathInputRefusalKey(rawPath) === null ? rawPath.trim() : null;
}

/** `-XREF PATH "<name>" "<newpath>"`, or `null` when either token cannot be quoted. */
export function changePathXrefCommand(name: string, rawPath: string): string | null {
  const quotedName = quoteXrefName(name);
  if (quotedName === null) return null;
  const path = normalizeChangePath(rawPath);
  if (path === null) return null;
  return `-XREF PATH ${quotedName} "${path}"`;
}

/**
 * Row eligibility: an open drawing, no busy command, a direct reference (a
 * nested reference belongs to its parent and is changed through it) and a name
 * the host grammar can quote.
 */
export function xrefChangePathRefusalKey(
  row: Pick<ReferenceRow, 'name' | 'depth' | 'kind'>,
  options: { readonly documentOpen: boolean; readonly busy?: boolean },
): ChangePathRefusalKey | null {
  if (!options.documentOpen) return 'references.change_path.refusal.no_document';
  if (options.busy === true) return 'references.change_path.refusal.busy';
  if (row.depth > 0) return 'references.change_path.refusal.nested';
  if (row.kind !== 'attached' && row.kind !== 'overlay') {
    return 'references.change_path.refusal.invalid_name';
  }
  if (quoteXrefName(row.name) === null) return 'references.change_path.refusal.invalid_name';
  return null;
}

/** A refusal the dialog can render: host words verbatim, or a catalog key. */
export type ChangePathFailure = XrefActionFailure;

/**
 * What the host showed when the submit started, plus the trimmed new raw path
 * the host is expected to store once the merge has committed.
 */
export interface ChangePathBaseline extends XrefActionBaseline {
  readonly expectedPath: string;
}

/** What the next host update means for one in-flight change-path. */
export type ChangePathTransition = XrefActionTransition;

/**
 * Decide the next state from one fresh host snapshot/command answer.
 *
 * Success needs this command's accepted answer, a fresh host snapshot, and the
 * target row still present with status `loaded` and its raw path equal to the
 * expected trimmed new path. Requiring the accepted answer and a fresh snapshot
 * keeps an already matching pre-submit row from reporting success against
 * itself. A host-side refusal is reported with the host's own words; while
 * neither success nor refusal is visible the caller keeps waiting instead of
 * guessing.
 */
export function xrefChangePathTransition(input: {
  readonly targetName: string;
  readonly expectedPath: string;
  readonly baseline: ChangePathBaseline;
  readonly status: Partial<CadStatus> | null | undefined;
  readonly commandResult: CadCommandResult | null;
}): ChangePathTransition {
  return xrefActionTransition({
    targetName: input.targetName,
    baseline: input.baseline,
    status: input.status,
    commandResult: input.commandResult,
    requireFreshStatus: true,
    requireAccepted: true,
    succeeded: rows => rows.some(
      row => row.name === input.targetName
        && row.status === 'loaded'
        && row.path === input.expectedPath,
    ),
  });
}
