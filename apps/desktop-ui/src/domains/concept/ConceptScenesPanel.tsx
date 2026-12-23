// The Scenes tray body, split out of `tray-display-bodies.tsx`. The read,
// rename editor, selection and keyboard wiring and the one command funnel stay
// here; the header, list, row, controls and overlay are display-only modules,
// playback lives in its own hook, the row menu and delete confirmation live in
// `useScenePanelMenu.ts`, and writes go through the one command funnel so the
// commands own every refusal.
import React, {
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import { useI18n, useShell } from '../../context.ts';
import type { ShellStatus } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { readScenes } from './scenes.ts';
import type { ScenesAnswer } from './scenes.ts';
import {
  findSceneName,
  nextSceneName,
  sceneNameForCommand,
  sceneRenameStoredName,
  sceneRestoreCommand,
  sceneSaveCommand,
  sceneTabsBaseline,
  sceneTabsTransition,
} from './scene-tabs.ts';
import type { SceneTabsBaseline } from './scene-tabs.ts';
import {
  sceneDeleteCommand,
  scenePanelFailureReason,
  scenePanelFailureText,
  scenePlayAvailable,
  sceneRenamePanelCommand,
  sceneRenameProblemText,
  sceneRenameValidationError,
  sceneUpdateCommand,
} from './scenes-panel.ts';
import type {
  ScenePanelAction,
  ScenePanelActionFailure,
  SceneRenameProblem,
} from './scenes-panel.ts';
import {
  activeSceneNameFor,
  activeSceneSnapshot,
  bindActiveSceneDocument,
  renameActiveScene,
  setActiveScene,
  subscribeActiveScene,
  syncActiveSceneScenes,
} from './active-scene.ts';
import { ScenePanelContextMenu } from './ScenePanelContextMenu.tsx';
import { ScenesPanelHeader } from './ScenesPanelHeader.tsx';
import { ScenesPanelList } from './ScenesPanelList.tsx';
import { ScenesPanelActions } from './ScenesPanelActions.tsx';
import { sceneRowFocusByKey } from './scene-row-focus.ts';
import { useScenesPlayback } from './useScenesPlayback.ts';
import { useScenePanelMenu, useScenePanelMenuState } from './useScenePanelMenu.ts';
import './concept-scenes-panel.css';
import type { CadCommandResult } from '../../cad/cad-command.ts';

/** One scenes read's state; the last good answer survives a failed refresh. */
type ScenesState =
  | { readonly phase: 'ready'; readonly answer: ScenesAnswer | null; readonly reason: '' }
  | { readonly phase: 'loading'; readonly answer: ScenesAnswer | null; readonly reason: '' }
  | { readonly phase: 'error'; readonly answer: ScenesAnswer | null; readonly reason: string };

/** One in-flight panel request, with the snapshot its outcome is read against. */
interface PendingSceneAction {
  readonly kind: ScenePanelAction;
  readonly name: string;
  readonly renameTo?: string;
  readonly baseline: SceneTabsBaseline<ShellStatus | null>;
  /** Whether the accepted funnel result has already been observed. */
  readonly accepted: boolean;
}

/** The last failed panel request and the real words that explain it. */
interface ScenePanelProblem {
  readonly action: ScenePanelAction;
  readonly failure: ScenePanelActionFailure;
  /** True when the failure stopped the panel's own play animation. */
  readonly playback?: boolean;
}

/**
 * The Scenes panel: rows from `cad_scenes`; actions dispatch real `SCENE`
 * lines through the one funnel, confirmed only by a fresh read.
 */
export function ScenesBody() {
  const { t } = useI18n();
  const shell = useShell();
  const documentLabel = shell.status?.documentLabel ?? null;
  const entityCount = shell.status?.entityCount ?? null;
  const commandCount = shell.status?.commandLog?.length ?? 0;
  const [name, setName] = useState('');
  const [nonce, setNonce] = useState(0);
  const [state, setState] = useState<ScenesState>({ phase: 'ready', answer: null, reason: '' });
  const [pending, setPending] = useState<PendingSceneAction | null>(null);
  const [problem, setProblem] = useState<ScenePanelProblem | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [renameDraft, setRenameDraft] = useState('');
  const [renameProblem, setRenameProblem] = useState<SceneRenameProblem | null>(null);
  const pendingRef = useRef<PendingSceneAction | null>(null);
  pendingRef.current = pending;
  const readSequenceRef = useRef(0);
  const submitActionRef = useRef<
    (kind: ScenePanelAction, rawName: string, rawTarget?: string) => boolean
  >(() => false);
  const activeSnapshot = useSyncExternalStore(
    subscribeActiveScene,
    activeSceneSnapshot,
    activeSceneSnapshot,
  );
  const active = activeSceneNameFor(documentLabel, activeSnapshot);
  const scenes = state.answer?.scenes ?? [];
  const hasAnswer = state.answer !== null;
  const canScene = shell.canCommand('SCENE');
  const actionBusy = pending !== null || shell.pending;
  const ready = state.phase === 'ready' && hasAnswer;
  const {
    menu,
    setMenu,
    confirmDelete,
    setConfirmDelete,
    requestDeleteConfirm,
    cancelDeleteConfirm,
  } = useScenePanelMenuState();
  const editing = renaming !== null || confirmDelete !== null || menu !== null;
  const playAvailable = scenePlayAvailable({
    canScene,
    ready,
    sceneCount: scenes.length,
    busy: actionBusy,
    editing,
  });
  const {
    playing,
    playingRef,
    playAwaitingRef,
    playConfirmedRef,
    startPlayback,
    stopPlayback,
    scheduleNextPlayStep,
    playDelayDraft,
    playDelayError,
    changePlayDelay,
    normalizePlayDelayDraft,
    playDelayKeyDown,
    resetPlayDelay,
  } = useScenesPlayback({
    documentLabel,
    scenes,
    active,
    activeSnapshot,
    playAvailable,
    submitActionRef,
    onStart: () => {
      setMenu(null);
      setConfirmDelete(null);
      setRenaming(null); setRenameDraft(''); setRenameProblem(null);
      setProblem(null);
    },
  });
  const busy = actionBusy || playing;
  const restoreDisabled = !canScene || busy;

  // A new drawing starts with no local selection, draft or in-flight request.
  useEffect(() => {
    stopPlayback();
    pendingRef.current = null;
    setPending(null);
    setProblem(null);
    bindActiveSceneDocument(documentLabel);
    setConfirmDelete(null);
    setRenaming(null); setRenameDraft(''); setRenameProblem(null);
    setMenu(null);
    setName('');
  }, [documentLabel]);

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
              setRenaming(previous => (previous === current.name ? null : previous));
              setRenameDraft('');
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

  const {
    menuRow,
    menuModel,
    openRowMenu,
    openRowMenuByKey,
    dismissRowMenu,
    runRowMenu,
    runDeleteConfirm,
  } = useScenePanelMenu({
    readState: state,
    scenes,
    active,
    canScene,
    busy,
    ready,
    restoreDisabled,
    renaming: renaming !== null,
    playingRef,
    stopPlayback,
    submitAction: (kind, name) => submitAction(kind, name),
    beginRename: name => beginRename(name),
    menu,
    setMenu,
    confirmDelete,
    setConfirmDelete,
  });

  // Settle the in-flight request from the next fresh command/status snapshot.
  useEffect(() => {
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
      if (playingRef.current && current.kind === 'restore') {
        stopPlayback();
        setProblem({ action: current.kind, failure: transition.failure, playback: true });
      } else {
        setProblem({ action: current.kind, failure: transition.failure });
      }
      return;
    }
    if (current.kind === 'restore') {
      pendingRef.current = null;
      setPending(null);
      setProblem(null);
      const playbackStep = playingRef.current && playAwaitingRef.current === current.name;
      if (playbackStep) {
        playAwaitingRef.current = null;
        playConfirmedRef.current = current.name;
      }
      setActiveScene(documentLabel, current.name);
      setNonce(value => value + 1);
      if (playbackStep) {
        scheduleNextPlayStep();
      } else if (playingRef.current) {
        stopPlayback();
      }
      return;
    }
    if (current.kind === 'update') {
      // The update keeps the same active row; the fresh read refreshes its facts.
      pendingRef.current = null;
      setPending(null);
      setProblem(null);
      setNonce(value => value + 1);
      return;
    }
    // A save/delete waits for its row to appear/disappear in a fresh read.
    const acceptedPending: PendingSceneAction = { ...current, accepted: true };
    pendingRef.current = acceptedPending;
    setPending(acceptedPending);
    setNonce(value => value + 1);
  }, [shell.status, shell.commandResult, pending, documentLabel]);

  if (documentLabel === null) {
    return <p className="concept-panel__hint">{t('concept.scenes.no_document')}</p>;
  }
  const loading = state.phase === 'loading' || (state.phase === 'ready' && !hasAnswer);
  const errorReason = state.phase === 'error' ? state.reason : null;
  const addDisabled = !canScene || busy || state.phase !== 'ready' || !hasAnswer;
  const namedValid = sceneNameForCommand(name) !== null;
  const saveDisabled = !canScene || busy || !namedValid || state.phase !== 'ready' || !hasAnswer;
  const activeInList = active !== null && scenes.some(scene => scene.name === active);
  const updateDisabled = !canScene || busy || active === null || !activeInList
    || state.phase !== 'ready' || !hasAnswer;
  const unavailableTitle = t('concept.scenes.unavailable');
  const updateTitle = !canScene
    ? unavailableTitle
    : active === null || !activeInList
      ? t('concept.scenes.update_unavailable')
      : updateDisabled
        ? unavailableTitle
        : t('concept.scenes.update');
  const renameTitle = !canScene ? unavailableTitle
    : active === null || !activeInList ? t('concept.scenes.rename_unavailable')
      : updateDisabled ? unavailableTitle : t('concept.scenes.rename');
  const playDisabled = !playing && !playAvailable;
  const playDisabledTitle = !canScene || !ready || actionBusy || editing
    ? unavailableTitle
    : t('concept.scenes.play_disabled');
  const playTitle = playing
    ? t('concept.scenes.stop')
    : playDisabled
      ? playDisabledTitle
      : t('concept.scenes.play_hint');
  const menuMessage = menu !== null && menuRow !== null && menu.phase === 'confirmDelete'
    ? t('concept.scenes.delete_confirm', { name: menuRow.name })
    : null;

  /** Dispatch one real `SCENE` line through the one funnel. */
  const submitAction = (kind: ScenePanelAction, rawName: string, rawTarget?: string): boolean => {
    if (pendingRef.current !== null || shell.pending) return false;
    const sceneName = sceneNameForCommand(rawName);
    if (sceneName === null || !shell.canCommand('SCENE')) return false;
    const targetName = rawTarget === undefined ? null : sceneNameForCommand(rawTarget);
    if (kind === 'rename' && targetName === null) return false;
    const command = kind === 'save'
      ? sceneSaveCommand(sceneName)
      : kind === 'restore'
        ? sceneRestoreCommand(sceneName)
        : kind === 'update'
          ? sceneUpdateCommand(sceneName)
          : kind === 'rename'
            ? sceneRenamePanelCommand(sceneName, targetName ?? '')
          : sceneDeleteCommand(sceneName);
    if (command === null) return false;
    const nextPending: PendingSceneAction = {
      kind,
      name: sceneName,
      renameTo: targetName ?? undefined,
      baseline: sceneTabsBaseline(
        shell.status,
        (shell.commandResult ?? null) as CadCommandResult | null,
      ),
      accepted: false,
    };
    pendingRef.current = nextPending;
    setPending(nextPending);
    setProblem(null);
    setConfirmDelete(null);
    if (kind !== 'rename') { setRenaming(null); setRenameDraft(''); setRenameProblem(null); }
    void shell.submitCommand(command).catch((reason: unknown) => {
      if (pendingRef.current !== nextPending) return;
      pendingRef.current = null;
      setPending(null);
      const playback = kind === 'restore' && playingRef.current;
      if (playback) stopPlayback();
      setProblem({
        action: kind,
        failure: {
          kind: 'host',
          detail: reason instanceof Error ? reason.message : String(reason),
        },
        playback,
      });
    });
    return true;
  };
  submitActionRef.current = submitAction;
  const addScene = () => {
    const existing = scenes.map(scene => scene.name);
    submitAction('save', nextSceneName(existing, t('concept.scenes.default_name')));
  };
  const saveNamed = () => {
    if (submitAction('save', name)) setName('');
  };
  const updateScene = () => {
    if (active === null) return;
    submitAction('update', active);
  };
  const cancelRename = () => { setRenaming(null); setRenameDraft(''); setRenameProblem(null); };
  const submitRename = () => {
    if (renaming === null) return;
    const invalid = sceneRenameValidationError(
      renaming, renameDraft, scenes.map(scene => scene.name));
    if (invalid !== null) { setRenameProblem(invalid); return; }
    const target = renameDraft.trim();
    if (target === renaming) { cancelRename(); return; }
    if (submitAction('rename', renaming, target)) setRenameProblem(null);
  };
  const beginRename = (rowName: string) => {
    if (restoreDisabled) return;
    setMenu(null);
    setProblem(null);
    setRenaming(rowName);
    setRenameDraft(rowName);
    setRenameProblem(null);
    setConfirmDelete(null);
  };
  // Arrow Up/Down/Home/End move focus between painted row main buttons;
  // Enter/Space, IME, modifier chords and open editors/confirm/menu stay out.
  const navigateRow = (rowName: string, event: React.KeyboardEvent<HTMLButtonElement>): boolean => {
    if (event.defaultPrevented || event.target !== event.currentTarget) return false;
    const scope = event.currentTarget.closest('.concept-scenespanel__list');
    const buttons = scope === null ? [] : Array.from(scope.querySelectorAll<HTMLButtonElement>('button.concept-scenespanel__scene:not(:disabled)'));
    const handled = sceneRowFocusByKey(
      buttons, rowName, event.key, event.nativeEvent.isComposing || event.keyCode === 229,
      { ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey },
      { renaming: renaming !== null, confirming: confirmDelete !== null, menuOpen: menu !== null },
    );
    if (!handled) return false;
    event.preventDefault(); event.stopPropagation();
    return true;
  };
  // F2/Delete on a focused scene row only open the existing inline rename or
  // delete confirmation; nested controls keep their own keys.
  const rowKeyTargetAllowed = (target: EventTarget | null): boolean => {
    if (!(target instanceof Element)) return true;
    if (target.closest('input, textarea, select') !== null) return false;
    if (target.closest('.concept-scenespanel__confirm') !== null) return false;
    if (target.closest('.concept-scenespanel__rename-editor') !== null) return false;
    const button = target.closest('button');
    return button === null || button.classList.contains('concept-scenespanel__scene');
  };
  const rowKeyDown = (rowName: string, event: React.KeyboardEvent<HTMLButtonElement>) => {
    if (navigateRow(rowName, event)) return;
    if (openRowMenuByKey(rowName, event)) return;
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    if (event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
    if (event.key !== 'F2' && event.key !== 'Delete') return;
    if (!rowKeyTargetAllowed(event.target)) return;
    if (event.key === 'F2') {
      if (restoreDisabled || renaming !== null || confirmDelete !== null || menu !== null) return;
      event.preventDefault();
      event.stopPropagation();
      beginRename(rowName);
      return;
    }
    if (restoreDisabled || renaming !== null || menu !== null) return;
    event.preventDefault();
    event.stopPropagation();
    requestDeleteConfirm(rowName);
  };
  const problemText = problem === null
    ? null
    : problem.playback === true
      ? t('concept.scenes.play_failed', { reason: scenePanelFailureReason(t, problem.failure) })
      : scenePanelFailureText(t, problem.action, problem.failure);
  const renameProblemText = renameProblem === null
    ? null
    : sceneRenameProblemText(t, renameProblem);

  return (
    <div
      className="concept-scenespanel"
      aria-busy={busy || loading ? true : undefined}
    >
      <ScenesPanelHeader errorReason={errorReason} problemText={problemText}
        addDisabled={addDisabled} unavailableTitle={unavailableTitle}
        onRetry={() => setNonce(value => value + 1)} onAdd={addScene} />
      <ScenesPanelList
        scenes={scenes} active={active} canScene={canScene} busy={busy} unavailableTitle={unavailableTitle}
        restoreDisabled={restoreDisabled} renaming={renaming} confirmDelete={confirmDelete} menuOpen={menu !== null}
        renameDraft={renameDraft} renameProblemText={renameProblemText} errorPhase={state.phase === 'error'} loading={loading}
        truncated={state.answer !== null && state.answer.truncated} total={state.answer?.total ?? 0}
        onContextMenu={openRowMenu} onRestore={name => { submitAction('restore', name); }}
        onDeleteRequest={requestDeleteConfirm} onConfirmDelete={runDeleteConfirm}
        onCancelDelete={cancelDeleteConfirm} onRowKeyDown={rowKeyDown}
        onRenameDraftChange={raw => { setRenameDraft(raw); setRenameProblem(null); }}
        onRenameKeyDown={event => { if (event.key === 'Enter') { event.preventDefault(); submitRename(); } else if (event.key === 'Escape') { event.preventDefault(); cancelRename(); } }}
        onSubmitRename={submitRename} onCancelRename={cancelRename}
      />
      <ScenesPanelActions
        name={name} canScene={canScene} busy={busy} saveDisabled={saveDisabled} onNameChange={setName} onSave={saveNamed}
        playing={playing} playTitle={playTitle} playDisabled={playDisabled} onTogglePlay={playing ? stopPlayback : startPlayback}
        playDelayDraft={playDelayDraft} playDelayError={playDelayError} changePlayDelay={changePlayDelay}
        normalizePlayDelayDraft={normalizePlayDelayDraft} playDelayKeyDown={playDelayKeyDown} resetPlayDelay={resetPlayDelay}
        updateDisabled={updateDisabled} updateTitle={updateTitle} onUpdate={updateScene} renameTitle={renameTitle}
        onRename={() => { if (active !== null) { setRenaming(active); setRenameDraft(active); setRenameProblem(null); setConfirmDelete(null); setProblem(null); } }}
      />
      {menu !== null && menuRow !== null && menuModel !== null ? (
        <ScenePanelContextMenu
          menu={menuModel}
          anchor={{ x: menu.x, y: menu.y }}
          label={t('concept.scenes.menu_label')}
          message={menuMessage}
          onRun={runRowMenu}
          onDismiss={dismissRowMenu}
        />
      ) : null}
    </div>
  );
}
