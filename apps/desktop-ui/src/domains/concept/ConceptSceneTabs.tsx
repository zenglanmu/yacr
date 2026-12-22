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
//
// A double-click or F2 on a tab opens a controlled rename field in the tab's
// place (prefilled, focused with its text selected): Enter submits
// `SCENE RENAME <old> <new>` through the same funnel, Escape or leaving the
// field cancels without a command. The local validation and the quote-aware
// line builder are the Scenes panel's own helpers. Mouse clicks on a tab wait
// briefly before restoring so the first click of a double-click never restores
// a scene on its way to the rename field; keyboard activation still restores
// at once. A rename is confirmed only by a fresh list that shows the new name
// (and, unless the change is case-only, no longer shows the old one); only
// then does the shared active name follow the edited row, and only when that
// row was the active one. A failed or unconfirmed rename keeps the field open
// with the host's own words so it can be retried or cancelled.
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
  renameActiveScene,
  setActiveScene,
  subscribeActiveScene,
  syncActiveSceneScenes,
} from './active-scene.ts';
import { sceneRenameValidationError, sceneRenameProblemText } from './scenes-panel.ts';
import type { SceneRenameProblem } from './scenes-panel.ts';
import {
  findSceneName,
  nextSceneName,
  sceneNameForCommand,
  sceneRenameCommand,
  sceneRenameStoredName,
  sceneRestoreCommand,
  sceneSaveCommand,
  sceneTabClickIntent,
  sceneTabsBaseline,
  sceneTabsFailureText,
  sceneTabsTransition,
  sceneTabsVisible,
  SCENE_TAB_CLICK_DELAY_MS,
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

type SceneTabsActionKind = 'restore' | 'save' | 'rename';

interface PendingSceneAction {
  readonly kind: SceneTabsActionKind;
  readonly name: string;
  readonly renameTo?: string;
  readonly baseline: SceneTabsBaseline<unknown>;
  /** Whether the accepted funnel result has already been observed. */
  readonly accepted: boolean;
}

interface SceneTabsProblem {
  readonly action: SceneTabsActionKind;
  readonly failure: SceneTabsActionFailure;
}

interface SceneRenameEdit {
  /** The stored name of the row this field edits. */
  readonly from: string;
  /** The controlled draft, prefilled with the stored name. */
  readonly draft: string;
  /** The latest local refusal, cleared as soon as the draft changes. */
  readonly problem: SceneRenameProblem | null;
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
  const [rename, setRename] = useState<SceneRenameEdit | null>(null);
  const [refreshNonce, setRefreshNonce] = useState(0);
  const pendingRef = useRef<PendingSceneAction | null>(null);
  pendingRef.current = pending;
  const readSequenceRef = useRef(0);
  const restoreTimerRef = useRef<number | null>(null);
  const restoreActionRef = useRef<
    (kind: SceneTabsActionKind, rawName: string, rawTarget?: string) => boolean
  >(() => false);
  const clearRestoreTimer = () => {
    if (restoreTimerRef.current !== null) {
      window.clearTimeout(restoreTimerRef.current);
      restoreTimerRef.current = null;
    }
  };
  const activeSnapshot = useSyncExternalStore(
    subscribeActiveScene,
    activeSceneSnapshot,
    activeSceneSnapshot,
  );
  const active = activeSceneNameFor(documentLabel, activeSnapshot);
  const busy = pending !== null || shell.pending;
  const renameFrom = rename?.from ?? null;
  const renameInputRef = useRef<HTMLInputElement | null>(null);

  // A failed rename keeps its field open; put focus back so Enter can retry
  // and Escape can cancel without reaching for the mouse.
  useEffect(() => {
    if (renameFrom === null || busy) return;
    renameInputRef.current?.focus();
  }, [renameFrom, busy]);

  // A pending single-click restore must not fire after the strip goes away.
  useEffect(() => () => { clearRestoreTimer(); }, []);

  // A new drawing starts with no active scene, editor, timer or messages.
  useEffect(() => {
    pendingRef.current = null;
    setPending(null);
    bindActiveSceneDocument(documentLabel);
    setProblem(null);
    setRename(null);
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
    // A save or rename waits for its row in a fresh read: only the accepted
    // marker is recorded here, and the read effect bumps itself to confirm.
    const acceptedPending: PendingSceneAction = { ...current, accepted: true };
    pendingRef.current = acceptedPending;
    setPending(acceptedPending);
    setRefreshNonce(value => value + 1);
  }, [visible, shell.status, shell.commandResult, pending, documentLabel]);

  // A row renamed or deleted elsewhere closes its inline editor; an in-flight
  // rename keeps the editor until its fresh list confirms or refuses it.
  useEffect(() => {
    if (rename === null) return;
    if (pending !== null && pending.kind === 'rename') return;
    if (data.phase !== 'ready' || data.answer === null) return;
    if (!data.answer.scenes.some(scene => scene.name === rename.from)) setRename(null);
  }, [rename, pending, data]);

  /** Dispatch one real `SCENE` line and record the pre-submit snapshot. */
  const submitAction = (
    kind: SceneTabsActionKind,
    rawName: string,
    rawTarget?: string,
  ): boolean => {
    if (!visible || pendingRef.current !== null || shell.pending) return false;
    const name = sceneNameForCommand(rawName);
    if (name === null || !shell.canCommand('SCENE')) return false;
    const targetName = rawTarget === undefined ? null : sceneNameForCommand(rawTarget);
    if (kind === 'rename' && targetName === null) return false;
    const command = kind === 'save'
      ? sceneSaveCommand(name)
      : kind === 'rename'
        ? sceneRenameCommand(name, targetName ?? '')
        : sceneRestoreCommand(name);
    if (command === null) return false;
    const nextPending: PendingSceneAction = {
      kind,
      name,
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
  // A deferred mouse click restores with the latest shell snapshot, not the
  // one captured when the click was queued.
  restoreActionRef.current = submitAction;

  if (!visible) return null;

  const scenes = data.answer?.scenes ?? [];
  const canScene = shell.canCommand('SCENE');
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
  const renameProblemText = rename !== null && rename.problem !== null
    ? sceneRenameProblemText(t, rename.problem)
    : null;
  const dataText = data.phase === 'error'
    ? t('concept.scene_tabs.read_error', { reason: data.reason })
    : null;

  const cancelRename = () => {
    setRename(null);
    setProblem(previous => (
      previous !== null && previous.action === 'rename' ? null : previous
    ));
  };
  const beginRename = (name: string) => {
    if (restoreDisabled) return;
    clearRestoreTimer();
    setProblem(null);
    setRename({ from: name, draft: name, problem: null });
  };
  const queueRestore = (name: string, detail: number) => {
    if (restoreDisabled) return;
    const intent = sceneTabClickIntent(detail);
    clearRestoreTimer();
    if (intent === 'ignore') return;
    if (intent === 'restore') {
      restoreActionRef.current('restore', name);
      return;
    }
    restoreTimerRef.current = window.setTimeout(() => {
      restoreTimerRef.current = null;
      restoreActionRef.current('restore', name);
    }, SCENE_TAB_CLICK_DELAY_MS);
  };
  const submitRename = () => {
    if (rename === null || restoreDisabled) return;
    const invalid = sceneRenameValidationError(
      rename.from,
      rename.draft,
      scenes.map(scene => scene.name),
    );
    if (invalid !== null) {
      setRename({ ...rename, problem: invalid });
      return;
    }
    const target = rename.draft.trim();
    if (target === rename.from) {
      cancelRename();
      return;
    }
    if (submitAction('rename', rename.from, target)) {
      setRename({ ...rename, draft: target, problem: null });
    }
  };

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
            if (rename !== null && rename.from === scene.name) {
              return (
                <div
                  key={scene.name}
                  className={[
                    'concept-scene-tabs__tab',
                    'concept-scene-tabs__tab--editing',
                    selected ? 'is-active' : '',
                  ].filter(Boolean).join(' ')}
                >
                  <input
                    ref={renameInputRef}
                    type="text"
                    className="concept-scene-tabs__rename-input"
                    value={rename.draft}
                    aria-label={t('concept.scene_tabs.rename_input')}
                    aria-invalid={rename.problem !== null ? true : undefined}
                    placeholder={t('concept.scene_tabs.rename_input')}
                    autoFocus
                    readOnly={busy}
                    onFocus={event => { event.currentTarget.select(); }}
                    onChange={event => {
                      if (busy) return;
                      const value = event.currentTarget.value;
                      setRename(previous => (
                        previous === null ? null : { ...previous, draft: value, problem: null }
                      ));
                    }}
                    onKeyDown={event => {
                      if (event.nativeEvent.isComposing) return;
                      if (event.key === 'Enter') {
                        event.preventDefault();
                        event.stopPropagation();
                        submitRename();
                      } else if (event.key === 'Escape') {
                        event.preventDefault();
                        event.stopPropagation();
                        cancelRename();
                      }
                    }}
                    onBlur={() => {
                      if (pendingRef.current === null) cancelRename();
                    }}
                  />
                </div>
              );
            }
            return (
              <button
                key={scene.name}
                type="button"
                role="tab"
                aria-selected={selected}
                aria-keyshortcuts="F2"
                className={['concept-scene-tabs__tab', selected ? 'is-active' : ''].filter(Boolean).join(' ')}
                disabled={restoreDisabled}
                title={canScene ? scene.name : t('concept.scene_tabs.unavailable')}
                onClick={event => { queueRestore(scene.name, event.detail); }}
                onDoubleClick={event => {
                  event.preventDefault();
                  beginRename(scene.name);
                }}
                onKeyDown={event => {
                  if (event.key === 'F2') {
                    event.preventDefault();
                    event.stopPropagation();
                    beginRename(scene.name);
                  }
                }}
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
      {problemText !== null || renameProblemText !== null || dataText !== null ? (
        <div className="concept-scene-tabs__message" role="alert">
          {problemText !== null ? (
            <span className="concept-scene-tabs__message-text">{problemText}</span>
          ) : null}
          {renameProblemText !== null ? (
            <span className="concept-scene-tabs__message-text">{renameProblemText}</span>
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
