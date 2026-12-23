// The concept profile's Scene Tabs strip: the row of saved scenes under the
// drawing tabs, with the add-scene control at its end.
//
// The host owns the rows (`cad_scenes` -> `kind: "scenes"`). This component
// reads them on mount, on a document change, whenever the host's command log
// grows and on an explicit retry, and never invents a row: an unreadable
// answer shows the real error and a retry, an empty answer the empty sentence.
//
// Tab clicks and `+` dispatch real `SCENE RESTORE`/`SCENE SAVE` lines through
// the one shell funnel (`submitCommand`), never a second `cad_command` site.
// Queue admission is not completion: the next fresh `cad_status` settles the
// action and a save also waits for its row in a fresh `cad_scenes` read. An
// inline rename, a controlled context menu and Shift+F10/ContextMenu drive the
// same strip: Enter submits, Escape/blur cancels, delete asks for a second
// confirming step. The active tab lives in the shared chrome-local store.
//
// The display-only tab strip and message row live in `SceneTabStrip.tsx`; the
// context-menu overlay in `SceneTabContextMenu.tsx`. This module owns every
// state owner, ref, effect, host read, command funnel, focus return and
// keyboard/menu handler.
import React, {
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import './concept-scene-tabs.css';
import { useI18n, useShell } from '../../context.ts';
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
import {
  sceneDeleteCommand,
  sceneRenameValidationError,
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
  sceneTabsBaseline,
  sceneTabsTransition,
  sceneTabsVisible,
  SCENE_TAB_MENU_CONFIRM_ITEMS,
  SCENE_TAB_MENU_ITEMS,
  SCENE_TAB_CLICK_DELAY_MS,
} from './scene-tabs.ts';
import type {
  SceneTabMenuItem,
  SceneTabsActionFailure,
  SceneTabsBaseline,
} from './scene-tabs.ts';
import { SceneTabContextMenu } from './SceneTabContextMenu.tsx';
import { SceneTabStrip, SceneTabsMessage } from './SceneTabStrip.tsx';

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
  const changeRenameDraft = (value: string) => {
    if (busy) return;
    setRename(previous => (previous === null ? null : { ...previous, draft: value, problem: null }));
  };
  const renameBlur = () => {
    if (pendingRef.current === null) cancelRename();
  };
  const addScene = () => {
    const existing = scenes.map(scene => scene.name);
    const name = nextSceneName(existing, t('concept.scene_tabs.default_name'));
    submitAction('save', name);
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
      <SceneTabStrip
        scenes={scenes}
        active={active}
        rename={rename}
        renameInputRef={renameInputRef}
        canScene={canScene}
        busy={busy}
        restoreDisabled={restoreDisabled}
        addDisabled={addDisabled}
        loading={loading}
        phase={data.phase}
        queueRestore={queueRestore}
        openTabMenu={openTabMenu}
        openTabMenuByKey={openTabMenuByKey}
        beginRename={beginRename}
        changeRenameDraft={changeRenameDraft}
        submitRename={submitRename}
        cancelRename={cancelRename}
        renameBlur={renameBlur}
        addScene={addScene}
      />
      <SceneTabsMessage
        data={data}
        problem={problem}
        rename={rename}
        onRetry={() => setRefreshNonce(value => value + 1)}
      />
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
