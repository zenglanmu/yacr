// The drafting profile's selection-time contextual ribbon tab for 3D solids
// (AutoCAD's Solid contextual tab).
//
// Like the other contextual tabs this is presentation only: every item is a
// real command or shell action admitted through the shared funnel, and the tab
// is a frozen tail tab outside the permanent `RIBBON_TABS` order. Detection is
// host-truth only: a non-empty, single-unmixed `type` row naming
// `AcDb3dSolid`; anything else opens nothing.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonTab } from './ribbon-model.ts';

/** Stable id of the solid contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_SOLID_TAB_ID = 'contextual-solid';

/** Host type names that open the solid contextual tab. */
export const SOLID_SELECTION_TYPES = Object.freeze(['AcDb3dSolid']);

/** The solid family named by the host selection's type row, or null. */
export function solidSelectionType(selection: CadSelection | null | undefined): string | null {
  if (!selection || selection.empty === true || !(selection.count > 0)) return null;
  const row = selection.rows.find(candidate => candidate.key === 'type');
  if (!row || row.mixed === true || typeof row.value !== 'string') return null;
  const value = row.value.trim().toLowerCase();
  if (!value) return null;
  return SOLID_SELECTION_TYPES.find(type => type.toLowerCase() === value) ?? null;
}

/** The frozen contextual 3D Solid tab. */
export const CONTEXTUAL_SOLID_TAB: RibbonTab = Object.freeze({
  id: CONTEXTUAL_SOLID_TAB_ID,
  labelKey: 'ribbon.contextual.solid',
  contextual: true,
  panels: [
    Object.freeze({
      id: 'contextual_solid_edit',
      titleKey: 'ribbon.panel.solid',
      items: Object.freeze([
        Object.freeze({
          id: 'UNION',
          labelKey: 'draw.kind.union',
          icon: 'layers',
          command: 'UNION',
          large: true,
          hintKey: 'draw.kind.union.hint',
        }),
        Object.freeze({ id: 'SUBTRACT', labelKey: 'draw.kind.subtract', icon: 'layers', command: 'SUBTRACT', hintKey: 'draw.kind.subtract.hint' }),
        Object.freeze({ id: 'INTERSECT', labelKey: 'draw.kind.intersect', icon: 'layers', command: 'INTERSECT', hintKey: 'draw.kind.intersect.hint' }),
        Object.freeze({ id: 'CHAMFEREDGE', labelKey: 'draw.kind.chamferedge', icon: 'chamfer', command: 'CHAMFEREDGE', hintKey: 'draw.kind.chamferedge.hint' }),
        Object.freeze({ id: 'FILLETEDGE', labelKey: 'draw.kind.filletedge', icon: 'fillet', command: 'FILLETEDGE', hintKey: 'draw.kind.filletedge.hint' }),
        Object.freeze({ id: 'SHELLBOX', labelKey: 'draw.kind.shell', icon: 'offset', command: 'SHELLBOX', hintKey: 'draw.kind.shell.hint' }),
      ]),
    }),
    Object.freeze({
      id: 'contextual_solid_modify',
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

/** The contextual tab for `selection`, or `null` when it is not solid-only. */
export function contextualSolidTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return solidSelectionType(selection) === null ? null : CONTEXTUAL_SOLID_TAB;
}
