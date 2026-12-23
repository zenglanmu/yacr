// The Scene Tabs strip's read state, pending action settlement and data
// effects, split out of `ConceptSceneTabs.tsx` so the strip body keeps the
// inline rename, click queue, command funnel, menu wiring and JSX under the
// code-file ceiling. This module owns the read state, pending action, problem,
// refresh nonce, pending/read-sequence refs, the document and visibility
// resets, the one `cad_scenes` read effect and the transition settle effect.
// Every read still goes through this one site and every write through the
// body's command funnel.
import { useEffect, useRef, useState } from 'react';
import type { Dispatch, SetStateAction } from 'react';
import type { ShellStatus } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import type { CadCommandResult } from '../../cad/cad-command.ts';
import {
  findSceneName,
  sceneRenameStoredName,
  sceneTabsTransition,
} from './scene-tabs.ts';
import type {
  SceneTabsActionFailure,
  SceneTabsBaseline,
} from './scene-tabs.ts';
import { readScenes } from './scenes.ts';
import type { ScenesAnswer } from './scenes.ts';
import {
  bindActiveSceneDocument,
  renameActiveScene,
  setActiveScene,
  syncActiveSceneScenes,
} from './active-scene.ts';
import type { SceneRenameProblem } from './scenes-panel.ts';

/** One scenes read's state; the last good answer survives a failed refresh. */
export interface SceneTabsData {
  readonly phase: 'idle' | 'loading' | 'ready' | 'error';
  readonly answer: ScenesAnswer | null;
  readonly reason: string;
}

/** The real scene actions the strip can dispatch. */
export type SceneTabsActionKind = 'restore' | 'save' | 'rename' | 'update' | 'delete';

/** One in-flight scene action, with the snapshot its outcome is read against. */
export interface PendingSceneAction {
  readonly kind: SceneTabsActionKind;
  readonly name: string;
  readonly renameTo?: string;
  readonly baseline: SceneTabsBaseline<unknown>;
  /** Whether the accepted funnel result has already been observed. */
  readonly accepted: boolean;
}

/** The last failed scene action and the real words that explain it. */
export interface SceneTabsProblem {
  readonly action: SceneTabsActionKind;
  readonly failure: SceneTabsActionFailure;
}

/** The inline rename field values owned by the strip body. */
export interface SceneRenameEdit {
  /** The stored name of the row this field edits. */
  readonly from: string;
  /** The controlled draft, prefilled with the stored name. */
  readonly draft: string;
  /** The latest local refusal, cleared as soon as the draft changes. */
  readonly problem: SceneRenameProblem | null;
}

/**
 * The Scene Tabs read state, pending action, problem, refresh nonce and refs.
 *
 * The hook registers no effect: the body calls the read hook at the original
 * reset/read effect position so the focus, unmount, reset, read, settle,
 * rename-close and menu-close effects keep their registration order. State and
 * ref slots stay in the same order the body used before the split.
 */
export function useSceneTabsData() {
  const [data, setData] = useState<SceneTabsData>({ phase: 'idle', answer: null, reason: '' });
  const [pending, setPending] = useState<PendingSceneAction | null>(null);
  const [problem, setProblem] = useState<SceneTabsProblem | null>(null);
  const [refreshNonce, setRefreshNonce] = useState(0);
  const pendingRef = useRef<PendingSceneAction | null>(null);
  pendingRef.current = pending;
  const readSequenceRef = useRef(0);
  return {
    data,
    setData,
    pending,
    setPending,
    problem,
    setProblem,
    refreshNonce,
    setRefreshNonce,
    pendingRef,
    readSequenceRef,
  };
}

interface SceneTabsReadOptions {
  readonly visible: boolean;
  readonly documentLabel: string | null;
  readonly commandLogLength: number;
  readonly refreshNonce: number;
  readonly status: ShellStatus | null;
  readonly commandResult: CadCommandResult | null;
  readonly pending: PendingSceneAction | null;
  readonly data: SceneTabsData;
  readonly pendingRef: { current: PendingSceneAction | null };
  readonly readSequenceRef: { current: number };
  readonly setData: Dispatch<SetStateAction<SceneTabsData>>;
  readonly setPending: Dispatch<SetStateAction<PendingSceneAction | null>>;
  readonly setProblem: Dispatch<SetStateAction<SceneTabsProblem | null>>;
  readonly setRefreshNonce: Dispatch<SetStateAction<number>>;
  readonly setRename: Dispatch<SetStateAction<SceneRenameEdit | null>>;
  /** Close the body's controlled menu when the document or strip resets. */
  readonly closeMenu: () => void;
  /** Drop the body's queued single-click restore. */
  readonly clearRestoreTimer: () => void;
}

/**
 * The Scene Tabs reset, read and settle effects.
 *
 * The body calls this hook after the rename focus and unmount-timer effects,
 * so the document reset, visibility reset, read and settle effects register at
 * their original positions before the body's rename-close effect and the tab
 * menu's own close effect. The read is raced by sequence and liveness; the
 * last good answer survives a failed refresh and accepted save/rename/delete
 * actions settle from the fresh rows.
 */
export function useSceneTabsRead({
  visible,
  documentLabel,
  commandLogLength,
  refreshNonce,
  status,
  commandResult,
  pending,
  data,
  pendingRef,
  readSequenceRef,
  setData,
  setPending,
  setProblem,
  setRefreshNonce,
  setRename,
  closeMenu,
  clearRestoreTimer,
}: SceneTabsReadOptions) {
  // A new drawing starts with no active scene, editor, timer or messages.
  useEffect(() => {
    pendingRef.current = null;
    setPending(null);
    bindActiveSceneDocument(documentLabel);
    setProblem(null);
    setRename(null);
    closeMenu();
    clearRestoreTimer();
    setData({ phase: 'idle', answer: null, reason: '' });
  }, [documentLabel]);

  // Hiding the strip drops an in-flight action, a pending click and its
  // sentence; the active scene is chrome-local and survives a clean-screen
  // toggle.
  useEffect(() => {
    if (visible) return;
    pendingRef.current = null;
    setPending(null);
    setProblem(null);
    setRename(null);
    closeMenu();
    clearRestoreTimer();
  }, [visible]);

  // The read: mount, document change, any executed host command (the command
  // log grows once per executed command) and an explicit retry/confirmation.
  // A stale answer from an earlier read never overwrites a newer one.
  useEffect(() => {
    if (!visible || documentLabel === null) return undefined;
    const sequence = readSequenceRef.current + 1;
    readSequenceRef.current = sequence;
    let live = true;
    setData(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readScenes(invoke)
      .then(answer => {
        if (!live || readSequenceRef.current !== sequence) return;
        setData({ phase: 'ready', answer, reason: '' });
        const current = pendingRef.current;
        if (current !== null && current.kind === 'save' && current.accepted) {
          const stored = findSceneName(answer.scenes, current.name);
          if (stored !== null) {
            pendingRef.current = null;
            setPending(null);
            setProblem(null);
            setActiveScene(documentLabel, stored);
          } else {
            pendingRef.current = null;
            setPending(null);
            setProblem({ action: 'save', failure: { kind: 'unconfirmed' } });
          }
        } else if (
          current !== null
          && current.kind === 'rename'
          && current.accepted
          && current.renameTo !== undefined
        ) {
          const stored = sceneRenameStoredName(answer.scenes, current.name, current.renameTo);
          pendingRef.current = null;
          setPending(null);
          if (stored !== null) {
            setProblem(null);
            renameActiveScene(documentLabel, current.name, stored);
            setRename(previous => (
              previous !== null && previous.from === current.name ? null : previous
            ));
          } else {
            setProblem({ action: 'rename', failure: { kind: 'unconfirmed' } });
          }
        } else if (current !== null && current.kind === 'delete' && current.accepted) {
          const remaining = findSceneName(answer.scenes, current.name);
          pendingRef.current = null;
          setPending(null);
          if (remaining === null) {
            setProblem(null);
          } else {
            setProblem({ action: 'delete', failure: { kind: 'unconfirmed' } });
          }
        }
        syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name));
      })
      .catch((error: unknown) => {
        if (!live || readSequenceRef.current !== sequence) return;
        const reason = error instanceof Error ? error.message : String(error);
        setData(previous => ({ phase: 'error', answer: previous.answer, reason }));
        const current = pendingRef.current;
        if (current !== null && current.kind === 'save' && current.accepted) {
          pendingRef.current = null;
          setPending(null);
          setProblem({ action: 'save', failure: { kind: 'unconfirmed' } });
        } else if (current !== null && current.kind === 'rename' && current.accepted) {
          pendingRef.current = null;
          setPending(null);
          setProblem({ action: 'rename', failure: { kind: 'unconfirmed' } });
        } else if (current !== null && current.kind === 'delete' && current.accepted) {
          pendingRef.current = null;
          setPending(null);
          setProblem({ action: 'delete', failure: { kind: 'unconfirmed' } });
        } else if (current !== null && current.kind === 'update' && current.accepted) {
          pendingRef.current = null;
          setPending(null);
          setProblem({ action: 'update', failure: { kind: 'unconfirmed' } });
        }
      });
    return () => { live = false; };
  }, [visible, documentLabel, commandLogLength, refreshNonce]);

  // Settle one in-flight action from the next fresh command/status snapshot.
  useEffect(() => {
    if (!visible) return;
    const current = pendingRef.current;
    if (current === null) return;
    const transition = sceneTabsTransition({
      baseline: current.baseline,
      accepted: current.accepted,
      status,
      commandResult,
    });
    if (transition.kind === 'wait') return;
    if (transition.kind === 'failed') {
      pendingRef.current = null;
      setPending(null);
      setProblem({ action: current.kind, failure: transition.failure });
      return;
    }
    if (current.kind === 'restore') {
      pendingRef.current = null;
      setPending(null);
      setProblem(null);
      setActiveScene(documentLabel, current.name);
      setRefreshNonce(value => value + 1);
      return;
    }
    if (current.kind === 'update') {
      pendingRef.current = null;
      setPending(null);
      setProblem(null);
      setRefreshNonce(value => value + 1);
      return;
    }
    // A save or rename waits for its row in a fresh read: only the accepted
    // marker is recorded here, and the read effect bumps itself to confirm.
    const acceptedPending: PendingSceneAction = { ...current, accepted: true };
    pendingRef.current = acceptedPending;
    setPending(acceptedPending);
    setRefreshNonce(value => value + 1);
  }, [visible, status, commandResult, pending, documentLabel]);
}
