// The drafting profile's selection-time contextual ribbon tab for dimensions
// (AutoCAD's Dimension tab).
//
// Like the Text/Hatch/Block contextual tabs this is presentation only: every
// item is a real command or shell action admitted through the shared funnel,
// and the tab is a frozen tail tab outside the permanent `RIBBON_TABS` order.
// Detection is host-truth only: a non-empty, single-unmixed `type` row naming
// `AcDbDimension`; anything else opens nothing.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonTab } from './ribbon-model.ts';

/** Stable id of the dimension contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_DIMENSION_TAB_ID = 'contextual-dimension';

/** Host type names that open the dimension contextual tab. */
export const DIMENSION_SELECTION_TYPES = Object.freeze(['AcDbDimension']);

/** The dimension family named by the host selection's type row, or null. */
export function dimensionSelectionType(selection: CadSelection | null | undefined): string | null {
  if (!selection || selection.empty === true || !(selection.count > 0)) return null;
  const row = selection.rows.find(candidate => candidate.key === 'type');
  if (!row || row.mixed === true || typeof row.value !== 'string') return null;
  const value = row.value.trim().toLowerCase();
  if (!value) return null;
  return DIMENSION_SELECTION_TYPES.find(type => type.toLowerCase() === value) ?? null;
}

/** The frozen contextual Dimension tab. */
export const CONTEXTUAL_DIMENSION_TAB: RibbonTab = Object.freeze({
  id: CONTEXTUAL_DIMENSION_TAB_ID,
  labelKey: 'ribbon.contextual.dimension',
  contextual: true,
  panels: [
    Object.freeze({
      id: 'contextual_dimension_edit',
      titleKey: 'ribbon.panel.dimension',
      items: Object.freeze([
        Object.freeze({
          id: 'DIMEDIT',
          labelKey: 'draw.kind.dimedit',
          icon: 'pencil',
          command: 'DIMEDIT',
          large: true,
        }),
        Object.freeze({ id: 'DIMTEDIT', labelKey: 'draw.kind.dimtedit', icon: 'pencil', command: 'DIMTEDIT' }),
        Object.freeze({ id: 'DIMOVERRIDE', labelKey: 'draw.kind.dimoverride', icon: 'properties', command: 'DIMOVERRIDE' }),
        Object.freeze({ id: 'DIMSPACE', labelKey: 'draw.kind.dimspace', icon: 'dimspace', command: 'DIMSPACE' }),
      ]),
    }),
    Object.freeze({
      id: 'contextual_dimension_style',
      titleKey: 'ribbon.panel.dimension_style',
      items: Object.freeze([
        Object.freeze({
          id: 'DIMSTYLE',
          labelKey: 'draw.kind.dimstyle',
          icon: 'properties',
          command: 'DIMSTYLE',
          large: true,
        }),
        Object.freeze({
          id: 'PROPERTIES',
          labelKey: 'properties.panel',
          icon: 'properties',
          action: 'properties',
        }),
      ]),
    }),
  ],
});

/** The contextual tab for `selection`, or `null` when it is not dimension-only. */
export function contextualDimensionTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return dimensionSelectionType(selection) === null ? null : CONTEXTUAL_DIMENSION_TAB;
}
