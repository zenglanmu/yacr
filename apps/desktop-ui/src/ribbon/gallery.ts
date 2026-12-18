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

/** The gallery kinds this build renders. */
export type RibbonGalleryKind = 'layers' | 'visualStyles' | 'currentColor';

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
