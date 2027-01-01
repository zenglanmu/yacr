// Split out of `contextual-hatch-create.ts` (piece 2) to keep both files within the 500-line gate.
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

/**
 * The chrome-local action token the Gap Tolerance rows carry.
 *
 * Like the palette row it is a shell action, not a router command: opening the
 * dialog has no document payload and no Rust command. The dialog writes
 * `SETVAR HPGAPTOL <value>` through the one command funnel on the field itself;
 * this module only names the token.
 */
export const HATCH_GAP_TOLERANCE_ACTION = 'hatchGapTolerance';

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
export { HATCH_PALETTE_TAB_BY_CODE, UNAVAILABLE, control, panel, patternTypeCodes, pendingItem, projectedCode, subgroup };
