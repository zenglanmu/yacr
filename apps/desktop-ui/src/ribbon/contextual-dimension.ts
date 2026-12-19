// The drafting profile's selection-time contextual ribbon tab for dimensions
// (the reference application's Dimension contextual tab).
//
// Like the Text/Hatch/Block contextual tabs this is presentation only: every
// item is a real command or shell action admitted through the shared funnel,
// and the tab is a frozen tail tab outside the permanent `RIBBON_TABS` order.
// Detection is host-truth only: a non-empty, single-unmixed `type` row naming
// `AcDbDimension`; anything else opens nothing.
//
// The two dimension-editing commands take a **typed option**, so their caret
// menus are the option lists the host contract declares
// (`crates/cad-app/src/command_id/dimension_edit.rs`):
//
//   * `DIMTEDIT` — `MOVE <x> <y>`, `LEFT`, `RIGHT`, `CENTER`, `HOME`,
//     `ANGLE <degrees>`, and `OBLIQUE <degrees>` as a named refusal. There is no
//     `ROTATE`/`RESET` spelling for it.
//   * `DIMEDIT` — `TEXT <override>`, `RESET`, `HOME`, `ROTATE <degrees>`, and
//     `OBLIQUE <degrees>` as a named refusal.
//   * `DIMOVERRIDE` — `<variable> <value>` only; the bare selector is the host's
//     own `dimoverride.payload` refusal that names the two arguments.
//
// A caret row is only offered as a **live** button when this chrome can really
// dispatch it; the rest are labelled, disabled pending rows whose sentence names
// what is missing, so no row is a dead button and none claims a capability the
// build does not have (the same rule `variants.ts` states for PEDIT/HATCHEDIT).
// Today exactly one option row is live — `DIMEDIT RESET`, which is
// payload-free (it drops the stored override) and admitted by the shared
// command funnel. The option rows that carry a value (a position pair, an angle,
// a text override) have no in-ribbon field in this build, and the parameter-free
// justification/position options (`DIMTEDIT LEFT|RIGHT|CENTER|HOME`,
// `DIMEDIT HOME`) are declared by the host but not yet admitted by this build's
// command-line argument grammar (`commands/argument-command-predicates.ts`), so
// a button for them would be refused before any IPC. They stay pending until
// that grammar mirrors the host option set; the sentence says so instead of
// promising a click that cannot run.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonCommandItem, RibbonItem, RibbonTab } from './ribbon-model.ts';

/** Stable id of the dimension contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_DIMENSION_TAB_ID = 'contextual-dimension';

/** Host type names that open the dimension contextual tab. */
export const DIMENSION_SELECTION_TYPES = Object.freeze(['AcDbDimension']);

/**
 * The `DIMTEDIT` option list, in the host contract's order.
 *
 * No row here is live today: `LEFT`/`RIGHT`/`CENTER`/`HOME` need the argument
 * grammar, `MOVE`/`ANGLE` need a typed value, and `OBLIQUE` is the host's named
 * `dimtedit.oblique_unsupported` refusal (no glyph oblique is stored for any
 * text in this build).
 */
export const DIMTEDIT_OPTION_ITEMS: readonly RibbonItem[] = Object.freeze([
  Object.freeze({
    id: 'DIMTEDIT MOVE',
    labelKey: 'ribbon.dimension.text_position',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.text_position',
  }),
  Object.freeze({
    id: 'DIMTEDIT LEFT',
    labelKey: 'ribbon.dimension.text_left',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.justify',
  }),
  Object.freeze({
    id: 'DIMTEDIT RIGHT',
    labelKey: 'ribbon.dimension.text_right',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.justify',
  }),
  Object.freeze({
    id: 'DIMTEDIT CENTER',
    labelKey: 'ribbon.dimension.text_center',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.justify',
  }),
  Object.freeze({
    id: 'DIMTEDIT HOME',
    labelKey: 'ribbon.dimension.text_home',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.text_home',
  }),
  Object.freeze({
    id: 'DIMTEDIT ANGLE',
    labelKey: 'ribbon.dimension.text_angle',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.text_angle',
  }),
  Object.freeze({
    id: 'DIMTEDIT OBLIQUE',
    labelKey: 'ribbon.dimension.text_oblique',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.text_oblique',
  }),
]);

/**
 * The `DIMEDIT` option list, in the host contract's order.
 *
 * `RESET` is the one live row: it is payload-free and the shared funnel admits
 * `DIMEDIT RESET` unchanged, so the host drops the stored override and the
 * formatted measurement renders again. `TEXT` is a typed string (the command
 * line is its channel and really works), `HOME` needs the argument grammar, and
 * `ROTATE`/`OBLIQUE` carry a value; `OBLIQUE` is additionally a named host
 * refusal.
 */
export const DIMEDIT_OPTION_ITEMS: readonly RibbonItem[] = Object.freeze([
  Object.freeze({
    id: 'DIMEDIT TEXT',
    labelKey: 'ribbon.dimension.override_text',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.override_text',
  }),
  Object.freeze({
    id: 'DIMEDIT RESET',
    labelKey: 'ribbon.dimension.reset_text',
    icon: 'text',
    command: 'DIMEDIT RESET',
  }),
  Object.freeze({
    id: 'DIMEDIT HOME',
    labelKey: 'ribbon.dimension.home_text',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.edit_home',
  }),
  Object.freeze({
    id: 'DIMEDIT ROTATE',
    labelKey: 'ribbon.dimension.rotate_text',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.rotate',
  }),
  Object.freeze({
    id: 'DIMEDIT OBLIQUE',
    labelKey: 'ribbon.dimension.oblique_text',
    icon: 'text',
    pendingKey: 'ribbon.dimension.pending.edit_oblique',
  }),
]);

/** The `DIMEDIT` head: the bare selector (the host names the typed form) plus its options. */
const DIMEDIT_ITEM: RibbonCommandItem = Object.freeze({
  id: 'DIMEDIT',
  labelKey: 'draw.kind.dimedit',
  icon: 'pencil',
  command: 'DIMEDIT',
  large: true,
  variants: DIMEDIT_OPTION_ITEMS,
});

/** The `DIMTEDIT` head: the bare selector plus the option list. */
const DIMTEDIT_ITEM: RibbonCommandItem = Object.freeze({
  id: 'DIMTEDIT',
  labelKey: 'draw.kind.dimtedit',
  icon: 'pencil',
  command: 'DIMTEDIT',
  variants: DIMTEDIT_OPTION_ITEMS,
});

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
        DIMEDIT_ITEM,
        DIMTEDIT_ITEM,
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

/** The dimension family named by the host selection's type row, or null. */
export function dimensionSelectionType(selection: CadSelection | null | undefined): string | null {
  if (!selection || selection.empty === true || !(selection.count > 0)) return null;
  const row = selection.rows.find(candidate => candidate.key === 'type');
  if (!row || row.mixed === true || typeof row.value !== 'string') return null;
  const value = row.value.trim().toLowerCase();
  if (!value) return null;
  return DIMENSION_SELECTION_TYPES.find(type => type.toLowerCase() === value) ?? null;
}

/** The contextual tab for `selection`, or `null` when it is not dimension-only. */
export function contextualDimensionTab(selection: CadSelection | null | undefined): RibbonTab | null {
  return dimensionSelectionType(selection) === null ? null : CONTEXTUAL_DIMENSION_TAB;
}
