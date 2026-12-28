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
  /** The `DRAWVIEW` direction token the row composes with the scale. */
  readonly direction: string;
  /** The exact command line the button dispatches (a `DRAWVIEW` spelling). */
  readonly command: string;
}

/**
 * The nine standard views, in the reference's order: the five single face-on
 * views, the isometric, dimetric and trimetric views, and the standard
 * three-view layout.
 *
 * Every command is the argument form of the one `DRAWVIEW` selector; the host
 * places the view with its fixed layout, which is why there is no position
 * argument here.
 */
export const VIEW_PALETTE_ITEMS: readonly ViewPaletteItem[] = Object.freeze<ViewPaletteItem[]>([
  { id: 'view.front', labelKey: 'view.standard.front', icon: 'viewFront', direction: 'FRONT', command: 'DRAWVIEW FRONT' },
  { id: 'view.right', labelKey: 'view.standard.right', icon: 'viewRight', direction: 'RIGHT', command: 'DRAWVIEW RIGHT' },
  { id: 'view.left', labelKey: 'view.standard.left', icon: 'viewLeft', direction: 'LEFT', command: 'DRAWVIEW LEFT' },
  { id: 'view.back', labelKey: 'view.standard.back', icon: 'viewBack', direction: 'BACK', command: 'DRAWVIEW BACK' },
  { id: 'view.bottom', labelKey: 'view.standard.bottom', icon: 'viewBottom', direction: 'BOTTOM', command: 'DRAWVIEW BOTTOM' },
  { id: 'view.iso', labelKey: 'view.standard.isometric', icon: 'viewIsometric', direction: 'ISO', command: 'DRAWVIEW ISO' },
  { id: 'view.dimetric', labelKey: 'view.standard.dimetric', icon: 'viewIsometric', direction: 'DIMETRIC', command: 'DRAWVIEW DIMETRIC' },
  { id: 'view.trimetric', labelKey: 'view.standard.trimetric', icon: 'viewIsometric', direction: 'TRIMETRIC', command: 'DRAWVIEW TRIMETRIC' },
  {
    id: 'view.standard_3_view',
    labelKey: 'mechanical.item.standard_3_view',
    icon: 'viewTop',
    direction: 'STANDARD',
    command: 'DRAWVIEW STANDARD',
  },
]);

/**
 * The command one palette row dispatches for the given scale and rotation text.
 *
 * An empty/omitted scale keeps the plain `DRAWVIEW <DIRECTION>` default; a
 * positive finite scale at most 1000 composes `DRAWVIEW <DIRECTION> SCALE <k>`
 * with the number canonicalised by `Number`. An empty/omitted rotation adds
 * nothing; any finite rotation (including 0 and negative values) is appended
 * after the scale as ` ROTATE <deg>`, also canonicalised by `Number`, so the
 * canonical order is always `SCALE` before `ROTATE`. Non-numeric, non-finite,
 * non-positive or out-of-range scale text and non-numeric/non-finite rotation
 * text return `null` so the caller can refuse locally without dispatching.
 * The helper stays a syntax layer: a rotation on `STANDARD` is composed here
 * and left to the host to refuse (`drawing.view_rotate`).
 */
export function viewPaletteCommand(
  direction: string,
  scaleText = '',
  rotateText = '',
): string | null {
  const normalized = direction.trim().toUpperCase();
  if (normalized === '') return null;
  const base = `DRAWVIEW ${normalized}`;
  let command = base;
  const scaleTrimmed = scaleText.trim();
  if (scaleTrimmed !== '') {
    const scale = Number(scaleTrimmed);
    if (!Number.isFinite(scale) || scale <= 0 || scale > 1000) return null;
    command = `${base} SCALE ${String(scale)}`;
  }
  const rotateTrimmed = rotateText.trim();
  if (rotateTrimmed !== '') {
    const rotate = Number(rotateTrimmed);
    if (!Number.isFinite(rotate)) return null;
    command = `${command} ROTATE ${String(rotate)}`;
  }
  return command;
}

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
