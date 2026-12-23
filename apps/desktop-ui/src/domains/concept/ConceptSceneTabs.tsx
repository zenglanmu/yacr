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
//
// Right-clicking a tab opens a controlled context menu with the strip's real
// capabilities: restore the scene, update it when it is the active row, open
// the existing inline rename editor, or delete it behind a confirming second
// step. The menu reads the same admission gates as the buttons, carries a
// neutral title on every disabled item and never changes the active row by
// opening. Delete dispatches only after the confirming item is chosen; the
// fresh scene list confirms the row disappeared and clears a deleted active
// name through the shared store.
//
// A focused tab button also answers Shift+F10 and the ContextMenu key with the
// same controlled menu, anchored at that button's own box and restoring focus
// to it on dismissal; plain F10 stays the application's polar key.
import React, {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import './concept-scene-tabs.css';
import { useI18n, useShell } from '../../context.ts';
import { Icon } from '../../icons.tsx';
import { invoke } from '../../host/invoke.ts';
import type { CadCommandResult } from '../../cad/cad-command.ts';
import {
  edgeEnabledIndex,
  nextEnabledIndex,
  placeContextMenu,
} from '../../commands/context-menu.ts';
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
import {
  sceneDeleteCommand,
  sceneRenameValidationError,
  sceneRenameProblemText,
  sceneUpdateCommand,
} from './scenes-panel.ts';
import type { SceneRenameProblem } from './scenes-panel.ts';
import {
  buildSceneTabMenu,
  findSceneName,
  nextSceneName,
  sceneNameForCommand,
  sceneRenameCommand,
  sceneRenameStoredName,
  sceneRestoreCommand,
  sceneSaveCommand,
  sceneTabDeleteConfirmMenu,
  sceneTabClickIntent,
  sceneTabContextMenuKey,
  sceneTabMenuAllowed,
  sceneTabMenuAnchor,
  sceneTabMenuItems,
  sceneTabsBaseline,
  sceneTabsFailureText,
  sceneTabsTransition,
  sceneTabsVisible,
  SCENE_TAB_MENU_CONFIRM_ITEMS,
  SCENE_TAB_MENU_ITEMS,
  SCENE_TAB_CLICK_DELAY_MS,
} from './scene-tabs.ts';
import type {
  SceneTabMenuItem,
  SceneTabMenuModel,
  SceneTabsActionFailure,
  SceneTabsBaseline,
} from './scene-tabs.ts';

interface SceneTabsData {
  readonly phase: 'idle' | 'loading' | 'ready' | 'error';
  readonly answer: ScenesAnswer | null;
  readonly reason: string;
}

type SceneTabsActionKind = 'restore' | 'save' | 'rename' | 'update' | 'delete';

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

interface SceneTabMenuState {
  /** The stored name of the real row this menu belongs to. */
  readonly rowName: string;
  readonly x: number;
  readonly y: number;
  readonly phase: 'main' | 'confirmDelete';
  readonly trigger: HTMLButtonElement | null;
}

interface SceneTabContextMenuProps {
  readonly menu: SceneTabMenuModel;
  readonly anchor: { readonly x: number; readonly y: number };
  readonly label: string;
  readonly message: string | null;
  readonly onRun: (item: SceneTabMenuItem) => void;
  readonly onDismiss: (restoreFocus: boolean) => void;
}

/**
 * The scene tab's context-menu overlay.
 *
 * It uses the shared pure placement and enabled-item navigation helpers from
 * `commands/context-menu.ts`: the focused root drives `aria-activedescendant`,
 * arrows/Home/End walk enabled rows, Enter/Space run, Escape/Tab close with
 * focus restored to the tab, and an outside press, window blur, resize or
 * scroll dismisses. No backdrop intercepts the press outside.
 */
function SceneTabContextMenu({
  menu,
  anchor,
  label,
  message,
  onRun,
  onDismiss,
}: SceneTabContextMenuProps) {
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
  const activeId = activeItem ? `concept-scene-tabs-menu-item-${activeItem.id}` : undefined;
  return (
    <div
      ref={rootRef}
      className={['concept-scene-tabs__menu', placed ? '' : 'is-unplaced'].filter(Boolean).join(' ')}
      role="menu"
      tabIndex={-1}
      aria-label={label}
      aria-activedescendant={activeId}
      style={{ left: `${placed?.left ?? 0}px`, top: `${placed?.top ?? 0}px` }}
      data-yacr-scene-tab-menu="row"
      onContextMenu={event => event.preventDefault()}
    >
      {message !== null ? (
        <div className="concept-scene-tabs__menu-message">{message}</div>
      ) : null}
      {menu.sections.map((section, sectionIndex) => (
        <React.Fragment key={section.id}>
          {sectionIndex > 0 ? (
            <div className="concept-scene-tabs__menu-separator" role="separator" />
          ) : null}
          {section.items.map(item => {
            const index = indexById.get(item.id) ?? -1;
            const disabled = item.enabled !== true;
            return (
              <button
                key={item.id}
                id={`concept-scene-tabs-menu-item-${item.id}`}
                type="button"
                role="menuitem"
                tabIndex={-1}
                className={[
                  'concept-scene-tabs__menu-item',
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
                <span className="concept-scene-tabs__menu-label">{t(item.key)}</span>
              </button>
            );
          })}
        </React.Fragment>
      ))}
    </div>
  );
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
  const [menu, setMenu] = useState<SceneTabMenuState | null>(null);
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
    setMenu(null);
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
    setMenu(null);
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
  }, [visible, shell.status, shell.commandResult, pending, documentLabel]);

  // A row renamed or deleted elsewhere closes its inline editor; an in-flight
  // rename keeps the editor until its fresh list confirms or refuses it.
  useEffect(() => {
    if (rename === null) return;
    if (pending !== null && pending.kind === 'rename') return;
    if (data.phase !== 'ready' || data.answer === null) return;
    if (!data.answer.scenes.some(scene => scene.name === rename.from)) setRename(null);
  }, [rename, pending, data]);

  // A row deleted or renamed elsewhere closes its menu; an in-flight delete
  // keeps it out of the way because its run path closed the menu first.
  useEffect(() => {
    if (menu === null) return;
    if (data.phase !== 'ready' || data.answer === null) return;
    if (!data.answer.scenes.some(scene => scene.name === menu.rowName)) setMenu(null);
  }, [menu, data]);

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
        : kind === 'update'
          ? sceneUpdateCommand(name)
          : kind === 'delete'
            ? sceneDeleteCommand(name)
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
  const ready = data.phase === 'ready' && data.answer !== null;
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
        renaming: rename !== null,
      })
      : buildSceneTabMenu({
        name: menuRow.name,
        activeName: active,
        canScene,
        busy,
        ready,
        renaming: rename !== null,
      })
    : null;
  const menuMessage = menu !== null && menuRow !== null && menu.phase === 'confirmDelete'
    ? t('concept.scene_tabs.delete_confirm', { name: menuRow.name })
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
    setMenu(null);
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
  // Shift+F10 / ContextMenu on a focused tab button open the same controlled
  // tab menu as a right-click, anchored at that button's own painted box.
  // Only the tab button itself answers; IME composition, modified variants and
  // every other key fall through. A recognized gesture is consumed even when
  // the gate refuses it, so plain F10 and the browser menu never see it.
  const openTabMenuByKey = (name: string, event: React.KeyboardEvent<HTMLButtonElement>): boolean => {
    const key = sceneTabContextMenuKey(
      event.key,
      event.nativeEvent.isComposing || event.keyCode === 229,
      { ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey },
    );
    if (key === null || event.target !== event.currentTarget) return false;
    if (!event.currentTarget.classList.contains('concept-scene-tabs__tab')) return false;
    event.preventDefault();
    event.stopPropagation();
    const allowed = sceneTabMenuAllowed({
      busy,
      restoreDisabled,
      renaming: rename !== null,
      menuOpen: menu !== null,
    });
    if (!allowed) return true;
    const anchor = sceneTabMenuAnchor(event.currentTarget.getBoundingClientRect());
    clearRestoreTimer();
    setMenu({
      rowName: name,
      x: anchor.x,
      y: anchor.y,
      phase: 'main',
      trigger: event.currentTarget,
    });
    return true;
  };
  const openTabMenu = (name: string, event: React.MouseEvent<HTMLButtonElement>) => {
    event.preventDefault();
    event.stopPropagation();
    if (restoreDisabled || rename !== null) return;
    clearRestoreTimer();
    setMenu({
      rowName: name,
      x: event.clientX,
      y: event.clientY,
      phase: 'main',
      trigger: event.currentTarget,
    });
  };
  const dismissTabMenu = (restoreFocus: boolean) => {
    const trigger = menu?.trigger ?? null;
    setMenu(null);
    if (restoreFocus) trigger?.focus?.({ preventScroll: true });
  };
  const runTabMenu = (item: SceneTabMenuItem) => {
    const current = menu;
    const row = menuRow;
    if (current === null || row === null) {
      setMenu(null);
      return;
    }
    if (current.phase === 'confirmDelete') {
      dismissTabMenu(true);
      if (item.id === SCENE_TAB_MENU_CONFIRM_ITEMS.confirm) {
        submitAction('delete', row.name);
      }
      return;
    }
    switch (item.id) {
      case SCENE_TAB_MENU_ITEMS.restore:
        dismissTabMenu(true);
        submitAction('restore', row.name);
        break;
      case SCENE_TAB_MENU_ITEMS.update:
        dismissTabMenu(true);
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
                onContextMenu={event => { openTabMenu(scene.name, event); }}
                onDoubleClick={event => {
                  event.preventDefault();
                  beginRename(scene.name);
                }}
                onKeyDown={event => {
                  if (openTabMenuByKey(scene.name, event)) return;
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
      {menu !== null && menuRow !== null && menuModel !== null ? (
        <SceneTabContextMenu
          menu={menuModel}
          anchor={{ x: menu.x, y: menu.y }}
          label={t('concept.scene_tabs.menu_label')}
          message={menuMessage}
          onRun={runTabMenu}
          onDismiss={dismissTabMenu}
        />
      ) : null}
    </div>
  );
}
