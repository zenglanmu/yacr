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
// context-menu overlay in `SceneTabContextMenu.tsx`; the controlled menu
// state, model and handlers in `useSceneTabMenu.ts`; the read state, pending
// settlement, reset/read/settle effects and active-row sync in
// `useSceneTabsData.ts`. This module keeps the inline rename, click queue,
// command funnel, focus/close effects and JSX.
import {
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from 'react';
import './concept-scene-tabs.css';
import { useI18n, useShell } from '../../context.ts';
import type { CadCommandResult } from '../../cad/cad-command.ts';
import { useRenderedDomain } from '../ui/use-domain.ts';
import {
  activeSceneNameFor,
  activeSceneSnapshot,
  subscribeActiveScene,
} from './active-scene.ts';
import {
  sceneDeleteCommand,
  sceneRenameValidationError,
  sceneUpdateCommand,
} from './scenes-panel.ts';
import {
  nextSceneName,
  sceneNameForCommand,
  sceneRenameCommand,
  sceneRestoreCommand,
  sceneSaveCommand,
  sceneTabClickIntent,
  sceneTabsBaseline,
  sceneTabsVisible,
  SCENE_TAB_CLICK_DELAY_MS,
} from './scene-tabs.ts';
import { SceneTabContextMenu } from './SceneTabContextMenu.tsx';
import { SceneTabStrip, SceneTabsMessage } from './SceneTabStrip.tsx';
import { useSceneTabMenu } from './useSceneTabMenu.ts';
import { useSceneTabsData, useSceneTabsRead } from './useSceneTabsData.ts';
import type {
  PendingSceneAction,
  SceneRenameEdit,
  SceneTabsActionKind,
} from './useSceneTabsData.ts';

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

  const {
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
  } = useSceneTabsData();
  const [rename, setRename] = useState<SceneRenameEdit | null>(null);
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
  const scenes = data.answer?.scenes ?? [];
  const canScene = shell.canCommand('SCENE');
  const addDisabled = !canScene || busy || data.phase !== 'ready';
  const restoreDisabled = !canScene || busy;
  const loading = data.phase === 'idle' || data.phase === 'loading';
  const ready = data.phase === 'ready' && data.answer !== null;

  // A failed rename keeps its field open; put focus back so Enter can retry
  // and Escape can cancel without reaching for the mouse.
  useEffect(() => {
    if (renameFrom === null || busy) return;
    renameInputRef.current?.focus();
  }, [renameFrom, busy]);

  // A pending single-click restore must not fire after the strip goes away.
  useEffect(() => () => { clearRestoreTimer(); }, []);

  // The document reset, visibility reset, read and pending settlement effects
  // register here, at their original positions before the rename-close and
  // menu-close effects.
  useSceneTabsRead({
    visible,
    documentLabel,
    commandLogLength,
    refreshNonce,
    status: shell.status,
    commandResult: (shell.commandResult ?? null) as CadCommandResult | null,
    pending,
    data,
    pendingRef,
    readSequenceRef,
    setData,
    setPending,
    setProblem,
    setRefreshNonce,
    setRename,
    closeMenu: () => setMenu(null),
    clearRestoreTimer,
  });

  // A row renamed or deleted elsewhere closes its inline editor; an in-flight
  // rename keeps the editor until its fresh list confirms or refuses it.
  useEffect(() => {
    if (rename === null) return;
    if (pending !== null && pending.kind === 'rename') return;
    if (data.phase !== 'ready' || data.answer === null) return;
    if (!data.answer.scenes.some(scene => scene.name === rename.from)) setRename(null);
  }, [rename, pending, data]);

  const {
    menu,
    setMenu,
    menuRow,
    menuModel,
    openTabMenu,
    openTabMenuByKey,
    dismissTabMenu,
    runTabMenu,
  } = useSceneTabMenu({
    data,
    scenes,
    active,
    canScene,
    busy,
    ready,
    restoreDisabled,
    renaming: rename !== null,
    clearRestoreTimer,
    submitAction: (kind, name) => submitAction(kind, name),
    beginRename: name => beginRename(name),
  });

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
