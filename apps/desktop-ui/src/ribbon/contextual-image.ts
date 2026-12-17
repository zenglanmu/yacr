// The drafting profile's selection-time contextual ribbon tab for raster
// images (AutoCAD's Image tab).
//
// Like the other contextual tabs this is presentation only: every item is a
// real command or shell action admitted through the shared funnel, and the tab
// is a frozen tail tab outside the permanent `RIBBON_TABS` order. Detection is
// host-truth only: a non-empty, single-unmixed `type` row naming
// `AcDbRasterImage`; anything else opens nothing.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonTab } from './ribbon-model.ts';

/** Stable id of the image contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_IMAGE_TAB_ID = 'contextual-image';

/** Host type names that open the image contextual tab. */
export const IMAGE_SELECTION_TYPES = Object.freeze(['AcDbRasterImage']);

/** The raster-image family named by the host selection's type row, or null. */
export function imageSelectionType(selection: CadSelection | null | undefined): string | null {
  if (!selection || selection.empty === true || !(selection.count > 0)) return null;
  const row = selection.rows.find(candidate => candidate.key === 'type');
  if (!row || row.mixed === true || typeof row.value !== 'string') return null;
  const value = row.value.trim().toLowerCase();
  if (!value) return null;
  return IMAGE_SELECTION_TYPES.find(type => type.toLowerCase() === value) ?? null;
}

/** The frozen contextual Image tab. */
export const CONTEXTUAL_IMAGE_TAB: RibbonTab = Object.freeze({
  id: CONTEXTUAL_IMAGE_TAB_ID,
  labelKey: 'ribbon.contextual.image',
  contextual: true,
  panels: [
    Object.freeze({
      id: 'contextual_image_adjust',
      titleKey: 'ribbon.panel.adjust',
      items: Object.freeze([
        Object.freeze({
          id: 'IMAGEADJUST',
          labelKey: 'draw.kind.imageadjust',
          icon: 'settings',
          command: 'IMAGEADJUST',
          large: true,
          hintKey: 'image_adjust.hint',
        }),
      ]),
    }),
    Object.freeze({
      id: 'contextual_image_clipping',
      titleKey: 'ribbon.panel.clipping',
      items: Object.freeze([
        Object.freeze({
          id: 'IMAGECLIP',
          labelKey: 'draw.kind.imageclip',
          icon: 'trim',
          command: 'IMAGECLIP',
          large: true,
          hintKey: 'draw.kind.imageclip.hint',
        }),
        Object.freeze({
          id: 'CLIP',
          labelKey: 'draw.kind.clip',
          icon: 'trim',
          command: 'CLIP',
          hintKey: 'draw.kind.clip.hint',
        }),
      ]),
    }),
    Object.freeze({
      id: 'contextual_image_modify',
      titleKey: 'ribbon.panel.modify',
      items: Object.freeze([
        Object.freeze({
          id: 'PROPERTIES',
          labelKey: 'properties.panel',
          icon: 'properties',
          action: 'properties',
          large: true,
        }),
        Object.freeze({ id: 'COPY', labelKey: 'draw.kind.copy', icon: 'copy', command: 'COPY' }),
        Object.freeze({ id: 'MOVE', labelKey: 'draw.kind.move', icon: 'move', command: 'MOVE' }),
        Object.freeze({ id: 'ROTATE', labelKey: 'draw.kind.rotate', icon: 'rotate', command: 'ROTATE' }),
        Object.freeze({ id: 'SCALE', labelKey: 'draw.kind.scale', icon: 'scale', command: 'SCALE' }),
        Object.freeze({ id: 'MIRROR', labelKey: 'draw.kind.mirror', icon: 'mirror', command: 'MIRROR' }),
        Object.freeze({ id: 'ERASE', labelKey: 'draw.kind.erase', icon: 'erase', command: 'ERASE' }),
      ]),
    }),
  ],
});

/** The contextual tab for `selection`, or `null` when it is not image-only. */
export function contextualImageTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return imageSelectionType(selection) === null ? null : CONTEXTUAL_IMAGE_TAB;
}
