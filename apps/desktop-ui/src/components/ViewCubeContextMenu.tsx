// The ViewCube right-click menu host.
//
// The cube sits in a pointer-transparent overlay with its own canvas; the menu
// is portalled to document.body so it stays clickable above that stacking
// context and the floating palette layer. The shared `ContextMenu` owns
// placement, keyboard traversal and dismissal; the pure model owns the rows.
//
// Standard-view rows are payload-carrying typed requests, so they are routed by
// their stable item id through `shell.runStandardView(view)` — never through
// `runCommand`. Home keeps its existing isometric path; only the mode rows
// (`2D/3D`, `Projection`) reach the name-only command funnel.
import React, { useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { ContextMenu } from './ContextMenu.tsx';
import { useShell } from '../context.ts';
import { standardViewAvailable } from '../cad/view3d.ts';
import {
  standardViewForMenuId,
  VIEWCUBE_MENU_IDS,
  viewCubeMenu,
  viewCubeMenuAnchor,
  viewCubeMenuKey,
} from '../cad/viewcube-menu.ts';

export interface ViewCubeContextMenuHandle {
  readonly onContextMenu: (event: React.MouseEvent<HTMLElement>) => void;
  readonly onKeyDown: (event: React.KeyboardEvent<HTMLElement>) => void;
  /** Open the menu from the small button at the cube's upper-right corner. */
  readonly onMenuClick: (event: React.MouseEvent<HTMLElement>) => void;
  readonly menu: React.ReactNode;
}

/** The focused control inside `root`, or `null` when focus is elsewhere. */
function focusedControl(root: HTMLElement): HTMLElement | null {
  if (typeof document === 'undefined') return null;
  const active = document.activeElement;
  return active instanceof HTMLElement && active !== document.body && root.contains(active)
    ? active
    : null;
}

export function useViewCubeContextMenu(visible = true): ViewCubeContextMenuHandle {
  const shell = useShell();
  const [anchor, setAnchor] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const triggerRef = useRef<HTMLElement | null>(null);
  useEffect(() => {
    if (visible) return;
    // A hidden cube must not keep a stale anchor and reopen its menu later.
    triggerRef.current = null;
    setAnchor(null);
  }, [visible]);
  const restoreTrigger = (): void => {
    const trigger = triggerRef.current;
    triggerRef.current = null;
    if (trigger && trigger.isConnected) trigger.focus({ preventScroll: true });
  };
  const onContextMenu = (event: React.MouseEvent<HTMLElement>) => {
    event.preventDefault();
    event.stopPropagation();
    const control = focusedControl(event.currentTarget);
    if (typeof document !== 'undefined') {
      const active = document.activeElement;
      triggerRef.current = active instanceof HTMLElement && active !== document.body
        ? active
        : (control ?? event.currentTarget);
    } else {
      triggerRef.current = null;
    }
    // A keyboard-fired `contextmenu` has no pointer position (0, 0): anchor it
    // at the real cube box instead of the viewport corner.
    if (event.clientX === 0 && event.clientY === 0) {
      setAnchor(viewCubeMenuAnchor(event.currentTarget.getBoundingClientRect()));
      return;
    }
    setAnchor({ x: event.clientX, y: event.clientY });
  };
  const onKeyDown = (event: React.KeyboardEvent<HTMLElement>) => {
    const gesture = viewCubeMenuKey(
      event.key,
      { shift: event.shiftKey, ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey },
      event.nativeEvent.isComposing || event.keyCode === 229,
    );
    if (gesture === null) return;
    event.preventDefault();
    event.stopPropagation();
    const control = focusedControl(event.currentTarget);
    triggerRef.current = control ?? event.currentTarget;
    setAnchor(viewCubeMenuAnchor(event.currentTarget.getBoundingClientRect()));
  };
  const onMenuClick = (event: React.MouseEvent<HTMLElement>) => {
    event.preventDefault();
    event.stopPropagation();
    triggerRef.current = event.currentTarget;
    setAnchor(viewCubeMenuAnchor(event.currentTarget.getBoundingClientRect()));
  };
  const menu = anchor === null || typeof document === 'undefined'
    ? null
    : createPortal(
      <ContextMenu
        menu={viewCubeMenu(
          standardViewAvailable(shell, 'isometric'),
          shell.canCommand('SWITCH2D3D'),
          shell.canCommand('PROJECTION'),
          view => standardViewAvailable(shell, view),
        )}
        anchor={anchor}
        onRun={item => {
          setAnchor(null);
          restoreTrigger();
          const view = standardViewForMenuId(item.id);
          if (view !== null) {
            shell.runStandardView(view);
            return;
          }
          if (item.id === VIEWCUBE_MENU_IDS.home) {
            shell.runStandardView('isometric');
            return;
          }
          if (item.command !== null) shell.runCommand(item.command);
        }}
        onDismiss={options => {
          setAnchor(null);
          if (options?.restoreFocus) restoreTrigger();
          else triggerRef.current = null;
        }}
      />,
      document.body,
    );
  return { onContextMenu, onKeyDown, onMenuClick, menu };
}
