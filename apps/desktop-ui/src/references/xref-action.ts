// Shared pure pieces for the real per-row XREF write actions
// (Detach/Reload/Unload).
//
// All three actions submit one quoted host command through the same `-XREF`
// selector, watch the next fresh host status/command answer, and report
// success only from the host's re-read `cad_status.references` rows. Detach
// succeeds when the target row is gone; Reload succeeds when this command was
// accepted and the refreshed row is present with status `loaded`; Unload
// succeeds when the target row is still present with status `unloaded` (the
// host keeps the row, block, layers and member entities). Nothing here mutates
// or invents a row.
import { referenceRows } from './references.ts';
import type { ReferenceRow } from './references.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';

/** Whether the host command line can safely carry this reference name. */
export function quoteXrefName(name: string): string | null {
  if (name.length === 0) return null;
  // The host's quote-aware tokenizer has no escape sequence, so a name with a
  // quote or a control character cannot be sent as one unambiguous token.
  if (/["\u0000-\u001f\u007f-\u009f]/.test(name)) return null;
  return `"${name}"`;
}

/** Find the live host row for one target name (the name is the command key). */
export function findReferenceRow(
  status: Partial<CadStatus> | null | undefined,
  name: string,
): ReferenceRow | null {
  return referenceRows(status).find(row => row.name === name) ?? null;
}

/** A refusal the dialog can render: host words verbatim, or a catalog key. */
export type XrefActionFailure =
  | { readonly kind: 'host'; readonly detail: string }
  | {
    readonly kind: 'local';
    readonly key: string;
    readonly params: Readonly<Record<string, string>>;
  };

/** What the host showed when the submit started (for change comparison). */
export interface XrefActionBaseline {
  readonly status: Partial<CadStatus> | null | undefined;
  readonly statusError: string;
  readonly commandResult: CadCommandResult | null;
}

/** What the next host update means for one in-flight XREF write. */
export type XrefActionTransition =
  | { readonly kind: 'wait' }
  | { readonly kind: 'succeeded' }
  | { readonly kind: 'failed'; readonly failure: XrefActionFailure };

function statusErrorOf(status: Partial<CadStatus> | null | undefined): string {
  const error = status?.error;
  return typeof error === 'string' ? error : '';
}

/**
 * Decide the next state from one fresh host snapshot/command answer.
 *
 * The caller supplies the success predicate over the host's freshly read rows:
 * Detach requires the target row to be gone, Reload requires the target row to
 * still exist with status `loaded`, while Unload requires the target row to
 * still exist with status `unloaded`. A host-side refusal (a queued command
 * that was rejected, an admission failure, or a new `cad_status.error`) is
 * reported with the host's own words; while no success or refusal is visible
 * the caller keeps waiting instead of guessing.
 *
 * Reload also passes `requireFreshStatus` and `requireAccepted`. Repeating a
 * reload of an already `loaded` row leaves the row's status equal to the
 * baseline, so the success predicate alone would match the pre-submit rows;
 * the caller instead waits for this command's accepted answer and a fresh host
 * snapshot before reporting success.
 */
export function xrefActionTransition(input: {
  readonly targetName: string;
  readonly baseline: XrefActionBaseline;
  readonly status: Partial<CadStatus> | null | undefined;
  readonly commandResult: CadCommandResult | null;
  readonly succeeded: (rows: readonly ReferenceRow[]) => boolean;
  /** Success also needs a fresh host snapshot (identity differs from baseline). */
  readonly requireFreshStatus?: boolean;
  /** Success also needs this command's own accepted answer. */
  readonly requireAccepted?: boolean;
}): XrefActionTransition {
  const {
    baseline, status, commandResult, succeeded,
    requireFreshStatus = false, requireAccepted = false,
  } = input;
  const accepted = commandResult !== null
    && commandResult !== baseline.commandResult
    && commandResult.kind === 'accepted';
  if (status !== null && status !== undefined) {
    const fresh = status !== baseline.status;
    if ((!requireFreshStatus || fresh) && (!requireAccepted || accepted)) {
      const rows = referenceRows(status);
      if (succeeded(rows)) return { kind: 'succeeded' };
    }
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
  const error = statusErrorOf(status);
  if (status !== baseline.status && error !== ''
    && (error !== baseline.statusError || accepted)) {
    return { kind: 'failed', failure: { kind: 'host', detail: error } };
  }
  return { kind: 'wait' };
}
