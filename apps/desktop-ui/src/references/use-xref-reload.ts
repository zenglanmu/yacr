// Shared controller for the real XREF Reload flow used by both panels.
//
// The hook owns only the confirmation phase and the target snapshot; the row
// list itself is always `referenceRows(shell.status)`. On confirm it sends the
// exact `-XREF RELOAD "<name>"` line through `shell.submitCommand`, then lets
// the next host status / command answer decide:
//
//   * the reload was accepted, a fresh host snapshot arrived, and the target
//     row is still present with status `loaded` -> succeeded (the panels simply
//     render the refreshed host rows, including the new resolved path);
//   * a queued command fails, or the host publishes a new error -> failed with
//     the host's own words and the row still present in its previous state (the
//     host rolled the whole reload back);
//   * anything else -> wait; no local reload result is invented.
import { useCallback, useEffect, useRef, useState } from 'react';
import { useShell } from '../context.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import {
  findReferenceRow, reloadXrefCommand, xrefReloadRefusalKey, xrefReloadTransition,
} from './xref-reload.ts';
import type { ReloadBaseline, ReloadFailure } from './xref-reload.ts';
import type { ReferenceRow } from './references.ts';

export type XrefReloadPhase = 'idle' | 'confirming' | 'submitting' | 'failed' | 'succeeded';

interface XrefReloadState {
  readonly target: ReferenceRow | null;
  readonly phase: XrefReloadPhase;
  readonly failure: ReloadFailure | null;
}

export interface XrefReloadController {
  readonly target: ReferenceRow | null;
  readonly phase: XrefReloadPhase;
  readonly failure: ReloadFailure | null;
  readonly command: string | null;
  readonly busy: boolean;
  requestReload(row: ReferenceRow): void;
  confirmReload(): void;
  closeReload(): void;
}

function errorDetail(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason ?? '');
}

const IDLE: XrefReloadState = Object.freeze({ target: null, phase: 'idle', failure: null });

export function useXrefReload(): XrefReloadController {
  const shell = useShell();
  const [state, setState] = useState<XrefReloadState>(IDLE);
  const stateRef = useRef<XrefReloadState>(IDLE);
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
  const baselineRef = useRef<ReloadBaseline | null>(null);

  // While one submit is in flight, every fresh host snapshot/answer is checked.
  // Success is only the accepted reload plus the target row's freshly read host
  // status becoming `loaded`; the row itself must still be there.
  useEffect(() => {
    if (state.phase !== 'submitting' || state.target === null) return;
    const baseline = baselineRef.current;
    if (baseline === null) return;
    const status = (shell.status ?? null) as CadStatus | null;
    const commandResult = (shell.commandResult ?? null) as CadCommandResult | null;
    const transition = xrefReloadTransition({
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

  const requestReload = useCallback((row: ReferenceRow) => {
    const current = stateRef.current;
    // An in-flight submit owns the dialog; never open a second confirmation.
    if (current.phase === 'submitting') return;
    const refusal = xrefReloadRefusalKey(row, {
      documentOpen: latest.current.documentOpen,
      busy: latest.current.pending,
    });
    // A disabled row never opens a confirmation that pretends to be actionable.
    if (refusal !== null) return;
    baselineRef.current = null;
    setState({ target: row, phase: 'confirming', failure: null });
  }, []);

  const confirmReload = useCallback(() => {
    const previous = stateRef.current;
    if (previous.phase !== 'confirming' && previous.phase !== 'failed') return;
    const target = previous.target;
    if (target === null) return;
    if (latest.current.pending) {
      setState({ target, phase: 'failed', failure: {
        kind: 'local', key: 'references.reload.refusal.busy', params: {},
      } });
      return;
    }
    const current = findReferenceRow(latest.current.status, target.name);
    if (current === null) {
      setState({ target, phase: 'failed', failure: {
        kind: 'local', key: 'references.reload.refusal.missing_row', params: {},
      } });
      return;
    }
    const refusal = xrefReloadRefusalKey(current, {
      documentOpen: latest.current.documentOpen,
      busy: false,
    });
    if (refusal !== null) {
      setState({ target: current, phase: 'failed', failure: {
        kind: 'local', key: refusal, params: {},
      } });
      return;
    }
    const command = reloadXrefCommand(current.name);
    if (command === null) {
      setState({ target: current, phase: 'failed', failure: {
        kind: 'local', key: 'references.reload.refusal.invalid_name', params: {},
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

  const closeReload = useCallback(() => {
    baselineRef.current = null;
    setState(IDLE);
  }, []);

  const command = state.target === null ? null : reloadXrefCommand(state.target.name);
  return {
    target: state.target,
    phase: state.phase,
    failure: state.failure,
    command,
    busy: shell.pending || state.phase === 'submitting',
    requestReload,
    confirmReload,
    closeReload,
  };
}
