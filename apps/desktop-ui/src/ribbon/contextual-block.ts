// The drafting profile's selection-time contextual ribbon tab for block
// references (AutoCAD's "Block Reference" tab).
//
// Like the Text/Hatch contextual tabs this is presentation only: every item is
// a real command or shell action admitted through the shared funnel, and the
// tab is a frozen tail tab outside the permanent `RIBBON_TABS` order.
// Detection is host-truth only: a non-empty, single-unmixed `type` row naming
// `AcDbBlockReference`; anything else opens nothing.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonTab } from './ribbon-model.ts';

/** Stable id of the block contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_BLOCK_TAB_ID = 'contextual-block';

/** Host type names that open the block contextual tab. */
export const BLOCK_SELECTION_TYPES = Object.freeze(['AcDbBlockReference']);

/** The block-reference family named by the host selection's type row, or null. */
export function blockSelectionType(selection: CadSelection | null | undefined): string | null {
  if (!selection || selection.empty === true || !(selection.count > 0)) return null;
  const row = selection.rows.find(candidate => candidate.key === 'type');
  if (!row || row.mixed === true || typeof row.value !== 'string') return null;
  const value = row.value.trim().toLowerCase();
  if (!value) return null;
  return BLOCK_SELECTION_TYPES.find(type => type.toLowerCase() === value) ?? null;
}

/** The frozen contextual Block Reference tab. */
export const CONTEXTUAL_BLOCK_TAB: RibbonTab = Object.freeze({
  id: CONTEXTUAL_BLOCK_TAB_ID,
  labelKey: 'ribbon.contextual.block',
  contextual: true,
  panels: [
    Object.freeze({
      id: 'contextual_block_reference',
      titleKey: 'ribbon.panel.block',
      items: Object.freeze([
        Object.freeze({ id: 'EXPLODE', labelKey: 'draw.kind.explode', icon: 'explode', command: 'EXPLODE', large: true }),
        Object.freeze({ id: 'ATTSYNC', labelKey: 'draw.kind.attsync', icon: 'properties', command: 'ATTSYNC' }),
        Object.freeze({ id: 'BATTORDER', labelKey: 'draw.kind.battorder', icon: 'properties', command: 'BATTORDER' }),
        Object.freeze({ id: 'ATTDISP', labelKey: 'draw.kind.attdisp', icon: 'eye', command: 'ATTDISP', hintKey: 'draw.kind.attdisp.hint' }),
        Object.freeze({ id: 'PROPERTIES', labelKey: 'properties.panel', icon: 'properties', action: 'properties', large: true }),
      ]),
    }),
    Object.freeze({
      id: 'contextual_block_modify',
      titleKey: 'ribbon.panel.modify',
      items: Object.freeze([
        Object.freeze({ id: 'COPY', labelKey: 'draw.kind.copy', icon: 'copy', command: 'COPY' }),
        Object.freeze({ id: 'MOVE', labelKey: 'draw.kind.move', icon: 'move', command: 'MOVE' }),
        Object.freeze({ id: 'ROTATE', labelKey: 'draw.kind.rotate', icon: 'rotate', command: 'ROTATE' }),
        Object.freeze({ id: 'SCALE', labelKey: 'draw.kind.scale', icon: 'scale', command: 'SCALE' }),
        Object.freeze({ id: 'MIRROR', labelKey: 'draw.kind.mirror', icon: 'mirror', command: 'MIRROR' }),
        Object.freeze({ id: 'ERASE', labelKey: 'draw.kind.erase', icon: 'erase', command: 'ERASE' }),
        Object.freeze({ id: 'SELECTSIMILAR', labelKey: 'draw.kind.selectsimilar', icon: 'selectAll', command: 'SELECTSIMILAR' }),
      ]),
    }),
  ],
});

/** The contextual tab for `selection`, or `null` when it is not block-only. */
export function contextualBlockTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return blockSelectionType(selection) === null ? null : CONTEXTUAL_BLOCK_TAB;
}
