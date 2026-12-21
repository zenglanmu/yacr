// Controller for the three real View Manager writes (`VIEW SAVE/RESTORE/DELETE
// "<name>"`). The dialog submits one quoted line through the one command
// funnel, then lets the next fresh host status / command answer decide:
//
//   * the command was accepted and the fresh `cad_status.views[]` shows the
//     saved row added / removed (restore keeps the row and refreshes the
//     current view/space) -> succeeded;
//   * the queued command fails or the host publishes a new `cad_status.error`
//     -> failed with the host's own words and the selection untouched;
//   * anything else -> wait; no local write or success is invented.
import { useCallback, useEffect, useRef, useState } from 'react';
import { useShell } from '../context.ts';
import type { CadCommandResult } from './cad-command.ts';
import type { CadStatus } from './cad-status.ts';
import {
  namedViewActionCommand,
  namedViewActionTransition,
  type NamedViewActionBaseline,
  type NamedViewActionFailure,
  type NamedViewActionKind,
} from './named-views.ts';

/** One finished action: succeeded, or failed with the host/local reason. */
export interface NamedViewActionOutcome {
  readonly id: number;
  readonly action: NamedViewActionKind;
  readonly targetName: string;
  readonly phase: 'succeeded' | 'failed';
  readonly failure: NamedViewActionFailure | null;
}

export interface NamedViewActionController {
  readonly busy: boolean;
  readonly outcome: NamedViewActionOutcome | null;
  submit(action: NamedViewActionKind, name: string): boolean;
  clearOutcome(): void;
}

interface InternalState {
  readonly phase: 'idle' | 'submitting' | 'succeeded' | 'failed';
  readonly action: NamedViewActionKind | null;
  readonly targetName: string | null;
  readonly failure: NamedViewActionFailure | null;
  readonly id: number;
}

const IDLE: InternalState = Object.freeze({
  phase: 'idle',
  action: null,
  targetName: null,
  failure: null,
  id: 0,
});

function reasonText(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason ?? '');
}

export function useNamedViewActionController(): NamedViewActionController {
  const shell = useShell();
  const [state, setState] = useState<InternalState>(IDLE);
  const stateRef = useRef(state);
  stateRef.current = state;
  const latest = useRef({
    status: (shell.status ?? null) as Partial<CadStatus> | null,
    commandResult: (shell.commandResult ?? null) as CadCommandResult | null,
  });
  latest.current = {
    status: (shell.status ?? null) as Partial<CadStatus> | null,
    commandResult: (shell.commandResult ?? null) as CadCommandResult | null,
  };
  const baselineRef = useRef<NamedViewActionBaseline | null>(null);
  const sequenceRef = useRef(0);

  useEffect(() => {
    if (state.phase !== 'submitting' || state.action === null || state.targetName === null) return;
    const baseline = baselineRef.current;
    if (baseline === null) return;
    const transition = namedViewActionTransition({
      action: state.action,
      targetName: state.targetName,
      baseline,
      status: latest.current.status,
      commandResult: latest.current.commandResult,
    });
    if (transition.kind === 'wait') return;
    baselineRef.current = null;
    sequenceRef.current += 1;
    const id = sequenceRef.current;
    setState(previous => previous.phase === 'submitting' ? {
      ...previous,
      phase: transition.kind === 'succeeded' ? 'succeeded' : 'failed',
      failure: transition.kind === 'failed' ? transition.failure : null,
      id,
    } : previous);
  }, [shell.status, shell.commandResult, state.phase, state.action, state.targetName]);

  const submit = useCallback((action: NamedViewActionKind, name: string): boolean => {
    if (stateRef.current.phase === 'submitting' || shell.pending) return false;
    const command = namedViewActionCommand(action, name);
    if (command === null) return false;
    const status = (shell.status ?? null) as Partial<CadStatus> | null;
    baselineRef.current = {
      status,
      statusError: typeof status?.error === 'string' ? status.error : '',
      commandResult: (shell.commandResult ?? null) as CadCommandResult | null,
    };
    const targetName = String(name ?? '').trim();
    setState({ phase: 'submitting', action, targetName, failure: null, id: 0 });
    void shell.submitCommand(command).catch((reason: unknown) => {
      baselineRef.current = null;
      sequenceRef.current += 1;
      const id = sequenceRef.current;
      setState(previous => previous.phase === 'submitting' ? {
        ...previous,
        phase: 'failed',
        failure: { kind: 'host', detail: reasonText(reason) },
        id,
      } : previous);
    });
    return true;
  }, [shell.submitCommand, shell.status, shell.commandResult, shell.pending]);

  const clearOutcome = useCallback(() => {
    if (stateRef.current.phase === 'submitting') return;
    baselineRef.current = null;
    setState(IDLE);
  }, []);

  let outcome: NamedViewActionOutcome | null = null;
  if (
    (state.phase === 'succeeded' || state.phase === 'failed')
    && state.action !== null
    && state.targetName !== null
  ) {
    outcome = {
      id: state.id,
      action: state.action,
      targetName: state.targetName,
      phase: state.phase,
      failure: state.failure,
    };
  }

  return {
    busy: shell.pending || state.phase === 'submitting',
    outcome,
    submit,
    clearOutcome,
  };
}
