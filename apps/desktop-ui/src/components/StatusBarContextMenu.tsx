// The status-bar right-click customization menu.
//
// Owns only the open menu anchor (a React state holder kept out of StatusBar so
// the bar itself stays a pure projection). The visibility it edits lives in
// `chrome/statusbar-items.ts`; every row reuses the shared `ContextMenu`, so
// placement, keyboard traversal and dismissal match the other chrome menus.
import React, { useState } from 'react';
import { ContextMenu } from './ContextMenu.tsx';
import { useShell } from '../context.ts';
import { useStatusBarItems } from '../chrome/use-chrome-store.ts';
import {
  STATUS_BAR_MENU_IDS,
  resetStatusBarItems,
  statusBarCustomizeMenu,
  statusBarItemFromMenuId,
  toggleStatusBarItem,
} from '../chrome/statusbar-items.ts';
import type { StatusBarItemId } from '../chrome/statusbar-items.ts';

export interface StatusBarContextMenuHandle {
  readonly onContextMenu: (event: React.MouseEvent<HTMLElement>) => void;
  readonly menu: React.ReactNode;
}

export function useStatusBarContextMenu(
  available: Partial<Record<StatusBarItemId, boolean>>,
): StatusBarContextMenuHandle {
  const shell = useShell();
  const visible = useStatusBarItems();
  const [anchor, setAnchor] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const onContextMenu = (event: React.MouseEvent<HTMLElement>) => {
    event.preventDefault();
    setAnchor({ x: event.clientX, y: event.clientY });
  };
  const menu = anchor === null ? null : (
    <ContextMenu
      menu={statusBarCustomizeMenu(visible, available)}
      anchor={anchor}
      onRun={item => {
        setAnchor(null);
        if (item.id === STATUS_BAR_MENU_IDS.reset) {
          resetStatusBarItems();
          return;
        }
        if (item.command !== null) {
          shell.runCommand(item.command);
          return;
        }
        const id = statusBarItemFromMenuId(item.id);
        if (id !== null) toggleStatusBarItem(id);
      }}
      onDismiss={() => setAnchor(null)}
    />
  );
  return { onContextMenu, menu };
}
