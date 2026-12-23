// The docked named tray's panel-visibility menu, split out of
// `ConceptDockedTrays.tsx`.
//
// This hook owns the menu open state and its placed coordinates, the menu and
// keyboard-trigger refs, the checked panel rows, the placement effect, the
// dismissal listeners, the menu keyboard navigation, focus return and the menu
// actions that toggle a panel, choose the dock and open Manage Trays. The
// docked column keeps the panel list, collapse state, drag reorder, docking,
// hiding, drag/drop coordination and the title bar/panel rendering.
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import type {
  KeyboardEvent as ReactKeyboardEvent,
  MouseEvent as ReactMouseEvent,
  RefObject,
} from 'react';
import { placeContextMenu } from '../../commands/context-menu.ts';
import { useI18n } from '../../context.ts';
import { openManageTraysDialog, selectManageTraysTray } from './manage-trays-dialog.ts';
import { conceptCustomTrayMenuRows, toggleConceptCustomTrayPanel } from './tray-menu.ts';
import type { ConceptCustomTrayMenuRow } from './tray-menu.ts';
import { setConceptTrayDock } from './tray-layout.ts';
import type { ConceptTray, ConceptTrayDock } from './tray-layout.ts';
import { trayPanelMenuAnchor, trayPanelMenuKey } from './tray-panel-menu.ts';

interface MenuAnchor {
  readonly x: number;
  readonly y: number;
}

/**
 * The docked tray titlebar that owns a keyboard menu gesture. The titlebar
 * itself and its title text qualify; the undock and close buttons never do, so
 * their own keys and focus behavior stay untouched.
 */
export function titleMenuTrigger(
  currentTarget: HTMLElement,
  target: EventTarget | null,
): HTMLElement | null {
  if (target === currentTarget) return currentTarget;
  if (!(target instanceof Element)) return null;
  const title = target.closest<HTMLElement>('.concept-docked-tray__title');
  if (title === null || !currentTarget.contains(title)) return null;
  return currentTarget;
}

/**
 * The panel header or its collapse toggle that owns a keyboard menu gesture.
 * The close button, body fields and other controls never qualify, so their
 * own keys and focus behavior stay untouched.
 */
export function panelMenuTrigger(
  currentTarget: HTMLElement,
  target: EventTarget | null,
): HTMLElement | null {
  if (target === currentTarget) return currentTarget;
  if (!(target instanceof Element)) return null;
  const toggle = target.closest<HTMLElement>('button.concept-tray__toggle');
  if (toggle === null) return null;
  if (currentTarget.classList.contains('concept-tray__toggle')) {
    return currentTarget === toggle ? currentTarget : null;
  }
  return currentTarget.contains(toggle) ? toggle : null;
}

/** The docked tray identity and membership the panel menu reads. */
export interface DockedTrayMenuOptions {
  readonly tray: Pick<ConceptTray, 'id' | 'panelIds'>;
}

/** The controlled menu state and every handler the docked tray renders. */
export interface DockedTrayMenuController {
  readonly menu: { readonly x: number; readonly y: number } | null;
  readonly menuRef: RefObject<HTMLDivElement | null>;
  readonly menuPlaced: { readonly left: number; readonly top: number } | null;
  readonly menuRows: readonly ConceptCustomTrayMenuRow[];
  readonly openMenu: (event: ReactMouseEvent<HTMLElement>) => void;
  readonly onMenuKeyDown: (event: ReactKeyboardEvent<HTMLDivElement>) => void;
  readonly openMenuByKey: (event: ReactKeyboardEvent<HTMLElement>, trigger: HTMLElement) => void;
  readonly onTitleKeyDown: (event: ReactKeyboardEvent<HTMLElement>) => void;
  readonly toggleMenuRow: (rowId: string) => void;
  readonly dockMenu: (dock: ConceptTrayDock) => void;
  readonly openManageMenu: () => void;
}

/**
 * The docked tray's panel menu: open state, placement, dismissal, focus
 * return, menu keyboard navigation and the menu actions that toggle a panel,
 * dock the tray and open Manage Trays.
 */
export function useDockedTrayMenu({ tray }: DockedTrayMenuOptions): DockedTrayMenuController {
  const { t } = useI18n();
  const [menu, setMenu] = useState<MenuAnchor | null>(null);
  const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const menuTriggerRef = useRef<HTMLElement | null>(null);
  const menuRows = useMemo(
    () => conceptCustomTrayMenuRows(tray.id),
    [tray.id, tray.panelIds],
  );
  const openMenu = useCallback((event: ReactMouseEvent<HTMLElement>) => {
    event.preventDefault();
    event.stopPropagation();
    menuTriggerRef.current = null;
    setMenuPlaced(null);
    setMenu({ x: event.clientX, y: event.clientY });
  }, []);
  const closeMenu = useCallback(() => {
    // Only the keyboard entry records a trigger; the mouse path leaves it null.
    const trigger = menuTriggerRef.current;
    menuTriggerRef.current = null;
    setMenu(null);
    setMenuPlaced(null);
    if (trigger !== null && trigger.isConnected) trigger.focus({ preventScroll: true });
  }, []);
  // Shift+F10 / ContextMenu on a focused titlebar, panel header or collapse
  // toggle open the same controlled menu as a right-click, anchored at that
  // real header/toggle box. IME composition and every other key fall through;
  // a recognized gesture is consumed even when the menu is already open, so
  // plain F10 and the browser menu never see it.
  const openMenuByKey = useCallback((event: ReactKeyboardEvent<HTMLElement>, trigger: HTMLElement) => {
    if (event.nativeEvent.isComposing || event.keyCode === 229) return;
    const modifiers = {
      ctrl: event.ctrlKey,
      alt: event.altKey,
      meta: event.metaKey,
      shift: event.shiftKey,
    };
    if (trayPanelMenuKey(event.key, false, modifiers, { menuOpen: false }) === null) return;
    event.preventDefault();
    event.stopPropagation();
    if (trayPanelMenuKey(event.key, false, modifiers, { menuOpen: menu !== null }) === null) return;
    const anchor = trayPanelMenuAnchor(trigger.getBoundingClientRect());
    menuTriggerRef.current = trigger;
    setMenuPlaced(null);
    setMenu({ x: anchor.x, y: anchor.y });
  }, [menu]);

  useLayoutEffect(() => {
    if (menu === null) return;
    const node = menuRef.current;
    if (node === null) return;
    const rect = node.getBoundingClientRect();
    setMenuPlaced(placeContextMenu({
      anchor: { x: menu.x, y: menu.y },
      size: { width: rect.width, height: rect.height },
      viewport: { width: window.innerWidth, height: window.innerHeight },
    }));
  }, [menu, menuRows, t]);

  useEffect(() => {
    if (menu === null) return undefined;
    const root = menuRef.current;
    const first = root?.querySelector<HTMLButtonElement>('[role="menuitemcheckbox"], [role="menuitem"]');
    (first ?? root)?.focus({ preventScroll: true });
    const dismiss = () => closeMenu();
    const contains = (target: EventTarget | null): boolean =>
      root !== null && target instanceof Node && root.contains(target);
    const onPointerDown = (event: PointerEvent) => { if (!contains(event.target)) dismiss(); };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      dismiss();
    };
    const onScroll = (event: Event) => { if (!contains(event.target)) dismiss(); };
    document.addEventListener('pointerdown', onPointerDown, true);
    // Capture phase so Escape closes this menu before the tray's own handler.
    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('blur', dismiss);
    window.addEventListener('resize', dismiss);
    window.addEventListener('scroll', onScroll, true);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true);
      window.removeEventListener('keydown', onKeyDown, true);
      window.removeEventListener('blur', dismiss);
      window.removeEventListener('resize', dismiss);
      window.removeEventListener('scroll', onScroll, true);
    };
  }, [menu, closeMenu]);

  function onTitleKeyDown(event: ReactKeyboardEvent<HTMLElement>): void {
    const trigger = titleMenuTrigger(event.currentTarget, event.target);
    if (trigger === null) return;
    openMenuByKey(event, trigger);
  }

  function onMenuKeyDown(event: ReactKeyboardEvent<HTMLDivElement>): void {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      closeMenu();
      return;
    }
    if (event.key === 'Tab') {
      event.preventDefault();
      closeMenu();
      return;
    }
    const items = Array.from(event.currentTarget.querySelectorAll<HTMLButtonElement>('[role="menuitemcheckbox"], [role="menuitem"]'));
    if (items.length === 0) return;
    const active = items.indexOf(document.activeElement as HTMLButtonElement);
    let next = active;
    if (event.key === 'ArrowDown') next = active < 0 ? 0 : (active + 1) % items.length;
    else if (event.key === 'ArrowUp') next = active < 0 ? items.length - 1 : (active - 1 + items.length) % items.length;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = items.length - 1;
    else return;
    event.preventDefault();
    items[next]?.focus();
  }

  function toggleMenuRow(rowId: string): void {
    toggleConceptCustomTrayPanel(tray.id, rowId);
    closeMenu();
  }

  function dockMenu(dock: ConceptTrayDock): void {
    setConceptTrayDock(tray.id, dock);
    closeMenu();
  }

  function openManageMenu(): void {
    closeMenu();
    selectManageTraysTray(tray.id);
    openManageTraysDialog();
  }

  return {
    menu,
    menuRef,
    menuPlaced,
    menuRows,
    openMenu,
    onMenuKeyDown,
    openMenuByKey,
    onTitleKeyDown,
    toggleMenuRow,
    dockMenu,
    openManageMenu,
  };
}
