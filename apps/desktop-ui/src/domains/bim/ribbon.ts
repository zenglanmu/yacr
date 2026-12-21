// BIM-domain ribbon model (Revit-derived structure).
//
// This is the **structure** of the reference application's ribbon — the tab and
// panel order — transcribed into plain data. It is not a screenshot copy: every
// glyph is our own line icon, every label is our own catalog string, and the
// reference product's assets are never shipped.
//
// A tool is wired only when the kernel actually has it:
//
//   * the architecture elements this build really has are live: `WALL` (one
//     selected LINE + default or typed thickness/height, an exact solid body),
//     `DOOR`/`WINDOW` (a hosted opening cut into the selected wall + a tagged
//     leaf), `OPENING` (a leaf-less rectangular hosted opening cut into the
//     selected wall, floor or roof + a closed boundary marker), `FLOOR`/`ROOF` (the selected
//     profile extruded into a slab),
//     `LEVEL`/`GRIDLINE` (named datums), `ROOM` (selected closed boundary with
//     an area label), `ELEVATION` (a named view), `CEILING`/`STAIR`/`RAMP`/
//     `FOOTING` (exact solids), `BIMAREA`/`BIMSPACE` (named area/space labels)
//     and the `DUCT`/`PIPE`/`CABLETRAY`/`CONDUIT` MEP runs. Structural framing
//     (`BEAM`/`BRACE`/`COLUMN`) is live as exact solids; the Schedules panel is
//     a real read-only `cad_bim_query` grouping and
//     `BIMEXPORT <path.csv>` exports the document's BIM rows as CSV;
//   * railings, non-rectangular/freestanding and anchored openings, color schemes, trusses/foundations, rebar/cover,
//     connections, MEP fittings/equipment/zones/system checks, links and family
//     loading, tags/legends/symbols, massing/site, worksharing/coordination,
//     callouts/view duplication, phasing and add-in manifests still have **no
//     kernel operation** and stay `RibbonPendingItem`s in their reference
//     position, disabled, naming the missing capability instead of pretending
//     to run;
//   * generic commands that do exist (`MOVE`, `EXTRUDE`, `DIST`, `XATTACH`,
//     `PDFIMPORT`, `PURGE`, `AUDIT`, `PARAMETERS`, the BIM browse panel, ...)
//     keep their stable token and therefore pass the one shared admission.
//
// No profile enables a command (ADR-0053 D5): a wired row is still disabled when
// the document/carrier cannot service it.
import type { RibbonItem, RibbonPanel, RibbonTab } from '../../ribbon/ribbon-model.ts';
import type { RibbonPendingItem } from '../../ribbon/ribbon-model.ts';
import { BIM_ACTION } from '../../ribbon/bim-panel.ts';
import { DOMAIN_PANEL } from '../../ribbon/domain-entry.ts';
import { FILE_PANEL, FILE_UTILITIES_PANEL } from '../../ribbon/panel-items.ts';
import { SHELL_ACTIONS } from '../../ribbon/actions.ts';

function panel(id: string, titleKey: string, items: readonly RibbonItem[]): RibbonPanel {
  return Object.freeze({ id, titleKey, items: Object.freeze([...items]) });
}

function tab(id: string, labelKey: string, panels: readonly RibbonPanel[]): RibbonTab {
  return Object.freeze({ id, labelKey, panels: Object.freeze([...panels]) });
}

/** A Revit tool this build cannot run; the row says so and is disabled. */
function pending(
  id: string,
  labelKey: string,
  icon: string,
  large = false,
  pendingKey = 'bim.pending.kernel',
): RibbonPendingItem {
  return {
    id,
    labelKey,
    icon,
    pendingKey,
    ...(large ? { large: true } : {}),
  };
}

// --- Architecture ---------------------------------------------------------

// `WALL` runs on the pre-selection path: one selected LINE is the baseline and
// the declared default thickness/height are used; `WALL <x1> <y1> <x2> <y2>
// <thickness> <height> [name]` is the exact form. `DOOR`/`WINDOW` cut a hosted
// opening into the **selected wall body** (the typed forms set offset/size/
// sill). `OPENING` is rectangle-only, leaf-less and marks the cut with a closed
// boundary: on a wall with `OPENING <offset> <width> <height> <sill>`, on a
// floor/roof with `OPENING FLOOR|ROOF <x> <y> <width> <depth>`; the bare form
// picks the selected host's defaults. Shaped/arched/elliptical/custom profiles,
// non-rectangular slab hosts and freestanding/anchored openings are not modelled.
const BUILD = panel('bim.build', 'bim.panel.build', [
  { id: 'bim.wall', labelKey: 'bim.item.wall', icon: 'rectang', command: 'WALL', large: true },
  { id: 'bim.door', labelKey: 'bim.item.door', icon: 'copy', command: 'DOOR', large: true },
  { id: 'bim.window', labelKey: 'bim.item.window', icon: 'rectang', command: 'WINDOW', large: true },
]);

const CIRCULATION = panel('bim.circulation', 'bim.panel.circulation', [
  { id: 'bim.stair', labelKey: 'bim.item.stair', icon: 'arrayrect', command: 'STAIR', large: true },
  { id: 'bim.ramp', labelKey: 'bim.item.ramp', icon: 'align', command: 'RAMP' },
  pending('bim.railing', 'bim.item.railing', 'line'),
]);

// `FLOOR`/`ROOF` extrude the selected closed profile into an exact slab.
const MODEL = panel('bim.model', 'bim.panel.model', [
  // The wall baseline is a model line; keeping it in this panel lets a plan
  // view be authored without switching to the annotate tab first.
  { id: 'bim.model_line', labelKey: 'bim.item.model_line', icon: 'line', command: 'LINE', large: true },
  { id: 'bim.floor', labelKey: 'bim.item.floor', icon: 'drawing', command: 'FLOOR', large: true },
  { id: 'bim.ceiling', labelKey: 'bim.item.ceiling', icon: 'grid', command: 'CEILING' },
  { id: 'bim.roof', labelKey: 'bim.item.roof', icon: 'home', command: 'ROOF' },
  { id: 'bim.opening', labelKey: 'bim.item.opening', hintKey: 'bim.item.opening.hint', icon: 'rectang', command: 'OPENING' },
]);

// `ROOM` binds the selected closed boundary as a named room (area label +
// BIM identity); the bare form auto-names the row.
const ROOMS = panel('bim.rooms', 'bim.panel.rooms', [
  { id: 'bim.room', labelKey: 'bim.item.room', icon: 'area', command: 'ROOM', large: true },
  { id: 'bim.area', labelKey: 'bim.item.area', icon: 'area', command: 'BIMAREA' },
  pending('bim.color_scheme', 'bim.item.color_scheme', 'palette'),
]);

// Levels/grids are real datum commands: `LEVEL` places a named horizontal datum
// at the session `ELEV` (typed form takes the elevation), `GRIDLINE` reads one
// selected LINE as the grid axis, and `DATUMPLANE` is the existing named
// reference plane.
const DATUM = panel('bim.datum', 'bim.panel.datum', [
  { id: 'bim.level', labelKey: 'bim.item.level', icon: 'viewTop', command: 'LEVEL', large: true },
  { id: 'bim.grid', labelKey: 'bim.item.grid', icon: 'grid', command: 'GRIDLINE', large: true },
  { id: 'bim.reference_plane', labelKey: 'bim.item.reference_plane', icon: 'axes', command: 'DATUMPLANE' },
]);

// Revit's Architecture tab opens with a Select panel: the idle Select tool plus
// the real selection commands this build has. It is a permanent panel, not a
// fake copy of the contextual tab (that one appears only with a selection).
const SELECT = panel('bim.select', 'bim.panel.select', [
  { id: 'bim.select_tool', labelKey: 'concept.tool.select', icon: 'select', action: SHELL_ACTIONS.select, large: true },
  { id: 'bim.select_properties', labelKey: 'properties.panel', icon: 'properties', action: SHELL_ACTIONS.properties, large: true },
  { id: 'bim.select_similar', labelKey: 'draw.kind.selectsimilar', icon: 'selectAll', command: 'SELECTSIMILAR' },
  { id: 'bim.qselect', labelKey: 'draw.kind.qselect', icon: 'filter', command: 'QSELECT' },
]);

// Revit's contextual "Modify" tab is a selection-time surface (see
// `contextual.ts`), but every discipline tab also carries a permanent "Modify"
// panel with the real generic edit run. These are the kernel's own commands, not
// a claim that BIM joins are modelled.
function modifyPanel(): RibbonPanel {
  return panel('bim.modify', 'bim.panel.modify', [
    { id: 'bim.move', labelKey: 'draw.kind.move', icon: 'move', command: 'MOVE' },
    { id: 'bim.copy', labelKey: 'draw.kind.copy', icon: 'copy', command: 'COPY' },
    { id: 'bim.rotate', labelKey: 'draw.kind.rotate', icon: 'rotate', command: 'ROTATE' },
    { id: 'bim.mirror', labelKey: 'draw.kind.mirror', icon: 'mirror', command: 'MIRROR' },
    { id: 'bim.arrayrect', labelKey: 'draw.kind.arrayrect', icon: 'arrayrect', command: 'ARRAYRECT' },
    { id: 'bim.align', labelKey: 'draw.kind.align', icon: 'align', command: 'ALIGN' },
    { id: 'bim.trim', labelKey: 'draw.kind.trim', icon: 'trim', command: 'TRIM' },
    { id: 'bim.offset', labelKey: 'draw.kind.offset', icon: 'offset', command: 'OFFSET' },
    { id: 'bim.erase', labelKey: 'draw.kind.erase', icon: 'erase', command: 'ERASE' },
    { id: 'bim.matchprop', labelKey: 'draw.kind.matchprop', icon: 'matchprop', command: 'MATCHPROP' },
  ]);
}

// --- Structure ------------------------------------------------------------

// `BEAM`/`BRACE` sweep one selected LINE with a rectangular section;
// `COLUMN` extrudes the selected closed profile up. All three are exact solids
// with BIM identity, so they run on every carrier that injected a modeler and
// refuse by name where it is absent.
const FRAMING = panel('bim.framing', 'bim.panel.framing', [
  { id: 'bim.beam', labelKey: 'bim.item.beam', icon: 'line', command: 'BEAM', large: true },
  { id: 'bim.brace', labelKey: 'bim.item.brace', icon: 'align', command: 'BRACE', large: true },
  { id: 'bim.column', labelKey: 'bim.item.column', icon: 'axes', command: 'COLUMN', large: true },
  pending('bim.truss', 'bim.item.truss', 'polyline'),
]);

const FOUNDATION = panel('bim.foundation', 'bim.panel.foundation', [
  { id: 'bim.isolated_foundation', labelKey: 'bim.item.isolated_foundation', icon: 'rectang', command: 'FOOTING' },
  pending('bim.wall_foundation', 'bim.item.wall_foundation', 'polyline'),
  pending('bim.pile_foundation', 'bim.item.pile_foundation', 'dot'),
]);

const REINFORCEMENT = panel('bim.reinforcement', 'bim.panel.reinforcement', [
  pending('bim.rebar', 'bim.item.rebar', 'line', true),
  pending('bim.rebar_set', 'bim.item.rebar_set', 'arrayrect'),
  pending('bim.cover', 'bim.item.cover', 'offset'),
]);

const CONNECTIONS = panel('bim.connections', 'bim.panel.connections', [
  pending('bim.connection', 'bim.item.connection', 'dot', true),
  pending('bim.modify_connection', 'bim.item.modify_connection', 'settings'),
]);

// --- Steel ----------------------------------------------------------------
//
// Revit 2024+ ships a dedicated Steel tab. This build has no steel connection or
// fabrication kernel, so every row is an explicit pending item under its own
// sentence instead of a dead live button.
const STEEL_CONNECTIONS = panel('bim.steel_connections', 'bim.panel.connections', [
  pending('bim.structural_connection', 'bim.item.structural_connection', 'dot', true, 'bim.pending.steel'),
  pending('bim.steel_automation', 'bim.item.steel_automation', 'settings', false, 'bim.pending.steel'),
]);

const FABRICATION = panel('bim.fabrication', 'bim.panel.fabrication', [
  pending('bim.plate', 'bim.item.plate', 'rectang', true, 'bim.pending.steel'),
  pending('bim.bolts', 'bim.item.bolts', 'dot', false, 'bim.pending.steel'),
  pending('bim.welds', 'bim.item.welds', 'line', false, 'bim.pending.steel'),
]);

const MODIFIERS = panel('bim.modifiers', 'bim.panel.modifiers', [
  pending('bim.corner_cut', 'bim.item.corner_cut', 'trim', false, 'bim.pending.steel'),
  pending('bim.cope', 'bim.item.cope', 'offset', false, 'bim.pending.steel'),
  pending('bim.shorten', 'bim.item.shorten', 'stretch', false, 'bim.pending.steel'),
]);

const PARAMETRIC_CUTS = panel('bim.parametric_cuts', 'bim.panel.parametric_cuts', [
  pending('bim.miter', 'bim.item.miter', 'trim', true, 'bim.pending.steel'),
]);

const WORK_PLANE = panel('bim.work_plane', 'bim.panel.work_plane', [
  pending('bim.work_plane_set', 'bim.item.work_plane_set', 'axes', true, 'bim.pending.steel'),
  pending('bim.work_plane_show', 'bim.item.work_plane_show', 'eye', false, 'bim.pending.steel'),
]);

// --- Precast --------------------------------------------------------------
//
// Revit's Precast tab follows Steel. No precast kernel exists here, so the tab
// keeps the reference position with pending rows.
const PRECAST_MODEL = panel('bim.precast_model', 'bim.panel.model', [
  pending('bim.precast_element', 'bim.item.precast_element', 'rectang', true, 'bim.pending.precast'),
]);

const PRECAST_REINFORCEMENT = panel('bim.precast_reinforcement', 'bim.panel.reinforcement', [
  pending('bim.precast_rebar', 'bim.item.precast_rebar', 'line', true, 'bim.pending.precast'),
]);

const PRECAST_CONNECTIONS = panel('bim.precast_connections', 'bim.panel.connections', [
  pending('bim.precast_connection', 'bim.item.connection', 'dot', true, 'bim.pending.precast'),
]);

const SEGMENTATION = panel('bim.segmentation', 'bim.panel.segmentation', [
  pending('bim.segmentation', 'bim.item.segmentation', 'grid', true, 'bim.pending.precast'),
]);

// --- Systems (MEP) --------------------------------------------------------
//
// Revit's Systems tab is the MEP discipline: mechanical, plumbing and
// electrical. The straight runs (`DUCT`, `PIPE`, `CABLETRAY`, `CONDUIT`) are
// live exact solids; fittings, equipment, zones and system checks stay explicit
// pending items under their own sentence instead of dead live buttons.

const MECHANICAL = panel('bim.mechanical', 'bim.panel.mechanical', [
  { id: 'bim.duct', labelKey: 'bim.item.duct', icon: 'polyline', command: 'DUCT', large: true },
  pending('bim.duct_fitting', 'bim.item.duct_fitting', 'offset', false, 'bim.pending.mep'),
  pending('bim.mechanical_equipment', 'bim.item.mechanical_equipment', 'rectang', false, 'bim.pending.mep'),
  pending('bim.hvac_zone', 'bim.item.hvac_zone', 'area', false, 'bim.pending.mep'),
]);

const PLUMBING = panel('bim.plumbing', 'bim.panel.plumbing', [
  { id: 'bim.pipe', labelKey: 'bim.item.pipe', icon: 'line', command: 'PIPE', large: true },
  pending('bim.pipe_fitting', 'bim.item.pipe_fitting', 'align', false, 'bim.pending.mep'),
  pending('bim.plumbing_fixture', 'bim.item.plumbing_fixture', 'dot', false, 'bim.pending.mep'),
]);

const ELECTRICAL = panel('bim.electrical', 'bim.panel.electrical', [
  { id: 'bim.cable_tray', labelKey: 'bim.item.cable_tray', icon: 'polyline', command: 'CABLETRAY', large: true },
  { id: 'bim.conduit', labelKey: 'bim.item.conduit', icon: 'line', command: 'CONDUIT' },
  pending('bim.electrical_equipment', 'bim.item.electrical_equipment', 'rectang', false, 'bim.pending.mep'),
  pending('bim.lighting_fixture', 'bim.item.lighting_fixture', 'sun', false, 'bim.pending.mep'),
]);

const SYSTEMS_CHECK = panel('bim.systems_check', 'bim.panel.systems_check', [
  pending('bim.system_browser', 'bim.item.system_browser', 'filter', true, 'bim.pending.mep'),
  pending('bim.check_systems', 'bim.item.check_systems', 'check', false, 'bim.pending.mep'),
]);

// --- Insert ---------------------------------------------------------------

const LINK = panel('bim.link', 'bim.panel.link', [
  pending('bim.link_revit', 'bim.item.link_revit', 'reference', true),
  pending('bim.link_ifc', 'bim.item.link_ifc', 'bim', true),
  { id: 'bim.link_cad', labelKey: 'bim.item.link_cad', icon: 'open', command: 'XATTACH' },
]);

const IMPORT = panel('bim.import', 'bim.panel.import', [
  { id: 'bim.import_pdf', labelKey: 'bim.item.import_pdf', icon: 'open', command: 'PDFIMPORT' },
  { id: 'bim.import_image', labelKey: 'bim.item.import_image', icon: 'reference', command: 'IMAGEATTACH' },
  { id: 'bim.attach_dgn', labelKey: 'draw.kind.dgnattach', icon: 'reference', command: 'DGNATTACH' },
]);

const FAMILY = panel('bim.family', 'bim.panel.family', [
  { id: 'bim.block', labelKey: 'draw.kind.blockdefine', icon: 'copy', command: 'BLOCK', large: true },
  { id: 'bim.insert', labelKey: 'draw.kind.insertblock', icon: 'copy', command: 'INSERT', large: true },
  { id: 'bim.bedit', labelKey: 'draw.kind.bedit', icon: 'pencil', command: 'BEDIT' },
  { id: 'bim.wblock', labelKey: 'draw.kind.wblock', icon: 'save', command: 'WBLOCK' },
]);

const LIBRARY = panel('bim.library', 'bim.panel.library', [
  pending('bim.load_family', 'bim.item.load_family', 'open', true),
  pending('bim.load_family_type', 'bim.item.load_family_type', 'copy'),
]);

// --- Annotate -------------------------------------------------------------

const DIMENSION = panel('bim.dimension', 'bim.panel.dimension', [
  { id: 'bim.dimlinear', labelKey: 'draw.kind.dimlinear', icon: 'dimlinear', command: 'DIMLINEAR', large: true },
  { id: 'bim.dimaligned', labelKey: 'draw.kind.dimaligned', icon: 'dimaligned', command: 'DIMALIGNED' },
  { id: 'bim.dimangular', labelKey: 'draw.kind.dimangular', icon: 'dimangular', command: 'DIMANGULAR' },
  { id: 'bim.dimradius', labelKey: 'draw.kind.dimradius', icon: 'dimradius', command: 'DIMRADIUS' },
  { id: 'bim.dimbaseline', labelKey: 'draw.kind.dimbaseline', icon: 'dimbaseline', command: 'DIMBASELINE' },
  { id: 'bim.dimcontinue', labelKey: 'draw.kind.dimcontinue', icon: 'dimcontinue', command: 'DIMCONTINUE' },
]);

const TEXT = panel('bim.text', 'bim.panel.text', [
  { id: 'bim.text', labelKey: 'draw.kind.text', icon: 'text', command: 'TEXT', large: true },
  { id: 'bim.mtext', labelKey: 'draw.kind.mtext', icon: 'mtext', command: 'MTEXT', large: true },
]);

const TAG = panel('bim.tag', 'bim.panel.tag', [
  pending('bim.tag', 'bim.item.tag', 'filter', true),
  pending('bim.material_tag', 'bim.item.material_tag', 'hatch'),
  { id: 'bim.mleader', labelKey: 'draw.kind.mleader', icon: 'mleader', command: 'MLEADER' },
  { id: 'bim.qleader', labelKey: 'draw.kind.qleader', icon: 'pencil', command: 'QLEADER' },
]);

const SYMBOL = panel('bim.symbol', 'bim.panel.symbol', [
  pending('bim.symbol', 'bim.item.symbol', 'filter', true),
]);

const DETAIL = panel('bim.detail', 'bim.panel.detail', [
  { id: 'bim.detail_line', labelKey: 'draw.kind.line', icon: 'line', command: 'LINE', large: true },
  { id: 'bim.hatch', labelKey: 'draw.kind.hatch', icon: 'hatch', command: 'HATCH', large: true },
  { id: 'bim.revcloud', labelKey: 'draw.kind.revcloud', icon: 'polyline', command: 'REVCLOUD' },
]);

const COLOR_FILL = panel('bim.color_fill', 'bim.panel.color_fill', [
  pending('bim.color_fill_legend', 'bim.item.color_fill_legend', 'palette', true),
]);

// --- Analyze --------------------------------------------------------------

const SCHEDULES = panel('bim.schedules', 'bim.panel.schedules', [
  { id: 'bim.browse', labelKey: 'bim.panel', icon: 'bim', action: BIM_ACTION, large: true },
  { id: 'bim.schedule', labelKey: 'bim.item.schedule', icon: 'properties', action: SHELL_ACTIONS.schedule, large: true },
  pending('bim.material_takeoff', 'bim.item.material_takeoff', 'properties', false),
]);

const MEASURE = panel('bim.measure', 'bim.panel.measure', [
  { id: 'bim.dist', labelKey: 'measure.kind.distance', icon: 'distance', command: 'DIST' },
  { id: 'bim.area_measure', labelKey: 'measure.kind.area', icon: 'area', command: 'AREA' },
  { id: 'bim.measuregeom', labelKey: 'measure.kind.measuregeom', icon: 'angle', command: 'MEASUREGEOM' },
]);

const SPACES = panel('bim.spaces', 'bim.panel.spaces', [
  { id: 'bim.space', labelKey: 'bim.item.space', icon: 'area', command: 'BIMSPACE', large: true },
  pending('bim.zone', 'bim.item.zone', 'filter'),
]);

// --- Massing & Site -------------------------------------------------------

const MASSING = panel('bim.massing', 'bim.panel.massing', [
  { id: 'bim.extrude', labelKey: 'draw.kind.extrude', icon: 'pushPull', command: 'EXTRUDE', large: true },
  { id: 'bim.revolve', labelKey: 'draw.kind.revolve', icon: 'rotate', command: 'REVOLVE' },
  { id: 'bim.sweep', labelKey: 'draw.kind.sweep', icon: 'spline', command: 'SWEEP' },
  { id: 'bim.loft', labelKey: 'draw.kind.loft', icon: 'polyline', command: 'LOFT' },
  pending('bim.mass_insitu', 'bim.item.mass_insitu', 'bim'),
]);

const MODEL_BY_FACE = panel('bim.model_by_face', 'bim.panel.model_by_face', [
  pending('bim.wall_by_face', 'bim.item.wall_by_face', 'rectang', true),
  pending('bim.roof_by_face', 'bim.item.roof_by_face', 'home'),
  pending('bim.curtain_by_face', 'bim.item.curtain_by_face', 'grid'),
]);

const SITE = panel('bim.site', 'bim.panel.site', [
  pending('bim.toposurface', 'bim.item.toposurface', 'drawing', true),
  pending('bim.building_pad', 'bim.item.building_pad', 'rectang'),
  pending('bim.site_split', 'bim.item.site_split', 'explode'),
]);

// --- Collaborate ----------------------------------------------------------

const COORDINATION = panel('bim.coordination', 'bim.panel.coordination', [
  pending('bim.copy_monitor', 'bim.item.copy_monitor', 'copy'),
  pending('bim.coordination_review', 'bim.item.coordination_review', 'check'),
]);

const WORKSHARING = panel('bim.worksharing', 'bim.panel.worksharing', [
  pending('bim.worksets', 'bim.item.worksets', 'layers', true),
  pending('bim.sync', 'bim.item.sync', 'refresh', true),
  pending('bim.reload_latest', 'bim.item.reload_latest', 'open'),
]);

const LINK_MODELS = panel('bim.link_models', 'bim.panel.link_models', [
  pending('bim.link_revit_model', 'bim.item.link_revit_model', 'reference', true),
  pending('bim.link_ifc_model', 'bim.item.link_ifc_model', 'bim', true),
]);

// --- View -----------------------------------------------------------------

const BIM_VIEWS = panel('bim.views', 'bim.panel.views', [
  { id: 'bim.view_overview', labelKey: 'bim.view.overview', icon: 'view', viewPreset: 'overview', large: true },
  { id: 'bim.view_plan', labelKey: 'bim.view.plan', icon: 'viewTop', viewPreset: 'plan', large: true },
  { id: 'bim.view_front', labelKey: 'bim.view.front', icon: 'viewFront', viewPreset: 'front' },
  { id: 'bim.view_back', labelKey: 'bim.view.back', icon: 'viewBack', viewPreset: 'back' },
  { id: 'bim.view_left', labelKey: 'bim.view.left', icon: 'viewLeft', viewPreset: 'left' },
  { id: 'bim.view_right', labelKey: 'bim.view.right', icon: 'viewRight', viewPreset: 'right' },
]);

const GRAPHICS = panel('bim.graphics', 'bim.panel.graphics', [
  { id: 'bim.visual_style', labelKey: 'draw.kind.vscurrent', icon: 'view', command: 'VSCURRENT', large: true },
  { id: 'bim.projection', labelKey: 'view.projection', icon: 'axes', command: 'PROJECTION' },
  { id: 'bim.grid_toggle', labelKey: 'overlay.grid', icon: 'grid', command: 'GRID' },
  { id: 'bim.clean_screen', labelKey: 'status.clean_screen', icon: 'cleanScreen', action: SHELL_ACTIONS.cleanScreen },
]);

// Revit's Create panel: the real view-creation commands this build has. A
// Walkthrough is the camera walk (`WALK`), a section is the section plane, and
// `PLAN` returns the view to the plan orientation. `ELEVATION` defines a named
// front elevation; callout and duplicate-view remain explicit pending rows (a
// callout needs a picked rectangle, a duplicate needs a name, and no prompt
// surface is wired to them here).
const CREATE = panel('bim.create', 'bim.panel.create', [
  { id: 'bim.camera', labelKey: 'draw.kind.camera', icon: 'view', command: 'CAMERA', large: true },
  { id: 'bim.walkthrough', labelKey: 'draw.kind.walk', icon: 'pan', command: 'WALK' },
  { id: 'bim.section', labelKey: 'concept.tool.section_plane', icon: 'view', command: 'SECTIONPLANE' },
  { id: 'bim.plan', labelKey: 'bim.item.plan_view', icon: 'viewTop', command: 'PLAN' },
  { id: 'bim.elevation', labelKey: 'bim.item.elevation', icon: 'viewFront', command: 'ELEVATION' },
  pending('bim.callout', 'bim.item.callout', 'rectang'),
  pending('bim.duplicate_view', 'bim.item.duplicate_view', 'copy'),
]);

const NAVIGATE = panel('bim.navigate', 'bim.panel.navigate', [
  { id: 'bim.orbit', labelKey: 'view.orbit_label', icon: 'orbit', command: 'ORBIT', large: true },
  { id: 'bim.pan', labelKey: 'toolbar.pan', icon: 'pan', command: 'PAN' },
  { id: 'bim.zoomin', labelKey: 'toolbar.zoom_in', icon: 'zoomIn', command: 'ZOOMIN' },
  { id: 'bim.zoomout', labelKey: 'toolbar.zoom_out', icon: 'zoomOut', command: 'ZOOMOUT' },
  { id: 'bim.fit', labelKey: 'toolbar.zoom_extents', icon: 'fit', command: 'FIT' },
  { id: 'bim.viewback', labelKey: 'toolbar.zoom_previous', icon: 'zoomPrevious', command: 'VIEWBACK' },
  { id: 'bim.switch2d3d', labelKey: 'ribbon.command.view_switch2d3d', icon: 'view', command: 'SWITCH2D3D' },
]);

const WINDOWS = panel('bim.windows', 'bim.panel.windows', [
  { id: 'bim.vports', labelKey: 'draw.kind.vports', icon: 'rectang', command: 'VPORTS', large: true },
  // Revit's View > Windows panel hosts User Interface (Properties/Project
  // Browser visibility). This chrome has one tray slot, so the same place owns
  // showing/hiding it; the tray's own header runs the identical action.
  { id: 'bim.domain_tray', labelKey: 'domain.tray_toggle', icon: 'menu', action: SHELL_ACTIONS.domainTray },
]);

// Revit's Visibility/Graphics lives on the View tab. The real surface for that
// state in this build is the Layers palette, so the row opens it by name.
const VISIBILITY = panel('bim.visibility_graphics', 'bim.panel.visibility', [
  { id: 'bim.visibility', labelKey: 'bim.panel.visibility', icon: 'layers', command: 'LAYER', large: true },
  // Session visibility for the selected components. `VIEW SAVE` records the
  // resulting hidden set with the view, so restoring a named 3D view restores
  // its component visibility (ADR-0119).
  { id: 'bim.hide_selection', labelKey: 'draw.kind.hideobjects', icon: 'clearSelection', command: 'HIDEOBJECTS' },
  { id: 'bim.isolate_selection', labelKey: 'draw.kind.isolateobjects', icon: 'layers', command: 'ISOLATEOBJECTS' },
  { id: 'bim.unhide_all', labelKey: 'draw.kind.unisolateobjects', icon: 'eye', command: 'UNISOLATEOBJECTS' },
]);

// --- Manage ---------------------------------------------------------------

const PARAMETERS = panel('bim.parameters', 'bim.panel.parameters', [
  { id: 'bim.parameters', labelKey: 'parameters.open', icon: 'properties', action: SHELL_ACTIONS.parameters, large: true },
  { id: 'bim.properties', labelKey: 'properties.panel', icon: 'properties', action: SHELL_ACTIONS.properties, large: true },
]);

const PROJECT = panel('bim.project', 'bim.panel.project', [
  { id: 'bim.purge', labelKey: 'draw.kind.purge', icon: 'trash', command: 'PURGE' },
]);

// File info, audit, status and options have one home in the shared File menu;
// this panel keeps the document-format settings that are BIM-specific.
const SETTINGS = panel('bim.settings', 'bim.panel.settings', [
  { id: 'bim.dimstyle', labelKey: 'draw.kind.dimstyle', icon: 'dimlinear', command: 'DIMSTYLE', large: true },
  { id: 'bim.sysvdlg', labelKey: 'draw.kind.sysvdlg', icon: 'terminal', command: 'SYSVDLG' },
]);

const PROJECT_SETTINGS = panel('bim.project_settings', 'bim.panel.project_settings', [
  { id: 'bim.units', labelKey: 'bim.item.project_units', icon: 'distance', command: 'UNITS', large: true },
  pending('bim.phasing', 'bim.item.phasing', 'layers'),
]);

const INQUIRY = panel('bim.inquiry', 'bim.panel.inquiry', [
  { id: 'bim.layers', labelKey: 'layers.panel', icon: 'layers', command: 'LAYER' },
  { id: 'bim.block_list', labelKey: 'draw.kind.block_list', icon: 'properties', command: 'BLOCK?' },
]);

// --- Add-Ins --------------------------------------------------------------
//
// The reference application's last tab lists loaded third-party add-ins. This
// build's extension surface (the plugin page of the Options dialog) is the
// shared File > Plugins entry every domain offers, so this tab keeps only the
// Revit add-in manifest row: it names the missing manifest kernel instead of
// pretending to load one.
const EXTERNAL = panel('bim.external', 'bim.panel.external', [
  pending('bim.addin_manifest', 'bim.item.addin_manifest', 'reference', true, 'bim.pending.addins'),
]);

/** The fourteen tabs, in the reference order: File first, then the thirteen Revit tabs. */
export const BIM_RIBBON_TABS: readonly RibbonTab[] = Object.freeze([
  // The reference application's File tab is the first tab and is accented; the
  // band opens on the first non-accented tab (`DomainRibbonBand`), like the
  // drafting ribbon opens on `home` rather than `file`. Its contents are the
  // **shared** application panels every profile puts under File, so File,
  // Diagnostics, Options, the domain switcher and the SQL console read the same
  // here as in the drafting, concept and mechanical profiles.
  { id: 'bim.file', labelKey: 'bim.tab.file', accent: true, panels: [FILE_PANEL, FILE_UTILITIES_PANEL, DOMAIN_PANEL] },
  tab('bim.architecture', 'bim.tab.architecture', [SELECT, BUILD, CIRCULATION, MODEL, ROOMS, DATUM, modifyPanel()]),
  tab('bim.structure', 'bim.tab.structure', [FRAMING, FOUNDATION, REINFORCEMENT, CONNECTIONS, modifyPanel()]),
  tab('bim.steel', 'bim.tab.steel', [STEEL_CONNECTIONS, FABRICATION, MODIFIERS, PARAMETRIC_CUTS, WORK_PLANE]),
  tab('bim.precast', 'bim.tab.precast', [PRECAST_MODEL, PRECAST_REINFORCEMENT, PRECAST_CONNECTIONS, SEGMENTATION]),
  tab('bim.systems', 'bim.tab.systems', [MECHANICAL, PLUMBING, ELECTRICAL, SYSTEMS_CHECK]),
  tab('bim.insert', 'bim.tab.insert', [LINK, IMPORT, FAMILY, LIBRARY]),
  tab('bim.annotate', 'bim.tab.annotate', [DIMENSION, TEXT, TAG, SYMBOL, DETAIL, COLOR_FILL]),
  tab('bim.analyze', 'bim.tab.analyze', [SCHEDULES, MEASURE, SPACES]),
  tab('bim.massing', 'bim.tab.massing', [MASSING, MODEL_BY_FACE, SITE]),
  tab('bim.collaborate', 'bim.tab.collaborate', [COORDINATION, WORKSHARING, LINK_MODELS]),
  tab('bim.view', 'bim.tab.view', [BIM_VIEWS, GRAPHICS, CREATE, NAVIGATE, VISIBILITY, WINDOWS]),
  tab('bim.manage', 'bim.tab.manage', [PARAMETERS, PROJECT, PROJECT_SETTINGS, SETTINGS, INQUIRY]),
  tab('bim.addins', 'bim.tab.addins', [EXTERNAL]),
]);
