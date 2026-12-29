// The mechanical domain's ribbon.
//
// Mechanical design is **one** domain: part features, assembly and drawing are
// tabs on this band rather than separate switchable domains. The tab set is a
// **preliminary, fixed** subset: the part/assembly/drawing surfaces this kernel
// can actually reach, in workflow order — Features, Sketch, Assembly, Drawing,
// Markup, Layout, Evaluate, View, Options. Markup and Layout are **drawing
// context only** (they are registered for the full band and the drawing tab
// set, never for part/assembly); File is **not** a CommandManager tab: the
// domain keeps File on the menu bar (`menu.ts`) and the top quick-access paths,
// matching the reference structure. The fixture in
// `test/fixtures/mechanical-2024.json` is the contract for that subset.
//
// A tool is wired only when the kernel has it:
//
//   * the sketch/annotation/solid/edit commands this build really runs
//     (`LINE` … `EXTRUDE`, `REVOLVE`, `SWEEP`, `LOFT`, `THICKEN`, the seven
//     exact primitives, `CHAMFEREDGE`/`FILLETEDGE`/`SHELLBOX`, `MASSPROP`, the
//     typed view commands, `INSERTCOMPONENT`/`MATE`/`REPLACECOMPONENT`,
//     `MAKEDRAWING`/`DRAWBOM`, `DRAWVIEW` and the paper annotation commands)
//     keep their stable token and therefore pass the one shared admission;
//   * only one tool has no kernel operation left: `mechanical.new_part` (no
//     standalone part file; assembly components are block references). It is a
//     `RibbonPendingItem` with its own sentence, never a clickable fake button.
//
// No profile enables a command (ADR-0053 D5): a wired row is still disabled when
// the document or carrier cannot service it.
import type { RibbonItem, RibbonPanel, RibbonTab } from '../../ribbon/ribbon-model.ts';
import type { RibbonPendingItem } from '../../ribbon/ribbon-model.ts';
import { STANDARD_VIEWS } from '../../cad/view3d.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';
import { ASSEMBLY_COMPONENTS, ASSEMBLY_MATES, ASSEMBLY_MOVE, ASSEMBLY_RIBBON_TABS, ASSEMBLY_TAB, BASIC_ASSEMBLY_TOOLS, BASIC_DRAWING_TOOLS, BASIC_MODELING_TOOLS, DRAWING_ANNOTATE, DRAWING_BOM, DRAWING_RIBBON_TABS, DRAWING_TAB, DRAWING_VIEWS, EVALUATE_CHECK, EVALUATE_MASS, EVALUATE_MEASURE, EVALUATE_TAB, FEATURES_TAB, FEATURE_BASE, FEATURE_CUT, FEATURE_FILLET, FEATURE_PATTERN, FEATURE_PRIMITIVES, FEATURE_REFERENCE, LAYOUT_SHEET, LAYOUT_TAB, MARKUP_ANNOTATE, MARKUP_TAB, MECHANICAL_RIBBON_TABS, NO_ASSEMBLY, OPTIONS_APP, OPTIONS_INQUIRY, OPTIONS_REFERENCES, OPTIONS_TAB, PART_RIBBON_TABS, SKETCH_DRAW, SKETCH_MODIFY, SKETCH_RELATIONS, SKETCH_TAB, VIEW_DISPLAY, VIEW_STANDARD, VIEW_TAB, VIEW_WINDOW, constraintItem, panel, pending, standardViewItems, tab } from "./mechanical-document.ts";
import type { MechanicalDocumentKind } from "./mechanical-document.ts";

/**
 * The ordinary CommandManager tab set per mechanical document context.
 *
 * `part` leads with Features, `assembly` with Assembly and `drawing` with
 * Drawing plus the Markup and Layout tabs; Sketch, Evaluate, View and Options
 * stay shared. The host derives the context (`cad_status.documentKind`) from
 * the authoritative document; there is no standalone document-type switch in
 * this build. Chrome keeps the full nine-tab registered set for an absent or
 * unknown token (older hosts).
 */
export const MECHANICAL_RIBBON_TABS_BY_KIND: Readonly<
  Record<MechanicalDocumentKind, readonly RibbonTab[]>
> = Object.freeze({
  part: PART_RIBBON_TABS,
  assembly: ASSEMBLY_RIBBON_TABS,
  drawing: DRAWING_RIBBON_TABS,
});

const BASIC_MODELING_TAB = tab(
  'mechanical.basic_modeling_tools',
  'mechanical.tab.basic_modeling_tools',
  [BASIC_MODELING_TOOLS],
);
const BASIC_ASSEMBLY_TAB = tab(
  'mechanical.basic_assembly_tools',
  'mechanical.tab.basic_assembly_tools',
  [BASIC_ASSEMBLY_TOOLS],
);
const BASIC_DRAWING_TAB = tab(
  'mechanical.basic_drawing_tools',
  'mechanical.tab.basic_drawing_tools',
  [BASIC_DRAWING_TOOLS],
);

/**
 * The four CommandManager tabs of the Simplified Interface's default (`part`)
 * set.
 *
 * Basic Modeling Tools is first and has no accent, so the band opens on it by
 * its normal first-non-accent rule. The other three are the same registered
 * tab objects as the full CommandManager; switching the mode off therefore
 * restores the ordinary nine tabs unchanged. Hidden/order choices stay in
 * the shared `ribbon-display-store`: ids of tabs absent from the simplified
 * set are ignored, an unlisted Basic tab is appended in registration order,
 * and hiding works through the same helper.
 */
export const MECHANICAL_SIMPLIFIED_RIBBON_TABS: readonly RibbonTab[] = Object.freeze([
  BASIC_MODELING_TAB,
  FEATURES_TAB,
  SKETCH_TAB,
  EVALUATE_TAB,
]);

const SIMPLIFIED_ASSEMBLY_TABS: readonly RibbonTab[] = Object.freeze([
  BASIC_ASSEMBLY_TAB,
  ASSEMBLY_TAB,
  SKETCH_TAB,
  EVALUATE_TAB,
]);

const SIMPLIFIED_DRAWING_TABS: readonly RibbonTab[] = Object.freeze([
  BASIC_DRAWING_TAB,
  DRAWING_TAB,
  SKETCH_TAB,
  EVALUATE_TAB,
]);

/**
 * The Simplified Interface CommandManager tab set per mechanical document
 * context.
 *
 * `part` is the legacy four-tab set (Basic Modeling Tools, Features, Sketch,
 * Evaluate). `assembly` and `drawing` lead with their own Basic tools tab and
 * otherwise reuse the exact registered full tab objects, so a document-context
 * change only swaps the Basic tab and its relevant full tab. The host derives
 * the context (`cad_status.documentKind`) from the authoritative document; the
 * chrome falls back to `part` for an absent or unknown token.
 *
 * The drawing simplified set keeps its fixed four tabs (Basic Drawing Tools,
 * Drawing, Sketch, Evaluate); the drawing-context Markup and Layout tabs are
 * full-band tabs only and are intentionally absent here.
 */
export const MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND: Readonly<
  Record<MechanicalDocumentKind, readonly RibbonTab[]>
> = Object.freeze({
  part: MECHANICAL_SIMPLIFIED_RIBBON_TABS,
  assembly: SIMPLIFIED_ASSEMBLY_TABS,
  drawing: SIMPLIFIED_DRAWING_TABS,
});

/**
 * Normalize a host `cad_status.documentKind` token to a known mechanical
 * document context. Absent, `null`, unknown strings and non-strings all fall
 * back to `part` — never a guessed assembly/drawing context.
 */
export function mechanicalDocumentKind(value: unknown): MechanicalDocumentKind {
  return value === 'assembly' || value === 'drawing' ? value : 'part';
}
export { MECHANICAL_RIBBON_TABS } from "./mechanical-document.ts";
export type { MechanicalDocumentKind } from "./mechanical-document.ts";
