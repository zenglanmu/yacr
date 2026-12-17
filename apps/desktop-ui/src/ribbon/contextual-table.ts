// The drafting profile's selection-time contextual ribbon tab for tables
// (AutoCAD's Table tab).
//
// Like the other contextual tabs this is presentation only: every item is a
// real command or shell action admitted through the shared funnel, and the tab
// is a frozen tail tab outside the permanent `RIBBON_TABS` order. Detection is
// host-truth only: a non-empty, single-unmixed `type` row naming `AcDbTable`;
// anything else opens nothing.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonTab } from './ribbon-model.ts';

/** Stable id of the table contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_TABLE_TAB_ID = 'contextual-table';

/** Host type names that open the table contextual tab. */
export const TABLE_SELECTION_TYPES = Object.freeze(['AcDbTable']);

/** The table family named by the host selection's type row, or null. */
export function tableSelectionType(selection: CadSelection | null | undefined): string | null {
  if (!selection || selection.empty === true || !(selection.count > 0)) return null;
  const row = selection.rows.find(candidate => candidate.key === 'type');
  if (!row || row.mixed === true || typeof row.value !== 'string') return null;
  const value = row.value.trim().toLowerCase();
  if (!value) return null;
  return TABLE_SELECTION_TYPES.find(type => type.toLowerCase() === value) ?? null;
}

/** The frozen contextual Table tab. */
export const CONTEXTUAL_TABLE_TAB: RibbonTab = Object.freeze({
  id: CONTEXTUAL_TABLE_TAB_ID,
  labelKey: 'ribbon.contextual.table',
  contextual: true,
  panels: [
    Object.freeze({
      id: 'contextual_table_edit',
      titleKey: 'ribbon.panel.table',
      items: Object.freeze([
        Object.freeze({
          id: 'TABLEDIT',
          labelKey: 'draw.kind.tabledit',
          icon: 'properties',
          command: 'TABLEDIT',
          large: true,
          hintKey: 'draw.kind.tabledit.hint',
        }),
        Object.freeze({
          id: 'TABLEEXPORT',
          labelKey: 'draw.kind.tableexport',
          icon: 'save',
          command: 'TABLEEXPORT',
          hintKey: 'draw.kind.tableexport.hint',
        }),
        Object.freeze({
          id: 'TABLESTYLE',
          labelKey: 'draw.kind.tablestyle',
          icon: 'properties',
          command: 'TABLESTYLE',
          hintKey: 'draw.kind.tablestyle.hint',
        }),
      ]),
    }),
    Object.freeze({
      id: 'contextual_table_properties',
      titleKey: 'properties.panel',
      items: Object.freeze([
        Object.freeze({
          id: 'PROPERTIES',
          labelKey: 'properties.panel',
          icon: 'properties',
          action: 'properties',
          large: true,
        }),
      ]),
    }),
  ],
});

/** The contextual tab for `selection`, or `null` when it is not table-only. */
export function contextualTableTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return tableSelectionType(selection) === null ? null : CONTEXTUAL_TABLE_TAB;
}
