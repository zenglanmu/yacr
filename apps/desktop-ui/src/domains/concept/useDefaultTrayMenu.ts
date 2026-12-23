// The concept default tray's panel-visibility menu logic, split out of
// `ConceptTray.tsx`.
//
// This hook owns the menu open state, its element and keyboard-trigger refs,
// the derived panel rows, the placement effect, the dismissal listeners, the
// menu keyboard navigation, the focus return and the menu action dispatches.
// The tray body still owns the visible panel list, the collapse set, the
// panel header drag/drop dispatch, the floating geometry and the panel focus
// request.
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import type { KeyboardEvent as ReactKeyboardEvent, MouseEvent as ReactMouseEvent, RefObject } from 'react';
import { placeContextMenu } from '../../commands/context-menu.ts';
import { useI18n } from '../../context.ts';
import type { TrayPanel } from '../ui/slots.ts';
import type { MenuAnchor } from './DefaultTrayShell.tsx';
import { openManageTraysDialog } from './manage-trays-dialog.ts';
import { conceptTrayMenuRows, setConceptDefaultTrayDock, toggleConceptTrayPanel } from './tray-layout.ts';
import type {
  ConceptDefaultTrayDock,
  ConceptTrayLayoutSnapshot,
  ConceptTrayMenuRow,
} from './tray-layout.ts';
import { trayPanelMenuAnchor, trayPanelMenuKey } from './tray-panel-menu.ts';

/**
 * The panel header or its collapse toggle that owns a keyboard menu gesture.
 * Nested controls (the close button, body fields and other buttons) never
 * qualify, so their own keys and focus behavior stay untouched.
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

/** The panels and session layout inputs the panel-visibility menu reads. */
export interface DefaultTrayMenuOptions {
  readonly panels: readonly TrayPanel[];
  readonly layout: ConceptTrayLayoutSnapshot;
}

/** The controlled menu state and every handler the tray shell renders. */
export interface DefaultTrayMenu {
  readonly menu: MenuAnchor | null;
  readonly menuRef: RefObject<HTMLDivElement | null>;
  readonly menuPlaced: { readonly left: number; readonly top: number } | null;
  readonly menuRows: readonly ConceptTrayMenuRow[];
  readonly openMenu: (event: ReactMouseEvent<HTMLElement>) => void;
  readonly onMenuKeyDown: (event: ReactKeyboardEvent<HTMLDivElement>) => void;
  readonly openPanelMenuByKey: (event: ReactKeyboardEvent<HTMLElement>, trigger: HTMLElement) => void;
  readonly toggleMenuPanel: (id: string) => void;
  readonly chooseMenuDock: (dock: ConceptDefaultTrayDock) => void;
  readonly openManageFromMenu: () => void;
}

/**
 * Session-local panel-visibility menu of the default tray: open state,
 * placement, dismissal, focus return, menu keyboard navigation and the menu
 * actions that toggle a panel, choose the default dock and open Manage Trays.
 */
export function useDefaultTrayMenu({ panels, layout }: DefaultTrayMenuOptions): DefaultTrayMenu {
  const { t } = useI18n();
  const [menu, setMenu] = useState<MenuAnchor | null>(null);
  const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);
  const menuRef = useRef<HTMLDivElement | null>(null);
  const menuTriggerRef = useRef<HTMLElement | null>(null);
  const menuRows = useMemo(
    () => conceptTrayMenuRows(panels, layout.hidden),
    [panels, layout.hidden, layout.order, layout.floating],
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

  const openPanelMenuByKey = useCallback((event: ReactKeyboardEvent<HTMLElement>, trigger: HTMLElement) => {
    const gesture = trayPanelMenuKey(
      event.key,
      event.nativeEvent.isComposing || event.keyCode === 229,
      { ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey },
      { menuOpen: menu !== null },
    );
    if (gesture === null) return;
    event.preventDefault();
    event.stopPropagation();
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
    // Capture phase so Escape closes this menu before any shell-level cancel.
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

  const onMenuKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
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
  };

  function toggleMenuPanel(id: string): void {
    toggleConceptTrayPanel(id);
    closeMenu();
  }

  function chooseMenuDock(dock: ConceptDefaultTrayDock): void {
    setConceptDefaultTrayDock(dock);
    closeMenu();
  }

  function openManageFromMenu(): void {
    closeMenu();
    openManageTraysDialog();
  }

  return {
    menu,
    menuRef,
    menuPlaced,
    menuRows,
    openMenu,
    onMenuKeyDown,
    openPanelMenuByKey,
    toggleMenuPanel,
    chooseMenuDock,
    openManageFromMenu,
  };
}
