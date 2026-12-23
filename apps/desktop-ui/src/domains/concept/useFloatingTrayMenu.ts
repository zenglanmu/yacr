// The floating tray window's title-bar menu logic, split out of
// `ConceptFloatingTrays.tsx`.
//
// This hook owns the menu open state and its error, the menu element and
// keyboard-trigger refs, the menu model, the placement effect, the dismissal
// listeners, the menu keyboard navigation, the focus return, the title-bar
// keyboard opener and the menu actions that turn the window into a named tray
// or close it. The floating window still owns its geometry, drag, dock, close
// control, window Escape and the shared panel body.
import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { KeyboardEvent as ReactKeyboardEvent, MouseEvent as ReactMouseEvent, RefObject } from 'react';
import { placeContextMenu } from '../../commands/context-menu.ts';
import { useI18n } from '../../context.ts';
import {
  closeConceptTrayFloatingPanel,
  makeConceptTrayFromPanel,
} from './tray-layout.ts';
import { suggestConceptTrayName } from './tray-names.ts';
import { trayPanelMenuAllowed, trayPanelMenuAnchor, trayPanelMenuKey } from './tray-panel-menu.ts';
import { conceptFloatingTrayMenuModel } from './floating-panels.ts';
import type { ConceptFloatingTrayMenu, ConceptFloatingTrayMenuAction } from './floating-panels.ts';

/**
 * The floating window's title bar or its title text is the only keyboard menu
 * trigger. The dock/close controls and the panel body keep their own keys, and
 * the mouse right-click path stays on `openMenu`.
 */
export function floatingTrayMenuTrigger(
  currentTarget: HTMLElement,
  target: EventTarget | null,
): HTMLElement | null {
  if (target === currentTarget) return currentTarget;
  if (!(target instanceof Element)) return null;
  const title = target.closest<HTMLElement>('.concept-floating-tray__title');
  if (title === null) return null;
  return currentTarget.contains(title) ? currentTarget : null;
}

/** The panel id and window element the title-bar menu focuses back into. */
export interface FloatingTrayMenuOptions {
  readonly panelId: string;
  readonly trayRef: RefObject<HTMLElement | null>;
}

/** The controlled menu state and every handler the floating window renders. */
export interface FloatingTrayMenu {
  readonly menu: { readonly x: number; readonly y: number } | null;
  readonly menuPlaced: { readonly left: number; readonly top: number } | null;
  readonly menuError: string | null;
  readonly menuRef: RefObject<HTMLDivElement | null>;
  readonly menuModel: ConceptFloatingTrayMenu;
  readonly openMenu: (event: ReactMouseEvent<HTMLElement>) => void;
  readonly openMenuByKey: (event: ReactKeyboardEvent<HTMLElement>) => void;
  readonly onMenuKeyDown: (event: ReactKeyboardEvent<HTMLDivElement>) => void;
  readonly runMenuAction: (action: ConceptFloatingTrayMenuAction) => void;
}

/**
 * Title-bar menu of a temporary floating tray: open state, placement,
 * dismissal, focus return, menu keyboard navigation, the title-bar keyboard
 * opener and the real Make Tray / Close actions.
 */
export function useFloatingTrayMenu({ panelId, trayRef }: FloatingTrayMenuOptions): FloatingTrayMenu {
  const { t } = useI18n();
  const menuRef = useRef<HTMLDivElement | null>(null);
  const menuTriggerRef = useRef<HTMLElement | null>(null);
  const [menu, setMenu] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const [menuPlaced, setMenuPlaced] = useState<{ readonly left: number; readonly top: number } | null>(null);
  const [menuError, setMenuError] = useState<string | null>(null);
  const menuModel = conceptFloatingTrayMenuModel(panelId);
  const openMenu = useCallback((event: ReactMouseEvent<HTMLElement>) => {
    event.preventDefault();
    event.stopPropagation();
    // Only the keyboard entry records a trigger; the mouse path leaves it null.
    menuTriggerRef.current = null;
    setMenuError(null);
    setMenuPlaced(null);
    setMenu({ x: event.clientX, y: event.clientY });
  }, []);
  const closeMenu = useCallback((restoreFocus = true) => {
    const trigger = menuTriggerRef.current;
    menuTriggerRef.current = null;
    setMenu(null);
    setMenuPlaced(null);
    setMenuError(null);
    if (restoreFocus && trigger !== null && trigger.isConnected) {
      trigger.focus({ preventScroll: true });
      return;
    }
    if (restoreFocus) trayRef.current?.focus({ preventScroll: true });
  }, []);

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
  }, [menu, menuError, t]);

  useEffect(() => {
    if (menu === null) return undefined;
    const root = menuRef.current;
    const first = root?.querySelector<HTMLButtonElement>('[role="menuitem"]:not(:disabled)');
    (first ?? root)?.focus({ preventScroll: true });
    const dismiss = () => closeMenu();
    const contains = (target: EventTarget | null): boolean =>
      root !== null && target instanceof Node && root.contains(target);
    const onPointerDown = (event: PointerEvent) => {
      if (!contains(event.target)) dismiss();
    };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      dismiss();
    };
    const onScroll = (event: Event) => { if (!contains(event.target)) dismiss(); };
    document.addEventListener('pointerdown', onPointerDown, true);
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

  function openMenuByKey(event: ReactKeyboardEvent<HTMLElement>): void {
    const trigger = floatingTrayMenuTrigger(event.currentTarget, event.target);
    if (trigger === null) return;
    const gesture = trayPanelMenuKey(
      event.key,
      event.nativeEvent.isComposing || event.keyCode === 229,
      { ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, shift: event.shiftKey },
      { menuOpen: false },
    );
    if (gesture === null) return;
    // A recognized title-bar gesture is consumed even when the open-menu gate
    // refuses it, so a repeated gesture never stacks a second menu and never
    // reaches the shell's own F10 handling.
    event.preventDefault();
    event.stopPropagation();
    if (!trayPanelMenuAllowed({ menuOpen: menu !== null })) return;
    const anchor = trayPanelMenuAnchor(trigger.getBoundingClientRect());
    menuTriggerRef.current = trigger;
    setMenuError(null);
    setMenuPlaced(null);
    setMenu({ x: anchor.x, y: anchor.y });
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
      event.stopPropagation();
      closeMenu();
      return;
    }
    const items = Array.from(
      event.currentTarget.querySelectorAll<HTMLButtonElement>('[role="menuitem"]:not(:disabled)'),
    );
    if (items.length === 0) return;
    const active = items.indexOf(document.activeElement as HTMLButtonElement);
    let next = active;
    if (event.key === 'ArrowDown') next = active < 0 ? 0 : (active + 1) % items.length;
    else if (event.key === 'ArrowUp') next = active < 0 ? items.length - 1 : (active - 1 + items.length) % items.length;
    else if (event.key === 'Home') next = 0;
    else if (event.key === 'End') next = items.length - 1;
    else return;
    // Only navigation keys are intercepted; Enter and Space fall through to
    // the focused <button>'s native activation (onClick).
    event.preventDefault();
    items[next]?.focus();
  }

  function runMenuAction(action: ConceptFloatingTrayMenuAction): void {
    if (action === 'make-tray') {
      const name = suggestConceptTrayName(t);
      const created = makeConceptTrayFromPanel(panelId, name);
      if (created === null) {
        // The store refused: keep the temporary window and menu open and say
        // so instead of closing as though a tray had been made.
        setMenuError(t('concept.floating.make_tray_failed'));
        return;
      }
      closeMenu(false);
      return;
    }
    closeConceptTrayFloatingPanel(panelId);
    closeMenu(false);
  }

  return {
    menu,
    menuPlaced,
    menuError,
    menuRef,
    menuModel,
    openMenu,
    openMenuByKey,
    onMenuKeyDown,
    runMenuAction,
  };
}
