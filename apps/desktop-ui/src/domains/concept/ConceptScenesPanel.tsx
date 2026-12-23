// The Scenes tray body, split out of `tray-display-bodies.tsx` so both files
// stay under the code-file ceiling. It reads the host's own projection
// (`cad_scenes`) and writes only through the ordinary command path, so the
// commands own every refusal.
import React, { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { useI18n, useShell } from '../../context.ts';
import type { ShellStatus } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { Icon } from '../../icons.tsx';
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
  scenePanelFailureText,
  scenePanelMeta,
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
}

/**
 * The Scenes panel (SketchUp pages).
 *
 * Rows come from the host's `cad_scenes` read of `tables/scenes.json`; a row
 * click dispatches `SCENE RESTORE <name>` and the confirmed delete button
 * `SCENE DELETE <name>`, so every write goes through the one shell funnel and
 * the panel never mutates the document itself. The `+` tool saves the first
 * unused automatic name; the name field is the secondary path for an explicit
 * name; Update Scene re-saves the shared active row. Row information is only
 * the host's real space/style/3D values, and a save or delete is reported as
 * done only after a fresh read shows the row appeared (or disappeared).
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
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const [renaming, setRenaming] = useState<string | null>(null);
  const [renameDraft, setRenameDraft] = useState('');
  const [renameProblem, setRenameProblem] = useState<SceneRenameProblem | null>(null);
  const pendingRef = useRef<PendingSceneAction | null>(null);
  pendingRef.current = pending;
  const readSequenceRef = useRef(0);
  const activeSnapshot = useSyncExternalStore(
    subscribeActiveScene,
    activeSceneSnapshot,
    activeSceneSnapshot,
  );
  const active = activeSceneNameFor(documentLabel, activeSnapshot);

  // A new drawing starts with no local selection, draft or in-flight request.
  useEffect(() => {
    pendingRef.current = null;
    setPending(null);
    setProblem(null);
    bindActiveSceneDocument(documentLabel);
    setConfirmDelete(null);
    setRenaming(null); setRenameDraft(''); setRenameProblem(null);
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
        const current = pendingRef.current;
        if (current !== null && current.accepted && current.kind !== 'restore') {
          pendingRef.current = null;
          setPending(null);
          setProblem({ action: current.kind, failure: { kind: 'unconfirmed' } });
        }
      });
    return () => { live = false; };
  }, [documentLabel, entityCount, commandCount, nonce]);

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
      setProblem({ action: current.kind, failure: transition.failure });
      return;
    }
    if (current.kind === 'restore') {
      pendingRef.current = null;
      setPending(null);
      setProblem(null);
      setActiveScene(documentLabel, current.name);
      setNonce(value => value + 1);
      return;
    }
    if (current.kind === 'update') {
      // The update keeps the same active row; the fresh read refreshes the
      // row's facts without claiming a write when the host reported no change.
      pendingRef.current = null;
      setPending(null);
      setProblem(null);
      setNonce(value => value + 1);
      return;
    }
    // A save/delete waits for its row to appear/disappear in a fresh read; only
    // the accepted marker is recorded here and the read effect confirms it.
    const acceptedPending: PendingSceneAction = { ...current, accepted: true };
    pendingRef.current = acceptedPending;
    setPending(acceptedPending);
    setNonce(value => value + 1);
  }, [shell.status, shell.commandResult, pending, documentLabel]);

  if (documentLabel === null) {
    return <p className="concept-panel__hint">{t('concept.scenes.no_document')}</p>;
  }
  const scenes = state.answer?.scenes ?? [];
  const hasAnswer = state.answer !== null;
  const loading = state.phase === 'loading' || (state.phase === 'ready' && !hasAnswer);
  const canScene = shell.canCommand('SCENE');
  const busy = pending !== null || shell.pending;
  const addDisabled = !canScene || busy || state.phase !== 'ready' || !hasAnswer;
  const restoreDisabled = !canScene || busy;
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
      setProblem({
        action: kind,
        failure: {
          kind: 'host',
          detail: reason instanceof Error ? reason.message : String(reason),
        },
      });
    });
    return true;
  };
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
  const problemText = problem === null
    ? null
    : scenePanelFailureText(t, problem.action, problem.failure);

  return (
    <div
      className="concept-scenespanel"
      aria-busy={busy || loading ? true : undefined}
    >
      {state.phase === 'error' ? (
        <div className="concept-scenespanel__message" role="alert">
          <span className="concept-scenespanel__message-text">
            {t('concept.scenes.error', { reason: state.reason })}
          </span>
          <button
            type="button"
            className="concept-scenespanel__retry"
            onClick={() => setNonce(value => value + 1)}
          >
            {t('concept.scenes.retry')}
          </button>
        </div>
      ) : null}
      {problemText !== null ? (
        <div className="concept-scenespanel__message" role="alert">
          <span className="concept-scenespanel__message-text">{problemText}</span>
        </div>
      ) : null}
      <div className="concept-scenespanel__toolbar">
        <button
          type="button"
          className="concept-scenespanel__tool"
          aria-label={t('concept.scenes.add')}
          title={addDisabled ? unavailableTitle : t('concept.scenes.add')}
          disabled={addDisabled}
          onClick={addScene}
        >
          <Icon name="plus" size={14} />
        </button>
      </div>
      {scenes.length === 0 ? (
        state.phase !== 'error' ? (
          <p className="concept-scenespanel__state">
            {loading ? t('concept.scenes.loading') : t('concept.scenes.empty')}
          </p>
        ) : null
      ) : (
        <ul className="concept-scenespanel__list" aria-label={t('concept.scenes.list_label')}>
          {scenes.map(scene => {
            const isActive = active === scene.name;
            const meta = scenePanelMeta(scene, t('concept.scenes.three_d'));
            return (
              <li
                key={scene.name}
                className="concept-scenespanel__row"
                data-active={isActive ? 'true' : undefined}
              >
                <div className="concept-scenespanel__card">
                  <button
                    type="button"
                    className="concept-scenespanel__scene"
                    aria-current={isActive ? 'true' : undefined}
                    disabled={restoreDisabled}
                    title={canScene ? t('concept.scenes.restore') : unavailableTitle}
                    onClick={() => { submitAction('restore', scene.name); }}
                  >
                    <span
                      className="concept-scenespanel__thumb"
                      role="img"
                      aria-label={t('concept.scenes.thumbnail_unavailable')}
                      title={t('concept.scenes.thumbnail_unavailable')}
                    >
                      <Icon name="image" size={18} />
                    </span>
                    <span className="concept-scenespanel__text">
                      <span className="concept-scenespanel__name">{scene.name}</span>
                      {meta.length > 0 ? (
                        <span className="concept-scenespanel__meta">{meta.join(' · ')}</span>
                      ) : null}
                    </span>
                  </button>
                  <button
                    type="button"
                    className="concept-scenespanel__delete"
                    aria-label={t('concept.scenes.delete')}
                    title={canScene ? t('concept.scenes.delete') : unavailableTitle}
                    disabled={!canScene || busy}
                    onClick={() => setConfirmDelete(scene.name)}
                  >
                    <Icon name="trash" size={14} />
                  </button>
                </div>
                {confirmDelete === scene.name ? (
                  <div className="concept-scenespanel__confirm">
                    <span className="concept-scenespanel__confirm-text">
                      {t('concept.scenes.delete_confirm', { name: scene.name })}
                    </span>
                    <button
                      type="button"
                      className="concept-scenespanel__confirm-yes"
                      disabled={!canScene || busy}
                      onClick={() => { submitAction('delete', scene.name); }}
                    >
                      {t('concept.scenes.confirm_delete')}
                    </button>
                    <button
                      type="button"
                      className="concept-scenespanel__confirm-no"
                      onClick={() => setConfirmDelete(null)}
                    >
                      {t('concept.scenes.cancel')}
                    </button>
                  </div>
                ) : null}
                {isActive && renaming === scene.name ? (
                  <div className="concept-scenespanel__rename-editor">
                    <input type="text" className="concept-scenespanel__rename-input" value={renameDraft} aria-label={t('concept.scenes.rename_input')} placeholder={t('concept.scenes.rename_input')} autoFocus disabled={busy} onChange={event => { setRenameDraft(event.currentTarget.value); setRenameProblem(null); }} onKeyDown={event => { if (event.key === 'Enter') { event.preventDefault(); submitRename(); } else if (event.key === 'Escape') { event.preventDefault(); cancelRename(); } }} />
                    <button type="button" className="concept-scenespanel__rename-confirm" disabled={busy || !canScene} onClick={submitRename}>{t('concept.scenes.rename_confirm')}</button>
                    <button type="button" className="concept-scenespanel__rename-cancel" onClick={cancelRename}>{t('concept.scenes.cancel')}</button>
                    {renameProblem !== null ? <span className="concept-scenespanel__rename-error" role="alert">{sceneRenameProblemText(t, renameProblem)}</span> : null}
                  </div>
                ) : null}
              </li>
            );
          })}
        </ul>
      )}
      {state.answer !== null && state.answer.truncated ? (
        <p className="concept-scenespanel__note">
          {t('concept.scenes.truncated', {
            shown: scenes.length,
            total: state.answer.total,
          })}
        </p>
      ) : null}
      <div className="concept-scenespanel__custom">
        <input
          type="text"
          className="concept-scenespanel__input"
          value={name}
          placeholder={t('concept.scenes.name')}
          aria-label={t('concept.scenes.name')}
          disabled={!canScene || busy}
          onChange={event => setName(event.currentTarget.value)}
        />
        <button
          type="button"
          className="concept-scenespanel__save"
          disabled={saveDisabled}
          onClick={saveNamed}
        >
          {t('concept.scenes.save')}
        </button>
      </div>
      <div className="concept-scenespanel__actions">
        <button
          type="button"
          className="concept-scenespanel__update"
          title={updateTitle}
          disabled={updateDisabled}
          onClick={updateScene}
        >
          {t('concept.scenes.update')}
        </button>
        <button
          type="button"
          className="concept-scenespanel__rename"
          title={renameTitle}
          disabled={updateDisabled}
          onClick={() => { if (active !== null) { setRenaming(active); setRenameDraft(active); setRenameProblem(null); setConfirmDelete(null); setProblem(null); } }}
        >
          {t('concept.scenes.rename')}
        </button>
      </div>
      <p className="concept-scenespanel__hint">{t('concept.scenes.hint')}</p>
    </div>
  );
}
