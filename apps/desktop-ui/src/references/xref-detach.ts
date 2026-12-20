// Pure helpers for the real XREF Detach action (References and classic panels).
//
// The host contract is `-XREF DETACH "<name>"`: the Rust command layer parses
// the quoted name, cascades the delete to the inserted instances, the xref block
// definition and the layer used only by that reference (shared layers stay),
// records one transaction/undo step and reports every refusal in its own words.
// The chrome only:
//
//   * decides which rows it may offer the action for (an open drawing, no busy
//     command, a top-level attachment, and a name the host grammar can quote);
//   * builds the exact quoted command line;
//   * watches the next host status/command answer to report success (the row is
//     gone from `cad_status.references`, i.e. the host rows were re-read) or the
//     host's refusal verbatim (the row stays exactly where the host left it).
//
// Nothing here removes a row locally; the panel list is always the host's
// `referenceRows` projection.
import { referenceRows } from './references.ts';
import type { ReferenceRow } from './references.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';

/** Why the Detach action is unavailable for a row (catalog keys). */
export type DetachRefusalKey =
  | 'references.detach.refusal.no_document'
  | 'references.detach.refusal.busy'
  | 'references.detach.refusal.nested'
  | 'references.detach.refusal.invalid_name'
  | 'references.detach.refusal.missing_row';

/** Whether the host command line can safely carry this reference name. */
export function quoteXrefName(name: string): string | null {
  if (name.length === 0) return null;
  // The host's quote-aware tokenizer has no escape sequence, so a name with a
  // quote or a control character cannot be sent as one unambiguous token.
  if (/["\u0000-\u001f\u007f-\u009f]/.test(name)) return null;
  return `"${name}"`;
}

/** `-XREF DETACH "<name>"`, or `null` when the name cannot be quoted. */
export function detachXrefCommand(name: string): string | null {
  const quoted = quoteXrefName(name);
  return quoted === null ? null : `-XREF DETACH ${quoted}`;
}

/** The row-independent reasons first, then nested/name reasons. */
export function xrefDetachRefusalKey(
  row: Pick<ReferenceRow, 'name' | 'depth' | 'kind'>,
  options: { readonly documentOpen: boolean; readonly busy?: boolean },
): DetachRefusalKey | null {
  if (!options.documentOpen) return 'references.detach.refusal.no_document';
  if (options.busy === true) return 'references.detach.refusal.busy';
  // Nested references belong to their parent reference: detaching the parent
  // cascades to them, and the host rejects a direct nested-name detach.
  if (row.depth > 0) return 'references.detach.refusal.nested';
  if (row.kind !== 'attached' && row.kind !== 'overlay') {
    return 'references.detach.refusal.invalid_name';
  }
  if (quoteXrefName(row.name) === null) return 'references.detach.refusal.invalid_name';
  return null;
}

/** Find the live host row for one target name (the name is the command key). */
export function findReferenceRow(
  status: Partial<CadStatus> | null | undefined,
  name: string,
): ReferenceRow | null {
  return referenceRows(status).find(row => row.name === name) ?? null;
}

/** A refusal the dialog can render: host words verbatim, or a catalog key. */
export type DetachFailure =
  | { readonly kind: 'host'; readonly detail: string }
  | {
    readonly kind: 'local';
    readonly key: string;
    readonly params: Readonly<Record<string, string>>;
  };

/** What the host showed when the submit started (for change comparison). */
export interface DetachBaseline {
  readonly status: Partial<CadStatus> | null | undefined;
  readonly statusError: string;
  readonly commandResult: CadCommandResult | null;
}

/** What the next host update means for one in-flight detach. */
export type DetachTransition =
  | { readonly kind: 'wait' }
  | { readonly kind: 'succeeded' }
  | { readonly kind: 'failed'; readonly failure: DetachFailure };

function statusErrorOf(status: Partial<CadStatus> | null | undefined): string {
  const error = status?.error;
  return typeof error === 'string' ? error : '';
}

/**
 * Decide the next state from one fresh host snapshot/command answer.
 *
 * Success is reported only when the host's freshly read `references` block no
 * longer contains the target name. A host-side refusal (a queued command that
 * was rejected, an admission failure, or a new `cad_status.error`) is reported
 * with the host's own words; while the row is still present and no refusal is
 * visible the caller keeps waiting instead of guessing.
 */
export function xrefDetachTransition(input: {
  readonly targetName: string;
  readonly baseline: DetachBaseline;
  readonly status: Partial<CadStatus> | null | undefined;
  readonly commandResult: CadCommandResult | null;
}): DetachTransition {
  const { targetName, baseline, status, commandResult } = input;
  if (status !== null && status !== undefined) {
    const rows = referenceRows(status);
    if (!rows.some(row => row.name === targetName)) return { kind: 'succeeded' };
  }
  if (commandResult !== null && commandResult !== baseline.commandResult) {
    if (commandResult.kind === 'failed') {
      if (commandResult.reasonKey) {
        return {
          kind: 'failed',
          failure: {
            kind: 'local',
            key: commandResult.reasonKey,
            params: { command: commandResult.command ?? '' },
          },
        };
      }
      return { kind: 'failed', failure: { kind: 'host', detail: commandResult.error } };
    }
    if (commandResult.kind === 'unsupported') {
      return {
        kind: 'failed',
        failure: {
          kind: 'local',
          key: commandResult.reasonKey ?? 'command.unsupported',
          params: { command: commandResult.command },
        },
      };
    }
    if (commandResult.kind === 'blocked') {
      return {
        kind: 'failed',
        failure: {
          kind: 'local',
          key: commandResult.messageKey,
          params: { command: commandResult.command },
        },
      };
    }
  }
  const accepted = commandResult !== null
    && commandResult !== baseline.commandResult
    && commandResult.kind === 'accepted';
  const error = statusErrorOf(status);
  if (status !== baseline.status && error !== ''
    && (error !== baseline.statusError || accepted)) {
    return { kind: 'failed', failure: { kind: 'host', detail: error } };
  }
  return { kind: 'wait' };
}
