// The drafting profile's Hatch Creation contextual tab.
//
// The tab appears while a hatch capture is running. Its controls follow the six
// documented panels in order: `Boundaries`, `Pattern`, `Properties`, `Origin`,
// `Options`, `Close`. The boundary-set controls are the `Specify Boundary Set`
// sub-section of `Boundaries` (a subtitled subgroup of the same panel), not a
// separate panel. Real commands that have no documented row of their own (Add
// Boundaries) sit in an `Additional` subgroup at the end of their panel.
//
// Two kinds of row live in this model, and they are never mixed:
//
//   * **items** (`RibbonItem`) — the same shape every other ribbon panel uses.
//     A live item carries one dispatch token that travels through the one shared
//     admission/dispatch funnel; an unmodelled control stays a labelled, disabled
//     row with the shared short status (`ribbon.pending.unavailable`).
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
  RibbonItem, RibbonPanel, RibbonPendingItem, RibbonSubgroup, RibbonTab,
} from './ribbon-model.ts';
import { TOOL_PARAMETER_SPECS } from '../tools/tool-parameter-specs.ts';
import { hatchPickOptionCommand } from '../tools/hatch-pick-options.ts';

/** Stable id of the Hatch Creation tab; never part of `RIBBON_TABS`. */
export const HATCH_CREATION_TAB_ID = 'contextual-hatch-create';

/** The host tool keys whose capture opens the tab (`cad_status.tool.key`). */
export const HATCH_CREATION_TOOL_KEYS: readonly string[] = Object.freeze([
  // The zero-point pre-selection form, kept for a direct `BeginDraw(Hatch)`.
  'draw.hatch',
  // Bare HATCH's capture: pick internal point(s), Enter applies. This is the key
  // `cad_status.tool.key` really carries right after the HATCH selector, so it is
  // the one that opens the tab in the ordinary flow.
  'draw.hatchpick',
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

/** The shared short status every unmodelled official control carries. */
const UNAVAILABLE = 'ribbon.pending.unavailable';

function subgroup(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonSubgroup {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

function panel(
  id: string,
  titleKey: string,
  items: readonly RibbonItem[],
  controls: readonly HatchCreationControl[] = [],
  subgroups: readonly RibbonSubgroup[] = [],
): HatchCreationPanel {
  return Object.freeze({
    id,
    titleKey,
    items: Object.freeze([...items]),
    ...(subgroups.length > 0 ? { subgroups: Object.freeze([...subgroups]) } : {}),
    controls: Object.freeze([...controls]),
  });
}

// --- the Pattern palette ----------------------------------------------------
//
// The `Pattern` panel's palette row opens a pattern library dialog. The dialog
// itself is `components/HatchPatternPaletteDialog.tsx` (React); everything it
// lists is modelled here as pure data so the tabs, the rows and the write plan
// are testable without a window:
//
//   * the **implemented** patterns are not a second table — they are read off
//     the one control spec the host already projects (`TOOL_PARAMETER_SPECS
//     .hatchPattern`: the closed 1-based index set with its catalog names), so a
//     pattern the dialog lists is always a pattern the strip can pick and the
//     host can resolve;
//   * the four reference tabs (`ANSI`, `ISO`, `Other Predefined`, `Custom`) are
//     kept, but a tab whose patterns this build does not implement lists
//     **nothing** and carries its own honest empty sentence. No row, name or
//     thumbnail is ever invented for it;
//   * the write plan is the same single parameter channel the strip uses
//     (`cad_set_tool_parameter` through `shell.stepToolParameter`): the dialog
//     never dispatches a command of its own.

/**
 * The chrome-local action token the `Pattern` palette row carries.
 *
 * It is a shell action, not a router command: opening the palette dialog has no
 * document payload and no Rust command.
 *
 * Wiring contract (the chrome side, not this model): the token is routed to
 * `openHatchPatternPalette()` and `HatchPatternPaletteHost` is mounted once —
 * both exported by `components/HatchPatternPaletteDialog.tsx`. This module only
 * names the token, exactly as it names every other panel row; it never dispatches
 * and never opens a surface itself.
 */
export const HATCH_PATTERN_PALETTE_ACTION = 'hatchPatternPalette';

/** The four reference tabs of the pattern library, in reference order. */
export type HatchPaletteTabId = 'ansi' | 'iso' | 'other_predefined' | 'custom';

/** One tab of the library: its name plus what an empty tab says. */
export interface HatchPaletteTab {
  readonly id: HatchPaletteTabId;
  readonly labelKey: string;
  /**
   * The sentence a tab with nothing real to list shows.
   *
   * Every tab carries one — including `ANSI`, whose codes the host does
   * implement — so an empty list is always explained by the same field and can
   * never fall back to a blank panel.
   */
  readonly emptyKey: string;
}

export const HATCH_PALETTE_TABS: readonly HatchPaletteTab[] = Object.freeze([
  Object.freeze({
    id: 'ansi', labelKey: 'ribbon.hatch.palette.tab.ansi', emptyKey: 'ribbon.hatch.palette.empty.ansi',
  }),
  Object.freeze({
    id: 'iso', labelKey: 'ribbon.hatch.palette.tab.iso', emptyKey: 'ribbon.hatch.palette.empty.iso',
  }),
  Object.freeze({
    id: 'other_predefined',
    labelKey: 'ribbon.hatch.palette.tab.other_predefined',
    emptyKey: 'ribbon.hatch.palette.empty.other_predefined',
  }),
  Object.freeze({
    id: 'custom', labelKey: 'ribbon.hatch.palette.tab.custom', emptyKey: 'ribbon.hatch.palette.empty.custom',
  }),
]);

/**
 * Which tab each implemented pattern code belongs to.
 *
 * The domain's three transcribed patterns are all `ANSI` family rows, so every
 * code the host accepts today lands on the `ANSI` tab. A code **not** in this
 * table still appears in the library — on `other_predefined` — because a code
 * the host accepts is a real pattern and hiding it would be the dishonest
 * direction; the test suite pins the table against the spec's own code set, so
 * a new code fails the suite instead of silently changing tab.
 */
const HATCH_PALETTE_TAB_BY_CODE: Readonly<Record<number, HatchPaletteTabId>> = Object.freeze({
  1: 'ansi',
  2: 'ansi',
  3: 'ansi',
});

/** One pattern the host really implements, as the library lists it. */
export interface HatchPalettePattern {
  /** The 1-based index the parameter channel carries. */
  readonly index: number;
  /** The catalog key of its name, or `null` when the spec names no code. */
  readonly nameKey: string | null;
  readonly tab: HatchPaletteTabId;
}

/**
 * Every pattern the host implements, in the spec's own code order.
 *
 * Derived from `TOOL_PARAMETER_SPECS.hatchPattern` rather than restated: the
 * library and the tool-options strip therefore cannot drift apart, and a code
 * the spec stops offering disappears here too.
 */
export const HATCH_PALETTE_PATTERNS: readonly HatchPalettePattern[] = Object.freeze(
  (() => {
    const spec = TOOL_PARAMETER_SPECS.hatchPattern;
    if (spec.kind !== 'number' || !spec.choices) return Object.freeze([]) as readonly HatchPalettePattern[];
    const rows: HatchPalettePattern[] = [];
    for (const index of spec.choices) {
      rows.push(Object.freeze({
        index,
        nameKey: spec.choiceLabelKeys?.[index] ?? null,
        tab: HATCH_PALETTE_TAB_BY_CODE[index] ?? 'other_predefined',
      }));
    }
    return Object.freeze(rows);
  })(),
);

/** The code of a positive code parameter the active tool projects, or `null`. */
function projectedCode(
  key: string,
  tool: CadTool | null | undefined,
): number | null {
  const spec = TOOL_PARAMETER_SPECS[key];
  if (!spec || spec.kind !== 'number') return null;
  const raw = tool?.params?.[spec.statusKey];
  const projectable = spec.projectable ?? spec.offered;
  return typeof raw === 'number' && projectable(raw) ? raw : null;
}

/**
 * The pattern type codes the `hatchPattern` row applies under (an empty list when
 * the spec declares no scope).
 *
 * Read off the spec's own scope rule (`activeWhen`, the same predicate the
 * tool-options strip mutes the row with) instead of hard-coding `2`, so the
 * dialog's "this pick takes effect now / switches the fill kind" split follows
 * the host contract.
 */
function patternTypeCodes(): readonly number[] {
  const spec = TOOL_PARAMETER_SPECS.hatchPattern;
  const when = spec.kind === 'number' ? spec.activeWhen : undefined;
  return when?.values ?? Object.freeze([]);
}

/** One tab with the patterns it really has. */
export interface HatchPaletteTabState extends HatchPaletteTab {
  readonly patterns: readonly HatchPalettePattern[];
}

/** Everything the palette dialog reads from the active tool. */
export interface HatchPatternPaletteState {
  readonly tabs: readonly HatchPaletteTabState[];
  /**
   * Whether a pick can reach the host right now.
   *
   * The pattern rows are hatch **tool** parameters: the host projects and
   * accepts them while a hatch capture runs, so without one the dialog stays
   * readable but every pick is disabled rather than silently dropped.
   */
  readonly writable: boolean;
  /** The pattern the host reports, or `null` when it reports none. */
  readonly currentIndex: number | null;
  readonly currentTab: HatchPaletteTabId | null;
  readonly currentNameKey: string | null;
  /** The live pattern type code, or `null` when the tool does not project it. */
  readonly patternType: number | null;
  /** Whether the host would use the pattern index under the current type. */
  readonly patternActive: boolean;
}

/**
 * The palette state for the active tool.
 *
 * Host truth only: the tabs and rows are the modelled capability, while the
 * selection, the type code and the writability come from `cad_status.tool`.
 * A value the spec would not project yields `null` rather than a default, so the
 * dialog never shows a pattern name the host did not report.
 */
export function hatchPatternPaletteState(
  tool: CadTool | null | undefined,
): HatchPatternPaletteState {
  const index = projectedCode('hatchPattern', tool);
  const patternType = projectedCode('hatchPatternType', tool);
  const current = index === null
    ? null
    : HATCH_PALETTE_PATTERNS.find(entry => entry.index === index) ?? null;
  const tabs = HATCH_PALETTE_TABS.map(tab => Object.freeze({
    id: tab.id,
    labelKey: tab.labelKey,
    emptyKey: tab.emptyKey,
    patterns: Object.freeze(HATCH_PALETTE_PATTERNS.filter(entry => entry.tab === tab.id)),
  }));
  return Object.freeze({
    tabs: Object.freeze(tabs),
    writable: hatchCreationActive(tool),
    currentIndex: current?.index ?? null,
    currentTab: current?.tab ?? null,
    currentNameKey: current?.nameKey ?? null,
    patternType,
    patternActive: patternType !== null && patternTypeCodes().includes(patternType),
  });
}

/** One parameter write the dialog's OK performs. */
export interface HatchPaletteWrite {
  readonly parameter: string;
  readonly number: number;
}

/**
 * The writes OK performs for `index`, in the order they must travel.
 *
 * An index outside the implemented table writes **nothing**: the palette can only
 * name a pattern the host resolves, so an unknown code is a programming error and
 * never a silent no-op write. When the live fill kind is not one the pattern row
 * applies under, the plan first switches `hatchPatternType` to the scope code the
 * spec declares (predefined) and then writes the index, so a pick from the
 * library is effective instead of landing under a solid/gradient fill the host
 * would ignore. A type code the host does not project at all leaves the plan at
 * the index alone — the dialog does not invent a type it never saw.
 */
export function hatchPatternPaletteWrites(
  index: number,
  patternType: number | null,
): readonly HatchPaletteWrite[] {
  const pattern = HATCH_PALETTE_PATTERNS.find(entry => entry.index === index);
  if (!pattern) return Object.freeze([]);
  const scope = patternTypeCodes()[0];
  const writes: HatchPaletteWrite[] = [];
  if (typeof scope === 'number' && patternType !== null && !patternTypeCodes().includes(patternType)) {
    writes.push(Object.freeze({ parameter: 'hatchPatternType', number: scope }));
  }
  writes.push(Object.freeze({ parameter: 'hatchPattern', number: pattern.index }));
  return Object.freeze(writes);
}

/**
 * The `Pattern` panel's palette row: a live chrome-local dialog action.
 *
 * The row is the real entry into `components/HatchPatternPaletteDialog.tsx`; it
 * carries no router command because opening the library never touches the
 * document — the pick reaches the host afterwards on the one tool-parameter
 * channel (`shell.stepToolParameter`). See {@link HATCH_PATTERN_PALETTE_ACTION}
 * for the chrome-side wiring contract this row depends on.
 */
export const HATCH_PATTERN_PALETTE_ITEM: RibbonItem = Object.freeze({
  id: 'HATCHPATTERNPALETTE',
  labelKey: 'ribbon.hatch.create.pattern_palette',
  icon: 'hatch',
  action: HATCH_PATTERN_PALETTE_ACTION,
  hintKey: 'ribbon.hatch.create.pattern_palette.hint',
});

// --- the six panels, in documented order ------------------------------------

/** `Boundaries`: how the boundary is defined, with the boundary-set sub-section. */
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
    pendingItem('HATCHSELECTOBJECTS', 'ribbon.hatch.create.select_objects', 'select', UNAVAILABLE),
    Object.freeze({
      id: 'HATCHREMOVEBOUNDARIES',
      labelKey: 'ribbon.hatch.create.remove_boundaries',
      icon: 'erase',
      command: hatchPickOptionCommand('removeBoundaries'),
      hintKey: 'ribbon.hatch.create.remove_boundaries.hint',
    }),
    Object.freeze({
      id: 'HATCHGENERATEBOUNDARY',
      labelKey: 'ribbon.hatch.create.recreate',
      icon: 'hatch',
      command: 'HATCHGENERATEBOUNDARY',
      hintKey: 'ribbon.hatch.create.recreate.hint',
    }),
    pendingItem('HATCHDISPLAYBOUNDARY', 'ribbon.hatch.create.display_boundary_objects', 'eye', UNAVAILABLE),
    pendingItem('HATCHRETAINBOUNDARIES', 'ribbon.hatch.create.retain_boundaries', 'layers', UNAVAILABLE),
  ],
  [],
  [
    /** `Specify Boundary Set`: which objects the point pick analyses. */
    subgroup('contextual_hatch_create_boundary_set', 'ribbon.panel.hatch_boundary_set', [
      pendingItem('HATCHBOUNDARYSETVIEWPORT', 'ribbon.hatch.create.boundary_set_current_viewport', 'view',
        UNAVAILABLE),
      Object.freeze({
        id: 'HATCHBOUNDARYSETNEW',
        labelKey: 'ribbon.hatch.create.boundary_set_new',
        icon: 'select',
        command: hatchPickOptionCommand('boundarySet'),
        hintKey: 'ribbon.hatch.create.boundary_set_new.hint',
        large: true,
      }),
    ]),
    /** Additional: the real add-boundaries option with no documented row of its own. */
    subgroup('contextual_hatch_create_boundaries_extra', 'ribbon.subgroup.additional', [
      Object.freeze({
        id: 'HATCHADDBOUNDARIES',
        labelKey: 'ribbon.hatch.create.add_boundaries',
        icon: 'hatch',
        command: hatchPickOptionCommand('addBoundaries'),
        hintKey: 'ribbon.hatch.create.add_boundaries.hint',
      }),
    ]),
  ],
);

/** `Pattern`: the pattern preview and the terms that scope it. */
const PATTERN_PANEL = panel(
  'contextual_hatch_create_pattern',
  'ribbon.panel.hatch_pattern',
  [
    HATCH_PATTERN_PALETTE_ITEM,
    pendingItem('HATCHCUSTOMPATTERN', 'ribbon.hatch.create.custom_pattern', 'reference',
      UNAVAILABLE),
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
      UNAVAILABLE),
    pendingItem('HATCHCREATIONBACKGROUND', 'ribbon.hatch.create.background_color', 'color',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONTRANSPARENCY', 'ribbon.hatch.create.transparency', 'properties',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONPATTERNSCALE', 'ribbon.hatch.create.pattern_scale', 'scale',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONLAYER', 'ribbon.hatch.create.layer', 'layers',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONPAPERSPACE', 'ribbon.hatch.create.relative_paper_space', 'view',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONISOPENWIDTH', 'ribbon.hatch.create.iso_pen_width', 'line',
      UNAVAILABLE),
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
      'HATCHCREATIONANGLE',
      'ribbon.hatch.create.hatch_angle',
      'status.tool_parameter.hatch_angle.hint',
      'hatchAngle',
      'number',
    ),
    control(
      'HATCHCREATIONSPACING',
      'ribbon.hatch.create.hatch_spacing',
      'status.tool_parameter.hatch_spacing.hint',
      'hatchSpacing',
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
      UNAVAILABLE, true),
    pendingItem('HATCHCREATIONORIGINBOTTOMLEFT', 'ribbon.hatch.create.origin_bottom_left', 'rectang',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONORIGINBOTTOMRIGHT', 'ribbon.hatch.create.origin_bottom_right', 'rectang',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONORIGINTOPLEFT', 'ribbon.hatch.create.origin_top_left', 'rectang',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONORIGINTOPRIGHT', 'ribbon.hatch.create.origin_top_right', 'rectang',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONORIGINCENTER', 'ribbon.hatch.create.origin_center', 'rectang',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONUSECURRENTORIGIN', 'ribbon.hatch.create.use_current_origin', 'reference',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONSTOREORIGIN', 'ribbon.hatch.create.store_default_origin', 'save',
      UNAVAILABLE),
  ],
);

/** `Options`: island style, draw order and the flags a fill carries. */
const OPTIONS_PANEL = panel(
  'contextual_hatch_create_options',
  'ribbon.panel.hatch_options',
  [
    pendingItem('HATCHCREATIONASSOCIATIVE', 'ribbon.hatch.create.associative', 'reference',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONANNOTATIVE', 'ribbon.hatch.create.annotative', 'text',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONMATCHPROP', 'ribbon.hatch.create.match_properties', 'matchprop',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONGAP', 'ribbon.hatch.create.gap_tolerance', 'offset',
      UNAVAILABLE),
    pendingItem('HATCHCREATIONSEPARATE', 'ribbon.hatch.create.separate_hatches', 'copy',
      UNAVAILABLE),
    Object.freeze({
      id: 'HATCHTOBACK',
      labelKey: 'ribbon.hatch.create.send_to_back',
      icon: 'draworder',
      command: 'HATCHTOBACK',
      hintKey: 'ribbon.hatch.create.send_to_back.hint',
      large: true,
    }),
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

/** The tab's six panels in documented order. */
export const HATCH_CREATION_PANELS: readonly HatchCreationPanel[] = Object.freeze([
  BOUNDARIES_PANEL,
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
