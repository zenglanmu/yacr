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

function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

function tab(id: string, labelKey: string, panels: readonly RibbonPanel[], icon?: string): RibbonTab {
  return Object.freeze({ id, labelKey, ...(icon ? { icon } : {}), panels: Object.freeze([...panels]) });
}

/** A mechanical tool this build cannot run; the row says so and is disabled. */
function pending(
  id: string,
  labelKey: string,
  icon: string,
  pendingKey: string,
  large = false,
): RibbonPendingItem {
  return {
    id,
    labelKey,
    icon,
    pendingKey,
    ...(large ? { large: true } : {}),
  };
}

/** The shared "no assembly model" sentence. */
const NO_ASSEMBLY = 'mechanical.pending.assembly';

/** The seven standard views, shared with the drafting band (same typed IPC). */
function standardViewItems(): readonly RibbonItem[] {
  return STANDARD_VIEWS.map(entry => ({ ...entry }));
}

// --- Sketch ---------------------------------------------------------------

const SKETCH_DRAW = panel('mechanical.sketch.draw', 'mechanical.panel.sketch_draw', [
  { id: 'mechanical.line', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE', large: true },
  { id: 'mechanical.rectang', labelKey: 'draw.kind.rectang', icon: 'rectang', command: 'RECTANG', large: true },
  { id: 'mechanical.circle', labelKey: 'draw.kind.circle', icon: 'circle', command: 'CIRCLE', large: true },
  { id: 'mechanical.arc', labelKey: 'draw.kind.arc', icon: 'arc', command: 'ARC' },
  { id: 'mechanical.polygon', labelKey: 'draw.kind.polygon', icon: 'polygon', command: 'POLYGON' },
  { id: 'mechanical.ellipse', labelKey: 'draw.kind.ellipse', icon: 'ellipse', command: 'ELLIPSE' },
  { id: 'mechanical.spline', labelKey: 'draw.kind.spline', icon: 'spline', command: 'SPLINE' },
  { id: 'mechanical.polyline', labelKey: 'draw.kind.polyline', icon: 'polyline', command: 'PLINE' },
  { id: 'mechanical.xline', labelKey: 'draw.kind.xline', icon: 'xline', command: 'XLINE' },
  { id: 'mechanical.slot', labelKey: 'draw.kind.slot', icon: 'rectang', action: SHELL_ACTIONS.slot },
]);

const SKETCH_MODIFY = panel('mechanical.sketch.modify', 'mechanical.panel.sketch_modify', [
  { id: 'mechanical.trim', labelKey: 'draw.kind.trim', icon: 'trim', command: 'TRIM' },
  { id: 'mechanical.extend', labelKey: 'draw.kind.extend', icon: 'extend', command: 'EXTEND' },
  { id: 'mechanical.offset', labelKey: 'draw.kind.offset', icon: 'offset', command: 'OFFSET' },
  { id: 'mechanical.mirror', labelKey: 'draw.kind.mirror', icon: 'mirror', command: 'MIRROR' },
  { id: 'mechanical.move', labelKey: 'draw.kind.move', icon: 'move', command: 'MOVE' },
  { id: 'mechanical.rotate', labelKey: 'draw.kind.rotate', icon: 'rotate', command: 'ROTATE' },
  { id: 'mechanical.scale', labelKey: 'draw.kind.scale', icon: 'scale', command: 'SCALE' },
  { id: 'mechanical.copy', labelKey: 'draw.kind.copy', icon: 'copy', command: 'COPY' },
  { id: 'mechanical.erase', labelKey: 'draw.kind.erase', icon: 'erase', command: 'ERASE' },
  { id: 'mechanical.sketch_mirror3d', labelKey: 'draw.kind.mirror3d', icon: 'mirror', action: SHELL_ACTIONS.transform3d },
  { id: 'mechanical.sketch_rotate3d', labelKey: 'draw.kind.rotate3d', icon: 'rotate', action: SHELL_ACTIONS.transform3d },
  { id: 'mechanical.construction', labelKey: 'draw.kind.construction', icon: 'line', command: 'CONSTRUCTION' },
  { id: 'mechanical.sketch_fillet', labelKey: 'draw.kind.sketchfillet', icon: 'fillet', action: SHELL_ACTIONS.sketchFillet },
  { id: 'mechanical.sketch_chamfer', labelKey: 'draw.kind.sketchchamfer', icon: 'chamfer', action: SHELL_ACTIONS.sketchChamfer },
]);

const constraintItem = (
  id: string,
  labelKey: string,
  icon: string,
  kind: string,
): RibbonItem => ({ id, labelKey, icon, command: `GEOMCONSTRAINT ${kind}` });

// The seven geometric relations and the length relation are separate small
// buttons so every kind is visible at once (the generic variant popover is
// clipped by the fixed band height). All eight dispatch the one
// `GEOMCONSTRAINT <kind>` command through the shared argument grammar; the
// `cad-constraint` solver owns the projection.
const SKETCH_RELATIONS = panel('mechanical.sketch.relations', 'mechanical.panel.sketch_relations', [
  // Smart Dimension: bare `DIMCONSTRAINT` pins the selected line at its current
  // length (the typed `DIMCONSTRAINT <length>` sets a new driving value).
  { id: 'mechanical.smart_dimension', labelKey: 'mechanical.item.smart_dimension', icon: 'dimlinear', command: 'DIMCONSTRAINT' },
  constraintItem('mechanical.constraint_coincident', 'constraint.kind.coincident', 'dot', 'COINCIDENT'),
  constraintItem('mechanical.constraint_horizontal', 'constraint.kind.horizontal', 'align', 'HORIZONTAL'),
  constraintItem('mechanical.constraint_vertical', 'constraint.kind.vertical', 'align', 'VERTICAL'),
  constraintItem('mechanical.constraint_parallel', 'constraint.kind.parallel', 'align', 'PARALLEL'),
  constraintItem('mechanical.constraint_perpendicular', 'constraint.kind.perpendicular', 'align', 'PERPENDICULAR'),
  constraintItem('mechanical.constraint_equal', 'constraint.kind.equal', 'scale', 'EQUAL'),
  constraintItem('mechanical.constraint_length', 'constraint.kind.length', 'dimlinear', 'LENGTH'),
  constraintItem('mechanical.pierce', 'mechanical.item.pierce', 'dot', 'PIERCE'),
]);

// --- Features -------------------------------------------------------------

const FEATURE_BASE = panel('mechanical.feature.base', 'mechanical.panel.feature_base', [
  { id: 'mechanical.extrude', labelKey: 'draw.kind.extrude', icon: 'pushPull', command: 'EXTRUDE', hintKey: 'draw.kind.extrude.hint', large: true },
  { id: 'mechanical.revolve', labelKey: 'draw.kind.revolve', icon: 'rotate', command: 'REVOLVE', hintKey: 'draw.kind.revolve.hint', large: true },
  { id: 'mechanical.sweep', labelKey: 'mechanical.item.sweep', icon: 'spline', command: 'SWEEP', hintKey: 'mechanical.item.sweep.hint' },
  { id: 'mechanical.loft', labelKey: 'mechanical.item.loft', icon: 'polyline', command: 'LOFT', hintKey: 'mechanical.item.loft.hint' },
  // The closed loft is the `LOFT CLOSED` argument form of the same shared-base
  // command (three or more sections, no end caps); no new command id.
  { id: 'mechanical.loft_closed', labelKey: 'mechanical.item.loft_closed', icon: 'polyline', command: 'LOFT CLOSED', hintKey: 'draw.kind.loft.hint' },
  { id: 'mechanical.thicken', labelKey: 'mechanical.item.thicken', icon: 'offset', command: 'THICKEN', hintKey: 'mechanical.item.thicken.hint' },
]);

// The seven exact-kernel 3D primitives. Each row is a real command token (its
// catalog label/icon and the shared argument grammar own the explicit-point
// input; there is no interactive prompt yet), so none of them is a pending row.
const FEATURE_PRIMITIVES = panel('mechanical.feature.primitives', 'mechanical.panel.feature_primitives', [
  { id: 'mechanical.box', labelKey: 'draw.kind.box', icon: 'rectang', command: 'BOX', hintKey: 'draw.kind.box.hint' },
  { id: 'mechanical.cone', labelKey: 'draw.kind.cone', icon: 'dot', command: 'CONE', hintKey: 'draw.kind.cone.hint' },
  { id: 'mechanical.cylinder', labelKey: 'draw.kind.cylinder', icon: 'dot', command: 'CYLINDER', hintKey: 'draw.kind.cylinder.hint' },
  { id: 'mechanical.sphere', labelKey: 'draw.kind.sphere', icon: 'circle', command: 'SPHERE', hintKey: 'draw.kind.sphere.hint' },
  { id: 'mechanical.torus', labelKey: 'draw.kind.torus', icon: 'circle', command: 'TORUS', hintKey: 'draw.kind.torus.hint' },
  { id: 'mechanical.wedge', labelKey: 'draw.kind.wedge', icon: 'dot', command: 'WEDGE', hintKey: 'draw.kind.wedge.hint' },
  { id: 'mechanical.pyramid', labelKey: 'draw.kind.pyramid', icon: 'dot', command: 'PYRAMID', hintKey: 'draw.kind.pyramid.hint' },
]);

const FEATURE_CUT = panel('mechanical.feature.cut', 'mechanical.panel.feature_cut', [
  { id: 'mechanical.subtract', labelKey: 'draw.kind.subtract', icon: 'dot', command: 'SUBTRACT', hintKey: 'draw.kind.subtract.hint', large: true },
  { id: 'mechanical.union', labelKey: 'draw.kind.union', icon: 'dot', command: 'UNION', hintKey: 'draw.kind.union.hint' },
  { id: 'mechanical.intersect', labelKey: 'draw.kind.intersect', icon: 'dot', command: 'INTERSECT', hintKey: 'draw.kind.intersect.hint' },
  { id: 'mechanical.presspull', labelKey: 'draw.kind.presspull', icon: 'move', command: 'PRESSPULL', hintKey: 'draw.kind.presspull.hint' },
  // The extruded cut row opens its tray panel, which dispatches the bare,
  // selection-based `EXTRUDECUT` command after the user confirms.
  { id: 'mechanical.extrude_cut', labelKey: 'mechanical.item.extrude_cut', icon: 'trim', action: SHELL_ACTIONS.extrudeCut, hintKey: 'draw.kind.extrudecut.hint', large: true },
  // The simple vertical hole: the tray panel owns the typed values and sends
  // `HOLE <x> <y> <diameter> <depth|THROUGH>`; this is not a Hole Wizard.
  { id: 'mechanical.hole', labelKey: 'draw.kind.hole', icon: 'circle', action: SHELL_ACTIONS.hole, hintKey: 'draw.kind.hole.hint' },
]);

const FEATURE_FILLET = panel('mechanical.feature.fillet', 'mechanical.panel.feature_fillet', [
  { id: 'mechanical.chamferedge', labelKey: 'draw.kind.chamferedge', icon: 'chamfer', command: 'CHAMFEREDGE', hintKey: 'draw.kind.chamferedge.hint', large: true },
  { id: 'mechanical.shell', labelKey: 'draw.kind.shell', icon: 'offset', command: 'SHELLBOX', hintKey: 'draw.kind.shell.hint', large: true },
  { id: 'mechanical.filletedge', labelKey: 'mechanical.item.filletedge', icon: 'fillet', command: 'FILLETEDGE', hintKey: 'draw.kind.filletedge.hint', large: true },
  // The weldment panel: the row opens the tray panel, which owns the typed
  // structural-member/end-cap/gusset/weld-bead/end-trim/profile values.
  { id: 'mechanical.weldment', labelKey: 'weldment.item.tab', icon: 'hatch', action: SHELL_ACTIONS.weldmentPanel },
]);

const FEATURE_PATTERN = panel('mechanical.feature.pattern', 'mechanical.panel.feature_pattern', [
  { id: 'mechanical.arrayrect', labelKey: 'draw.kind.arrayrect', icon: 'arrayrect', command: 'ARRAYRECT', large: true },
  { id: 'mechanical.arraypolar', labelKey: 'draw.kind.arraypolar', icon: 'arraypolar', command: 'ARRAYPOLAR' },
  // The Mirror feature: this build's real `MIRROR` reflects selected bodies (and
  // curves) across the vertical plane through the two picked axis points. The
  // separate pure-3D transforms are real typed commands now (`MIRROR3D <axis>`,
  // `ROTATE3D <axis> <deg>`), reached through the Sketch tab's panel rows.
  { id: 'mechanical.mirror3d', labelKey: 'mechanical.item.mirror3d', icon: 'mirror', command: 'MIRROR' },
]);

const FEATURE_REFERENCE = panel('mechanical.feature.reference', 'mechanical.panel.feature_reference', [
  { id: 'mechanical.datum_plane', labelKey: 'mechanical.item.datum_plane', icon: 'axes', command: 'DATUMPLANE', hintKey: 'mechanical.item.datum_plane.hint' },
  { id: 'mechanical.datum_axis', labelKey: 'mechanical.item.datum_axis', icon: 'axes', command: 'DATUMAXIS', hintKey: 'mechanical.item.datum_axis.hint' },
  { id: 'mechanical.hatch', labelKey: 'draw.kind.hatch', icon: 'hatch', command: 'HATCH' },
  // Feature-history writes: the rows open the Feature Ops panel, which owns the
  // order/new-order choice and dispatches `FEATUREDELETE`/`FEATUREREORDER`.
  { id: 'mechanical.feature_delete', labelKey: 'draw.kind.featuredelete', icon: 'erase', action: SHELL_ACTIONS.featureOps },
  { id: 'mechanical.feature_reorder', labelKey: 'draw.kind.featurereorder', icon: 'move', action: SHELL_ACTIONS.featureOps },
]);

// --- Assembly -------------------------------------------------------------

const ASSEMBLY_COMPONENTS = panel('mechanical.assembly.components', 'mechanical.panel.assembly_components', [
  { id: 'mechanical.insert_component', labelKey: 'assembly.item.insert_component', icon: 'copy', action: SHELL_ACTIONS.insertComponent, large: true },
  { id: 'mechanical.insert', labelKey: 'draw.kind.insertblock', icon: 'copy', command: 'INSERT' },
  { id: 'mechanical.block', labelKey: 'draw.kind.blockdefine', icon: 'copy', command: 'BLOCK' },
  { id: 'mechanical.replace_component', labelKey: 'draw.kind.replacecomponent', icon: 'copy', action: SHELL_ACTIONS.replaceComponent },
  { id: 'mechanical.component_pattern', labelKey: 'draw.kind.componentpattern', icon: 'arrayrect', action: SHELL_ACTIONS.componentPattern },
  { id: 'mechanical.mirror_component', labelKey: 'draw.kind.mirrorcomponent', icon: 'mirror', action: SHELL_ACTIONS.mirrorComponent },
  pending('mechanical.new_part', 'mechanical.item.new_part', 'new', NO_ASSEMBLY),
]);

const ASSEMBLY_MATES = panel('mechanical.assembly.mates', 'mechanical.panel.assembly_mates', [
  { id: 'mechanical.mate_coincident', labelKey: 'assembly.item.mate_coincident', icon: 'align', command: 'MATE COINCIDENT', large: true },
  { id: 'mechanical.mate_parallel', labelKey: 'assembly.item.mate_parallel', icon: 'align', command: 'MATE PARALLEL' },
  { id: 'mechanical.more_mates', labelKey: 'assembly.item.more_mates', icon: 'align', action: SHELL_ACTIONS.assemblyMates },
  { id: 'mechanical.interference', labelKey: 'mechanical.item.interference', icon: 'check', command: 'INTERFERENCECHECK', hintKey: 'mechanical.item.interference.hint' },
]);

const ASSEMBLY_MOVE = panel('mechanical.assembly.move', 'mechanical.panel.assembly_move', [
  { id: 'mechanical.assembly_move', labelKey: 'draw.kind.move', icon: 'move', command: 'MOVE' },
  { id: 'mechanical.assembly_rotate', labelKey: 'draw.kind.rotate', icon: 'rotate', command: 'ROTATE' },
  { id: 'mechanical.explode', labelKey: 'mechanical.item.explode', icon: 'explode', command: 'EXPLODEASSEMBLY', hintKey: 'mechanical.item.explode.hint' },
]);

// --- Drawing --------------------------------------------------------------

const DRAWING_VIEWS = panel('mechanical.drawing.views', 'mechanical.panel.drawing_views', [
  { id: 'mechanical.make_drawing', labelKey: 'drawing.item.make', icon: 'drawing', command: 'MAKEDRAWING', large: true },
  { id: 'mechanical.new_sheet', labelKey: 'drawing.item.new_sheet', icon: 'plus', command: 'NEWSHEET' },
  { id: 'mechanical.projected_view', labelKey: 'drawing.item.projected_view', icon: 'viewFront', command: 'DRAWVIEW FRONT' },
  { id: 'mechanical.projected_right', labelKey: 'drawing.item.view_right', icon: 'viewRight', command: 'DRAWVIEW RIGHT' },
  { id: 'mechanical.projected_left', labelKey: 'drawing.item.view_left', icon: 'viewLeft', command: 'DRAWVIEW LEFT' },
  { id: 'mechanical.projected_back', labelKey: 'drawing.item.view_back', icon: 'viewBack', command: 'DRAWVIEW BACK' },
  { id: 'mechanical.projected_bottom', labelKey: 'drawing.item.view_bottom', icon: 'viewBottom', command: 'DRAWVIEW BOTTOM' },
  { id: 'mechanical.projected_iso', labelKey: 'view.standard.isometric', icon: 'viewIsometric', command: 'DRAWVIEW ISO' },
  { id: 'mechanical.standard_3_view', labelKey: 'mechanical.item.standard_3_view', icon: 'viewTop', command: 'DRAWVIEW STANDARD', hintKey: 'mechanical.item.standard_3_view.hint' },
  // Section and Detail views open the existing Section/Detail tray panels:
  // the panels own the cut-line/boundary coordinates and the hatch/scale
  // options and dispatch the real `SECTIONVIEW`/`DETAILVIEW` lines, so these
  // rows carry a shell action instead of a value-less command.
  { id: 'mechanical.section_view', labelKey: 'draw.kind.sectionview', icon: 'cut', action: SHELL_ACTIONS.drawingSection },
  { id: 'mechanical.detail_view', labelKey: 'draw.kind.detailview', icon: 'zoomIn', action: SHELL_ACTIONS.drawingDetail },
  { id: 'mechanical.view_palette', labelKey: 'drawing.panel.view_palette', icon: 'drawing', action: SHELL_ACTIONS.viewPalette },
  { id: 'mechanical.vports', labelKey: 'draw.kind.vports', icon: 'rectang', command: 'VPORTS', hintKey: 'draw.kind.vports.hint' },
]);

const DRAWING_ANNOTATE = panel('mechanical.drawing.annotate', 'mechanical.panel.drawing_annotate', [
  { id: 'mechanical.dimlinear', labelKey: 'draw.kind.dimlinear', icon: 'dimlinear', command: 'DIMLINEAR', large: true },
  { id: 'mechanical.dimaligned', labelKey: 'draw.kind.dimaligned', icon: 'dimaligned', command: 'DIMALIGNED' },
  { id: 'mechanical.dimradius', labelKey: 'draw.kind.dimradius', icon: 'dimradius', command: 'DIMRADIUS' },
  { id: 'mechanical.text', labelKey: 'draw.kind.text', icon: 'text', command: 'TEXT' },
  { id: 'mechanical.mtext', labelKey: 'draw.kind.mtext', icon: 'mtext', command: 'MTEXT' },
  { id: 'mechanical.qleader', labelKey: 'draw.kind.qleader', icon: 'pencil', command: 'QLEADER' },
  { id: 'mechanical.drawing_smart_dimension', labelKey: 'drawing.item.smart_dimension', icon: 'dimlinear', command: 'DRAWSMARTDIM', hintKey: 'drawing.item.smart_dimension.hint' },
  { id: 'mechanical.model_items', labelKey: 'drawing.item.model_items', icon: 'list', command: 'DRAWMODELITEMS', hintKey: 'drawing.item.model_items.hint' },
  { id: 'mechanical.center_mark', labelKey: 'drawing.item.center_mark', icon: 'circle', command: 'CENTERMARK' },
  { id: 'mechanical.center_line', labelKey: 'drawing.item.center_line', icon: 'line', command: 'CENTERLINE' },
  // The paper note and symbol tools: the Note row opens the Note panel (which
  // owns the coordinates/text/border and dispatches `DRAWNOTE`); the Balloon
  // row and the five remaining symbol rows (datum feature, geometric
  // tolerance, surface finish, hole callout, weld symbol) open the Symbols
  // panel filtered to their own tool section (which owns the paper
  // coordinates/text/type and dispatches the real typed command). All reuse
  // the Markup rows' shell action tokens and catalog label/glyph; the weld
  // row keeps its existing catalog hint.
  { id: 'mechanical.drawing_note', labelKey: 'draw.kind.drawnote', icon: 'pencil', action: SHELL_ACTIONS.drawingNote },
  { id: 'mechanical.drawing_balloon', labelKey: 'draw.kind.balloon', icon: 'circle', action: SHELL_ACTIONS.drawingBalloon },
  { id: 'mechanical.drawing_balloon_stack', labelKey: 'draw.kind.balloonstack', icon: 'circle', action: SHELL_ACTIONS.drawingBalloonStack },
  { id: 'mechanical.drawing_datum_feature', labelKey: 'draw.kind.datumfeature', icon: 'axes', action: SHELL_ACTIONS.drawingDatumFeature },
  { id: 'mechanical.drawing_geom_tol', labelKey: 'draw.kind.geomtol', icon: 'check', action: SHELL_ACTIONS.drawingGeomTol },
  { id: 'mechanical.drawing_surface_finish', labelKey: 'draw.kind.surfacefinish', icon: 'check', action: SHELL_ACTIONS.drawingSurfaceFinish },
  { id: 'mechanical.drawing_hole_callout', labelKey: 'draw.kind.holecallout', icon: 'pencil', action: SHELL_ACTIONS.drawingHoleCallout },
  { id: 'mechanical.drawing_weld_symbol', labelKey: 'drawing.item.weld_symbol', icon: 'hatch', action: SHELL_ACTIONS.drawingWeldSymbol, hintKey: 'drawing.item.weld_symbol.hint' },
  // The paper symbols: the row opens the Symbols panel, which owns the paper
  // coordinates/text and dispatches `BALLOON`/`DATUMFEATURE`/`GEOMTOL`/
  // `SURFACEFINISH`/`HOLECALLOUT`/`WELDSYMBOL`/`BALLOONSTACK` and shows all seven tool sections.
  { id: 'mechanical.drawing_symbols', labelKey: 'drawing.panel.symbols', icon: 'check', action: SHELL_ACTIONS.drawingSymbols },
]);

const DRAWING_BOM = panel('mechanical.drawing.bom', 'drawing.panel.bom', [
  { id: 'mechanical.bom', labelKey: 'drawing.item.bom', icon: 'table', command: 'DRAWBOM', large: true },
  { id: 'mechanical.bom_rollup', labelKey: 'drawing.item.bom_rollup', icon: 'table', command: 'BOMROLLUP' },
  { id: 'mechanical.weld_symbol', labelKey: 'drawing.item.weld_symbol', icon: 'hatch', command: 'WELDSYMBOL', hintKey: 'drawing.item.weld_symbol.hint' },
  // Paper-table placements: the rows open the Drawing Tables panel, which owns
  // the x/y coordinates and dispatches `WELDCUTLIST`/`SHEETLIST`/`MATLIST`.
  { id: 'mechanical.weldcutlist', labelKey: 'draw.kind.weldcutlist', icon: 'table', action: SHELL_ACTIONS.drawingTables },
  { id: 'mechanical.sheetlist', labelKey: 'draw.kind.sheetlist', icon: 'table', action: SHELL_ACTIONS.drawingTables },
  { id: 'mechanical.matlist', labelKey: 'draw.kind.matlist', icon: 'table', action: SHELL_ACTIONS.drawingTables },
]);

// --- Markup (drawing context only) ---------------------------------------
//
// The official drawing band's Markup tab. Every row reuses an existing real
// paper-annotation command token or panel action and its catalog label/glyph
// (the symbols and smart-dimension rows reuse the exact
// Drawing-tab/command-catalog spellings); the revision-cloud rows reuse the
// shared-base `REVCLOUD` / `REVCLOUDPROPERTIES` commands and their existing
// catalog hints. The Note and Symbols rows open the tray panels that own the
// paper coordinates/text/border/alignment/padding/style for `DRAWNOTE` and the
// typed placement commands (`BALLOON`, `DATUMFEATURE`, `GEOMTOL`,
// `SURFACEFINISH`, `HOLECALLOUT`) plus `WELDSYMBOL`, so the buttons never fire
// a value-less command. The six individual symbol rows ask the Symbols panel
// to show only their own tool section; the general Symbols row shows all seven.
// No command id, schema or pending row is added.
const MARKUP_ANNOTATE = panel('mechanical.markup.panel', 'mechanical.panel.markup', [
  { id: 'mechanical.markup.symbols', labelKey: 'drawing.panel.symbols', icon: 'check', action: SHELL_ACTIONS.drawingSymbols },
  { id: 'mechanical.markup.revcloud', labelKey: 'draw.kind.revcloud', icon: 'polyline', command: 'REVCLOUD', hintKey: 'draw.kind.revcloud.hint' },
  { id: 'mechanical.markup.revcloud_properties', labelKey: 'draw.kind.revcloudproperties', icon: 'properties', command: 'REVCLOUDPROPERTIES', hintKey: 'draw.kind.revcloudproperties.hint' },
  { id: 'mechanical.markup.note', labelKey: 'draw.kind.drawnote', icon: 'pencil', action: SHELL_ACTIONS.drawingNote },
  { id: 'mechanical.markup.balloon', labelKey: 'draw.kind.balloon', icon: 'circle', action: SHELL_ACTIONS.drawingBalloon },
  { id: 'mechanical.markup.balloon_stack', labelKey: 'draw.kind.balloonstack', icon: 'circle', action: SHELL_ACTIONS.drawingBalloonStack },
  { id: 'mechanical.markup.datum_feature', labelKey: 'draw.kind.datumfeature', icon: 'axes', action: SHELL_ACTIONS.drawingDatumFeature },
  { id: 'mechanical.markup.geom_tol', labelKey: 'draw.kind.geomtol', icon: 'check', action: SHELL_ACTIONS.drawingGeomTol },
  { id: 'mechanical.markup.surface_finish', labelKey: 'draw.kind.surfacefinish', icon: 'check', action: SHELL_ACTIONS.drawingSurfaceFinish },
  { id: 'mechanical.markup.hole_callout', labelKey: 'draw.kind.holecallout', icon: 'pencil', action: SHELL_ACTIONS.drawingHoleCallout },
  { id: 'mechanical.markup.weld_symbol', labelKey: 'drawing.item.weld_symbol', icon: 'hatch', action: SHELL_ACTIONS.drawingWeldSymbol, hintKey: 'drawing.item.weld_symbol.hint' },
  { id: 'mechanical.markup.smart_dimension', labelKey: 'drawing.item.smart_dimension', icon: 'dimlinear', command: 'DRAWSMARTDIM', hintKey: 'drawing.item.smart_dimension.hint' },
  { id: 'mechanical.markup.model_items', labelKey: 'drawing.item.model_items', icon: 'list', command: 'DRAWMODELITEMS', hintKey: 'drawing.item.model_items.hint' },
  { id: 'mechanical.markup.center_mark', labelKey: 'drawing.item.center_mark', icon: 'circle', command: 'CENTERMARK' },
  { id: 'mechanical.markup.center_line', labelKey: 'drawing.item.center_line', icon: 'line', command: 'CENTERLINE' },
]);

// --- Layout (drawing context only) ---------------------------------------
//
// The official drawing band's Layout tab. Rows are real sheet/layout commands
// (`NEWSHEET`, the `LAYOUT LIST` selector form, `DRAWBOM`, `DRAWVIEW STANDARD`)
// plus the existing drawing-tables and view-palette panel actions; bare
// `SHEETFORMAT` has no payload-free form (the Sheets panel owns the format
// token) and is deliberately not a row.
const LAYOUT_SHEET = panel('mechanical.layout.panel', 'mechanical.panel.layout', [
  { id: 'mechanical.layout.new_sheet', labelKey: 'drawing.item.new_sheet', icon: 'plus', command: 'NEWSHEET', large: true },
  { id: 'mechanical.layout.layout_list', labelKey: 'draw.kind.layout', icon: 'drawing', command: 'LAYOUT LIST' },
  { id: 'mechanical.layout.bom', labelKey: 'drawing.item.bom', icon: 'table', command: 'DRAWBOM' },
  { id: 'mechanical.layout.standard_3_view', labelKey: 'mechanical.item.standard_3_view', icon: 'viewTop', command: 'DRAWVIEW STANDARD', hintKey: 'mechanical.item.standard_3_view.hint' },
  { id: 'mechanical.layout.drawing_tables', labelKey: 'drawing.panel.tables', icon: 'table', action: SHELL_ACTIONS.drawingTables },
  { id: 'mechanical.layout.view_palette', labelKey: 'drawing.panel.view_palette', icon: 'drawing', action: SHELL_ACTIONS.viewPalette },
]);

// --- Evaluate -------------------------------------------------------------

const EVALUATE_MASS = panel('mechanical.evaluate.mass', 'mechanical.panel.evaluate_mass', [
  { id: 'mechanical.massprop', labelKey: 'draw.kind.massprop', icon: 'properties', command: 'MASSPROP', hintKey: 'draw.kind.massprop.hint', large: true },
  { id: 'mechanical.section_props', labelKey: 'mechanical.item.section_props', icon: 'area', command: 'SECTIONPROPS', hintKey: 'mechanical.item.section_props.hint' },
]);

const EVALUATE_MEASURE = panel('mechanical.evaluate.measure', 'mechanical.panel.evaluate_measure', [
  { id: 'mechanical.dist', labelKey: 'measure.kind.distance', icon: 'distance', command: 'DIST' },
  { id: 'mechanical.area', labelKey: 'measure.kind.area', icon: 'area', command: 'AREA' },
  { id: 'mechanical.measuregeom', labelKey: 'measure.kind.measuregeom', icon: 'angle', command: 'MEASUREGEOM' },
]);

const EVALUATE_CHECK = panel('mechanical.evaluate.check', 'mechanical.panel.evaluate_check', [
  { id: 'mechanical.interference_check', labelKey: 'mechanical.item.interference', icon: 'check', command: 'INTERFERENCECHECK', hintKey: 'mechanical.item.interference.hint' },
  { id: 'mechanical.draft_check', labelKey: 'mechanical.item.draft_check', icon: 'check', command: 'DRAFTCHECK', hintKey: 'mechanical.item.draft_check.hint' },
]);

// --- View -----------------------------------------------------------------

const VIEW_DISPLAY = panel('mechanical.view.display', 'mechanical.panel.view_display', [
  { id: 'mechanical.visual_style', labelKey: 'draw.kind.vscurrent', icon: 'view', command: 'VSCURRENT', large: true },
  { id: 'mechanical.projection', labelKey: 'view.projection', icon: 'axes', command: 'PROJECTION' },
  { id: 'mechanical.grid_toggle', labelKey: 'overlay.grid', icon: 'grid', command: 'GRID' },
  { id: 'mechanical.clean_screen', labelKey: 'status.clean_screen', icon: 'cleanScreen', action: SHELL_ACTIONS.cleanScreen },
  { id: 'mechanical.material', labelKey: 'mechanical.item.material', icon: 'palette', command: 'MATERIALS' },
]);

const VIEW_STANDARD = panel('mechanical.view.standard', 'mechanical.panel.view_standard', standardViewItems());

const VIEW_WINDOW = panel('mechanical.view.window', 'mechanical.panel.view_window', [
  { id: 'mechanical.orbit', labelKey: 'view.orbit_label', icon: 'orbit', command: 'ORBIT', large: true },
  { id: 'mechanical.pan', labelKey: 'toolbar.pan', icon: 'pan', command: 'PAN' },
  { id: 'mechanical.zoomin', labelKey: 'toolbar.zoom_in', icon: 'zoomIn', command: 'ZOOMIN' },
  { id: 'mechanical.zoomout', labelKey: 'toolbar.zoom_out', icon: 'zoomOut', command: 'ZOOMOUT' },
  { id: 'mechanical.fit', labelKey: 'toolbar.zoom_extents', icon: 'fit', command: 'FIT' },
  { id: 'mechanical.viewback', labelKey: 'toolbar.zoom_previous', icon: 'zoomPrevious', command: 'VIEWBACK' },
  { id: 'mechanical.switch2d3d', labelKey: 'ribbon.command.view_switch2d3d', icon: 'view', command: 'SWITCH2D3D' },
  // The manager tray's visibility lives with the other window controls; the tray
  // header runs the same action.
  { id: 'mechanical.domain_tray', labelKey: 'domain.tray_toggle', icon: 'menu', action: SHELL_ACTIONS.domainTray },
]);

// --- Options --------------------------------------------------------------

const OPTIONS_APP = panel('mechanical.options.app', 'mechanical.panel.options_app', [
  { id: 'mechanical.parameters', labelKey: 'parameters.open', icon: 'properties', action: SHELL_ACTIONS.parameters, large: true },
  { id: 'mechanical.properties', labelKey: 'properties.panel', icon: 'properties', action: SHELL_ACTIONS.properties },
]);

const OPTIONS_REFERENCES = panel('mechanical.options.references', 'mechanical.panel.options_references', [
  { id: 'mechanical.layers', labelKey: 'layers.panel', icon: 'layers', command: 'LAYER' },
  { id: 'mechanical.dimstyle', labelKey: 'draw.kind.dimstyle', icon: 'dimlinear', command: 'DIMSTYLE' },
  { id: 'mechanical.appearance', labelKey: 'mechanical.item.appearance', icon: 'palette', command: 'MATERIALS' },
]);

const OPTIONS_INQUIRY = panel('mechanical.options.inquiry', 'mechanical.panel.options_inquiry', [
  { id: 'mechanical.status', labelKey: 'draw.kind.status', icon: 'report', command: 'STATUS' },
  { id: 'mechanical.purge', labelKey: 'draw.kind.purge', icon: 'trash', command: 'PURGE' },
]);

// --- Simplified CommandManager -------------------------------------------
//
// The reference Simplified Interface shows a "Basic Modeling Tools" first tab
// with six large buttons with text (Sketch, Line, Corner Rectangle, Circle,
// Polygon, Centerpoint Arc), followed by the ordinary Features, Sketch and
// Evaluate tabs. This build reuses the existing real commands and their
// existing catalog labels: `draw.kind.rectang` ("Rectangle") is the
// reference's Corner Rectangle, and `draw.kind.arc` ("Arc") is its
// Centerpoint Arc. No command, action or label key beyond the tab title is
// added.
const BASIC_MODELING_TOOLS = panel(
  'mechanical.basic_modeling_tools.panel',
  'mechanical.tab.basic_modeling_tools',
  [
    { id: 'mechanical.basic.sketch', labelKey: 'draw.kind.sketch', icon: 'spline', command: 'SKETCH', large: true },
    { id: 'mechanical.basic.line', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE', large: true },
    { id: 'mechanical.basic.rectang', labelKey: 'draw.kind.rectang', icon: 'rectang', command: 'RECTANG', large: true },
    { id: 'mechanical.basic.circle', labelKey: 'draw.kind.circle', icon: 'circle', command: 'CIRCLE', large: true },
    { id: 'mechanical.basic.polygon', labelKey: 'draw.kind.polygon', icon: 'polygon', command: 'POLYGON', large: true },
    { id: 'mechanical.basic.arc', labelKey: 'draw.kind.arc', icon: 'arc', command: 'ARC', large: true },
  ],
);

// The Simplified Interface also has Basic Assembly Tools and Basic Drawing
// Tools, shown while the authoritative document is in that mechanical context
// (`cad_status.documentKind`). Every row reuses an existing Assembly/Drawing
// tab row's real command or shell action, label key and glyph; the simplified
// ids are new so no row id is shared with the full tabs, and none is pending.
const BASIC_ASSEMBLY_TOOLS = panel(
  'mechanical.basic_assembly_tools.panel',
  'mechanical.tab.basic_assembly_tools',
  [
    { id: 'mechanical.basic.insert_component', labelKey: 'assembly.item.insert_component', icon: 'copy', action: SHELL_ACTIONS.insertComponent, large: true },
    { id: 'mechanical.basic.mate_coincident', labelKey: 'assembly.item.mate_coincident', icon: 'align', command: 'MATE COINCIDENT', large: true },
    { id: 'mechanical.basic.mate_parallel', labelKey: 'assembly.item.mate_parallel', icon: 'align', command: 'MATE PARALLEL', large: true },
    { id: 'mechanical.basic.assembly_mates', labelKey: 'assembly.item.more_mates', icon: 'align', action: SHELL_ACTIONS.assemblyMates, large: true },
    { id: 'mechanical.basic.component_pattern', labelKey: 'draw.kind.componentpattern', icon: 'arrayrect', action: SHELL_ACTIONS.componentPattern, large: true },
    { id: 'mechanical.basic.replace_component', labelKey: 'draw.kind.replacecomponent', icon: 'copy', action: SHELL_ACTIONS.replaceComponent, large: true },
  ],
);

const BASIC_DRAWING_TOOLS = panel(
  'mechanical.basic_drawing_tools.panel',
  'mechanical.tab.basic_drawing_tools',
  [
    { id: 'mechanical.basic.make_drawing', labelKey: 'drawing.item.make', icon: 'drawing', command: 'MAKEDRAWING', large: true },
    { id: 'mechanical.basic.projected_view', labelKey: 'drawing.item.projected_view', icon: 'viewFront', command: 'DRAWVIEW FRONT', large: true },
    { id: 'mechanical.basic.bom', labelKey: 'drawing.item.bom', icon: 'table', command: 'DRAWBOM', large: true },
    { id: 'mechanical.basic.drawing_smart_dimension', labelKey: 'drawing.item.smart_dimension', icon: 'dimlinear', command: 'DRAWSMARTDIM', hintKey: 'drawing.item.smart_dimension.hint', large: true },
    { id: 'mechanical.basic.view_palette', labelKey: 'drawing.panel.view_palette', icon: 'drawing', action: SHELL_ACTIONS.viewPalette, large: true },
    { id: 'mechanical.basic.drawing_tables', labelKey: 'draw.kind.weldcutlist', icon: 'table', action: SHELL_ACTIONS.drawingTables, large: true },
  ],
);

// The real tabs are named once so the simplified subset reuses the exact
// registered objects (same ids, labels and panels), never a copy.
const FEATURES_TAB = tab('mechanical.features', 'mechanical.tab.features', [FEATURE_BASE, FEATURE_PRIMITIVES, FEATURE_CUT, FEATURE_FILLET, FEATURE_PATTERN, FEATURE_REFERENCE], 'pushPull');
const SKETCH_TAB = tab('mechanical.sketch', 'mechanical.tab.sketch', [SKETCH_DRAW, SKETCH_MODIFY, SKETCH_RELATIONS], 'pencil');
const ASSEMBLY_TAB = tab('mechanical.assembly', 'mechanical.tab.assembly', [ASSEMBLY_COMPONENTS, ASSEMBLY_MATES, ASSEMBLY_MOVE], 'copy');
const DRAWING_TAB = tab('mechanical.drawing', 'mechanical.tab.drawing', [DRAWING_VIEWS, DRAWING_ANNOTATE, DRAWING_BOM], 'drawing');
const MARKUP_TAB = tab('mechanical.markup', 'mechanical.tab.markup', [MARKUP_ANNOTATE], 'pencil');
const LAYOUT_TAB = tab('mechanical.layout', 'mechanical.tab.layout', [LAYOUT_SHEET], 'layers');
const EVALUATE_TAB = tab('mechanical.evaluate', 'mechanical.tab.evaluate', [EVALUATE_MASS, EVALUATE_MEASURE, EVALUATE_CHECK], 'properties');
const VIEW_TAB = tab('mechanical.view', 'mechanical.tab.view', [VIEW_DISPLAY, VIEW_STANDARD, VIEW_WINDOW], 'view');
const OPTIONS_TAB = tab('mechanical.options', 'mechanical.tab.options', [OPTIONS_APP, OPTIONS_REFERENCES, OPTIONS_INQUIRY], 'settings');

/** The mechanical document contexts the CommandManager switches on. */
export type MechanicalDocumentKind = 'part' | 'assembly' | 'drawing';

/** The nine fixed CommandManager tabs, in workflow order (File is on the menu bar). */
export const MECHANICAL_RIBBON_TABS: readonly RibbonTab[] = Object.freeze([
  // A part opens on Features, not Sketch: the first working tab is the feature
  // history. The rest follows the part → assembly → drawing workflow.
  FEATURES_TAB,
  SKETCH_TAB,
  ASSEMBLY_TAB,
  DRAWING_TAB,
  MARKUP_TAB,
  LAYOUT_TAB,
  EVALUATE_TAB,
  VIEW_TAB,
  OPTIONS_TAB,
]);

// The ordinary CommandManager is document-context-sensitive too: the reference
// band updates its tab strip for the active document. Each set reuses the exact
// registered tab objects above (same ids, labels, panels and rows), so no
// command, label key or pending row is added. Markup and Layout belong to the
// drawing context only. The full nine-tab list stays the registration/Help
// Center source and the legacy-host fallback.
const PART_RIBBON_TABS: readonly RibbonTab[] = Object.freeze([
  FEATURES_TAB,
  SKETCH_TAB,
  EVALUATE_TAB,
  VIEW_TAB,
  OPTIONS_TAB,
]);

const ASSEMBLY_RIBBON_TABS: readonly RibbonTab[] = Object.freeze([
  ASSEMBLY_TAB,
  SKETCH_TAB,
  EVALUATE_TAB,
  VIEW_TAB,
  OPTIONS_TAB,
]);

const DRAWING_RIBBON_TABS: readonly RibbonTab[] = Object.freeze([
  DRAWING_TAB,
  MARKUP_TAB,
  LAYOUT_TAB,
  SKETCH_TAB,
  EVALUATE_TAB,
  VIEW_TAB,
  OPTIONS_TAB,
]);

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
