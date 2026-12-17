// The ViewCube right-click menu host.
//
// The cube sits in a pointer-transparent overlay with its own canvas; the menu
// is portalled to document.body so it stays clickable above that stacking
// context and the floating palette layer. The shared `ContextMenu` owns
// placement, keyboard traversal and dismissal; the pure model owns the rows.
import React, { useState } from 'react';
import { createPortal } from 'react-dom';
import { ContextMenu } from './ContextMenu.tsx';
import { useShell } from '../context.ts';
import { standardViewAvailable } from '../cad/view3d.ts';
import { VIEWCUBE_MENU_IDS, viewCubeMenu } from '../cad/viewcube-menu.ts';

export interface ViewCubeContextMenuHandle {
  readonly onContextMenu: (event: React.MouseEvent<HTMLElement>) => void;
  readonly menu: React.ReactNode;
}

export function useViewCubeContextMenu(): ViewCubeContextMenuHandle {
  const shell = useShell();
  const [anchor, setAnchor] = useState<{ readonly x: number; readonly y: number } | null>(null);
  const onContextMenu = (event: React.MouseEvent<HTMLElement>) => {
    event.preventDefault();
    event.stopPropagation();
    setAnchor({ x: event.clientX, y: event.clientY });
  };
  const menu = anchor === null || typeof document === 'undefined'
    ? null
    : createPortal(
      <ContextMenu
        menu={viewCubeMenu(
          standardViewAvailable(shell, 'isometric'),
          shell.canCommand('SWITCH2D3D'),
          shell.canCommand('PROJECTION'),
        )}
        anchor={anchor}
        onRun={item => {
          setAnchor(null);
          if (item.id === VIEWCUBE_MENU_IDS.home) {
            shell.runStandardView('isometric');
            return;
          }
          if (item.command !== null) shell.runCommand(item.command);
        }}
        onDismiss={() => setAnchor(null)}
      />,
      document.body,
    );
  return { onContextMenu, menu };
}
