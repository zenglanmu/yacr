// The drafting profile's Hatch Creation contextual tab.
//
// The reference application shows this tab while a hatch capture is running: the
// ribbon-band contextual slot replaces the Hatch and Gradient dialog. The
// reference help page groups the tab's controls into six panels (`Boundaries`,
// `Pattern`, `Properties`, `Origin`, `Options`, `Close`) and lists the boundary
// set as a sub-section of `Boundaries`; this build models the boundary set as its
// own seventh panel because it is a separate pick mode here, and keeps the
// reference order otherwise.
//
// Two kinds of row live in this model, and they are never mixed:
//
//   * **items** (`RibbonItem`) — the same shape every other ribbon panel uses.
//     A live item carries one dispatch token that travels through the one shared
//     admission/dispatch funnel; a reference control this build cannot run stays a
//     labelled, disabled row with its own refusal sentence (`pendingKey`).
//   * **controls** (`HatchCreationControl`) — the tab's property rows. Their value
//     is not a command: it is one of the ten `hatch*` tool parameters the host
//     already projects while HATCH/HATCHPOINT runs, written through the one
//     `cad_set_tool_parameter` channel (`shell.stepToolParameter` /
//     `toggleToolParameter`). They therefore carry a `parameter` key and no
//     dispatch token, and the panel they belong to says so; the existing
//     tool-options strip is the surface that renders them today.
//
// Nothing here is a fake button and nothing here fabricates a value: every
// `parameter` is a key `TOOL_PARAMETERS['draw.hatch']` really owns, every
// `command` is a name the router already admits, and every pending row names the
// missing capability instead of pretending the command exists.
import type { CadTool } from '../cad/cad-status.ts';
import type {
  RibbonItem, RibbonPanel, RibbonPendingItem, RibbonTab,
} from './ribbon-model.ts';

/** Stable id of the Hatch Creation tab; never part of `RIBBON_TABS`. */
export const HATCH_CREATION_TAB_ID = 'contextual-hatch-create';

/** The host tool keys whose capture opens the tab (`cad_status.tool.key`). */
export const HATCH_CREATION_TOOL_KEYS: readonly string[] = Object.freeze([
  'draw.hatch',
  'draw.hatchpoint',
]);

/** How a property row writes its value on the one parameter channel. */
export type HatchControlWrite = 'number' | 'flag';

/**
 * One property row of the tab: an existing tool parameter, named by the key the
 * wire carries.
 *
 * `labelKey`/`hintKey` are the same catalog words the tool-options strip uses
 * where the reference label matches; `choiceLabelKeys` gives a closed set the
 * names a numeric code stands for, exactly like the strip's own chooser.
 */
export interface HatchCreationControl {
  readonly id: string;
  readonly labelKey: string;
  readonly hintKey: string;
  readonly parameter: string;
  readonly write: HatchControlWrite;
  readonly choiceLabelKeys?: Readonly<Record<number, string>>;
}

/** One panel: the reference panel plus its real property rows. */
export interface HatchCreationPanel extends RibbonPanel {
  /** Parameter-backed rows rendered by the tool-options surface. */
  readonly controls: readonly HatchCreationControl[];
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

function control(
  id: string,
  labelKey: string,
  hintKey: string,
  parameter: string,
  write: HatchControlWrite,
  choiceLabelKeys?: Readonly<Record<number, string>>,
): HatchCreationControl {
  return Object.freeze({
    id,
    labelKey,
    hintKey,
    parameter,
    write,
    ...(choiceLabelKeys ? { choiceLabelKeys: Object.freeze(choiceLabelKeys) } : {}),
  });
}

function panel(
  id: string,
  titleKey: string,
  items: readonly RibbonItem[],
  controls: readonly HatchCreationControl[] = [],
): HatchCreationPanel {
  return Object.freeze({
    id,
    titleKey,
    items: Object.freeze([...items]),
    controls: Object.freeze([...controls]),
  });
}

// --- the seven panels, in reference order -----------------------------------

/** `Boundaries`: how the boundary is defined. */
const BOUNDARIES_PANEL = panel(
  'contextual_hatch_create_boundaries',
  'ribbon.panel.hatch_boundaries',
  [
    Object.freeze({
      id: 'HATCHPICKPOINTS',
      labelKey: 'ribbon.hatch.create.pick_points',
      icon: 'hatch',
      command: 'HATCHPOINT',
      hintKey: 'ribbon.hatch.create.pick_points.hint',
      large: true,
    }),
    pendingItem('HATCHSELECTOBJECTS', 'ribbon.hatch.create.select_objects', 'select',
      'ribbon.hatch.pending.select_objects'),
    pendingItem('HATCHREMOVEBOUNDARIES', 'ribbon.hatch.create.remove_boundaries', 'erase',
      'ribbon.hatch.pending.remove_boundaries'),
    Object.freeze({
      id: 'HATCHGENERATEBOUNDARY',
      labelKey: 'draw.kind.hatchgenerateboundary',
      icon: 'hatch',
      command: 'HATCHGENERATEBOUNDARY',
      hintKey: 'draw.kind.hatchgenerateboundary.hint',
    }),
    pendingItem('HATCHDISPLAYBOUNDARY', 'ribbon.hatch.create.display_boundary_objects', 'eye',
      'ribbon.hatch.pending.display_boundary_objects'),
    pendingItem('HATCHRETAINBOUNDARIES', 'ribbon.hatch.create.retain_boundaries', 'layers',
      'ribbon.hatch.pending.retain_boundaries'),
  ],
);

/** `Specify Boundary Set`: which objects the point pick analyses. */
const BOUNDARY_SET_PANEL = panel(
  'contextual_hatch_create_boundary_set',
  'ribbon.panel.hatch_boundary_set',
  [
    pendingItem('HATCHBOUNDARYSETVIEWPORT', 'ribbon.hatch.create.boundary_set_current_viewport', 'view',
      'ribbon.hatch.pending.boundary_set'),
    pendingItem('HATCHBOUNDARYSETNEW', 'ribbon.hatch.create.boundary_set_new', 'select',
      'ribbon.hatch.pending.boundary_set', true),
  ],
);

/** `Pattern`: the pattern preview and the terms that scope it. */
const PATTERN_PANEL = panel(
  'contextual_hatch_create_pattern',
  'ribbon.panel.hatch_pattern',
  [
    pendingItem('HATCHPATTERNPALETTE', 'ribbon.hatch.create.pattern_palette', 'hatch',
      'ribbon.hatch.pending.pattern_palette'),
    pendingItem('HATCHCUSTOMPATTERN', 'ribbon.hatch.create.custom_pattern', 'reference',
      'ribbon.hatch.pending.custom_pattern'),
  ],
  [
    control(
      'HATCHCREATIONPATTERN',
      'status.tool_parameter.hatch_pattern',
      'status.tool_parameter.hatch_pattern.hint',
      'hatchPattern',
      'number',
      {
        1: 'status.tool_parameter.hatch_pattern.ansi31',
        2: 'status.tool_parameter.hatch_pattern.ansi32',
        3: 'status.tool_parameter.hatch_pattern.ansi37',
      },
    ),
  ],
);

/** `Properties`: the fill kind and every value that scopes it. */
const PROPERTIES_PANEL = panel(
  'contextual_hatch_create_properties',
  'properties.panel',
  [
    pendingItem('HATCHCREATIONHATCHCOLOR', 'ribbon.hatch.create.hatch_color', 'color',
      'ribbon.hatch.pending.hatch_color'),
    pendingItem('HATCHCREATIONBACKGROUND', 'ribbon.hatch.create.background_color', 'color',
      'ribbon.hatch.pending.background_color'),
    pendingItem('HATCHCREATIONTRANSPARENCY', 'ribbon.hatch.create.transparency', 'properties',
      'ribbon.hatch.pending.transparency'),
    pendingItem('HATCHCREATIONLAYER', 'ribbon.hatch.create.layer', 'layers',
      'ribbon.hatch.pending.layer'),
    pendingItem('HATCHCREATIONPAPERSPACE', 'ribbon.hatch.create.relative_paper_space', 'view',
      'ribbon.hatch.pending.relative_paper_space'),
    pendingItem('HATCHCREATIONISOPENWIDTH', 'ribbon.hatch.create.iso_pen_width', 'line',
      'ribbon.hatch.pending.iso_pen_width'),
  ],
  [
    control(
      'HATCHCREATIONTYPE',
      'ribbon.hatch.create.hatch_type',
      'status.tool_parameter.hatch_pattern_type.hint',
      'hatchPatternType',
      'number',
      {
        0: 'ribbon.hatch.create.type_solid',
        1: 'ribbon.hatch.create.type_user_defined',
        2: 'ribbon.hatch.create.type_predefined',
        3: 'ribbon.hatch.create.type_gradient',
      },
    ),
    control(
      'HATCHCREATIONGRADIENTONE',
      'ribbon.hatch.create.gradient_color_1',
      'status.tool_parameter.hatch_gradient_color_a.hint',
      'hatchGradientColorA',
      'number',
    ),
    control(
      'HATCHCREATIONGRADIENTTWO',
      'ribbon.hatch.create.gradient_color_2',
      'status.tool_parameter.hatch_gradient_color_b.hint',
      'hatchGradientColorB',
      'number',
    ),
    control(
      'HATCHCREATIONGRADIENTKIND',
      'ribbon.hatch.create.gradient_pattern',
      'status.tool_parameter.hatch_gradient_kind.hint',
      'hatchGradientKind',
      'number',
      {
        0: 'status.tool_parameter.hatch_gradient_kind.linear',
        1: 'status.tool_parameter.hatch_gradient_kind.spherical',
      },
    ),
    control(
      'HATCHCREATIONGRADIENTANGLE',
      'status.tool_parameter.hatch_gradient_angle',
      'status.tool_parameter.hatch_gradient_angle.hint',
      'hatchGradientAngle',
      'number',
    ),
    control(
      'HATCHCREATIONANGLE',
      'status.tool_parameter.hatch_angle',
      'status.tool_parameter.hatch_angle.hint',
      'hatchAngle',
      'number',
    ),
    control(
      'HATCHCREATIONSPACING',
      'status.tool_parameter.hatch_spacing',
      'status.tool_parameter.hatch_spacing.hint',
      'hatchSpacing',
      'number',
    ),
    control(
      'HATCHCREATIONDOUBLE',
      'ribbon.hatch.create.double',
      'status.tool_parameter.hatch_double.hint',
      'hatchDouble',
      'flag',
    ),
  ],
);

/** `Origin`: where pattern generation starts. */
const ORIGIN_PANEL = panel(
  'contextual_hatch_create_origin',
  'ribbon.panel.hatch_origin',
  [
    pendingItem('HATCHCREATIONSETORIGIN', 'ribbon.hatch.create.set_origin', 'reference',
      'ribbon.hatch.pending.origin', true),
    pendingItem('HATCHCREATIONORIGINCORNER', 'ribbon.hatch.create.origin_corner', 'rectang',
      'ribbon.hatch.pending.origin'),
    pendingItem('HATCHCREATIONUSECURRENTORIGIN', 'ribbon.hatch.create.use_current_origin', 'reference',
      'ribbon.hatch.pending.origin'),
    pendingItem('HATCHCREATIONSTOREORIGIN', 'ribbon.hatch.create.store_default_origin', 'save',
      'ribbon.hatch.pending.origin'),
  ],
);

/** `Options`: island style, draw order and the flags a fill carries. */
const OPTIONS_PANEL = panel(
  'contextual_hatch_create_options',
  'ribbon.panel.hatch_options',
  [
    Object.freeze({
      id: 'HATCHTOBACK',
      labelKey: 'draw.kind.hatchtoback',
      icon: 'draworder',
      command: 'HATCHTOBACK',
      hintKey: 'draw.kind.hatchtoback.hint',
      large: true,
    }),
    pendingItem('HATCHCREATIONASSOCIATIVE', 'ribbon.hatch.create.associative', 'reference',
      'ribbon.hatch.pending.associative'),
    pendingItem('HATCHCREATIONANNOTATIVE', 'ribbon.hatch.create.annotative', 'text',
      'ribbon.hatch.pending.annotative'),
    pendingItem('HATCHCREATIONSEPARATE', 'ribbon.hatch.create.separate_hatches', 'copy',
      'ribbon.hatch.pending.separate_hatches'),
    pendingItem('HATCHCREATIONGAP', 'ribbon.hatch.create.gap_tolerance', 'offset',
      'ribbon.hatch.pending.gap_tolerance'),
    pendingItem('HATCHCREATIONMATCHPROP', 'ribbon.hatch.create.match_properties', 'matchprop',
      'ribbon.hatch.pending.match_properties'),
  ],
  [
    control(
      'HATCHCREATIONSTYLE',
      'ribbon.hatch.create.island_detection',
      'status.tool_parameter.hatch_style.hint',
      'hatchStyle',
      'number',
      {
        0: 'ribbon.hatch.create.island_normal',
        1: 'ribbon.hatch.create.island_outer',
        2: 'ribbon.hatch.create.island_ignore',
      },
    ),
  ],
);

/** `Close`: leave the capture and its tab. */
const CLOSE_PANEL = panel(
  'contextual_hatch_create_close',
  'ribbon.panel.hatch_close',
  [
    Object.freeze({
      id: 'HATCHCREATIONCLOSE',
      labelKey: 'ribbon.hatch.create.close',
      icon: 'clearSelection',
      command: 'CANCEL',
      hintKey: 'ribbon.hatch.create.close.hint',
      large: true,
    }),
  ],
);

/** The tab's panels in reference order (see the module header for the split). */
export const HATCH_CREATION_PANELS: readonly HatchCreationPanel[] = Object.freeze([
  BOUNDARIES_PANEL,
  BOUNDARY_SET_PANEL,
  PATTERN_PANEL,
  PROPERTIES_PANEL,
  ORIGIN_PANEL,
  OPTIONS_PANEL,
  CLOSE_PANEL,
]);

/** Every parameter-backed row of the tab, in panel order. */
export const HATCH_CREATION_CONTROLS: readonly HatchCreationControl[] = Object.freeze(
  HATCH_CREATION_PANELS.flatMap(entry => entry.controls),
);

/** The frozen Hatch Creation tab (items only; controls ride their panels). */
export const HATCH_CREATION_TAB: RibbonTab = Object.freeze({
  id: HATCH_CREATION_TAB_ID,
  labelKey: 'ribbon.contextual.hatch_create',
  contextual: true,
  panels: HATCH_CREATION_PANELS,
});

/**
 * Whether the active tool is one of the HATCH captures this tab belongs to.
 *
 * Host truth only: the tool key comes from `cad_status.tool.key`, the same key
 * `TOOL_PARAMETERS` uses, so a tool the host does not report never opens it.
 */
export function hatchCreationActive(tool: CadTool | null | undefined): boolean {
  return typeof tool?.key === 'string' && HATCH_CREATION_TOOL_KEYS.includes(tool.key);
}

/** The Hatch Creation tab for the active tool, or `null` when it is not HATCH. */
export function contextualHatchCreationTab(tool: CadTool | null | undefined): RibbonTab | null {
  return hatchCreationActive(tool) ? HATCH_CREATION_TAB : null;
}
