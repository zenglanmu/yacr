// Shared controller for the real XREF Detach flow used by both panels.
//
// The hook owns only the confirmation phase and the target snapshot; the row
// list itself is always `referenceRows(shell.status)`. On confirm it sends the
// exact `-XREF DETACH "<name>"` line through `shell.submitCommand`, then lets
// the next host status / command answer decide:
//
//   * the target row disappears from the host's fresh `references` block ->
//     succeeded (the panels simply render the refreshed host rows);
//   * a queued command fails, or the host publishes a new error -> failed with
//     the host's own words and the row still present;
//   * anything else -> wait; no local deletion or success is invented.
import { useCallback, useEffect, useRef, useState } from 'react';
import { useShell } from '../context.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import {
  detachXrefCommand, findReferenceRow, xrefDetachRefusalKey, xrefDetachTransition,
} from './xref-detach.ts';
import type { DetachBaseline, DetachFailure } from './xref-detach.ts';
import type { ReferenceRow } from './references.ts';

export type XrefDetachPhase = 'idle' | 'confirming' | 'submitting' | 'failed' | 'succeeded';

interface XrefDetachState {
  readonly target: ReferenceRow | null;
  readonly phase: XrefDetachPhase;
  readonly failure: DetachFailure | null;
}

export interface XrefDetachController {
  readonly target: ReferenceRow | null;
  readonly phase: XrefDetachPhase;
  readonly failure: DetachFailure | null;
  readonly command: string | null;
  readonly busy: boolean;
  requestDetach(row: ReferenceRow): void;
  confirmDetach(): void;
  closeDetach(): void;
}

function errorDetail(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason ?? '');
}

const IDLE: XrefDetachState = Object.freeze({ target: null, phase: 'idle', failure: null });

export function useXrefDetach(): XrefDetachController {
  const shell = useShell();
  const [state, setState] = useState<XrefDetachState>(IDLE);
  const stateRef = useRef<XrefDetachState>(IDLE);
  stateRef.current = state;
  const latest = useRef({
    status: (shell.status ?? null) as CadStatus | null,
    documentOpen: shell.documentOpen,
    pending: shell.pending,
    commandResult: (shell.commandResult ?? null) as CadCommandResult | null,
  });
  latest.current = {
    status: (shell.status ?? null) as CadStatus | null,
    documentOpen: shell.documentOpen,
    pending: shell.pending,
    commandResult: (shell.commandResult ?? null) as CadCommandResult | null,
  };
  const baselineRef = useRef<DetachBaseline | null>(null);

  // While one submit is in flight, every fresh host snapshot/answer is checked.
  // Success is only the target's absence from freshly read host rows.
  useEffect(() => {
    if (state.phase !== 'submitting' || state.target === null) return;
    const baseline = baselineRef.current;
    if (baseline === null) return;
    const status = (shell.status ?? null) as CadStatus | null;
    const commandResult = (shell.commandResult ?? null) as CadCommandResult | null;
    const transition = xrefDetachTransition({
      targetName: state.target.name,
      baseline,
      status,
      commandResult,
    });
    if (transition.kind === 'succeeded') {
      baselineRef.current = null;
      setState(previous => previous.phase === 'submitting'
        ? { ...previous, phase: 'succeeded', failure: null }
        : previous);
    } else if (transition.kind === 'failed') {
      baselineRef.current = null;
      setState(previous => previous.phase === 'submitting'
        ? { ...previous, phase: 'failed', failure: transition.failure }
        : previous);
    }
  }, [shell.status, shell.commandResult, state.phase, state.target]);

  const requestDetach = useCallback((row: ReferenceRow) => {
    const current = stateRef.current;
    // An in-flight submit owns the dialog; never open a second confirmation.
    if (current.phase === 'submitting') return;
    const refusal = xrefDetachRefusalKey(row, {
      documentOpen: latest.current.documentOpen,
      busy: latest.current.pending,
    });
    // A disabled row never opens a confirmation that pretends to be actionable.
    if (refusal !== null) return;
    baselineRef.current = null;
    setState({ target: row, phase: 'confirming', failure: null });
  }, []);

  const confirmDetach = useCallback(() => {
    const previous = stateRef.current;
    if (previous.phase !== 'confirming' && previous.phase !== 'failed') return;
    const target = previous.target;
    if (target === null) return;
    if (latest.current.pending) {
      setState({ target, phase: 'failed', failure: {
        kind: 'local', key: 'references.detach.refusal.busy', params: {},
      } });
      return;
    }
    const current = findReferenceRow(latest.current.status, target.name);
    if (current === null) {
      setState({ target, phase: 'failed', failure: {
        kind: 'local', key: 'references.detach.refusal.missing_row', params: {},
      } });
      return;
    }
    const refusal = xrefDetachRefusalKey(current, {
      documentOpen: latest.current.documentOpen,
      busy: false,
    });
    if (refusal !== null) {
      setState({ target: current, phase: 'failed', failure: {
        kind: 'local', key: refusal, params: {},
      } });
      return;
    }
    const command = detachXrefCommand(current.name);
    if (command === null) {
      setState({ target: current, phase: 'failed', failure: {
        kind: 'local', key: 'references.detach.refusal.invalid_name', params: {},
      } });
      return;
    }
    baselineRef.current = {
      status: latest.current.status,
      statusError: typeof latest.current.status?.error === 'string'
        ? latest.current.status.error
        : '',
      commandResult: latest.current.commandResult,
    };
    setState({ target: current, phase: 'submitting', failure: null });
    void shell.submitCommand(command).catch((reason: unknown) => {
      baselineRef.current = null;
      setState(latestState => latestState.phase === 'submitting'
        ? {
          ...latestState,
          phase: 'failed',
          failure: { kind: 'host', detail: errorDetail(reason) },
        }
        : latestState);
    });
  }, [shell.submitCommand]);

  const closeDetach = useCallback(() => {
    baselineRef.current = null;
    setState(IDLE);
  }, []);

  const command = state.target === null ? null : detachXrefCommand(state.target.name);
  return {
    target: state.target,
    phase: state.phase,
    failure: state.failure,
    command,
    busy: shell.pending || state.phase === 'submitting',
    requestDetach,
    confirmDetach,
    closeDetach,
  };
}
