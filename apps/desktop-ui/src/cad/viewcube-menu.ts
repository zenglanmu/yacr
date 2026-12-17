// The ViewCube's right-click menu model (pure data).
//
// AutoCAD's ViewCube context menu exposes view/navigation actions without
// inventing a second view state: Home runs the existing isometric standard-view
// path, 2D/3D dispatches `SWITCH2D3D`, and Projection dispatches `PROJECTION`
// through the shared command funnel. Each row stays visible when unavailable,
// disabled with the shared admission answer.
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';

export const VIEWCUBE_MENU_IDS = Object.freeze({
  home: 'viewcube.home',
  switch23: 'viewcube.switch_2d_3d',
  projection: 'viewcube.projection',
});

function item(id: string, key: string, command: string | null, enabled: boolean): ContextMenuItem {
  return { id, key, command, enabled };
}

export function viewCubeMenu(canHome: boolean, canSwitch: boolean, canProjection: boolean): ContextMenuModel {
  return {
    sections: [
      {
        id: 'viewcube.views',
        items: [
          item(VIEWCUBE_MENU_IDS.home, 'viewcube.home', null, canHome),
        ],
      },
      {
        id: 'viewcube.mode',
        items: [
          item(VIEWCUBE_MENU_IDS.switch23, 'ribbon.command.view_switch2d3d', 'SWITCH2D3D', canSwitch),
          item(VIEWCUBE_MENU_IDS.projection, 'view.projection', 'PROJECTION', canProjection),
        ],
      },
    ],
  };
}
