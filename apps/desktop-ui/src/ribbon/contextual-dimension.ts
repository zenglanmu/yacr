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
//
// The **payload-free** option rows are live: `DIMTEDIT LEFT|RIGHT|CENTER|HOME`
// (justify the text along the dimension line, restore the derived position) and
// `DIMEDIT RESET|HOME` (drop the stored override, restore the derived position).
// Each one is admitted end to end — the shared funnel runs the local argument
// grammar (`commands/argument-command-predicates.ts`, which mirrors the host's
// `parse_dimtedit_argument`/`parse_dimedit_argument`), the selection gate
// requires a dimension to be selected, and the host then performs the edit.
// The rows that carry a **value** stay pending because this interface has no
// in-ribbon field for it: a position pair (`DIMTEDIT MOVE`), an angle
// (`DIMTEDIT ANGLE`, `DIMEDIT ROTATE`) and the override string
// (`DIMEDIT TEXT` — the command line is its channel). `DIMTEDIT OBLIQUE` /
// `DIMEDIT OBLIQUE` are additionally the host's named refusals (no glyph-level
// slant, no extension-line oblique is stored), so a live button would only
// promise an error.
import type { CadSelection } from '../cad/cad-status-types.ts';
import type { RibbonCommandItem, RibbonItem, RibbonTab } from './ribbon-model.ts';

/** Stable id of the dimension contextual tab; never part of `RIBBON_TABS`. */
export const CONTEXTUAL_DIMENSION_TAB_ID = 'contextual-dimension';

/** Host type names that open the dimension contextual tab. */
export const DIMENSION_SELECTION_TYPES = Object.freeze(['AcDbDimension']);

/**
 * The `DIMTEDIT` option list, in the host contract's order.
 *
 * `LEFT`/`RIGHT`/`CENTER`/`HOME` are live (payload-free options the shared
 * funnel admits and the host applies to the one selected dimension).
 * `MOVE`/`ANGLE` need a typed value this interface has no field for, and
 * `OBLIQUE` is the host's named `dimtedit.oblique_unsupported` refusal (no glyph
 * oblique is stored for any text in this build), so those three stay labelled,
 * disabled pending rows.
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
    command: 'DIMTEDIT LEFT',
  }),
  Object.freeze({
    id: 'DIMTEDIT RIGHT',
    labelKey: 'ribbon.dimension.text_right',
    icon: 'text',
    command: 'DIMTEDIT RIGHT',
  }),
  Object.freeze({
    id: 'DIMTEDIT CENTER',
    labelKey: 'ribbon.dimension.text_center',
    icon: 'text',
    command: 'DIMTEDIT CENTER',
  }),
  Object.freeze({
    id: 'DIMTEDIT HOME',
    labelKey: 'ribbon.dimension.text_home',
    icon: 'text',
    command: 'DIMTEDIT HOME',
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
 * `RESET` and `HOME` are live: both are payload-free and the shared funnel
 * admits them unchanged, so the host drops the stored override / restores the
 * derived text position. `TEXT` is a typed string (the command line is its
 * channel and really works), `ROTATE` carries a value this interface has no
 * field for, and `OBLIQUE` is additionally a named host refusal.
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
    command: 'DIMEDIT HOME',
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
