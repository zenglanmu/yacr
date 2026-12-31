// The ribbon-tab right-click menu host (shared by the band and menu bar).
//
// Keeps only the open anchor in React state and renders the shared `ContextMenu`
// so placement, keyboard traversal and dismissal match every other chrome menu.
// The actions themselves live in `ribbon/ribbon-tab-menu.ts`; a toggle updates
// the one `shell.ribbonCollapsed` owner and Close dispatches the real
// `RIBBONCLOSE` command through the shared funnel.
import React, { useRef, useState } from 'react';
import { ContextMenu } from './ContextMenu.tsx';
import { useShell } from '../context.ts';
import { RIBBON_TAB_MENU_IDS, ribbonTabMenu } from '../ribbon/ribbon-tab-menu.ts';

export interface RibbonTabContextMenuHandle {
  readonly onContextMenu: (event: React.MouseEvent<HTMLElement>) => void;
  readonly menu: React.ReactNode;
}

export function useRibbonTabContextMenu(collapsed: boolean): RibbonTabContextMenuHandle {
  const shell = useShell();
  const [anchor, setAnchor] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const openerRef = useRef<HTMLElement | null>(null);
  const onContextMenu = (event: React.MouseEvent<HTMLElement>) => {
    event.preventDefault();
    openerRef.current = event.currentTarget;
    setAnchor({ x: event.clientX, y: event.clientY });
  };
  const menu = anchor === null ? null : (
    <ContextMenu
      menu={ribbonTabMenu(collapsed, shell.canCommand('RIBBONCLOSE'))}
      anchor={anchor}
      onRun={item => {
        setAnchor(null);
        if (item.id === RIBBON_TAB_MENU_IDS.toggleCollapsed) {
          shell.setRibbonCollapsed(value => !value);
          return;
        }
        if (item.command !== null) shell.runCommand(item.command);
      }}
      onDismiss={({ restoreFocus }) => {
        setAnchor(null);
        if (restoreFocus === true) openerRef.current?.focus?.({ preventScroll: true });
      }}
    />
  );
  return { onContextMenu, menu };
}
