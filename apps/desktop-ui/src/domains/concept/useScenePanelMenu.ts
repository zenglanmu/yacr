// The Scenes panel row context menu and delete confirmation, split out of the
// panel body so it keeps the read, the one command funnel, restore settlement,
// playback, selection and the rename editor under the code-file ceiling. This
// module owns the menu state, the delete
// confirmation state, the row/model derivation, the pointer and keyboard open
// paths, dismiss with focus return, the action dispatch, the inline delete
// confirmation handlers and the vanished-row close effect; the body keeps the
// command funnel and the real row facts and passes its callbacks in.
//
// The state and the handlers are two hooks of this module on purpose: the
// playback hook needs the open menu/confirmation to gate Play before it runs,
// while the menu gates need the playback ref and disabled flags after it runs.
// The close effect is registered by the handler hook at its original point
// after the read effect, so the panel's effect registration order is unchanged.
import { useEffect, useState } from 'react';
import type { KeyboardEvent, MouseEvent, RefObject } from 'react';
import {
  buildSceneTabMenu,
  sceneTabDeleteConfirmMenu,
  SCENE_TAB_MENU_CONFIRM_ITEMS,
  SCENE_TAB_MENU_ITEMS,
} from './scene-tabs.ts';
import type { SceneTabMenuItem } from './scene-tabs.ts';
import {
  sceneRowContextMenuKey,
  sceneRowMenuAllowed,
  sceneRowMenuAnchor,
} from './scenes-panel.ts';
import type { SceneRow } from './scenes.ts';

/** The stored row an open menu belongs to, its origin and its trigger. */
export interface ScenePanelMenuState {
  /** The stored name of the real row this menu belongs to. */
  readonly rowName: string;
  readonly x: number;
  readonly y: number;
  readonly phase: 'main' | 'confirmDelete';
  readonly trigger: HTMLButtonElement | null;
}

/** The read facts the close effect checks when a listed row disappears. */
interface ScenePanelMenuReadState {
  readonly phase: 'ready' | 'loading' | 'error';
  readonly answer: { readonly scenes: readonly SceneRow[] } | null;
}

interface ScenePanelMenuOptions {
  /** The body's current read state; the vanished-row effect closes on it. */
  readonly readState: ScenePanelMenuReadState;
  /** The rows currently rendered; the menu only points at a real row. */
  readonly scenes: readonly SceneRow[];
  /** The stored name of the active row, or null when unknown. */
  readonly active: string | null;
  readonly canScene: boolean;
  readonly busy: boolean;
  readonly ready: boolean;
  readonly restoreDisabled: boolean;
  /** Whether an inline rename editor is open; the menu stays closed then. */
  readonly renaming: boolean;
  /** The playback flag, read at gesture time without subscribing to it. */
  readonly playingRef: RefObject<boolean>;
  /** Stop playback before the row menu takes over. */
  readonly stopPlayback: () => void;
  /** Dispatch one menu row's real command through the body funnel. */
  readonly submitAction: (kind: 'restore' | 'update' | 'delete', name: string) => boolean;
  /** Open the inline rename editor for a row. */
  readonly beginRename: (name: string) => void;
  /** The controlled menu state owned by `useScenePanelMenuState`. */
  readonly menu: ScenePanelMenuState | null;
  readonly setMenu: (menu: ScenePanelMenuState | null) => void;
  /** The delete confirmation row owned by `useScenePanelMenuState`. */
  readonly confirmDelete: string | null;
  readonly setConfirmDelete: (name: string | null) => void;
}

/**
 * The controlled menu state and the inline delete confirmation row.
 *
 * Kept separate from the handlers so the playback gate can read both before
 * the playback hook runs; the setters are handed to the body for its reset
 * effects, the command funnel and the rename editor, which clear them.
 */
export function useScenePanelMenuState() {
  const [menu, setMenu] = useState<ScenePanelMenuState | null>(null);
  const [confirmDelete, setConfirmDelete] = useState<string | null>(null);
  const requestDeleteConfirm = (rowName: string) => {
    setConfirmDelete(rowName);
  };
  const cancelDeleteConfirm = () => {
    setConfirmDelete(null);
  };
  return {
    menu,
    setMenu,
    confirmDelete,
    setConfirmDelete,
    requestDeleteConfirm,
    cancelDeleteConfirm,
  };
}

/**
 * The Scenes panel row menu.
 *
 * The menu is anchored at the real pointer or the pressed row button's painted
 * box, its model comes from the same row facts as the list, and its actions
 * only reuse the body's command funnel and inline rename editor.
 */
export function useScenePanelMenu({
  readState,
  scenes,
  active,
  canScene,
  busy,
  ready,
  restoreDisabled,
  renaming,
  playingRef,
  stopPlayback,
  submitAction,
  beginRename,
  menu,
  setMenu,
  confirmDelete,
  setConfirmDelete,
}: ScenePanelMenuOptions) {
  // A row that disappeared from a fresh list closes its menu.
  useEffect(() => {
    if (menu === null) return;
    if (readState.phase !== 'ready' || readState.answer === null) return;
    if (!readState.answer.scenes.some(scene => scene.name === menu.rowName)) setMenu(null);
  }, [menu, readState]);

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
        renaming,
      })
      : buildSceneTabMenu({
        name: menuRow.name,
        activeName: active,
        canScene,
        busy,
        ready,
        renaming,
      })
    : null;

  // Shift+F10 / ContextMenu on the row main button opens the row menu from its
  // box. Only the row button itself answers; IME composition, modified
  // variants and every other key fall through, and a recognized gesture is
  // consumed even when the gate refuses it.
  const openRowMenuByKey = (rowName: string, event: KeyboardEvent<HTMLButtonElement>): boolean => {
    const key = sceneRowContextMenuKey(event.key, event.nativeEvent.isComposing || event.keyCode === 229, { ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey });
    if (key === null || event.target !== event.currentTarget) return false;
    if (!event.currentTarget.classList.contains('concept-scenespanel__scene')) return false;
    event.preventDefault(); event.stopPropagation();
    const allowed = sceneRowMenuAllowed({ playing: playingRef.current, restoreDisabled, renaming, confirming: confirmDelete !== null, menuOpen: menu !== null });
    if (!allowed) return true;
    const anchor = sceneRowMenuAnchor(event.currentTarget.getBoundingClientRect());
    setMenu({ rowName, x: anchor.x, y: anchor.y, phase: 'main', trigger: event.currentTarget });
    return true;
  };

  const openRowMenu = (rowName: string, event: MouseEvent<HTMLLIElement>) => {
    event.preventDefault();
    event.stopPropagation();
    if (playingRef.current) { stopPlayback(); return; }
    if (restoreDisabled || renaming) return;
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

  const runDeleteConfirm = (rowName: string) => {
    submitAction('delete', rowName);
  };

  return {
    menuRow,
    menuModel,
    openRowMenu,
    openRowMenuByKey,
    dismissRowMenu,
    runRowMenu,
    runDeleteConfirm,
  };
}
