// The drafting profile's selection-time contextual ribbon tab for hatches
// (AutoCAD's "Hatch Editor" tab).
//
// Like the Text Editor contextual tab, this is presentation only: every item
// carries a real command or shell action admitted through the same shared
// funnel, and the tab is never part of the permanent `RIBBON_TABS` order.
// Detection is host-truth only: the selection must be non-empty and carry a
// single, unmixed `type` row naming a hatch (`AcDbHatch`); any other, missing
// or mixed type row opens nothing.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonTab } from './ribbon-model.ts';
import { HATCHEDIT_ITEM } from './variants.ts';

/** Stable id of the hatch contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_HATCH_TAB_ID = 'contextual-hatch';

/** Host type names that open the hatch contextual tab. */
export const HATCH_SELECTION_TYPES = Object.freeze(['AcDbHatch']);

/**
 * The hatch family named by the host's selection `type` row, or `null` when the
 * selection is empty, mixed, missing a type row or names another entity.
 */
export function hatchSelectionType(selection: CadSelection | null | undefined): string | null {
  if (!selection || selection.empty === true || !(selection.count > 0)) return null;
  const row = selection.rows.find(candidate => candidate.key === 'type');
  if (!row || row.mixed === true || typeof row.value !== 'string') return null;
  const value = row.value.trim().toLowerCase();
  if (!value) return null;
  return HATCH_SELECTION_TYPES.find(type => type.toLowerCase() === value) ?? null;
}

/** The frozen contextual Hatch Editor tab. */
export const CONTEXTUAL_HATCH_TAB: RibbonTab = Object.freeze({
  id: CONTEXTUAL_HATCH_TAB_ID,
  labelKey: 'ribbon.contextual.hatch',
  contextual: true,
  panels: [
    Object.freeze({
      id: 'contextual_hatch_pattern',
      titleKey: 'ribbon.panel.hatch_pattern',
      items: Object.freeze([
        Object.freeze({ ...HATCHEDIT_ITEM, large: true }),
        Object.freeze({ id: 'HATCHTOBACK', labelKey: 'draw.kind.hatchtoback', icon: 'hatch', command: 'HATCHTOBACK' }),
      ]),
    }),
    Object.freeze({
      id: 'contextual_hatch_boundary',
      titleKey: 'ribbon.panel.hatch_boundary',
      items: Object.freeze([
        Object.freeze({ id: 'HATCHGENERATEBOUNDARY', labelKey: 'draw.kind.hatchgenerateboundary', icon: 'hatch', command: 'HATCHGENERATEBOUNDARY', large: true }),
        Object.freeze({ id: 'HATCHSETBOUNDARY', labelKey: 'draw.kind.hatchsetboundary', icon: 'properties', command: 'HATCHSETBOUNDARY', hintKey: 'draw.kind.hatchsetboundary.hint' }),
      ]),
    }),
    Object.freeze({
      id: 'contextual_hatch_properties',
      titleKey: 'properties.panel',
      items: Object.freeze([
        Object.freeze({ id: 'PROPERTIES', labelKey: 'properties.panel', icon: 'properties', action: 'properties', large: true }),
      ]),
    }),
  ],
});

/** The contextual tab for `selection`, or `null` when it is not hatch-only. */
export function contextualHatchTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return hatchSelectionType(selection) === null ? null : CONTEXTUAL_HATCH_TAB;
}
