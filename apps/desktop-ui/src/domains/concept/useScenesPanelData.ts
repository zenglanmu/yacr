// The Scenes panel's read state and read effect, split out of the tray body so
// the body stays under the code-file ceiling. This module owns the refresh
// nonce, read state, in-flight request, problem, read sequence and the read
// effect; the body keeps the one command funnel, restore settlement, playback,
// menu, rename, selection, row keyboard and JSX. Every read still goes through
// the one read site and every write through the body's funnel.
import { useEffect, useRef, useState } from 'react';
import type { Dispatch, SetStateAction } from 'react';
import type { ShellStatus } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { findSceneName, sceneRenameStoredName } from './scene-tabs.ts';
import type { SceneTabsBaseline } from './scene-tabs.ts';
import { readScenes } from './scenes.ts';
import type { ScenesAnswer } from './scenes.ts';
import { renameActiveScene, setActiveScene, syncActiveSceneScenes } from './active-scene.ts';
import type { ScenePanelAction, ScenePanelActionFailure } from './scenes-panel.ts';

/** One scenes read's state; the last good answer survives a failed refresh. */
export type ScenesState =
  | { readonly phase: 'ready'; readonly answer: ScenesAnswer | null; readonly reason: '' }
  | { readonly phase: 'loading'; readonly answer: ScenesAnswer | null; readonly reason: '' }
  | { readonly phase: 'error'; readonly answer: ScenesAnswer | null; readonly reason: string };

/** One in-flight panel request, with the snapshot its outcome is read against. */
export interface PendingSceneAction {
  readonly kind: ScenePanelAction;
  readonly name: string;
  readonly renameTo?: string;
  readonly baseline: SceneTabsBaseline<ShellStatus | null>;
  /** Whether the accepted funnel result has already been observed. */
  readonly accepted: boolean;
}

/** The last failed panel request and the real words that explain it. */
export interface ScenePanelProblem {
  readonly action: ScenePanelAction;
  readonly failure: ScenePanelActionFailure;
  /** True when the failure stopped the panel's own play animation. */
  readonly playback?: boolean;
}

/**
 * The Scenes panel read state, in-flight request, problem and refresh nonce.
 *
 * The hook registers no effect: the body calls the read hook at the read
 * effect's original position so the playback, document reset, read, menu close
 * and settle effects keep their registration order. State and ref slots stay
 * in the same order the body used before the split.
 */
export function useScenesPanelData() {
  const [nonce, setNonce] = useState(0);
  const [state, setState] = useState<ScenesState>({ phase: 'ready', answer: null, reason: '' });
  const [pending, setPending] = useState<PendingSceneAction | null>(null);
  const [problem, setProblem] = useState<ScenePanelProblem | null>(null);
  const pendingRef = useRef<PendingSceneAction | null>(null);
  pendingRef.current = pending;
  const readSequenceRef = useRef(0);
  return {
    nonce,
    setNonce,
    state,
    setState,
    pending,
    setPending,
    problem,
    setProblem,
    pendingRef,
    readSequenceRef,
  };
}

interface ScenesPanelReadOptions {
  readonly documentLabel: string | null;
  readonly entityCount: number;
  readonly commandCount: number;
  readonly nonce: number;
  readonly readSequenceRef: { current: number };
  readonly pendingRef: { current: PendingSceneAction | null };
  readonly setState: Dispatch<SetStateAction<ScenesState>>;
  readonly setPending: Dispatch<SetStateAction<PendingSceneAction | null>>;
  readonly setProblem: Dispatch<SetStateAction<ScenePanelProblem | null>>;
  readonly playingRef: { readonly current: boolean };
  readonly stopPlayback: () => void;
  readonly finishRename: (fromName: string) => void;
}

/**
 * The Scenes read effect: a fresh `cad_scenes` read on document, status or
 * refresh-nonce changes, raced by sequence and liveness. The last good answer
 * survives a failed refresh; accepted save/delete/rename requests settle from
 * the fresh rows, and a rejected read reports them as unconfirmed.
 */
export function useScenesPanelRead({
  documentLabel,
  entityCount,
  commandCount,
  nonce,
  readSequenceRef,
  pendingRef,
  setState,
  setPending,
  setProblem,
  playingRef,
  stopPlayback,
  finishRename,
}: ScenesPanelReadOptions) {
  useEffect(() => {
    if (documentLabel === null) {
      setState({ phase: 'ready', answer: null, reason: '' });
      return undefined;
    }
    const sequence = readSequenceRef.current + 1;
    readSequenceRef.current = sequence;
    let live = true;
    setState(previous => ({ phase: 'loading', answer: previous.answer, reason: '' }));
    readScenes(invoke)
      .then(answer => {
        if (!live || readSequenceRef.current !== sequence) return;
        setState({ phase: 'ready', answer, reason: '' });
        const current = pendingRef.current;
        if (current !== null && current.accepted) {
          if (current.kind === 'save') {
            const stored = findSceneName(answer.scenes, current.name);
            pendingRef.current = null;
            setPending(null);
            if (stored !== null) {
              setProblem(null);
              setActiveScene(documentLabel, stored);
            } else {
              setProblem({ action: 'save', failure: { kind: 'unconfirmed' } });
            }
          } else if (current.kind === 'delete') {
            const remaining = findSceneName(answer.scenes, current.name);
            pendingRef.current = null;
            setPending(null);
            if (remaining === null) {
              setProblem(null);
            } else {
              setProblem({ action: 'delete', failure: { kind: 'unconfirmed' } });
            }
          } else if (current.kind === 'rename' && current.renameTo !== undefined) {
            // Shared with Scene Tabs: case-only renames confirm by stored spelling.
            const stored = sceneRenameStoredName(answer.scenes, current.name, current.renameTo);
            pendingRef.current = null;
            setPending(null);
            if (stored !== null) {
              setProblem(null);
              renameActiveScene(documentLabel, current.name, stored);
              finishRename(current.name);
            } else {
              setProblem({ action: 'rename', failure: { kind: 'unconfirmed' } });
            }
          }
        }
        syncActiveSceneScenes(documentLabel, answer.scenes.map(scene => scene.name));
      })
      .catch((error: unknown) => {
        if (!live || readSequenceRef.current !== sequence) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState(previous => ({ phase: 'error', answer: previous.answer, reason }));
        if (playingRef.current) stopPlayback();
        const current = pendingRef.current;
        if (current !== null && current.accepted && current.kind !== 'restore') {
          pendingRef.current = null;
          setPending(null);
          setProblem({ action: current.kind, failure: { kind: 'unconfirmed' } });
        }
      });
    return () => { live = false; };
  }, [documentLabel, entityCount, commandCount, nonce]);
}
