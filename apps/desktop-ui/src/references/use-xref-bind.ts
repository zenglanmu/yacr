// Shared controller for the real XREF Bind/Insert flow used by both panels.
//
// The hook owns only the confirmation phase and the target snapshot; the row
// list itself is always `referenceRows(shell.status)`. The Bind Type choice
// defaults to Bind; choosing Insert previews `-XREF INSERT "<name>"`. On
// confirm it sends the exact line for the selected type through
// `shell.submitCommand`, then lets the next host status / command answer
// decide:
//
//   * this command was accepted, a fresh host snapshot arrived and the target
//     row disappears from the `references` block -> succeeded (the panels
//     render the refreshed host rows; no local row removal);
//   * a queued command fails, or the host publishes a new error -> failed with
//     the host's own words and the row still present;
//   * anything else -> wait; no local rename or success is invented.
import { useCallback, useEffect, useRef, useState } from 'react';
import { useShell } from '../context.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import {
  findReferenceRow, xrefBindCommand, xrefBindRefusalKey, xrefBindTransition,
} from './xref-bind.ts';
import type { BindBaseline, BindFailure, XrefBindType } from './xref-bind.ts';
import type { ReferenceRow } from './references.ts';

export type XrefBindPhase = 'idle' | 'confirming' | 'submitting' | 'failed' | 'succeeded';

interface XrefBindState {
  readonly target: ReferenceRow | null;
  readonly bindType: XrefBindType;
  readonly phase: XrefBindPhase;
  readonly failure: BindFailure | null;
}

export interface XrefBindController {
  readonly target: ReferenceRow | null;
  readonly bindType: XrefBindType;
  readonly phase: XrefBindPhase;
  readonly failure: BindFailure | null;
  readonly command: string | null;
  readonly busy: boolean;
  requestBind(row: ReferenceRow): void;
  setBindType(type: XrefBindType): void;
  confirmBind(): void;
  closeBind(): void;
}

function errorDetail(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason ?? '');
}

const IDLE: XrefBindState = Object.freeze({
  target: null, bindType: 'bind', phase: 'idle', failure: null,
});

export function useXrefBind(): XrefBindController {
  const shell = useShell();
  const [state, setState] = useState<XrefBindState>(IDLE);
  const stateRef = useRef<XrefBindState>(IDLE);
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
  const baselineRef = useRef<BindBaseline | null>(null);

  // While one submit is in flight, every fresh host snapshot/answer is checked.
  // Success is only this command's accepted answer plus the target row gone
  // from a fresh snapshot.
  useEffect(() => {
    if (state.phase !== 'submitting' || state.target === null) return;
    const baseline = baselineRef.current;
    if (baseline === null) return;
    const status = (shell.status ?? null) as CadStatus | null;
    const commandResult = (shell.commandResult ?? null) as CadCommandResult | null;
    const transition = xrefBindTransition({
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

  const requestBind = useCallback((row: ReferenceRow) => {
    const current = stateRef.current;
    // An in-flight submit owns the dialog; never open a second confirmation.
    if (current.phase === 'submitting') return;
    const refusal = xrefBindRefusalKey(row, {
      documentOpen: latest.current.documentOpen,
      busy: latest.current.pending,
    });
    // A disabled row never opens a confirmation that pretends to be actionable.
    if (refusal !== null) return;
    baselineRef.current = null;
    setState({ target: row, bindType: 'bind', phase: 'confirming', failure: null });
  }, []);

  const setBindType = useCallback((type: XrefBindType) => {
    const current = stateRef.current;
    if (current.phase === 'submitting' || current.phase === 'succeeded') return;
    if (current.phase === 'idle') return;
    setState({ ...current, bindType: type });
  }, []);

  const confirmBind = useCallback(() => {
    const previous = stateRef.current;
    if (previous.phase !== 'confirming' && previous.phase !== 'failed') return;
    const target = previous.target;
    if (target === null) return;
    const bindType = previous.bindType;
    if (latest.current.pending) {
      setState({ target, bindType, phase: 'failed', failure: {
        kind: 'local', key: 'references.bind.refusal.busy', params: {},
      } });
      return;
    }
    const current = findReferenceRow(latest.current.status, target.name);
    if (current === null) {
      setState({ target, bindType, phase: 'failed', failure: {
        kind: 'local', key: 'references.bind.refusal.missing_row', params: {},
      } });
      return;
    }
    const refusal = xrefBindRefusalKey(current, {
      documentOpen: latest.current.documentOpen,
      busy: false,
    });
    if (refusal !== null) {
      setState({ target: current, bindType, phase: 'failed', failure: {
        kind: 'local', key: refusal, params: {},
      } });
      return;
    }
    const command = xrefBindCommand(current.name, bindType);
    if (command === null) {
      setState({ target: current, bindType, phase: 'failed', failure: {
        kind: 'local', key: 'references.bind.refusal.invalid_name', params: {},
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
    setState({ target: current, bindType, phase: 'submitting', failure: null });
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

  const closeBind = useCallback(() => {
    baselineRef.current = null;
    setState(IDLE);
  }, []);

  const command = state.target === null
    ? null
    : xrefBindCommand(state.target.name, state.bindType);
  return {
    target: state.target,
    bindType: state.bindType,
    phase: state.phase,
    failure: state.failure,
    command,
    busy: shell.pending || state.phase === 'submitting',
    requestBind,
    setBindType,
    confirmBind,
    closeBind,
  };
}
