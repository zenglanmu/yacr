// The ribbon gallery model: the declarative descriptor a panel carries for a
// gallery control (a card/row popover, not a command list).
//
// AutoCAD's Home > Layers panel leads with a current-layer combo box that shows
// the layer new objects go on and lists the drawing's layers with their state
// marks. This build's gallery is the real equivalent over the host's own
// `cad_layers` answer: the list comes from `layers/shared-store.ts`, picking a
// row calls `cad_set_active_layer` through the store, and no layer fact is
// invented here. Only the pure view projections live in this module so they are
// unit-testable without a window.
import type { LayerRow, LayersState } from '../layers/layers.ts';
import type { IconName } from '../icons.tsx';
import { dimStyleSetCommand } from '../properties/dimension-style.ts';

/** The gallery kinds this build renders. */
export type RibbonGalleryKind = 'layers' | 'visualStyles' | 'currentColor' | 'dimStyle';

/** One gallery declared as panel data (rendered by `RibbonGalleryButton`). */
export interface RibbonGallerySpec {
  readonly id: string;
  readonly kind: RibbonGalleryKind;
  /** The gallery's own name (trigger accessible name / menu label). */
  readonly labelKey: string;
  /** One sentence saying what choosing a card does. */
  readonly hintKey: string;
}

/** The Home > Layers panel's current-layer gallery. */
export const LAYER_GALLERY: RibbonGallerySpec = Object.freeze({
  id: 'layer-gallery',
  kind: 'layers',
  labelKey: 'layers.gallery.label',
  hintKey: 'layers.gallery.hint',
});

/** The View > Visualize panel's visual-styles gallery. */
export const VISUAL_STYLES_GALLERY: RibbonGallerySpec = Object.freeze({
  id: 'visual-style-gallery',
  kind: 'visualStyles',
  labelKey: 'view.gallery.visual_styles',
  hintKey: 'view.gallery.visual_styles.hint',
});

/** The Home > Properties panel's current-colour combo (`COLOR`). */
export const CURRENT_COLOR_GALLERY: RibbonGallerySpec = Object.freeze({
  id: 'current-color-gallery',
  kind: 'currentColor',
  labelKey: 'ribbon.current_color',
  hintKey: 'ribbon.current_color.hint',
});

/**
 * The Annotate > Dimension panel's Dimension Style drop-down (`DIMSTYLE SET`).
 *
 * AutoCAD's Dimensions panel head lists the drawing's stored dimension styles
 * and names the current one; choosing another style sends the real
 * `DIMSTYLE SET <name>` line through the command funnel.
 */
export const DIM_STYLE_GALLERY: RibbonGallerySpec = Object.freeze({
  id: 'dim-style-gallery',
  kind: 'dimStyle',
  labelKey: 'ribbon.current_dim_style',
  hintKey: 'ribbon.current_dim_style.hint',
});

/** One selectable row of the Dimension Style drop-down. */
export interface DimStyleGalleryRow {
  readonly name: string;
  /** Whether the host currently flags this row as the current style. */
  readonly current: boolean;
  /** Whether `DIMSTYLE SET <name>` can be spelled safely for the host parser. */
  readonly selectable: boolean;
}

/** The Dimension Style drop-down's trigger name and rows. */
export interface DimStyleGalleryView {
  /** The current style name the host reports (`cad_status.dimStyle`). */
  readonly current: string;
  readonly rows: readonly DimStyleGalleryRow[];
}

/**
 * The Dimension Style drop-down state derived from `cad_status`.
 *
 * Reads the host's `dimStyle` (current style name) and `dimStyles[]` rows; an
 * absent drawing, a loading session, an empty row list or a missing current name
 * answers `null`, so the ribbon renders no fake control. A row whose name the
 * host grammar cannot accept (quotes/control characters) stays listed but is
 * marked unselectable rather than being silently rewritten.
 */
export function dimStyleGalleryView(
  status: Record<string, unknown> | null | undefined,
): DimStyleGalleryView | null {
  if (!status || status.loading === true) return null;
  const documentLabel = status.documentLabel;
  if (typeof documentLabel !== 'string' || documentLabel.length === 0) return null;
  const rawRows = Array.isArray(status.dimStyles) ? status.dimStyles : [];
  const rows: DimStyleGalleryRow[] = [];
  for (const raw of rawRows) {
    if (!raw || typeof raw !== 'object') continue;
    const row = raw as { readonly name?: unknown; readonly current?: unknown };
    if (typeof row.name !== 'string' || row.name.trim().length === 0) continue;
    rows.push(Object.freeze({
      name: row.name,
      current: row.current === true,
      selectable: dimStyleSetCommand(row.name) !== null,
    }));
  }
  if (rows.length === 0) return null;
  const reported = typeof status.dimStyle === 'string' ? status.dimStyle.trim() : '';
  const flagged = rows.find(row => row.current) ?? null;
  const current = reported.length > 0 ? reported : flagged?.name ?? null;
  if (current === null) return null;
  // The host's `dimStyle` name and the row's own `current` flag are the two
  // authorities; when only the name is present, mark the matching row.
  const marked = rows.map(row => {
    const isCurrent = row.current || row.name === current;
    return isCurrent === row.current ? row : Object.freeze({ ...row, current: isCurrent });
  });
  return Object.freeze({ current, rows: Object.freeze(marked) });
}

/** The `openMenu` key one panel's gallery owns (disjoint from item ids). */
export function galleryMenuId(panelId: string): string {
  return `${panelId}:gallery`;
}

/**
 * The row the gallery trigger names: the host's current row, or `null` when the
 * list has none. `current` is the host's own row flag; `state.active` is the
 * fallback for a row list whose current flag was not sent.
 */
export function currentGalleryLayer(state: Pick<LayersState, 'layers' | 'active'>): LayerRow | null {
  const flagged = state.layers.find(row => row.current);
  if (flagged) return flagged;
  if (typeof state.active === 'string' && state.active.length > 0) {
    return state.layers.find(row => row.name === state.active) ?? null;
  }
  return null;
}

/**
 * The gallery order: the current layer first (as AutoCAD's dropdown does), then
 * the host's own row order, never mutating the input.
 */
export function orderGalleryLayers(state: Pick<LayersState, 'layers' | 'active'>): LayerRow[] {
  const current = currentGalleryLayer(state);
  if (!current) return [...state.layers];
  return [current, ...state.layers.filter(row => row.name !== current.name)];
}

/** One state mark carried by a gallery row. */
export interface GalleryLayerMark {
  readonly key: 'off' | 'frozen' | 'locked';
  readonly icon: IconName;
  readonly labelKey: string;
}

/**
 * The non-default stored states of one layer, in the palette's own order. These
 * are read straight off the host row (the same flags the Layer Properties
 * Manager writes); a default layer produces no marks.
 */
export function galleryLayerMarks(layer: LayerRow | null | undefined): GalleryLayerMark[] {
  if (!layer) return [];
  const marks: GalleryLayerMark[] = [];
  if (layer.off) marks.push({ key: 'off', icon: 'lightbulbOff', labelKey: 'layers.off' });
  if (layer.frozen) marks.push({ key: 'frozen', icon: 'snowflake', labelKey: 'layers.frozen' });
  if (layer.locked) marks.push({ key: 'locked', icon: 'lock', labelKey: 'layers.locked' });
  return marks;
}
