// The Scenes tray body, split out of `tray-display-bodies.tsx` so both files
// stay under the code-file ceiling. It reads the host's own projection
// (`cad_scenes`) and writes only through the ordinary command path, so the
// commands own every refusal.
//
// Right-clicking a real scene row opens a controlled menu with the panel's own
// real capabilities: restore, update the active row, open that row's inline
// rename editor, or delete behind a confirming second step. The menu reuses the
// Scene Tabs menu model and never changes the active row by opening.
import React, {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import { useI18n, useShell } from '../../context.ts';
import type { ShellStatus } from '../../context.ts';
import { invoke } from '../../host/invoke.ts';
import { Icon } from '../../icons.tsx';
import {
  edgeEnabledIndex,
  nextEnabledIndex,
  placeContextMenu,
} from '../../commands/context-menu.ts';
import { readScenes } from './scenes.ts';
import type { ScenesAnswer } from './scenes.ts';
import {
  buildSceneTabMenu,
  findSceneName,
  nextSceneName,
  sceneNameForCommand,
  sceneRenameStoredName,
  sceneRestoreCommand,
  sceneSaveCommand,
  sceneTabDeleteConfirmMenu,
  sceneTabMenuItems,
  sceneTabsBaseline,
  sceneTabsTransition,
  SCENE_TAB_MENU_CONFIRM_ITEMS,
  SCENE_TAB_MENU_ITEMS,
} from './scene-tabs.ts';
import type {
  SceneTabMenuItem,
  SceneTabMenuModel,
  SceneTabsBaseline,
} from './scene-tabs.ts';
import {
  SCENE_PLAY_DELAY_MS,
  sceneDeleteCommand,
  scenePanelFailureReason,
  scenePanelFailureText,
  scenePanelMeta,
  scenePlayAvailable,
  scenePlayOrder,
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
  /** True when the failure stopped the panel's own play animation. */
  readonly playback?: boolean;
}

interface ScenePanelMenuState {
  /** The stored name of the real row this menu belongs to. */
  readonly rowName: string;
  readonly x: number;
  readonly y: number;
  readonly phase: 'main' | 'confirmDelete';
  readonly trigger: HTMLButtonElement | null;
}

interface ScenePanelMenuProps {
  readonly menu: SceneTabMenuModel;
  readonly anchor: { readonly x: number; readonly y: number };
  readonly label: string;
  readonly message: string | null;
  readonly onRun: (item: SceneTabMenuItem) => void;
  readonly onDismiss: (restoreFocus: boolean) => void;
}

/**
 * The scene row's context-menu overlay.
 *
 * It uses the shared pure placement and enabled-item navigation helpers from
 * `commands/context-menu.ts`: the focused root drives `aria-activedescendant`,
 * arrows/Home/End walk enabled rows, Enter/Space run, Escape/Tab close with
 * focus restored to the row, and an outside press, window blur, resize or
 * scroll dismisses. No backdrop intercepts the press outside.
 */
function ScenePanelContextMenu({
  menu,
  anchor,
  label,
  message,
  onRun,
  onDismiss,
}: ScenePanelMenuProps) {
  const { t } = useI18n();
  const rootRef = useRef<HTMLDivElement | null>(null);
  const [placed, setPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);
  const [activeIndex, setActiveIndex] = useState(-1);
  const items = useMemo(() => sceneTabMenuItems(menu), [menu]);
  const indexById = useMemo(
    () => new Map(items.map((item, index) => [item.id, index])),
    [items],
  );

  useLayoutEffect(() => {
    const node = rootRef.current;
    if (node === null) return;
    const rect = node.getBoundingClientRect();
    setPlaced(placeContextMenu({
      anchor,
      size: { width: rect.width, height: rect.height },
      viewport: { width: window.innerWidth, height: window.innerHeight },
    }));
  }, [anchor, items, t]);

  useEffect(() => {
    rootRef.current?.focus?.({ preventScroll: true });
  }, []);

  // A phase change is a different menu (main vs confirming delete): start
  // with no active item so a stale index never selects a removed row.
  useEffect(() => {
    setActiveIndex(-1);
  }, [menu]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.isComposing || event.keyCode === 229) return;
      const key = event.key;
      const close = () => {
        event.preventDefault();
        event.stopPropagation();
        onDismiss(true);
      };
      if (key === 'Escape' || key === 'Tab') {
        close();
        return;
      }
      if (key === 'ArrowDown' || key === 'ArrowUp') {
        event.preventDefault();
        event.stopPropagation();
        setActiveIndex(index => nextEnabledIndex(items, index, key === 'ArrowDown' ? 1 : -1));
        return;
      }
      if (key === 'Home' || key === 'End') {
        event.preventDefault();
        event.stopPropagation();
        setActiveIndex(edgeEnabledIndex(items, key === 'Home' ? 'first' : 'last'));
        return;
      }
      if (key === 'Enter' || key === ' ' || key === 'Spacebar') {
        event.preventDefault();
        event.stopPropagation();
        const item = items[activeIndex];
        if (item?.enabled === true) onRun(item);
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [items, activeIndex, onDismiss, onRun]);

  useEffect(() => {
    const dismiss = () => onDismiss(false);
    const contains = (target: EventTarget | null): boolean => {
      const root = rootRef.current;
      return Boolean(root && target && typeof target === 'object' && root.contains(target as Node));
    };
    const onPointerDown = (event: PointerEvent) => {
      if (!contains(event.target)) dismiss();
    };
    const onScroll = (event: Event) => {
      if (!contains(event.target)) dismiss();
    };
    document.addEventListener('pointerdown', onPointerDown, true);
    window.addEventListener('blur', dismiss);
    window.addEventListener('resize', dismiss);
    window.addEventListener('scroll', onScroll, true);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true);
      window.removeEventListener('blur', dismiss);
      window.removeEventListener('resize', dismiss);
      window.removeEventListener('scroll', onScroll, true);
    };
  }, [onDismiss]);

  const activeItem = items[activeIndex];
  const activeId = activeItem ? `concept-scenespanel-menu-item-${activeItem.id}` : undefined;
  return (
    <div
      ref={rootRef}
      className={['concept-scenespanel__menu', placed ? '' : 'is-unplaced'].filter(Boolean).join(' ')}
      role="menu"
      tabIndex={-1}
      aria-label={label}
      aria-activedescendant={activeId}
      style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
      data-yacr-scenes-panel-menu="row"
      onContextMenu={event => event.preventDefault()}
    >
      {message !== null ? (
        <div className="concept-scenespanel__menu-message">{message}</div>
      ) : null}
      {menu.sections.map((section, sectionIndex) => (
        <React.Fragment key={section.id}>
          {sectionIndex > 0 ? (
            <div className="concept-scenespanel__menu-separator" role="separator" />
          ) : null}
          {section.items.map(item => {
            const index = indexById.get(item.id) ?? -1;
            const disabled = item.enabled !== true;
            return (
              <button
                key={item.id}
                id={`concept-scenespanel-menu-item-${item.id}`}
                type="button"
                role="menuitem"
                tabIndex={-1}
                className={[
                  'concept-scenespanel__menu-item',
                  disabled ? 'is-disabled' : '',
                  index === activeIndex ? 'is-active' : '',
                ].filter(Boolean).join(' ')}
                aria-disabled={disabled ? 'true' : undefined}
                title={t(item.titleKey)}
                onMouseEnter={() => {
                  if (!disabled) setActiveIndex(index);
                }}
                onClick={() => {
                  if (!disabled) onRun(item);
                }}
              >
                <span className="concept-scenespanel__menu-label">{t(item.key)}</span>
              </button>
            );
          })}
        </React.Fragment>
      ))}
    </div>
  );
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
  const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);
  const [playing, setPlaying] = useState(false);
  const pendingRef = useRef<PendingSceneAction | null>(null);
  pendingRef.current = pending;
  const playingRef = useRef(false);
  const playTimerRef = useRef<number | null>(null);
  const playQueueRef = useRef<readonly string[]>([]);
  const playIndexRef = useRef(0);
  const playAwaitingRef = useRef<string | null>(null);
  const playConfirmedRef = useRef<string | null>(null);
  const playSubmitRef = useRef<() => void>(() => {});
  const playDocumentRef = useRef<string | null>(null);
  const sceneNamesRef = useRef<readonly string[]>([]);
  const readSequenceRef = useRef(0);
  const activeSnapshot = useSyncExternalStore(
    subscribeActiveScene,
    activeSceneSnapshot,
    activeSceneSnapshot,
  );
  const active = activeSceneNameFor(documentLabel, activeSnapshot);
  const documentRef = useRef<string | null>(documentLabel);
  documentRef.current = documentLabel;

  const clearPlayTimer = () => {
    if (playTimerRef.current !== null) {
      window.clearTimeout(playTimerRef.current);
      playTimerRef.current = null;
    }
  };

  // Session-local playback; a restore already accepted settles normally.
  const stopPlayback = () => {
    clearPlayTimer();
    playingRef.current = false;
    playQueueRef.current = [];
    playIndexRef.current = 0;
    playAwaitingRef.current = null;
    playConfirmedRef.current = null;
    setPlaying(false);
  };

  const scheduleNextPlayStep = () => {
    if (!playingRef.current) return;
    if (playIndexRef.current >= playQueueRef.current.length) {
      stopPlayback();
      return;
    }
    clearPlayTimer();
    playTimerRef.current = window.setTimeout(() => {
      playTimerRef.current = null;
      if (!playingRef.current) return;
      if (documentRef.current !== playDocumentRef.current) {
        stopPlayback();
        return;
      }
      playSubmitRef.current();
    }, SCENE_PLAY_DELAY_MS);
  };

  // A click outside Play/Stop ends playback before it reaches a row or the tabs.
  useEffect(() => {
    if (!playing) return undefined;
    const onPointerDown = (event: PointerEvent) => {
      const target = event.target;
      if (target instanceof Element && target.closest('.concept-scenespanel__play') !== null) return;
      stopPlayback();
    };
    document.addEventListener('pointerdown', onPointerDown, true);
    return () => document.removeEventListener('pointerdown', onPointerDown, true);
  }, [playing]);

  // Unmounting (closing the tray) drops the timer; StrictMode is unharmed.
  useEffect(() => () => {
    if (playTimerRef.current !== null) {
      window.clearTimeout(playTimerRef.current);
      playTimerRef.current = null;
    }
    playingRef.current = false;
    playQueueRef.current = [];
  }, []);

  // Another surface (tabs, a reset, a fresh list) changed active: stop.
  useEffect(() => {
    if (!playingRef.current) return;
    if (active !== null && active === playAwaitingRef.current) return;
    if (playConfirmedRef.current !== null && active === playConfirmedRef.current) return;
    if (active === null && playConfirmedRef.current === null
      && activeSnapshot.document === documentRef.current) return;
    stopPlayback();
  }, [active, activeSnapshot]);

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

  // A row that disappeared from a fresh list closes its menu.
  useEffect(() => {
    if (menu === null) return;
    if (state.phase !== 'ready' || state.answer === null) return;
    if (!state.answer.scenes.some(scene => scene.name === menu.rowName)) setMenu(null);
  }, [menu, state]);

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
  const sceneNames = scenes.map(scene => scene.name);
  sceneNamesRef.current = sceneNames;
  const hasAnswer = state.answer !== null;
  const loading = state.phase === 'loading' || (state.phase === 'ready' && !hasAnswer);
  const canScene = shell.canCommand('SCENE');
  const actionBusy = pending !== null || shell.pending;
  const busy = actionBusy || playing;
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
  const ready = state.phase === 'ready' && hasAnswer;
  const editing = renaming !== null || confirmDelete !== null || menu !== null;
  const playAvailable = scenePlayAvailable({
    canScene,
    ready,
    sceneCount: scenes.length,
    busy: actionBusy,
    editing,
  });
  const playDisabled = !playing && !playAvailable;
  const playDisabledTitle = !canScene || !ready || actionBusy || editing
    ? unavailableTitle
    : t('concept.scenes.play_disabled');
  const playTitle = playing
    ? t('concept.scenes.stop')
    : playDisabled
      ? playDisabledTitle
      : t('concept.scenes.play_hint');
  const menuRow = menu === null
    ? null
    : (scenes.find(scene => scene.name === menu.rowName) ?? null);
  const menuModel = menu !== null && menuRow !== null
    ? menu.phase === 'confirmDelete'
      ? sceneTabDeleteConfirmMenu({
        name: menuRow.name,
        activeName: active,
        canScene,
        busy,
        ready,
        renaming: renaming !== null,
      })
      : buildSceneTabMenu({
        name: menuRow.name,
        activeName: active,
        canScene,
        busy,
        ready,
        renaming: renaming !== null,
      })
    : null;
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
  const openRowMenu = (rowName: string, event: React.MouseEvent<HTMLLIElement>) => {
    event.preventDefault();
    event.stopPropagation();
    if (playingRef.current) { stopPlayback(); return; }
    if (restoreDisabled || renaming !== null) return;
    const target = event.target;
    if (target instanceof Element) {
      const button = target.closest('button');
      if (button !== null && !button.classList.contains('concept-scenespanel__scene')) return;
      if (target.closest('input, textarea, select') !== null) return;
      if (target.closest('.concept-scenespanel__confirm') !== null) return;
      if (target.closest('.concept-scenespanel__rename-editor') !== null) return;
    }
    const trigger = event.currentTarget.querySelector<HTMLButtonElement>(
      '.concept-scenespanel__scene',
    );
    setConfirmDelete(null);
    setMenu({
      rowName,
      x: event.clientX,
      y: event.clientY,
      phase: 'main',
      trigger,
    });
  };
  const dismissRowMenu = (restoreFocus: boolean) => {
    const trigger = menu?.trigger ?? null;
    setMenu(null);
    if (restoreFocus) trigger?.focus?.({ preventScroll: true });
  };
  const runRowMenu = (item: SceneTabMenuItem) => {
    const current = menu;
    const row = menuRow;
    if (current === null || row === null || !item.enabled) {
      setMenu(null);
      return;
    }
    if (current.phase === 'confirmDelete') {
      dismissRowMenu(true);
      if (item.id === SCENE_TAB_MENU_CONFIRM_ITEMS.confirm) {
        submitAction('delete', row.name);
      }
      return;
    }
    switch (item.id) {
      case SCENE_TAB_MENU_ITEMS.restore:
        dismissRowMenu(true);
        submitAction('restore', row.name);
        break;
      case SCENE_TAB_MENU_ITEMS.update:
        dismissRowMenu(true);
        submitAction('update', row.name);
        break;
      case SCENE_TAB_MENU_ITEMS.rename:
        setMenu(null);
        beginRename(row.name);
        break;
      case SCENE_TAB_MENU_ITEMS.delete:
        setMenu({ ...current, phase: 'confirmDelete' });
        break;
      default:
        setMenu(null);
        break;
    }
  };
  const submitPlayStep = () => {
    if (!playingRef.current) return;
    const order = playQueueRef.current;
    const index = playIndexRef.current;
    if (index >= order.length) {
      stopPlayback();
      return;
    }
    const target = order[index];
    if (!sceneNamesRef.current.includes(target)) {
      stopPlayback();
      return;
    }
    playIndexRef.current = index + 1;
    playAwaitingRef.current = target;
    if (!submitAction('restore', target)) stopPlayback();
  };
  playSubmitRef.current = submitPlayStep;
  const startPlayback = () => {
    if (playingRef.current || !playAvailable) return;
    clearPlayTimer();
    setMenu(null);
    setConfirmDelete(null);
    setRenaming(null); setRenameDraft(''); setRenameProblem(null);
    setProblem(null);
    playQueueRef.current = scenePlayOrder(scenes, active);
    playIndexRef.current = 0;
    playAwaitingRef.current = null;
    playConfirmedRef.current = null;
    playDocumentRef.current = documentLabel;
    playingRef.current = true;
    setPlaying(true);
    submitPlayStep();
  };
  const problemText = problem === null
    ? null
    : problem.playback === true
      ? t('concept.scenes.play_failed', { reason: scenePanelFailureReason(t, problem.failure) })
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
                onContextMenu={event => { openRowMenu(scene.name, event); }}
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
                {renaming === scene.name ? (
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
          className="concept-scenespanel__play"
          data-playing={playing ? 'true' : undefined}
          aria-label={playing ? t('concept.scenes.stop') : t('concept.scenes.play')}
          title={playTitle}
          disabled={playDisabled}
          onClick={playing ? stopPlayback : startPlayback}
        >
          {playing ? t('concept.scenes.stop') : t('concept.scenes.play')}
        </button>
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
