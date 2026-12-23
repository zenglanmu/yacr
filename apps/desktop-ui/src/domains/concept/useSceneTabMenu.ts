// The Scene Tabs context-menu state and handlers, split out of the strip body
// so the body keeps the read, action, rename and keyboard wiring under the
// code-file ceiling. This hook owns the controlled menu state, its row/model
// derivation, the open/dismiss/run paths, focus return to the stored trigger
// and the vanished-row close effect; the body keeps the command funnel, the
// shared read state and the inline rename editor.
import { useEffect, useState } from 'react';
import type { KeyboardEvent, MouseEvent } from 'react';
import {
  buildSceneTabMenu,
  sceneTabContextMenuKey,
  sceneTabDeleteConfirmMenu,
  sceneTabMenuAllowed,
  sceneTabMenuAnchor,
  SCENE_TAB_MENU_CONFIRM_ITEMS,
  SCENE_TAB_MENU_ITEMS,
} from './scene-tabs.ts';
import type { SceneTabMenuItem } from './scene-tabs.ts';
import type { SceneRow } from './scenes.ts';

/** The stored row an open tab menu belongs to, its origin and its trigger. */
export interface SceneTabMenuState {
  /** The stored name of the real row this menu belongs to. */
  readonly rowName: string;
  readonly x: number;
  readonly y: number;
  readonly phase: 'main' | 'confirmDelete';
  readonly trigger: HTMLButtonElement | null;
}

/** The read facts the close effect checks when a listed row disappears. */
interface SceneTabMenuReadState {
  readonly phase: 'idle' | 'loading' | 'ready' | 'error';
  readonly answer: { readonly scenes: readonly SceneRow[] } | null;
}

interface SceneTabMenuOptions {
  /** The strip's current read state; the vanished-row effect closes on it. */
  readonly data: SceneTabMenuReadState;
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
  /** Drop a queued single-click restore before the menu takes over. */
  readonly clearRestoreTimer: () => void;
  /** Dispatch one menu row's real command through the body funnel. */
  readonly submitAction: (kind: 'restore' | 'update' | 'delete', name: string) => boolean;
  /** Open the inline rename editor for a row. */
  readonly beginRename: (name: string) => void;
}

/**
 * Controlled Scene Tab context menu.
 *
 * The menu is anchored at the real pointer or the pressed tab's painted box,
 * its model comes from the same row facts as the strip, and its actions only
 * reuse the body's command funnel and inline rename editor.
 */
export function useSceneTabMenu({
  data,
  scenes,
  active,
  canScene,
  busy,
  ready,
  restoreDisabled,
  renaming,
  clearRestoreTimer,
  submitAction,
  beginRename,
}: SceneTabMenuOptions) {
  const [menu, setMenu] = useState<SceneTabMenuState | null>(null);

  // A row deleted or renamed elsewhere closes its menu; an in-flight delete
  // keeps it out of the way because its run path closed the menu first.
  useEffect(() => {
    if (menu === null) return;
    if (data.phase !== 'ready' || data.answer === null) return;
    if (!data.answer.scenes.some(scene => scene.name === menu.rowName)) setMenu(null);
  }, [menu, data]);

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

  // Shift+F10 / ContextMenu on a focused tab button open the same controlled
  // tab menu as a right-click, anchored at that button's own painted box.
  // Only the tab button itself answers; IME composition, modified variants and
  // every other key fall through. A recognized gesture is consumed even when
  // the gate refuses it, so plain F10 and the browser menu never see it.
  const openTabMenuByKey = (name: string, event: KeyboardEvent<HTMLButtonElement>): boolean => {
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
      renaming,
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
  const openTabMenu = (name: string, event: MouseEvent<HTMLButtonElement>) => {
    event.preventDefault();
    event.stopPropagation();
    if (restoreDisabled || renaming) return;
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

  return {
    menu,
    setMenu,
    menuRow,
    menuModel,
    openTabMenu,
    openTabMenuByKey,
    dismissTabMenu,
    runTabMenu,
  };
}
