// The mechanical heads-up orientation menu's pure data.
//
// The toolbar's view-orientation button opens one shared `ContextMenu` with
// the seven real standard views. The rows are generated from `STANDARD_VIEWS`
// so the order, ids, labels and icons stay the same as the ribbon and the
// ViewCube menu; each row carries `command: null` because a standard view is a
// payload-carrying typed request (`shell.runStandardView(view)`), never a
// name-only `cad_command`. Unavailable views stay visible and disabled — the
// caller supplies the per-view availability from the shell.
import type { ContextMenuItem, ContextMenuModel } from '../../commands/context-menu.ts';
import { STANDARD_VIEWS } from '../../cad/view3d.ts';
import type { StandardViewName } from '../../cad/view3d.ts';
import type { IconName } from '../../icons.tsx';

/** Section id of the orientation menu (one section, stable). */
export const HEADSUP_VIEW_SECTION_ID = 'headsup.standard_views';

/** The stable item id of each of the seven standard views. */
export const HEADSUP_STANDARD_VIEW_IDS: Readonly<Record<StandardViewName, string>> = Object.freeze({
  top: 'headsup.view.top',
  bottom: 'headsup.view.bottom',
  front: 'headsup.view.front',
  back: 'headsup.view.back',
  left: 'headsup.view.left',
  right: 'headsup.view.right',
  isometric: 'headsup.view.isometric',
});

/**
 * Whether one standard view may be requested right now.
 *
 * The caller computes it from the shell (`standardViewAvailable(shell, view)`);
 * the model never reads the host itself, so it can be exercised with plain Node.
 */
export type HeadSupStandardViewAvailability = (view: StandardViewName) => boolean;

/** The standard view named by a menu item id, or `null` for any other id. */
export function headsupStandardViewForMenuId(id: string): StandardViewName | null {
  for (const entry of STANDARD_VIEWS) {
    if (HEADSUP_STANDARD_VIEW_IDS[entry.standardView] === id) return entry.standardView;
  }
  return null;
}

/**
 * The seven-row standard-view menu model, in `STANDARD_VIEWS` order.
 *
 * Disabled rows are retained so the menu never reads as "this build has no
 * top view"; the shared `ContextMenu` renders them disabled and skips them
 * during keyboard traversal.
 */
export function headsupStandardViewMenu(
  availability: HeadSupStandardViewAvailability,
): ContextMenuModel {
  const items: ContextMenuItem[] = STANDARD_VIEWS.map(entry => ({
    id: HEADSUP_STANDARD_VIEW_IDS[entry.standardView],
    key: entry.labelKey,
    command: null,
    enabled: availability(entry.standardView) === true,
    // The same glyph the ribbon, the ViewCube menu and the cube faces show.
    icon: entry.icon as IconName,
  }));
  return { sections: [{ id: HEADSUP_VIEW_SECTION_ID, items }] };
}
