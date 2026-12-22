// The concept profile's Scene Tabs strip: the row of saved scenes under the
// drawing tabs, with the add-scene control at its end.
//
// The host owns the rows (`cad_scenes` -> `kind: "scenes"`). This component
// reads them on mount, on a document change and whenever the host's command
// log grows (a save/delete from the Scenes tray is a host command too), and it
// never invents a row: an unreadable answer shows the real error and a retry,
// and an empty answer shows the empty sentence.
//
// Clicking a tab dispatches the same `SCENE RESTORE <name>` line the Scenes
// tray uses; `+` dispatches `SCENE SAVE <name>` with the first unused automatic
// name. Both travel through the one shell funnel (`submitCommand`), never a
// second `cad_command` site. Queue admission is not completion: the action is
// settled by the next fresh `cad_status` (a new error fails it) and a save
// additionally waits for its row in a fresh `cad_scenes` read before it becomes
// active. The active tab lives in the chrome-local store shared with the
// Scenes tray panel; it resets on a document switch, clears when the row
// disappears and never guesses an initial active row.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import './concept-scene-tabs.css';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { invoke } from '../../host/invoke.ts';
import type { CadCommandResult } from '../../cad/cad-command.ts';
import { useRenderedDomain } from '../ui/use-domain.ts';
import { readScenes } from './scenes.ts';
import type { ScenesAnswer } from './scenes.ts';
import {
  activeSceneNameFor,
  activeSceneSnapshot,
  bindActiveSceneDocument,
  setActiveScene,
  subscribeActiveScene,
  syncActiveSceneScenes,
} from './active-scene.ts';
import {
  findSceneName,
  nextSceneName,
  sceneNameForCommand,
  sceneRestoreCommand,
  sceneSaveCommand,
  sceneTabsBaseline,
  sceneTabsFailureText,
  sceneTabsTransition,
  sceneTabsVisible,
} from './scene-tabs.ts';
import type {
  SceneTabsActionFailure,
  SceneTabsBaseline,
} from './scene-tabs.ts';

interface SceneTabsData {
  readonly phase: 'idle' | 'loading' | 'ready' | 'error';
  readonly answer: ScenesAnswer | null;
  readonly reason: string;
}

interface PendingSceneAction {
  readonly kind: 'restore' | 'save';
  readonly name: string;
  readonly baseline: SceneTabsBaseline<unknown>;
  /** Whether the accepted funnel result has already been observed. */
  readonly accepted: boolean;
}

interface SceneTabsProblem {
  readonly action: 'restore' | 'save';
  readonly failure: SceneTabsActionFailure;
}

export function ConceptSceneTabs() {
  const { t } = useI18n();
  const shell = useShell();
  const domain = useRenderedDomain(shell.status);
  const documentLabel = shell.status?.documentLabel ?? null;
  const commandLogLength = shell.status?.commandLog?.length ?? 0;
  const visible = sceneTabsVisible({
    domain,
    mobile: shell.mobile,
    cleanScreen: shell.cleanScreen,
    fileTabs: shell.chromeVisibility.fileTabs,
    viewer: shell.viewerMode,
    hasDocument: documentLabel !== null,
  });

  const [data, setData] = useState<SceneTabsData>({ phase: 'idle', answer: null, reason: '' });
  const [pending, setPending] = useState<PendingSceneAction | null>(null);
  const [problem, setProblem] = useState<SceneTabsProblem | null>(null);
  const [refreshNonce, setRefreshNonce] = useState(0);
  const pendingRef = useRef<PendingSceneAction | null>(null);
  pendingRef.current = pending;
  const readSequenceRef = useRef(0);
  const activeSnapshot = useSyncExternalStore(
    subscribeActiveScene,
    activeSceneSnapshot,
    activeSceneSnapshot,
  );
  const active = activeSceneNameFor(documentLabel, activeSnapshot);

  // A new drawing starts with no active scene and none of the previous
  // drawing's rows or messages.
  useEffect(() => {
    pendingRef.current = null;
    setPending(null);
    bindActiveSceneDocument(documentLabel);
    setProblem(null);
    setData({ phase: 'idle', answer: null, reason: '' });
  }, [documentLabel]);

  // Hiding the strip drops an in-flight action and its sentence; the active
  // scene is chrome-local and survives a clean-screen toggle.
  useEffect(() => {
    if (visible) return;
    pendingRef.current = null;
    setPending(null);
    setProblem(null);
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
      status: shell.status,
      commandResult: (shell.commandResult ?? null) as CadCommandResult | null,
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
    // A save waits for its row in a fresh read: only the accepted marker is
    // recorded here, and the read effect bumps itself to confirm.
    const acceptedPending: PendingSceneAction = { ...current, accepted: true };
    pendingRef.current = acceptedPending;
    setPending(acceptedPending);
    setRefreshNonce(value => value + 1);
  }, [visible, shell.status, shell.commandResult, pending, documentLabel]);

  /** Dispatch one real `SCENE` line and record the pre-submit snapshot. */
  const submitAction = (kind: 'restore' | 'save', rawName: string) => {
    if (!visible || pendingRef.current !== null || shell.pending) return;
    const name = sceneNameForCommand(rawName);
    if (name === null || !shell.canCommand('SCENE')) return;
    const command = kind === 'save' ? sceneSaveCommand(name) : sceneRestoreCommand(name);
    if (command === null) return;
    const nextPending: PendingSceneAction = {
      kind,
      name,
      baseline: sceneTabsBaseline(
        shell.status,
        (shell.commandResult ?? null) as CadCommandResult | null,
      ),
      accepted: false,
    };
    pendingRef.current = nextPending;
    setPending(nextPending);
    setProblem(null);
    void shell.submitCommand(command).catch((reason: unknown) => {
      if (pendingRef.current !== nextPending) return;
      pendingRef.current = null;
      setPending(null);
      setProblem({
        action: kind,
        failure: {
          kind: 'host',
          detail: reason instanceof Error ? reason.message : String(reason),
        },
      });
    });
  };

  if (!visible) return null;

  const scenes = data.answer?.scenes ?? [];
  const canScene = shell.canCommand('SCENE');
  const busy = pending !== null || shell.pending;
  const addDisabled = !canScene || busy || data.phase !== 'ready';
  const restoreDisabled = !canScene || busy;
  const loading = data.phase === 'idle' || data.phase === 'loading';
  const emptyText = scenes.length === 0
    ? loading
      ? t('concept.scene_tabs.loading')
      : data.phase === 'ready'
        ? t('concept.scene_tabs.empty')
        : null
    : null;
  const problemText = problem === null
    ? null
    : sceneTabsFailureText(t, problem.action, problem.failure);
  const dataText = data.phase === 'error'
    ? t('concept.scene_tabs.read_error', { reason: data.reason })
    : null;

  return (
    <div
      className="region concept-scene-tabs app-region"
      aria-busy={busy || loading ? true : undefined}
    >
      <div className="concept-scene-tabs__strip">
        <div
          className="concept-scene-tabs__tablist"
          role="tablist"
          aria-label={t('concept.scene_tabs.label')}
        >
          {scenes.map(scene => {
            const selected = active === scene.name;
            return (
              <button
                key={scene.name}
                type="button"
                role="tab"
                aria-selected={selected}
                className={['concept-scene-tabs__tab', selected ? 'is-active' : ''].filter(Boolean).join(' ')}
                disabled={restoreDisabled}
                title={canScene ? scene.name : t('concept.scene_tabs.unavailable')}
                onClick={() => submitAction('restore', scene.name)}
              >
                <span className="concept-scene-tabs__label">{scene.name}</span>
              </button>
            );
          })}
        </div>
        {emptyText !== null ? (
          <span className="concept-scene-tabs__empty">{emptyText}</span>
        ) : null}
        <button
          type="button"
          className="concept-scene-tabs__add"
          aria-label={t('concept.scene_tabs.add')}
          title={addDisabled ? t('concept.scene_tabs.unavailable') : t('concept.scene_tabs.add')}
          disabled={addDisabled}
          onClick={() => {
            const existing = scenes.map(scene => scene.name);
            const name = nextSceneName(existing, t('concept.scene_tabs.default_name'));
            submitAction('save', name);
          }}
        >
          <Icon name="plus" size={14} />
        </button>
      </div>
      {problemText !== null || dataText !== null ? (
        <div className="concept-scene-tabs__message" role="alert">
          {problemText !== null ? (
            <span className="concept-scene-tabs__message-text">{problemText}</span>
          ) : null}
          {dataText !== null ? (
            <span className="concept-scene-tabs__message-text">{dataText}</span>
          ) : null}
          {data.phase === 'error' ? (
            <button
              type="button"
              className="concept-scene-tabs__retry"
              onClick={() => setRefreshNonce(value => value + 1)}
            >
              {t('concept.scene_tabs.retry')}
            </button>
          ) : null}
        </div>
      ) : null}
    </div>
  );
}
