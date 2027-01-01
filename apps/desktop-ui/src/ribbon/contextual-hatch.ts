// The drafting profile's selection-time contextual ribbon tab for hatches
// (the "Hatch Editor" tab).
//
// Like the Text Editor contextual tab, this is presentation only: every live
// item carries a real command or shell action admitted through the same shared
// funnel, and the tab is never part of the permanent `RIBBON_TABS` order.
// Detection is host-truth only: the selection must be non-empty and carry a
// single, unmixed `type` row naming a hatch (`AcDbHatch`); any other, missing
// or mixed type row opens nothing.
//
// The reference help page groups the hatch editor's controls into six panels.
// The version this tab shipped with had three; the reference order is restored
// here (`Boundaries`, `Pattern`, `Properties`, `Origin`, `Options`, `Close`).
// Only the commands the router really runs are live: the payload-free
// `HATCHEDIT <option>` forms (`STYLE`, `DRAWORDER`, `SEPARATE`,
// `ADDBOUNDARIES`, `REMOVEBOUNDARIES`, `ASSOCIATE`, `DISASSOCIATE`, `SOLID`,
// `GRADIENT`), `HATCHTOBACK`,
// `HATCHGENERATEBOUNDARY`, `HATCHSETBOUNDARY`, `HATCHSETORIGIN` and the
// properties palette. A reference control whose edit needs a typed value (angle,
// scale, colour, transparency, layer, pattern name, custom pattern file) has no
// payload-free dispatch token, so it stays a disabled row whose sentence names
// the real typed command instead of sending an invented value.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonItem, RibbonPanel, RibbonPendingItem, RibbonTab } from './ribbon-model.ts';
import { HATCHEDIT_ITEM } from './variants.ts';
import { HATCH_GAP_TOLERANCE_ACTION } from './creation-tab.ts';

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

function pendingItem(
  id: string,
  labelKey: string,
  icon: string,
  pendingKey: string,
  large = false,
): RibbonPendingItem {
  return Object.freeze({
    id,
    labelKey,
    icon,
    pendingKey,
    ...(large ? { large: true } : {}),
  });
}

/** One panel of the editor tab. */
function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

/** The boundary edits `HATCHEDIT` really runs on the current pre-selection. */
const BOUNDARY_EDITS: readonly RibbonItem[] = Object.freeze([
  Object.freeze({
    id: 'HATCHEDITADDBOUNDARIES',
    labelKey: 'ribbon.hatch.edit.add_boundaries',
    icon: 'hatch',
    command: 'HATCHEDIT ADDBOUNDARIES',
    hintKey: 'ribbon.hatch.edit.boundary_hint',
  }),
  Object.freeze({
    id: 'HATCHEDITREMOVEBOUNDARIES',
    labelKey: 'ribbon.hatch.edit.remove_boundaries',
    icon: 'hatch',
    command: 'HATCHEDIT REMOVEBOUNDARIES',
    hintKey: 'ribbon.hatch.edit.boundary_hint',
  }),
  pendingItem('HATCHEDITRETAIN', 'ribbon.hatch.create.retain_boundaries', 'layers',
    'ribbon.hatch.pending.retain_boundaries'),
]);

/** The island style and draw order, each a real `HATCHEDIT` keyword. */
const ISLAND_ITEM: RibbonItem = Object.freeze({
  id: 'HATCHEDITSTYLE',
  labelKey: 'ribbon.hatch.edit.island_detection',
  icon: 'hatch',
  command: 'HATCHEDIT STYLE NORMAL',
  hintKey: 'ribbon.hatch.edit.island_detection.hint',
  variants: Object.freeze([
    Object.freeze({
      id: 'HATCHEDITSTYLEOUTER',
      labelKey: 'ribbon.hatch.create.island_outer',
      icon: 'hatch',
      command: 'HATCHEDIT STYLE OUTER',
    }),
    Object.freeze({
      id: 'HATCHEDITSTYLEIGNORE',
      labelKey: 'ribbon.hatch.create.island_ignore',
      icon: 'hatch',
      command: 'HATCHEDIT STYLE IGNORE',
    }),
  ]),
});

const DRAWORDER_ITEM: RibbonItem = Object.freeze({
  id: 'HATCHEDITDRAWORDER',
  labelKey: 'ribbon.hatch.edit.draw_order',
  icon: 'draworder',
  command: 'HATCHEDIT DRAWORDER FRONT',
  hintKey: 'ribbon.hatch.edit.draw_order.hint',
  variants: Object.freeze([
    Object.freeze({
      id: 'HATCHEDITDRAWORDERBACK',
      labelKey: 'ribbon.hatch.edit.draw_order_back',
      icon: 'draworder',
      command: 'HATCHEDIT DRAWORDER BEHIND',
    }),
  ]),
});

/** The frozen contextual Hatch Editor tab. */
export const CONTEXTUAL_HATCH_TAB: RibbonTab = Object.freeze({
  id: CONTEXTUAL_HATCH_TAB_ID,
  labelKey: 'ribbon.contextual.hatch',
  contextual: true,
  panels: [
    panel('contextual_hatch_boundary', 'ribbon.panel.hatch_boundaries', [
      Object.freeze({
        id: 'HATCHGENERATEBOUNDARY',
        labelKey: 'draw.kind.hatchgenerateboundary',
        icon: 'hatch',
        command: 'HATCHGENERATEBOUNDARY',
        hintKey: 'draw.kind.hatchgenerateboundary.hint',
        large: true,
      }),
      Object.freeze({
        id: 'HATCHSETBOUNDARY',
        labelKey: 'draw.kind.hatchsetboundary',
        icon: 'properties',
        command: 'HATCHSETBOUNDARY',
        hintKey: 'draw.kind.hatchsetboundary.hint',
      }),
      ...BOUNDARY_EDITS,
    ]),
    panel('contextual_hatch_pattern', 'ribbon.panel.hatch_pattern', [
      Object.freeze({ ...HATCHEDIT_ITEM, large: true }),
      pendingItem('HATCHEDITPATTERNNAME', 'ribbon.hatch.edit.pattern_name', 'hatch',
        'ribbon.hatch.pending.edit_pattern_name'),
      pendingItem('HATCHEDITPATTERNFILE', 'ribbon.hatch.create.custom_pattern', 'reference',
        'ribbon.hatch.pending.edit_pattern_file'),
    ]),
    panel('contextual_hatch_properties', 'properties.panel', [
      Object.freeze({
        id: 'PROPERTIES',
        labelKey: 'properties.panel',
        icon: 'properties',
        action: 'properties',
        large: true,
      }),
      pendingItem('HATCHEDITCOLOR', 'ribbon.hatch.create.hatch_color', 'color',
        'ribbon.hatch.pending.edit_color'),
      pendingItem('HATCHEDITBACKGROUND', 'ribbon.hatch.create.background_color', 'color',
        'ribbon.hatch.pending.background_color'),
      pendingItem('HATCHEDITTRANSPARENCY', 'ribbon.hatch.create.transparency', 'properties',
        'ribbon.hatch.pending.edit_transparency'),
      pendingItem('HATCHEDITLAYER', 'ribbon.hatch.create.layer', 'layers',
        'ribbon.hatch.pending.edit_layer'),
      pendingItem('HATCHEDITANGLE', 'ribbon.hatch.edit.angle', 'angle',
        'ribbon.hatch.pending.edit_angle'),
      pendingItem('HATCHEDITSCALE', 'ribbon.hatch.edit.scale', 'scale',
        'ribbon.hatch.pending.edit_scale'),
    ]),
    panel('contextual_hatch_origin', 'ribbon.panel.hatch_origin', [
      Object.freeze({
        id: 'HATCHSETORIGIN',
        labelKey: 'draw.kind.hatchsetorigin',
        icon: 'reference',
        command: 'HATCHSETORIGIN',
        hintKey: 'draw.kind.hatchsetorigin.hint',
        large: true,
      }),
      pendingItem('HATCHEDITORIGIN', 'ribbon.hatch.edit.origin', 'reference',
        'ribbon.hatch.pending.edit_origin'),
      pendingItem('HATCHEDITUSECURRENTORIGIN', 'ribbon.hatch.create.use_current_origin', 'reference',
        'ribbon.hatch.pending.origin'),
      pendingItem('HATCHEDITSTOREDEFAULTORIGIN', 'ribbon.hatch.create.store_default_origin', 'save',
        'ribbon.hatch.pending.origin'),
    ]),
    panel('contextual_hatch_options', 'ribbon.panel.hatch_options', [
      ISLAND_ITEM,
      DRAWORDER_ITEM,
      Object.freeze({
        id: 'HATCHTOBACK',
        labelKey: 'draw.kind.hatchtoback',
        icon: 'draworder',
        command: 'HATCHTOBACK',
        hintKey: 'draw.kind.hatchtoback.hint',
      }),
      Object.freeze({
        id: 'HATCHEDITSEPARATE',
        labelKey: 'ribbon.hatch.edit.separate',
        icon: 'copy',
        command: 'HATCHEDIT SEPARATE',
        hintKey: 'ribbon.hatch.edit.separate.hint',
      }),
      Object.freeze({
        id: 'HATCHEDITASSOCIATE',
        labelKey: 'ribbon.hatch.edit.associate',
        icon: 'reference',
        command: 'HATCHEDIT ASSOCIATE',
        hintKey: 'ribbon.hatch.edit.associate.hint',
      }),
      Object.freeze({
        id: 'HATCHEDITDISASSOCIATE',
        labelKey: 'ribbon.hatch.edit.disassociate',
        icon: 'reference',
        command: 'HATCHEDIT DISASSOCIATE',
        hintKey: 'ribbon.hatch.edit.disassociate.hint',
      }),
      pendingItem('HATCHEDITANNOTATIVE', 'ribbon.hatch.create.annotative', 'text',
        'ribbon.hatch.pending.annotative'),
      Object.freeze({
        id: 'HATCHEDITGAP',
        labelKey: 'ribbon.hatch.create.gap_tolerance',
        icon: 'offset',
        action: HATCH_GAP_TOLERANCE_ACTION,
        hintKey: 'hatch_gap.hint',
      }),
      pendingItem('HATCHEDITMATCHPROP', 'ribbon.hatch.create.match_properties', 'matchprop',
        'ribbon.hatch.pending.match_properties'),
      pendingItem('HATCHEDITDRAWORDERBOUNDARY', 'ribbon.hatch.edit.draw_order_boundary', 'draworder',
        'ribbon.hatch.pending.edit_draw_order_boundary'),
    ]),
    panel('contextual_hatch_close', 'ribbon.panel.hatch_close', [
      pendingItem('HATCHEDITCLOSE', 'ribbon.hatch.edit.close', 'clearSelection',
        'ribbon.hatch.pending.edit_close', true),
    ]),
  ],
});

/** The contextual tab for `selection`, or `null` when it is not hatch-only. */
export function contextualHatchTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return hatchSelectionType(selection) === null ? null : CONTEXTUAL_HATCH_TAB;
}
