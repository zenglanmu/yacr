// The ViewCube's right-click menu model (pure data).
//
// AutoCAD's ViewCube context menu exposes view/navigation actions without
// inventing a second view state: Home runs the existing isometric standard-view
// path, the seven standard views each run the same `runStandardView(view)` path
// the cube's faces and the ribbon use, 2D/3D dispatches `SWITCH2D3D`, and
// Projection dispatches `PROJECTION` through the shared command funnel. Each row
// stays visible when unavailable, disabled with the shared admission answer.
//
// Standard-view rows carry `command: null` on purpose: a standard view is a
// payload-carrying typed request, never a name-only `cad_command`, so the menu
// only names the view (`viewcube.view.<name>`) and the host (the ViewCube menu
// component) routes it through `shell.runStandardView`. The row ids and the
// label keys come from `STANDARD_VIEWS`, so the menu order matches the ribbon
// and the cube's own faces.
import type { ContextMenuModel, ContextMenuItem } from '../commands/context-menu.ts';
import { STANDARD_VIEWS } from './view3d.ts';
import type { StandardViewName } from './view3d.ts';
import type { IconName } from '../icons.tsx';

export const VIEWCUBE_MENU_IDS = Object.freeze({
  home: 'viewcube.home',
  switch23: 'viewcube.switch_2d_3d',
  projection: 'viewcube.projection',
});

/** Section ids, in rendering order. Stable: tests and CSS may key on them. */
export const VIEWCUBE_SECTION_IDS = Object.freeze({
  views: 'viewcube.views',
  standardViews: 'viewcube.standard_views',
  mode: 'viewcube.mode',
});

/** The stable item id of each of the seven standard views. */
export const VIEWCUBE_STANDARD_VIEW_IDS: Readonly<Record<StandardViewName, string>> = Object.freeze({
  top: 'viewcube.view.top',
  bottom: 'viewcube.view.bottom',
  front: 'viewcube.view.front',
  back: 'viewcube.view.back',
  left: 'viewcube.view.left',
  right: 'viewcube.view.right',
  isometric: 'viewcube.view.isometric',
});

/**
 * Whether one standard view may be requested right now.
 *
 * The caller computes it from the shell (`standardViewAvailable(shell, view)`);
 * the model never reads the host itself, so the menu can be exercised with
 * plain Node.
 */
export type StandardViewAvailability = (view: StandardViewName) => boolean;

/** The standard view named by a menu item id, or `null` for any other id. */
export function standardViewForMenuId(id: string): StandardViewName | null {
  for (const entry of STANDARD_VIEWS) {
    if (VIEWCUBE_STANDARD_VIEW_IDS[entry.standardView] === id) return entry.standardView;
  }
  return null;
}

/**
 * Which keyboard gesture opens the ViewCube context menu.
 *
 * `ContextMenu` and `Shift+F10` are the two standard shortcuts; modified
 * chords, other keys and an IME composition stay with the focused control.
 */
export type ViewCubeMenuKey = 'context-menu' | 'shift-f10' | null;

export interface ViewCubeMenuKeyModifiers {
  readonly shift?: boolean;
  readonly ctrl?: boolean;
  readonly alt?: boolean;
  readonly meta?: boolean;
}

export function viewCubeMenuKey(
  key: string,
  modifiers: ViewCubeMenuKeyModifiers = {},
  composing = false,
): ViewCubeMenuKey {
  if (composing) return null;
  if (modifiers.ctrl || modifiers.alt || modifiers.meta) return null;
  if (key === 'ContextMenu' && !modifiers.shift) return 'context-menu';
  if (key === 'F10' && modifiers.shift) return 'shift-f10';
  return null;
}

/**
 * The viewport anchor of a keyboard-opened ViewCube menu: the lower-left
 * corner of the real control box that received the gesture. The shared
 * `placeContextMenu` then flips/clamps it inside the viewport.
 */
export function viewCubeMenuAnchor(
  rect: { readonly left: number; readonly bottom: number },
): { readonly x: number; readonly y: number } {
  return { x: rect.left, y: rect.bottom };
}

function item(
  id: string,
  key: string,
  command: string | null,
  enabled: boolean,
  icon?: IconName,
): ContextMenuItem {
  // Icons are optional so rows without an established glyph stay plain text.
  return icon ? { id, key, command, enabled, icon } : { id, key, command, enabled };
}

export function viewCubeMenu(
  canHome: boolean,
  canSwitch: boolean,
  canProjection: boolean,
  availability: StandardViewAvailability,
): ContextMenuModel {
  return {
    sections: [
      {
        id: VIEWCUBE_SECTION_IDS.views,
        items: [
          // Home runs the isometric view; the cube's own Home affordance uses
          // the house glyph, so the menu row matches it.
          item(VIEWCUBE_MENU_IDS.home, 'viewcube.home', null, canHome, 'home'),
        ],
      },
      {
        id: VIEWCUBE_SECTION_IDS.standardViews,
        items: STANDARD_VIEWS.map(entry => item(
          VIEWCUBE_STANDARD_VIEW_IDS[entry.standardView],
          entry.labelKey,
          null,
          availability(entry.standardView) === true,
          entry.icon as IconName,
        )),
      },
      {
        id: VIEWCUBE_SECTION_IDS.mode,
        items: [
          // Same glyphs the ribbon uses for these two commands.
          item(VIEWCUBE_MENU_IDS.switch23, 'ribbon.command.view_switch2d3d', 'SWITCH2D3D', canSwitch, 'view'),
          item(VIEWCUBE_MENU_IDS.projection, 'view.projection', 'PROJECTION', canProjection, 'axes'),
        ],
      },
    ],
  };
}
