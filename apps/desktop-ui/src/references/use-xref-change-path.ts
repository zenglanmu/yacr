// Shared controller for the real XREF Change Path flow used by both panels.
//
// The hook owns only the confirmation phase, the typed new path and the target
// snapshot; the row list itself is always `referenceRows(shell.status)`. On
// confirm it validates the new path locally, then sends the exact
// `-XREF PATH "<name>" "<newpath>"` line through `shell.submitCommand` and lets
// the next host status / command answer decide:
//
//   * the command was accepted, a fresh host snapshot arrived, and the target
//     row is still present with status `loaded` and its raw path equal to the
//     trimmed new path -> succeeded (the panels render the refreshed host rows,
//     including the new raw and resolved path);
//   * a queued command fails, the new path cannot be quoted, or the host
//     publishes a new error -> failed with the host's own words (or the local
//     catalog key) and the row still present in its previous state;
//   * anything else -> wait; no local path write or success is invented.
import { useCallback, useEffect, useRef, useState } from 'react';
import { useShell } from '../context.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import {
  changePathInputRefusalKey, changePathXrefCommand, findReferenceRow,
  xrefChangePathRefusalKey, xrefChangePathTransition,
} from './xref-change-path.ts';
import type {
  ChangePathBaseline, ChangePathFailure, ChangePathInputRefusalKey,
} from './xref-change-path.ts';
import type { ReferenceRow } from './references.ts';

export type XrefChangePathPhase = 'idle' | 'confirming' | 'submitting' | 'failed' | 'succeeded';

interface XrefChangePathState {
  readonly target: ReferenceRow | null;
  readonly phase: XrefChangePathPhase;
  readonly failure: ChangePathFailure | null;
  readonly newPath: string;
}

export interface XrefChangePathController {
  readonly target: ReferenceRow | null;
  readonly phase: XrefChangePathPhase;
  readonly failure: ChangePathFailure | null;
  readonly command: string | null;
  readonly newPath: string;
  readonly pathRefusalKey: ChangePathInputRefusalKey | null;
  readonly busy: boolean;
  requestChangePath(row: ReferenceRow): void;
  setNewPath(value: string): void;
  confirmChangePath(): void;
  closeChangePath(): void;
}

function errorDetail(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason ?? '');
}

const IDLE: XrefChangePathState = Object.freeze({
  target: null, phase: 'idle', failure: null, newPath: '',
});

export function useXrefChangePath(): XrefChangePathController {
  const shell = useShell();
  const [state, setState] = useState<XrefChangePathState>(IDLE);
  const stateRef = useRef<XrefChangePathState>(IDLE);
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
  const baselineRef = useRef<ChangePathBaseline | null>(null);

  // While one submit is in flight, every fresh host snapshot/answer is checked.
  // Success is only the accepted change plus the target row's freshly read raw
  // path and status becoming the new path and `loaded`; the row must still be
  // there.
  useEffect(() => {
    if (state.phase !== 'submitting' || state.target === null) return;
    const baseline = baselineRef.current;
    if (baseline === null) return;
    const status = (shell.status ?? null) as CadStatus | null;
    const commandResult = (shell.commandResult ?? null) as CadCommandResult | null;
    const transition = xrefChangePathTransition({
      targetName: state.target.name,
      expectedPath: baseline.expectedPath,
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

  const requestChangePath = useCallback((row: ReferenceRow) => {
    const current = stateRef.current;
    // An in-flight submit owns the dialog; never open a second confirmation.
    if (current.phase === 'submitting') return;
    const refusal = xrefChangePathRefusalKey(row, {
      documentOpen: latest.current.documentOpen,
      busy: latest.current.pending,
    });
    // A disabled row never opens a confirmation that pretends to be actionable.
    if (refusal !== null) return;
    baselineRef.current = null;
    setState({ target: row, phase: 'confirming', failure: null, newPath: '' });
  }, []);

  const setNewPath = useCallback((value: string) => {
    setState(previous => {
      if (previous.target === null) return previous;
      if (previous.phase !== 'confirming' && previous.phase !== 'failed') return previous;
      return {
        ...previous,
        newPath: value,
        phase: 'confirming',
        failure: null,
      };
    });
  }, []);

  const confirmChangePath = useCallback(() => {
    const previous = stateRef.current;
    if (previous.phase !== 'confirming' && previous.phase !== 'failed') return;
    const target = previous.target;
    if (target === null) return;
    if (latest.current.pending) {
      setState({ target, phase: 'failed', failure: {
        kind: 'local', key: 'references.change_path.refusal.busy', params: {},
      }, newPath: previous.newPath });
      return;
    }
    const current = findReferenceRow(latest.current.status, target.name);
    if (current === null) {
      setState({ target, phase: 'failed', failure: {
        kind: 'local', key: 'references.change_path.refusal.missing_row', params: {},
      }, newPath: previous.newPath });
      return;
    }
    const refusal = xrefChangePathRefusalKey(current, {
      documentOpen: latest.current.documentOpen,
      busy: false,
    });
    if (refusal !== null) {
      setState({ target: current, phase: 'failed', failure: {
        kind: 'local', key: refusal, params: {},
      }, newPath: previous.newPath });
      return;
    }
    const inputRefusal = changePathInputRefusalKey(previous.newPath);
    if (inputRefusal !== null) {
      setState({ target: current, phase: 'failed', failure: {
        kind: 'local', key: inputRefusal, params: {},
      }, newPath: previous.newPath });
      return;
    }
    const expectedPath = previous.newPath.trim();
    const command = changePathXrefCommand(current.name, expectedPath);
    if (command === null) {
      setState({ target: current, phase: 'failed', failure: {
        kind: 'local', key: 'references.change_path.refusal.unquotable_path', params: {},
      }, newPath: previous.newPath });
      return;
    }
    baselineRef.current = {
      status: latest.current.status,
      statusError: typeof latest.current.status?.error === 'string'
        ? latest.current.status.error
        : '',
      commandResult: latest.current.commandResult,
      expectedPath,
    };
    setState({ target: current, phase: 'submitting', failure: null, newPath: previous.newPath });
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

  const closeChangePath = useCallback(() => {
    baselineRef.current = null;
    setState(IDLE);
  }, []);

  const target = state.target;
  const pathRefusalKey = target === null
    ? null
    : changePathInputRefusalKey(state.newPath);
  const command = target === null || state.newPath.trim().length === 0
    ? null
    : changePathXrefCommand(target.name, state.newPath);
  return {
    target,
    phase: state.phase,
    failure: state.failure,
    command,
    newPath: state.newPath,
    pathRefusalKey,
    busy: shell.pending || state.phase === 'submitting',
    requestChangePath,
    setNewPath,
    confirmChangePath,
    closeChangePath,
  };
}
