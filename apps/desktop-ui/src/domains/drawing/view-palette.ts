// The drawing View Palette: the standard views a sheet can receive, plus the
// projection of the document's imported source views.
//
// The reference's View Palette lists the standard views and inserts one onto the
// drawing sheet. This build has no drag-placement model, so a view is inserted
// through the existing `DRAWVIEW` selector and the host's fixed layout decides
// where it lands (the panel's hint says so). Nothing here places geometry: the
// rows are command spellings and catalog keys only.
//
// Source views are **metadata-only** rows: a row that restores a named view or
// carries a derived 2D camera opens it, a row with neither stays informational.
// That mirror is the same one the BIM project browser already uses, so both
// surfaces agree on what `cad_status.sourceSurfaces[]` means.
import type { IconName } from '../../icons.tsx';
import type { CadSourceSurfaceStatus } from '../../cad/cad-status.ts';

/** One standard-view button in the palette. */
export interface ViewPaletteItem {
  /** Stable row id (React key and test identity). */
  readonly id: string;
  /** Catalog key of the button label. */
  readonly labelKey: string;
  readonly icon: IconName;
  /** The exact command line the button dispatches (a `DRAWVIEW` spelling). */
  readonly command: string;
}

/**
 * The six standard views, in the reference's order.
 *
 * Every command is the argument form of the one `DRAWVIEW` selector; the host
 * places the view with its fixed layout, which is why there is no position
 * argument here.
 */
export const VIEW_PALETTE_ITEMS: readonly ViewPaletteItem[] = Object.freeze<ViewPaletteItem[]>([
  { id: 'view.front', labelKey: 'view.standard.front', icon: 'viewFront', command: 'DRAWVIEW FRONT' },
  { id: 'view.right', labelKey: 'view.standard.right', icon: 'viewRight', command: 'DRAWVIEW RIGHT' },
  { id: 'view.left', labelKey: 'view.standard.left', icon: 'viewLeft', command: 'DRAWVIEW LEFT' },
  { id: 'view.back', labelKey: 'view.standard.back', icon: 'viewBack', command: 'DRAWVIEW BACK' },
  { id: 'view.bottom', labelKey: 'view.standard.bottom', icon: 'viewBottom', command: 'DRAWVIEW BOTTOM' },
  {
    id: 'view.standard_3_view',
    labelKey: 'mechanical.item.standard_3_view',
    icon: 'viewTop',
    command: 'DRAWVIEW STANDARD',
  },
]);

/**
 * The command one imported source view row opens, or `null` when informational.
 *
 * A camera-bearing row with a real target was imported as a named view, so it
 * restores through `VIEW RESTORE <name>`; a plan/section/drafting row with a
 * derived camera opens through `VIEWSOURCE <id>`. A row with neither has no
 * command and must stay a plain informational row.
 */
export function sourceViewCommand(row: CadSourceSurfaceStatus): string | null {
  if (row.restore !== null) return `VIEW RESTORE ${row.restore}`;
  if (row.hasView) return `VIEWSOURCE ${row.id}`;
  return null;
}
