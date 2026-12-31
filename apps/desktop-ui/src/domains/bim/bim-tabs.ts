// Split out of `ribbon.ts` (piece 2) to keep both files within the 500-line gate.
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
  { id: 'bim.wall', labelKey: 'bim.item.wall', icon: 'bimWall', command: 'WALL', large: true },
  { id: 'bim.door', labelKey: 'bim.item.door', icon: 'bimDoor', command: 'DOOR', large: true },
  { id: 'bim.window', labelKey: 'bim.item.window', icon: 'bimWindow', command: 'WINDOW', large: true },
]);

const CIRCULATION = panel('bim.circulation', 'bim.panel.circulation', [
  { id: 'bim.stair', labelKey: 'bim.item.stair', icon: 'bimStair', command: 'STAIR', large: true },
  { id: 'bim.ramp', labelKey: 'bim.item.ramp', icon: 'bimRamp', command: 'RAMP' },
  { id: 'bim.railing', labelKey: 'bim.item.railing', icon: 'bimRailing', command: 'RAILING' },
]);

// `FLOOR`/`ROOF` extrude the selected closed profile into an exact slab.
const MODEL = panel('bim.model', 'bim.panel.model', [
  // The wall baseline is a model line; keeping it in this panel lets a plan
  // view be authored without switching to the annotate tab first.
  { id: 'bim.model_line', labelKey: 'bim.item.model_line', icon: 'bimModelLine', command: 'LINE', large: true },
  { id: 'bim.floor', labelKey: 'bim.item.floor', icon: 'bimFloor', command: 'FLOOR', large: true },
  { id: 'bim.ceiling', labelKey: 'bim.item.ceiling', icon: 'bimCeiling', command: 'CEILING' },
  { id: 'bim.roof', labelKey: 'bim.item.roof', icon: 'bimRoof', command: 'ROOF' },
  { id: 'bim.opening', labelKey: 'bim.item.opening', hintKey: 'bim.item.opening.hint', icon: 'bimOpening', command: 'OPENING' },
  { id: 'bim.opening_tools', labelKey: 'bim.openingtools.title', icon: 'bimOpening', action: SHELL_ACTIONS.openingTools },
]);

// `ROOM` binds the selected closed boundary as a named room (area label +
// BIM identity); the bare form auto-names the row.
const ROOMS = panel('bim.rooms', 'bim.panel.rooms', [
  { id: 'bim.room', labelKey: 'bim.item.room', icon: 'bimRoom', command: 'ROOM', large: true },
  { id: 'bim.area', labelKey: 'bim.item.area', icon: 'bimArea', command: 'BIMAREA' },
  { id: 'bim.color_scheme', labelKey: 'bim.item.color_scheme', icon: 'bimColorScheme', action: SHELL_ACTIONS.colorScheme },
]);

// Levels/grids are real datum commands: `LEVEL` places a named horizontal datum
// at the session `ELEV` (typed form takes the elevation), `GRIDLINE` reads one
// selected LINE as the grid axis, and `DATUMPLANE` is the existing named
// reference plane.
const DATUM = panel('bim.datum', 'bim.panel.datum', [
  { id: 'bim.level', labelKey: 'bim.item.level', icon: 'bimLevel', command: 'LEVEL', large: true },
  { id: 'bim.grid', labelKey: 'bim.item.grid', icon: 'bimGrid', command: 'GRIDLINE', large: true },
  { id: 'bim.reference_plane', labelKey: 'bim.item.reference_plane', icon: 'bimReferencePlane', command: 'DATUMPLANE' },
]);

// Revit's Architecture tab opens with a Select panel: the idle Select tool plus
// the real selection commands this build has. It is a permanent panel, not a
// fake copy of the contextual tab (that one appears only with a selection).
const SELECT = panel('bim.select', 'bim.panel.select', [
  { id: 'bim.select_tool', labelKey: 'concept.tool.select', icon: 'bimSelect', action: SHELL_ACTIONS.select, large: true },
  { id: 'bim.select_properties', labelKey: 'properties.panel', icon: 'bimSelectProperties', action: SHELL_ACTIONS.properties, large: true },
  { id: 'bim.select_similar', labelKey: 'draw.kind.selectsimilar', icon: 'bimSelectSimilar', command: 'SELECTSIMILAR' },
  { id: 'bim.qselect', labelKey: 'draw.kind.qselect', icon: 'bimQuickSelect', command: 'QSELECT' },
]);

// Revit's contextual "Modify" tab is a selection-time surface (see
// `contextual.ts`), but every discipline tab also carries a permanent "Modify"
// panel with the real generic edit run. These are the kernel's own commands, not
// a claim that BIM joins are modelled.
function modifyPanel(): RibbonPanel {
  return panel('bim.modify', 'bim.panel.modify', [
    { id: 'bim.move', labelKey: 'draw.kind.move', icon: 'bimMove', command: 'MOVE' },
    { id: 'bim.copy', labelKey: 'draw.kind.copy', icon: 'bimCopy', command: 'COPY' },
    { id: 'bim.rotate', labelKey: 'draw.kind.rotate', icon: 'bimRotate', command: 'ROTATE' },
    { id: 'bim.mirror', labelKey: 'draw.kind.mirror', icon: 'bimMirror', command: 'MIRROR' },
    { id: 'bim.arrayrect', labelKey: 'draw.kind.arrayrect', icon: 'bimArrayRect', command: 'ARRAYRECT' },
    { id: 'bim.align', labelKey: 'draw.kind.align', icon: 'bimAlign', command: 'ALIGN' },
    { id: 'bim.trim', labelKey: 'draw.kind.trim', icon: 'bimTrim', command: 'TRIM' },
    { id: 'bim.offset', labelKey: 'draw.kind.offset', icon: 'bimOffset', command: 'OFFSET' },
    { id: 'bim.erase', labelKey: 'draw.kind.erase', icon: 'bimErase', command: 'ERASE' },
    { id: 'bim.matchprop', labelKey: 'draw.kind.matchprop', icon: 'bimMatchProp', command: 'MATCHPROP' },
  ]);
}

// --- Structure ------------------------------------------------------------

// `BEAM`/`BRACE` sweep one selected LINE with a rectangular section;
// `COLUMN` extrudes the selected closed profile up. All three are exact solids
// with BIM identity, so they run on every carrier that injected a modeler and
// refuse by name where it is absent.
const FRAMING = panel('bim.framing', 'bim.panel.framing', [
  { id: 'bim.beam', labelKey: 'bim.item.beam', icon: 'bimBeam', command: 'BEAM', large: true },
  { id: 'bim.brace', labelKey: 'bim.item.brace', icon: 'bimBrace', command: 'BRACE', large: true },
  { id: 'bim.column', labelKey: 'bim.item.column', icon: 'bimColumn', command: 'COLUMN', large: true },
  { id: 'bim.truss', labelKey: 'bim.item.truss', icon: 'bimTruss', command: 'TRUSS' },
]);

const FOUNDATION = panel('bim.foundation', 'bim.panel.foundation', [
  { id: 'bim.isolated_foundation', labelKey: 'bim.item.isolated_foundation', icon: 'bimIsolatedFoundation', command: 'FOOTING' },
  { id: 'bim.wall_foundation', labelKey: 'bim.item.wall_foundation', icon: 'bimWallFoundation', command: 'WALLFOUNDATION' },
  { id: 'bim.pile_foundation', labelKey: 'bim.item.pile_foundation', icon: 'bimPileFoundation', command: 'PILEFOUNDATION' },
]);

const REINFORCEMENT = panel('bim.reinforcement', 'bim.panel.reinforcement', [
  { id: 'bim.rebar', labelKey: 'bim.item.rebar', icon: 'bimRebar', command: 'REBAR', large: true },
  { id: 'bim.rebar_set', labelKey: 'bim.item.rebar_set', icon: 'bimRebarSet', command: 'REBARSET' },
  { id: 'bim.cover', labelKey: 'bim.item.cover', icon: 'bimCover', action: SHELL_ACTIONS.cover },
]);

const CONNECTIONS = panel('bim.connections', 'bim.panel.connections', [
  { id: 'bim.connection', labelKey: 'bim.item.connection', icon: 'bimConnection', command: 'CONNECTION', large: true },
  { id: 'bim.modify_connection', labelKey: 'bim.item.modify_connection', icon: 'bimModifyConnection', command: 'MODIFYCONNECTION' },
]);

// --- Steel ----------------------------------------------------------------
//
// Revit 2024+ ships a dedicated Steel tab. Every row dispatches a real command:
// structural connection, steel automation, plate, bolts, welds, shorten, corner
// cut, cope, miter and the work-plane tools.
const STEEL_CONNECTIONS = panel('bim.steel_connections', 'bim.panel.connections', [
  { id: 'bim.structural_connection', labelKey: 'bim.item.structural_connection', icon: 'bimStructuralConnection', command: 'STRUCTURALCONNECTION', large: true },
  { id: 'bim.steel_automation', labelKey: 'bim.item.steel_automation', icon: 'bimSteelAutomation', command: 'STEELAUTOMATION' },
]);

const FABRICATION = panel('bim.fabrication', 'bim.panel.fabrication', [
  { id: 'bim.plate', labelKey: 'bim.item.plate', icon: 'bimPlate', command: 'PLATE', large: true },
  { id: 'bim.bolts', labelKey: 'bim.item.bolts', icon: 'bimBolts', command: 'BOLTS' },
  { id: 'bim.welds', labelKey: 'bim.item.welds', icon: 'bimWelds', command: 'WELDS' },
]);

const MODIFIERS = panel('bim.modifiers', 'bim.panel.modifiers', [
  { id: 'bim.corner_cut', labelKey: 'bim.item.corner_cut', icon: 'bimCornerCut', command: 'CORNERCUT' },
  { id: 'bim.cope', labelKey: 'bim.item.cope', icon: 'bimCope', command: 'COPE' },
  { id: 'bim.shorten', labelKey: 'bim.item.shorten', icon: 'bimShorten', command: 'SHORTEN' },
]);

const PARAMETRIC_CUTS = panel('bim.parametric_cuts', 'bim.panel.parametric_cuts', [
  { id: 'bim.miter', labelKey: 'bim.item.miter', icon: 'bimMiter', command: 'MITER', large: true },
]);

const WORK_PLANE = panel('bim.work_plane', 'bim.panel.work_plane', [
  { id: 'bim.work_plane_set', labelKey: 'bim.item.work_plane_set', icon: 'bimWorkPlaneSet', command: 'WORKPLANESET', large: true },
  { id: 'bim.work_plane_show', labelKey: 'bim.item.work_plane_show', icon: 'bimWorkPlaneShow', command: 'WORKPLANESHOW' },
]);

// --- Precast --------------------------------------------------------------
//
// Revit's Precast tab follows Steel: `PRECASTELEMENT`/`PRECASTREBAR`,
// `PRECASTCONNECTION` and `PRECASTSEGMENT` are exact-solid precast primitives.
const PRECAST_MODEL = panel('bim.precast_model', 'bim.panel.model', [
  { id: 'bim.precast_element', labelKey: 'bim.item.precast_element', icon: 'bimPrecastElement', command: 'PRECASTELEMENT', large: true },
]);

const PRECAST_REINFORCEMENT = panel('bim.precast_reinforcement', 'bim.panel.reinforcement', [
  { id: 'bim.precast_rebar', labelKey: 'bim.item.precast_rebar', icon: 'bimPrecastRebar', command: 'PRECASTREBAR', large: true },
]);

const PRECAST_CONNECTIONS = panel('bim.precast_connections', 'bim.panel.connections', [
  { id: 'bim.precast_connection', labelKey: 'bim.item.connection', icon: 'bimPrecastConnection', command: 'PRECASTCONNECTION', large: true },
]);

const SEGMENTATION = panel('bim.segmentation', 'bim.panel.segmentation', [
  { id: 'bim.segmentation', labelKey: 'bim.item.segmentation', icon: 'bimSegmentation', command: 'PRECASTSEGMENT', large: true },
]);

// --- Systems (MEP) --------------------------------------------------------
//
// Revit's Systems tab is the MEP discipline: mechanical, plumbing and
// electrical. The straight runs (`DUCT`, `PIPE`, `CABLETRAY`, `CONDUIT`),
// fittings, equipment and the HVAC zone are live; system checks stay explicit
// pending items under their own sentence instead of dead live buttons.

const MECHANICAL = panel('bim.mechanical', 'bim.panel.mechanical', [
  { id: 'bim.duct', labelKey: 'bim.item.duct', icon: 'bimDuct', command: 'DUCT', large: true },
  { id: 'bim.duct_fitting', labelKey: 'bim.item.duct_fitting', icon: 'bimDuctFitting', command: 'DUCTFITTING' },
  { id: 'bim.mechanical_equipment', labelKey: 'bim.item.mechanical_equipment', icon: 'bimMechanicalEquipment', command: 'MECHANICALEQUIPMENT' },
  { id: 'bim.hvac_zone', labelKey: 'bim.item.hvac_zone', icon: 'bimHvacZone', command: 'HVACZONE' },
]);

const PLUMBING = panel('bim.plumbing', 'bim.panel.plumbing', [
  { id: 'bim.pipe', labelKey: 'bim.item.pipe', icon: 'bimPipe', command: 'PIPE', large: true },
  { id: 'bim.pipe_fitting', labelKey: 'bim.item.pipe_fitting', icon: 'bimPipeFitting', command: 'PIPEFITTING' },
  { id: 'bim.plumbing_fixture', labelKey: 'bim.item.plumbing_fixture', icon: 'bimPlumbingFixture', command: 'PLUMBINGFIXTURE' },
]);

const ELECTRICAL = panel('bim.electrical', 'bim.panel.electrical', [
  { id: 'bim.cable_tray', labelKey: 'bim.item.cable_tray', icon: 'bimCableTray', command: 'CABLETRAY', large: true },
  { id: 'bim.conduit', labelKey: 'bim.item.conduit', icon: 'bimConduit', command: 'CONDUIT' },
  { id: 'bim.electrical_equipment', labelKey: 'bim.item.electrical_equipment', icon: 'bimElectricalEquipment', command: 'ELECTRICALEQUIPMENT' },
  { id: 'bim.lighting_fixture', labelKey: 'bim.item.lighting_fixture', icon: 'bimLightingFixture', command: 'LIGHTINGFIXTURE' },
]);

const SYSTEMS_CHECK = panel('bim.systems_check', 'bim.panel.systems_check', [
  { id: 'bim.system_browser', labelKey: 'bim.item.system_browser', icon: 'bimSystemBrowser', action: SHELL_ACTIONS.systemBrowser, large: true },
  { id: 'bim.check_systems', labelKey: 'bim.item.check_systems', icon: 'bimCheckSystems', command: 'CHECKSYSTEMS' },
]);

// --- Insert ---------------------------------------------------------------

const LINK = panel('bim.link', 'bim.panel.link', [
  { id: 'bim.link_revit', labelKey: 'bim.item.link_revit', icon: 'bimLinkRevit', action: SHELL_ACTIONS.linkModel, large: true },
  { id: 'bim.link_ifc', labelKey: 'bim.item.link_ifc', icon: 'bimLinkIfc', action: SHELL_ACTIONS.linkModel, large: true },
  { id: 'bim.link_cad', labelKey: 'bim.item.link_cad', icon: 'bimLinkCad', command: 'XATTACH' },
]);

const IMPORT = panel('bim.import', 'bim.panel.import', [
  { id: 'bim.import_pdf', labelKey: 'bim.item.import_pdf', icon: 'bimImportPdf', command: 'PDFIMPORT' },
  { id: 'bim.import_image', labelKey: 'bim.item.import_image', icon: 'bimImportImage', command: 'IMAGEATTACH' },
  { id: 'bim.attach_dgn', labelKey: 'draw.kind.dgnattach', icon: 'bimAttachDgn', command: 'DGNATTACH' },
]);

const FAMILY = panel('bim.family', 'bim.panel.family', [
  { id: 'bim.block', labelKey: 'draw.kind.blockdefine', icon: 'bimBlock', command: 'BLOCK', large: true },
  { id: 'bim.insert', labelKey: 'draw.kind.insertblock', icon: 'bimInsertBlock', command: 'INSERT', large: true },
  { id: 'bim.bedit', labelKey: 'draw.kind.bedit', icon: 'bimBedit', command: 'BEDIT' },
  { id: 'bim.wblock', labelKey: 'draw.kind.wblock', icon: 'bimWblock', command: 'WBLOCK' },
]);

const LIBRARY = panel('bim.library', 'bim.panel.library', [
  { id: 'bim.load_family', labelKey: 'bim.item.load_family', icon: 'bimLoadFamily', action: SHELL_ACTIONS.loadFamily, large: true },
  { id: 'bim.load_family_type', labelKey: 'bim.item.load_family_type', icon: 'bimLoadFamilyType', action: SHELL_ACTIONS.loadFamily },
]);

// --- Annotate -------------------------------------------------------------

const DIMENSION = panel('bim.dimension', 'bim.panel.dimension', [
  { id: 'bim.dimlinear', labelKey: 'draw.kind.dimlinear', icon: 'bimDimLinear', command: 'DIMLINEAR', large: true },
  { id: 'bim.dimaligned', labelKey: 'draw.kind.dimaligned', icon: 'bimDimAligned', command: 'DIMALIGNED' },
  { id: 'bim.dimangular', labelKey: 'draw.kind.dimangular', icon: 'bimDimAngular', command: 'DIMANGULAR' },
  { id: 'bim.dimradius', labelKey: 'draw.kind.dimradius', icon: 'bimDimRadius', command: 'DIMRADIUS' },
  { id: 'bim.dimbaseline', labelKey: 'draw.kind.dimbaseline', icon: 'bimDimBaseline', command: 'DIMBASELINE' },
  { id: 'bim.dimcontinue', labelKey: 'draw.kind.dimcontinue', icon: 'bimDimContinue', command: 'DIMCONTINUE' },
]);

const TEXT = panel('bim.text', 'bim.panel.text', [
  { id: 'bim.text', labelKey: 'draw.kind.text', icon: 'bimText', command: 'TEXT', large: true },
  { id: 'bim.mtext', labelKey: 'draw.kind.mtext', icon: 'bimMtext', command: 'MTEXT', large: true },
]);

const TAG = panel('bim.tag', 'bim.panel.tag', [
  { id: 'bim.tag', labelKey: 'bim.item.tag', icon: 'bimTag', command: 'TAG', large: true },
  { id: 'bim.material_tag', labelKey: 'bim.item.material_tag', icon: 'bimMaterialTag', command: 'MATERIALTAG' },
  { id: 'bim.mleader', labelKey: 'draw.kind.mleader', icon: 'bimLeader', command: 'MLEADER' },
  { id: 'bim.qleader', labelKey: 'draw.kind.qleader', icon: 'bimQleader', command: 'QLEADER' },
  { id: 'bim.annotation_tools', labelKey: 'bim.annotationtools.title', icon: 'bimTag', action: SHELL_ACTIONS.annotationTools },
  { id: 'bim.keynote_library', labelKey: 'bim.keynotelib.title', icon: 'bimTag', action: SHELL_ACTIONS.keynoteLibrary },
]);

const SYMBOL = panel('bim.symbol', 'bim.panel.symbol', [
  { id: 'bim.symbol', labelKey: 'bim.item.symbol', icon: 'bimSymbol', command: 'SYMBOL', large: true },
]);

const DETAIL = panel('bim.detail', 'bim.panel.detail', [
  { id: 'bim.detail_line', labelKey: 'draw.kind.line', icon: 'bimDetailLine', command: 'LINE', large: true },
  { id: 'bim.hatch', labelKey: 'draw.kind.hatch', icon: 'bimHatch', command: 'HATCH', large: true },
  { id: 'bim.revcloud', labelKey: 'draw.kind.revcloud', icon: 'bimRevCloud', command: 'REVCLOUD' },
]);

const COLOR_FILL = panel('bim.color_fill', 'bim.panel.color_fill', [
  { id: 'bim.color_fill_legend', labelKey: 'bim.item.color_fill_legend', icon: 'bimColorFillLegend', command: 'COLORFILLLEGEND', large: true },
]);

// --- Analyze --------------------------------------------------------------

const SCHEDULES = panel('bim.schedules', 'bim.panel.schedules', [
  { id: 'bim.browse', labelKey: 'bim.panel', icon: 'bimBrowse', action: BIM_ACTION, large: true },
  { id: 'bim.schedule', labelKey: 'bim.item.schedule', icon: 'bimSchedule', action: SHELL_ACTIONS.schedule, large: true },
  { id: 'bim.material_takeoff', labelKey: 'bim.item.material_takeoff', icon: 'bimMaterialTakeoff', command: 'MATERIALTAKEOFF' },
  { id: 'bim.placement_tables', labelKey: 'bim.placement.tables.title', icon: 'bimSchedule', action: SHELL_ACTIONS.placementTables },
]);

const MEASURE = panel('bim.measure', 'bim.panel.measure', [
  { id: 'bim.dist', labelKey: 'measure.kind.distance', icon: 'bimMeasureDistance', command: 'DIST' },
  { id: 'bim.area_measure', labelKey: 'measure.kind.area', icon: 'bimMeasureArea', command: 'AREA' },
  { id: 'bim.measuregeom', labelKey: 'measure.kind.measuregeom', icon: 'bimMeasureAngle', command: 'MEASUREGEOM' },
]);

const SPACES = panel('bim.spaces', 'bim.panel.spaces', [
  { id: 'bim.space', labelKey: 'bim.item.space', icon: 'bimSpace', command: 'BIMSPACE', large: true },
  { id: 'bim.zone', labelKey: 'bim.item.zone', icon: 'bimZone', command: 'BIMZONE' },
]);

// --- Massing & Site -------------------------------------------------------

const MASSING = panel('bim.massing', 'bim.panel.massing', [
  { id: 'bim.extrude', labelKey: 'draw.kind.extrude', icon: 'bimExtrude', command: 'EXTRUDE', large: true },
  { id: 'bim.revolve', labelKey: 'draw.kind.revolve', icon: 'bimRevolve', command: 'REVOLVE' },
  { id: 'bim.sweep', labelKey: 'draw.kind.sweep', icon: 'bimSweep', command: 'SWEEP' },
  { id: 'bim.loft', labelKey: 'draw.kind.loft', icon: 'bimLoft', command: 'LOFT' },
  { id: 'bim.mass_insitu', labelKey: 'bim.item.mass_insitu', icon: 'bimMassInsitu', command: 'MASSINSITU' },
]);

const MODEL_BY_FACE = panel('bim.model_by_face', 'bim.panel.model_by_face', [
  { id: 'bim.wall_by_face', labelKey: 'bim.item.wall_by_face', icon: 'bimWallByFace', command: 'WALLBYFACE', large: true },
  { id: 'bim.roof_by_face', labelKey: 'bim.item.roof_by_face', icon: 'bimRoofByFace', command: 'ROOFBYFACE' },
  { id: 'bim.curtain_by_face', labelKey: 'bim.item.curtain_by_face', icon: 'bimCurtainByFace', action: SHELL_ACTIONS.curtainByFace },
  { id: 'bim.mullion', labelKey: 'bim.mullion.title', icon: 'bimCurtainByFace', action: SHELL_ACTIONS.mullion },
  { id: 'bim.curtaingrid', labelKey: 'bim.curtaingrid.title', icon: 'bimCurtainByFace', action: SHELL_ACTIONS.curtainGrid },
]);

const SITE = panel('bim.site', 'bim.panel.site', [
  { id: 'bim.toposurface', labelKey: 'bim.item.toposurface', icon: 'bimToposurface', command: 'TOPOSURFACE', large: true },
  { id: 'bim.building_pad', labelKey: 'bim.item.building_pad', icon: 'bimBuildingPad', command: 'BUILDINGPAD' },
  { id: 'bim.site_split', labelKey: 'bim.item.site_split', icon: 'bimSiteSplit', command: 'SITESPLIT' },
]);

// --- Collaborate ----------------------------------------------------------

const COORDINATION = panel('bim.coordination', 'bim.panel.coordination', [
  { id: 'bim.copy_monitor', labelKey: 'bim.item.copy_monitor', icon: 'bimCopyMonitor', command: 'COPYMONITOR' },
  { id: 'bim.coordination_review', labelKey: 'bim.item.coordination_review', icon: 'bimCoordinationReview', command: 'COORDINATIONREVIEW' },
]);

const WORKSHARING = panel('bim.worksharing', 'bim.panel.worksharing', [
  { id: 'bim.worksets', labelKey: 'bim.item.worksets', icon: 'bimWorksets', action: SHELL_ACTIONS.worksets, large: true },
  { id: 'bim.sync', labelKey: 'bim.item.sync', icon: 'bimSync', command: 'SYNC', large: true },
  { id: 'bim.reload_latest', labelKey: 'bim.item.reload_latest', icon: 'bimReloadLatest', command: 'RELOADLATEST' },
]);

const LINK_MODELS = panel('bim.link_models', 'bim.panel.link_models', [
  { id: 'bim.link_revit_model', labelKey: 'bim.item.link_revit_model', icon: 'bimLinkRevitModel', action: SHELL_ACTIONS.linkModel, large: true },
  { id: 'bim.link_ifc_model', labelKey: 'bim.item.link_ifc_model', icon: 'bimLinkIfcModel', action: SHELL_ACTIONS.linkModel, large: true },
]);

// --- View -----------------------------------------------------------------

const BIM_VIEWS = panel('bim.views', 'bim.panel.views', [
  { id: 'bim.view_overview', labelKey: 'bim.view.overview', icon: 'bimViewOverview', viewPreset: 'overview', large: true },
  { id: 'bim.view_plan', labelKey: 'bim.view.plan', icon: 'bimViewPlan', viewPreset: 'plan', large: true },
  { id: 'bim.view_front', labelKey: 'bim.view.front', icon: 'bimViewFront', viewPreset: 'front' },
  { id: 'bim.view_back', labelKey: 'bim.view.back', icon: 'bimViewBack', viewPreset: 'back' },
  { id: 'bim.view_left', labelKey: 'bim.view.left', icon: 'bimViewLeft', viewPreset: 'left' },
  { id: 'bim.view_right', labelKey: 'bim.view.right', icon: 'bimViewRight', viewPreset: 'right' },
]);

const GRAPHICS = panel('bim.graphics', 'bim.panel.graphics', [
  { id: 'bim.visual_style', labelKey: 'draw.kind.vscurrent', icon: 'bimVisualStyle', command: 'VSCURRENT', large: true },
  { id: 'bim.projection', labelKey: 'view.projection', icon: 'bimProjection', command: 'PROJECTION' },
  { id: 'bim.grid_toggle', labelKey: 'overlay.grid', icon: 'bimGridToggle', command: 'GRID' },
  { id: 'bim.clean_screen', labelKey: 'status.clean_screen', icon: 'bimCleanScreen', action: SHELL_ACTIONS.cleanScreen },
]);

// Revit's Create panel: the real view-creation commands this build has. A
// Walkthrough is the camera walk (`WALK`), a section is the section plane, and
// `PLAN` returns the view to the plan orientation. `ELEVATION` defines a named
// front elevation; `CALLOUT` writes one rectangular callout boundary and
// `DUPLICATEVIEW` duplicates one named view under a new name.
const CREATE = panel('bim.create', 'bim.panel.create', [
  { id: 'bim.camera', labelKey: 'draw.kind.camera', icon: 'bimCamera', command: 'CAMERA', large: true },
  { id: 'bim.walkthrough', labelKey: 'draw.kind.walk', icon: 'bimWalkthrough', command: 'WALK' },
  { id: 'bim.section', labelKey: 'concept.tool.section_plane', icon: 'bimSection', command: 'SECTIONPLANE' },
  { id: 'bim.plan', labelKey: 'bim.item.plan_view', icon: 'bimPlanView', command: 'PLAN' },
  { id: 'bim.elevation', labelKey: 'bim.item.elevation', icon: 'bimElevation', command: 'ELEVATION' },
  { id: 'bim.callout', labelKey: 'bim.item.callout', icon: 'bimCallout', command: 'CALLOUT' },
  { id: 'bim.duplicate_view', labelKey: 'bim.item.duplicate_view', icon: 'bimDuplicateView', command: 'DUPLICATEVIEW' },
]);

const NAVIGATE = panel('bim.navigate', 'bim.panel.navigate', [
  { id: 'bim.orbit', labelKey: 'view.orbit_label', icon: 'bimOrbit', command: 'ORBIT', large: true },
  { id: 'bim.pan', labelKey: 'toolbar.pan', icon: 'bimPan', command: 'PAN' },
  { id: 'bim.zoomin', labelKey: 'toolbar.zoom_in', icon: 'bimZoomIn', command: 'ZOOMIN' },
  { id: 'bim.zoomout', labelKey: 'toolbar.zoom_out', icon: 'bimZoomOut', command: 'ZOOMOUT' },
  { id: 'bim.fit', labelKey: 'toolbar.zoom_extents', icon: 'bimFit', command: 'FIT' },
  { id: 'bim.viewback', labelKey: 'toolbar.zoom_previous', icon: 'bimZoomPrevious', command: 'VIEWBACK' },
  { id: 'bim.switch2d3d', labelKey: 'ribbon.command.view_switch2d3d', icon: 'bimSwitch2d3d', command: 'SWITCH2D3D' },
]);

const WINDOWS = panel('bim.windows', 'bim.panel.windows', [
  { id: 'bim.vports', labelKey: 'draw.kind.vports', icon: 'bimViewports', command: 'VPORTS', large: true },
  // Revit's View > Windows panel hosts User Interface (Properties/Project
  // Browser visibility). This chrome has one tray slot, so the same place owns
  // showing/hiding it; the tray's own header runs the identical action.
  { id: 'bim.domain_tray', labelKey: 'domain.tray_toggle', icon: 'bimDomainTray', action: SHELL_ACTIONS.domainTray },
]);

// Revit's Visibility/Graphics lives on the View tab. The real surface for that
// state in this build is the Layers palette, so the row opens it by name.
const VISIBILITY = panel('bim.visibility_graphics', 'bim.panel.visibility', [
  { id: 'bim.visibility', labelKey: 'bim.panel.visibility', icon: 'bimVisibility', command: 'LAYER', large: true },
  // Session visibility for the selected components. `VIEW SAVE` records the
  // resulting hidden set with the view, so restoring a named 3D view restores
  // its component visibility (ADR-0119).
  { id: 'bim.hide_selection', labelKey: 'draw.kind.hideobjects', icon: 'bimHideSelection', command: 'HIDEOBJECTS' },
  { id: 'bim.isolate_selection', labelKey: 'draw.kind.isolateobjects', icon: 'bimIsolateSelection', command: 'ISOLATEOBJECTS' },
  { id: 'bim.unhide_all', labelKey: 'draw.kind.unisolateobjects', icon: 'bimUnhideAll', command: 'UNISOLATEOBJECTS' },
]);

// --- Manage ---------------------------------------------------------------

const PARAMETERS = panel('bim.parameters', 'bim.panel.parameters', [
  { id: 'bim.parameters', labelKey: 'parameters.open', icon: 'bimParameters', action: SHELL_ACTIONS.parameters, large: true },
  { id: 'bim.properties', labelKey: 'properties.panel', icon: 'bimProperties', action: SHELL_ACTIONS.properties, large: true },
]);

const PROJECT = panel('bim.project', 'bim.panel.project', [
  { id: 'bim.purge', labelKey: 'draw.kind.purge', icon: 'bimPurge', command: 'PURGE' },
]);

// File info, audit, status and options have one home in the shared File menu;
// this panel keeps the document-format settings that are BIM-specific.
const SETTINGS = panel('bim.settings', 'bim.panel.settings', [
  { id: 'bim.dimstyle', labelKey: 'draw.kind.dimstyle', icon: 'bimDimStyle', command: 'DIMSTYLE', large: true },
  { id: 'bim.sysvdlg', labelKey: 'draw.kind.sysvdlg', icon: 'bimSystemVariables', command: 'SYSVDLG' },
  { id: 'bim.materials', labelKey: 'concept.panel.materials', icon: 'bimMaterialTag', action: SHELL_ACTIONS.materials },
]);

const PROJECT_SETTINGS = panel('bim.project_settings', 'bim.panel.project_settings', [
  { id: 'bim.units', labelKey: 'bim.item.project_units', icon: 'bimUnits', command: 'UNITS', large: true },
  { id: 'bim.project_info', labelKey: 'bim.projectinfo.title', icon: 'bimParameters', action: SHELL_ACTIONS.projectInfo },
  { id: 'bim.phasing', labelKey: 'bim.item.phasing', icon: 'bimPhasing', action: SHELL_ACTIONS.phasing },
  { id: 'bim.view_templates', labelKey: 'bim.viewtemplates.title', icon: 'bimVisualStyle', action: SHELL_ACTIONS.viewTemplates, large: true },
  { id: 'bim.view_filters', labelKey: 'bim.viewfilters.title', icon: 'bimVisualStyle', action: SHELL_ACTIONS.viewFilters },
  { id: 'bim.global_parameters', labelKey: 'bim.globalparams.title', icon: 'bimParameters', action: SHELL_ACTIONS.globalParameters },
  { id: 'bim.design_options', labelKey: 'bim.designoptions.title', icon: 'bimDomainTray', action: SHELL_ACTIONS.designOptions },
  { id: 'bim.datum_tools', labelKey: 'bim.datumtools.title', icon: 'bimReferencePlane', action: SHELL_ACTIONS.datumTools },
  { id: 'bim.sheets', labelKey: 'drawing.panel.sheets', icon: 'bimViewports', action: SHELL_ACTIONS.sheets },
  { id: 'bim.title_fields', labelKey: 'drawing.panel.fields', icon: 'bimBlockList', action: SHELL_ACTIONS.titleFields },
]);

const INQUIRY = panel('bim.inquiry', 'bim.panel.inquiry', [
  { id: 'bim.layers', labelKey: 'layers.panel', icon: 'bimLayers', command: 'LAYER' },
  { id: 'bim.block_list', labelKey: 'draw.kind.block_list', icon: 'bimBlockList', command: 'BLOCK?' },
]);

// --- Add-Ins --------------------------------------------------------------
//
// The reference application's last tab lists loaded third-party add-ins. The
// manifest row opens the Add-Ins tray panel, which lists the shell's own plugin
// registry (decoders first, then UI plugins); the shared File > Plugins entry
// every domain offers remains the management page.
const EXTERNAL = panel('bim.external', 'bim.panel.external', [
  { id: 'bim.addin_manifest', labelKey: 'bim.item.addin_manifest', icon: 'bimAddin', action: SHELL_ACTIONS.addins, large: true },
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
export { BIM_VIEWS, BUILD, CIRCULATION, COLOR_FILL, CONNECTIONS, COORDINATION, CREATE, DATUM, DETAIL, DIMENSION, ELECTRICAL, EXTERNAL, FABRICATION, FAMILY, FOUNDATION, FRAMING, GRAPHICS, IMPORT, INQUIRY, LIBRARY, LINK, LINK_MODELS, MASSING, MEASURE, MECHANICAL, MODEL, MODEL_BY_FACE, MODIFIERS, NAVIGATE, PARAMETERS, PARAMETRIC_CUTS, PLUMBING, PRECAST_CONNECTIONS, PRECAST_MODEL, PRECAST_REINFORCEMENT, PROJECT, PROJECT_SETTINGS, REINFORCEMENT, ROOMS, SCHEDULES, SEGMENTATION, SELECT, SETTINGS, SITE, SPACES, STEEL_CONNECTIONS, SYMBOL, SYSTEMS_CHECK, TAG, TEXT, VISIBILITY, WINDOWS, WORKSHARING, WORK_PLANE, modifyPanel, panel, pending, tab };
