// Shared controller for the real XREF Attach flow used by both panels.
//
// The hook owns the dialog phase, the typed attach fields and the baseline
// snapshot; the row list itself is always `referenceRows(shell.status)`.
// Attach opens the dialog on a fresh form (path empty, name prefilled from the
// path stem until the user edits it, per-axis scales/uniform flag/rotation/
// insertion defaults), validates the fields locally, and on confirm sends the
// exact `-XREF ATTACH "<name>" "<path>" ...` line through
// `shell.submitCommand`. While Uniform Scale is checked, edits to X copy into
// Y and Z and the two dependent fields ignore edits (the dialog disables
// them). Then the next host status / command answer decides:
//
//   * the command was accepted, a fresh host snapshot arrived, and a NEW host
//     row with the trimmed name and status `loaded` is present -> succeeded:
//     the dialog closes and resets, and the panels render the refreshed host
//     rows (the new reference is already in `cad_status.references`);
//   * a local field refusal, a queued command failure, or a new host error ->
//     failed with the host's own words (or the local catalog key); the typed
//     inputs are kept so they can be corrected and retried, and no row is
//     invented;
//   * anything else -> wait; no local attach success is invented.
import { useCallback, useEffect, useRef, useState } from 'react';
import { useShell } from '../context.ts';
import type { CadCommandResult } from '../cad/cad-command.ts';
import type { CadStatus } from '../cad/cad-status.ts';
import {
  ATTACH_DEFAULT_INSERT_X, ATTACH_DEFAULT_INSERT_Y, ATTACH_DEFAULT_INSERT_Z,
  ATTACH_DEFAULT_PATH_TYPE,
  ATTACH_DEFAULT_ROTATION, ATTACH_DEFAULT_SCALE_X, ATTACH_DEFAULT_SCALE_Y,
  ATTACH_DEFAULT_SCALE_Z, ATTACH_DEFAULT_UNIFORM_SCALE, applyAttachScaleValue,
  applyAttachUniformScale, attachExistingNames, attachXrefCommand,
  firstAttachInputRefusal, pathStemDefault, statusRefPathType, xrefAttachRefusalKey,
  xrefAttachTransition,
} from './xref-attach.ts';
import type { AttachBaseline, AttachFailure, XrefPathType } from './xref-attach.ts';

export type XrefAttachPhase = 'idle' | 'editing' | 'submitting' | 'failed';

interface XrefAttachState {
  readonly phase: XrefAttachPhase;
  readonly failure: AttachFailure | null;
  readonly name: string;
  readonly path: string;
  readonly pathType: XrefPathType;
  readonly overlay: boolean;
  readonly scaleX: string;
  readonly scaleY: string;
  readonly scaleZ: string;
  readonly uniformScale: boolean;
  readonly rotation: string;
  readonly insertX: string;
  readonly insertY: string;
  readonly insertZ: string;
  /** Whether the user edited the name; until then it follows the path stem. */
  readonly nameEdited: boolean;
}

export interface XrefAttachController {
  readonly phase: XrefAttachPhase;
  readonly failure: AttachFailure | null;
  readonly command: string | null;
  readonly name: string;
  readonly path: string;
  readonly pathType: XrefPathType;
  readonly overlay: boolean;
  readonly scaleX: string;
  readonly scaleY: string;
  readonly scaleZ: string;
  readonly uniformScale: boolean;
  readonly rotation: string;
  readonly insertX: string;
  readonly insertY: string;
  readonly insertZ: string;
  readonly busy: boolean;
  requestAttach(): void;
  setName(value: string): void;
  setPath(value: string): void;
  setPathType(value: XrefPathType): void;
  setOverlay(value: boolean): void;
  setScaleX(value: string): void;
  setScaleY(value: string): void;
  setScaleZ(value: string): void;
  setUniformScale(value: boolean): void;
  setRotation(value: string): void;
  setInsertX(value: string): void;
  setInsertY(value: string): void;
  setInsertZ(value: string): void;
  confirmAttach(): void;
  closeAttach(): void;
}

function errorDetail(reason: unknown): string {
  return reason instanceof Error ? reason.message : String(reason ?? '');
}

const IDLE: XrefAttachState = Object.freeze({
  phase: 'idle',
  failure: null,
  name: '',
  path: '',
  pathType: ATTACH_DEFAULT_PATH_TYPE,
  overlay: false,
  scaleX: ATTACH_DEFAULT_SCALE_X,
  scaleY: ATTACH_DEFAULT_SCALE_Y,
  scaleZ: ATTACH_DEFAULT_SCALE_Z,
  uniformScale: ATTACH_DEFAULT_UNIFORM_SCALE,
  rotation: ATTACH_DEFAULT_ROTATION,
  insertX: ATTACH_DEFAULT_INSERT_X,
  insertY: ATTACH_DEFAULT_INSERT_Y,
  insertZ: ATTACH_DEFAULT_INSERT_Z,
  nameEdited: false,
});

function inputOf(state: XrefAttachState) {
  return {
    name: state.name,
    path: state.path,
    pathType: state.pathType,
    overlay: state.overlay,
    scaleX: state.scaleX,
    scaleY: state.scaleY,
    scaleZ: state.scaleZ,
    uniformScale: state.uniformScale,
    rotation: state.rotation,
    insertX: state.insertX,
    insertY: state.insertY,
    insertZ: state.insertZ,
  };
}

export function useXrefAttach(): XrefAttachController {
  const shell = useShell();
  const [state, setState] = useState<XrefAttachState>(IDLE);
  const stateRef = useRef<XrefAttachState>(IDLE);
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
  const baselineRef = useRef<AttachBaseline | null>(null);

  // While one submit is in flight, every fresh host snapshot/answer is checked.
  // Success is only the accepted attach plus a fresh snapshot that contains a
  // new row with the expected name and status `loaded`; then the dialog closes
  // and resets (the panel list is already the host's refreshed rows).
  useEffect(() => {
    if (state.phase !== 'submitting') return;
    const baseline = baselineRef.current;
    if (baseline === null) return;
    const status = (shell.status ?? null) as CadStatus | null;
    const commandResult = (shell.commandResult ?? null) as CadCommandResult | null;
    const transition = xrefAttachTransition({
      targetName: stateRef.current.name.trim(),
      baseline,
      status,
      commandResult,
    });
    if (transition.kind === 'succeeded') {
      baselineRef.current = null;
      setState(previous => previous.phase === 'submitting' ? IDLE : previous);
    } else if (transition.kind === 'failed') {
      baselineRef.current = null;
      setState(previous => previous.phase === 'submitting'
        ? { ...previous, phase: 'failed', failure: transition.failure }
        : previous);
    }
  }, [shell.status, shell.commandResult, state.phase]);

  const requestAttach = useCallback(() => {
    const current = stateRef.current;
    // An in-flight submit owns the dialog; never open a second form.
    if (current.phase === 'submitting') return;
    const refusal = xrefAttachRefusalKey({
      documentOpen: latest.current.documentOpen,
      busy: latest.current.pending,
    });
    // A disabled Attach never opens a dialog that pretends to be actionable.
    if (refusal !== null) return;
    baselineRef.current = null;
    setState({
      ...IDLE,
      pathType: statusRefPathType(latest.current.status),
      phase: 'editing',
    });
  }, []);

  const edit = useCallback((update: (previous: XrefAttachState) => XrefAttachState) => {
    setState(previous => {
      if (previous.phase === 'submitting' || previous.phase === 'idle') return previous;
      return { ...update(previous), phase: 'editing', failure: null };
    });
  }, []);

  const setName = useCallback((value: string) => {
    edit(previous => ({ ...previous, name: value, nameEdited: true }));
  }, [edit]);

  const setPath = useCallback((value: string) => {
    edit(previous => ({
      ...previous,
      path: value,
      name: previous.nameEdited ? previous.name : pathStemDefault(value),
    }));
  }, [edit]);

  const setPathType = useCallback((value: XrefPathType) => {
    edit(previous => ({ ...previous, pathType: value }));
  }, [edit]);

  const setOverlay = useCallback((value: boolean) => {
    edit(previous => ({ ...previous, overlay: value }));
  }, [edit]);

  const setScaleX = useCallback((value: string) => {
    edit(previous => ({ ...previous, ...applyAttachScaleValue(previous, 'x', value) }));
  }, [edit]);

  const setScaleY = useCallback((value: string) => {
    edit(previous => ({ ...previous, ...applyAttachScaleValue(previous, 'y', value) }));
  }, [edit]);

  const setScaleZ = useCallback((value: string) => {
    edit(previous => ({ ...previous, ...applyAttachScaleValue(previous, 'z', value) }));
  }, [edit]);

  const setUniformScale = useCallback((value: boolean) => {
    edit(previous => ({ ...previous, ...applyAttachUniformScale(previous, value) }));
  }, [edit]);

  const setRotation = useCallback((value: string) => {
    edit(previous => ({ ...previous, rotation: value }));
  }, [edit]);

  const setInsertX = useCallback((value: string) => {
    edit(previous => ({ ...previous, insertX: value }));
  }, [edit]);

  const setInsertY = useCallback((value: string) => {
    edit(previous => ({ ...previous, insertY: value }));
  }, [edit]);

  const setInsertZ = useCallback((value: string) => {
    edit(previous => ({ ...previous, insertZ: value }));
  }, [edit]);

  const confirmAttach = useCallback(() => {
    const previous = stateRef.current;
    if (previous.phase !== 'editing' && previous.phase !== 'failed') return;
    if (latest.current.pending) {
      setState({ ...previous, phase: 'failed', failure: {
        kind: 'local', key: 'references.attach.refusal.busy', params: {},
      } });
      return;
    }
    const input = inputOf(previous);
    const refusal = firstAttachInputRefusal(input);
    if (refusal !== null) {
      setState({ ...previous, phase: 'failed', failure: {
        kind: 'local', key: refusal, params: {},
      } });
      return;
    }
    const command = attachXrefCommand(input);
    if (command === null) {
      setState({ ...previous, phase: 'failed', failure: {
        kind: 'local', key: 'references.attach.refusal.invalid_input', params: {},
      } });
      return;
    }
    baselineRef.current = {
      status: latest.current.status,
      statusError: typeof latest.current.status?.error === 'string'
        ? latest.current.status.error
        : '',
      commandResult: latest.current.commandResult,
      existingNames: attachExistingNames(latest.current.status),
    };
    setState({ ...previous, phase: 'submitting', failure: null });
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

  const closeAttach = useCallback(() => {
    baselineRef.current = null;
    setState(IDLE);
  }, []);

  const command = state.phase === 'idle' ? null : attachXrefCommand(inputOf(state));
  return {
    phase: state.phase,
    failure: state.failure,
    command,
    name: state.name,
    path: state.path,
    pathType: state.pathType,
    overlay: state.overlay,
    scaleX: state.scaleX,
    scaleY: state.scaleY,
    scaleZ: state.scaleZ,
    uniformScale: state.uniformScale,
    rotation: state.rotation,
    insertX: state.insertX,
    insertY: state.insertY,
    insertZ: state.insertZ,
    busy: shell.pending || state.phase === 'submitting',
    requestAttach,
    setName,
    setPath,
    setPathType,
    setOverlay,
    setScaleX,
    setScaleY,
    setScaleZ,
    setUniformScale,
    setRotation,
    setInsertX,
    setInsertY,
    setInsertZ,
    confirmAttach,
    closeAttach,
  };
}
