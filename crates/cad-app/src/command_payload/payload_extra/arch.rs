//! Typed payloads of the architecture commands (`WALL`, `LEVEL`, `GRID`, `ROOM`,
//! plus the hosted `DOOR`/`WINDOW`/`OPENING` and profile-based `FLOOR`/`ROOF`).
use super::assembly::{AssemblyDeleteInput, AssemblyInput, AssemblyRenameInput};
use super::assembly_view::AssemblyViewInput;
use super::family_type::FamilyTypeInput;
use super::project_info::ProjectInfoInput;
use super::{curtaingrid::CurtainGridInput, mullion::MullionInput, mullion_h::MullionHInput};
use cad_domain::Point3;
/// The architecture/datum/view command payloads.
///
/// One nested enum keeps `CommandPayload` (a file at the 1000-line gate) to a
/// single new variant while every architecture input stays together here.
#[derive(Debug, Clone, PartialEq)]
pub enum ArchCommand {
    Wall(WallInput),
    Level(LevelInput),
    /// `LEVELEDIT <name> ELEVATION <value>|NAME <new>|DELETE`.
    LevelEdit(LevelEditInput),
    Grid(GridInput),
    Room(RoomInput),
    ElevationView(ElevationInput),
    /// Hosted opening inputs: `DOOR`, `WINDOW` and the leaf-less `OPENING`.
    Door(HostedOpeningInput),
    Window(HostedOpeningInput),
    /// Leaf-less rectangular hosted opening (`OPENING`).
    Opening(HostedOpeningInput),
    /// Leaf-less rectangular opening cut into a selected floor slab
    /// (`OPENING FLOOR <x> <y> <width> <depth>`).
    FloorOpening(SlabOpeningInput),
    /// Leaf-less rectangular opening cut into a selected roof slab
    /// (`OPENING ROOF <x> <y> <width> <depth>`).
    RoofOpening(SlabOpeningInput),
    Floor(SlabInput),
    Roof(SlabInput),
    Ceiling(SlabInput),
    /// Structural framing: a straight rectangular member between two points.
    Beam(MemberInput),
    Brace(MemberInput),
    /// A column from one selected closed profile, extruded up.
    Column(ColumnInput),
    /// Circulation elements: straight-run stair / ramp.
    Stair(StairInput),
    Ramp(RampInput),
    /// Isolated rectangular footing.
    Footing(FootingInput),
    /// MEP straight runs.
    Duct(DuctInput),
    CableTray(DuctInput),
    Pipe(PipeInput),
    Conduit(PipeInput),
    /// Region elements sharing the ROOM boundary path.
    BimArea(RoomInput),
    BimSpace(RoomInput),
    /// Round-1 BIM elements: railing, truss, foundations, rebar, equipment,
    /// fittings, tag and symbol inputs.
    Railing(RailingInput),
    Truss(TrussInput),
    WallFoundation(WallFoundationInput),
    PileFoundation(PileFoundationInput),
    Rebar(RebarInput),
    RebarSet(RebarSetInput),
    MechanicalEquipment(EquipmentInput),
    PlumbingFixture(EquipmentInput),
    ElectricalEquipment(EquipmentInput),
    LightingFixture(EquipmentInput),
    DuctFitting(DuctFittingInput),
    PipeFitting(PipeFittingInput),
    Tag(TagInput),
    Symbol(SymbolInput),
    /// Round-2 BIM elements: annotation views, site, zones, mass, material
    /// tags and the color-fill legend.
    Callout(CalloutInput),
    DuplicateView(DuplicateViewInput),
    Toposurface(ToposurfaceInput),
    BuildingPad(BuildingPadInput),
    BimZone(RoomInput),
    HvacZone(RoomInput),
    Mass(MassInput),
    MaterialTag(TagInput),
    ColorFillLegend(ColorFillLegendInput),
    /// Round-3 steel fabrication elements: a plate, a bolt row and a weld bead.
    Plate(PlateInput),
    Bolts(BoltsInput),
    Welds(WeldsInput),
    /// Round-5 precast concrete elements and the site surface split.
    PrecastElement(PrecastElementInput),
    PrecastRebar(RebarInput),
    PrecastConnection(PrecastConnectionInput),
    PrecastSegment(PrecastSegmentInput),
    SiteSplit(SiteSplitInput),
    /// Round-6 cover settings, face-based elements and work-plane state.
    RebarCover(RebarCoverInput),
    WallByFace(WallByFaceInput),
    RoofByFace(RoofByFaceInput),
    WorkPlaneSet(WorkPlaneSetInput),
    WorkPlaneShow(WorkPlaneShowInput),
    /// Round-7 BIM: document phasing, face-based curtain systems and steel
    /// member end modifiers.
    Phasing(PhasingInput),
    CurtainByFace(CurtainByFaceInput),
    Shorten(ShortenInput),
    Miter(MiterInput),
    /// Round-8 BIM: steel end cuts, connection plates, steel automation,
    /// copy/monitor, coordination review and the area color scheme.
    CornerCut(CornerCutInput),
    Cope(CopeInput),
    Connection(ConnectionInput),
    ModifyConnection(ModifyConnectionInput),
    StructuralConnection(StructuralConnectionInput),
    SteelAutomation(SteelAutomationInput),
    CopyMonitor(CopyMonitorInput),
    CoordinationReview,
    ColorScheme(ColorSchemeInput),
    /// Round-9 BIM worksharing: `WORKSETS <name> [ASSIGN]`, `SYNC` and
    /// `RELOADLATEST`.
    Worksets(WorksetsInput),
    Sync,
    ReloadLatest,
    /// Round-10 BIM: non-rectangular wall openings, freestanding openings and
    /// family type parameter editing.
    OpeningProfile(OpeningProfileInput),
    OpeningFree(OpeningFreeInput),
    FamilyTypeEdit(FamilyTypeEditInput),
    /// Round-11 BIM: non-rectangular slab openings, the static schedule and
    /// the static legend.
    OpeningProfileSlab(OpeningProfileSlabInput),
    Schedule(ScheduleInput),
    Legend(LegendInput),
    /// Round-13 BIM: named view templates (`VIEWTEMPLATE SAVE|APPLY|DELETE
    /// <name>` / `VIEWTEMPLATE [LIST]`).
    ViewTemplate(ViewTemplateInput),
    /// Round-14 BIM: design options, the official datum points and the scope
    /// box reference entity.
    DesignOptions(DesignOptionsInput),
    ProjectBasePoint(DatumPointInput),
    SurveyPoint(DatumPointInput),
    ScopeBox(ScopeBoxInput),
    /// Round-15 BIM: named view filters, the boundary/separator reference
    /// lines, the property-line boundary and the keynote annotation.
    ViewFilter(ViewFilterInput),
    RoomSeparator(LineInput),
    AreaBoundary(LineInput),
    PropertyLine(RectInput),
    Keynote(KeynoteInput),
    /// Round-16 BIM: global parameters, the section-box wireframe frame, the
    /// scope-box view crop and the room-tag annotation.
    GlobalParam(GlobalParamInput),
    SectionBox(SectionBoxInput),
    ScopeCrop(ScopeCropInput),
    RoomTag(RoomTagInput),
    /// Round-17 BIM: the leadered keynote annotation and the spot elevation.
    KeynoteLeader(KeynoteLeaderInput),
    SpotElevation(SpotElevationInput),
    /// Round-18 BIM: the keynote library rows, the type-selector switch and
    /// the spot-coordinate annotation.
    KeynoteKey(KeynoteKeyInput),
    SetType(SetTypeInput),
    SpotCoordinate(SpotCoordinateInput),
    /// Round-20 BIM: the static area-tag and space-tag annotations.
    AreaTag(AreaTagInput),
    SpaceTag(SpaceTagInput),
    /// Round-21 BIM: in-place refresh of one static schedule table.
    ScheduleRefresh(ScheduleRefreshInput),
    /// Round-22 BIM: in-place refresh of one static legend table.
    LegendRefresh(LegendRefreshInput),
    /// Round-23 BIM: rename or delete one loaded family type row.
    FamilyType(FamilyTypeInput),
    /// Round-25 BIM: document-level project information.
    ProjectInfo(ProjectInfoInput),
    /// Round-26 BIM: one static assembly grouping marker.
    Assembly(AssemblyInput),
    /// Round-27 BIM: delete an assembly marker or list the stored assemblies.
    AssemblyDelete(AssemblyDeleteInput),
    AssemblyList,
    /// Round-28 BIM: rename one static assembly grouping marker.
    AssemblyRename(AssemblyRenameInput),
    /// Round-31 BIM: one exact vertical mullion solid.
    Mullion(MullionInput),
    /// Round-36 BIM: one exact horizontal mullion solid.
    MullionH(MullionHInput),
    /// Round-45 BIM: one exact curtain-wall grid of mullion solids.
    CurtainGrid(CurtainGridInput),
    /// Round-52 BIM: create one named view from a stored assembly marker.
    AssemblyView(AssemblyViewInput),
}
/// `STAIR <x1> <y1> <x2> <y2> <width> <risers> <riser_height> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct StairInput {
    pub start: Point3,
    pub end: Point3,
    pub width: f64,
    pub risers: u32,
    pub riser_height: f64,
    pub name: Option<String>,
}
/// `RAMP <x1> <y1> <x2> <y2> <width> <rise> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct RampInput {
    pub start: Point3,
    pub end: Point3,
    pub width: f64,
    pub rise: f64,
    pub name: Option<String>,
}
/// `FOOTING <x> <y> <width> <depth> <height> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct FootingInput {
    pub center: Point3,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    pub name: Option<String>,
}
/// `DUCT|CABLETRAY <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct DuctInput {
    pub start: Point3,
    pub end: Point3,
    pub width: f64,
    pub height: f64,
    pub name: Option<String>,
}
/// `PIPE|CONDUIT <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct PipeInput {
    pub start: Point3,
    pub end: Point3,
    pub diameter: f64,
    pub name: Option<String>,
}
/// `BEAM|BRACE <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct MemberInput {
    pub start: Point3,
    pub end: Point3,
    pub width: f64,
    pub height: f64,
    pub name: Option<String>,
}
/// `COLUMN <height> [name]`: one closed profile extruded up by `height`.
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnInput {
    pub height: f64,
    pub name: Option<String>,
}
/// `WALL <x1> <y1> <x2> <y2> <thickness> <height> [name]`.
///
/// The baseline is the wall's centre line; the footprint is `thickness` wide
/// around it and `height` tall from the baseline's z. The typed command carries
/// no z, so it uses the active work plane's elevation (an opened source plan's
/// level); a selected LINE keeps its own z.
#[derive(Debug, Clone, PartialEq)]
pub struct WallInput {
    pub start: Point3,
    pub end: Point3,
    pub thickness: f64,
    pub height: f64,
    pub name: Option<String>,
}
/// `LEVEL <elevation> [name]`: one named horizontal datum at `z = elevation`.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelInput {
    pub elevation: f64,
    pub name: Option<String>,
}
/// `LEVELEDIT <name> ELEVATION <value>` / `NAME <new-name>` / `DELETE`.
///
/// The name is matched case-insensitively against the stored level's
/// `Level Data.Name`. `ELEVATION` and `NAME` update the datum LINE, the label
/// TEXT and the BIM `Level Data` pset in one revision/undo step; `DELETE`
/// removes all three.
#[derive(Debug, Clone, PartialEq)]
pub enum LevelEditInput {
    Elevation { name: String, elevation: f64 },
    Rename { name: String, new_name: String },
    Delete { name: String },
}
/// `GRID <x1> <y1> <x2> <y2> [name]`: one named vertical grid line in the XY
/// plane, drawn with a bubble label at its midpoint.
#[derive(Debug, Clone, PartialEq)]
pub struct GridInput {
    pub start: Point3,
    pub end: Point3,
    pub name: Option<String>,
}
/// `ROOM <name>`: bind the selected closed model-space boundary as one room,
/// writing its area label and BIM identity.
#[derive(Debug, Clone, PartialEq)]
pub struct RoomInput {
    pub name: String,
}
/// `RAILING <x1> <y1> <x2> <y2> <height> <spacing> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct RailingInput {
    pub start: Point3,
    pub end: Point3,
    pub height: f64,
    pub spacing: f64,
    pub name: Option<String>,
}
/// `TRUSS <x1> <y1> <x2> <y2> <height> <panels> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct TrussInput {
    pub start: Point3,
    pub end: Point3,
    pub height: f64,
    pub panels: u32,
    pub name: Option<String>,
}
/// `WALLFOUNDATION <x1> <y1> <x2> <y2> <width> <height> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct WallFoundationInput {
    pub start: Point3,
    pub end: Point3,
    pub width: f64,
    pub height: f64,
    pub name: Option<String>,
}
/// `PILEFOUNDATION <x> <y> <diameter> <depth> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct PileFoundationInput {
    pub center: Point3,
    pub diameter: f64,
    pub depth: f64,
    pub name: Option<String>,
}
/// `REBAR <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct RebarInput {
    pub start: Point3,
    pub end: Point3,
    pub diameter: f64,
    pub name: Option<String>,
}
/// `REBARSET <x1> <y1> <x2> <y2> <bar_length> <diameter> <spacing> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct RebarSetInput {
    pub start: Point3,
    pub end: Point3,
    pub bar_length: f64,
    pub diameter: f64,
    pub spacing: f64,
    pub name: Option<String>,
}
/// `MECHANICALEQUIPMENT|PLUMBINGFIXTURE|ELECTRICALEQUIPMENT|LIGHTINGFIXTURE
/// <x> <y> <width> <depth> <height> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct EquipmentInput {
    pub center: Point3,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
    pub name: Option<String>,
}

/// `DUCTFITTING <x> <y> <z> <width> <arm> <height> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct DuctFittingInput {
    pub corner: Point3,
    pub width: f64,
    pub arm: f64,
    pub height: f64,
    pub name: Option<String>,
}

/// `PIPEFITTING <x> <y> <z> <diameter> <arm> [name]`.
#[derive(Debug, Clone, PartialEq)]
pub struct PipeFittingInput {
    pub corner: Point3,
    pub diameter: f64,
    pub arm: f64,
    pub name: Option<String>,
}

/// `TAG [<x> <y>]`: the optional placed label position; a bare `TAG` leaves
/// `position: None` so the command places the tag from the current selection.
#[derive(Debug, Clone, PartialEq)]
pub struct TagInput {
    pub position: Option<[f64; 2]>,
}

/// `SYMBOL <x> <y> [label]`: one annotation symbol placement with an optional
/// trailing label (the whole remainder, spaces preserved).
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolInput {
    pub origin: Point3,
    pub label: Option<String>,
}

/// `CALLOUT <x1> <y1> <x2> <y2> [name]`: one rectangular callout boundary
/// (both corners at `z = 0`) with an optional name.
#[derive(Debug, Clone, PartialEq)]
pub struct CalloutInput {
    pub first: Point3,
    pub second: Point3,
    pub name: Option<String>,
}

/// `DUPLICATEVIEW <source> <new>`: duplicate one named view under a new name.
#[derive(Debug, Clone, PartialEq)]
pub struct DuplicateViewInput {
    pub source: String,
    pub name: String,
}

/// `TOPOSURFACE [name]`: one topographical surface with an optional name
/// (an absent name auto-names the surface).
#[derive(Debug, Clone, PartialEq)]
pub struct ToposurfaceInput {
    pub name: Option<String>,
}

/// `BUILDINGPAD <x1> <y1> <x2> <y2> <thickness> [name]`: one rectangular
/// building pad (both corners at `z = 0`) with an optional name.
#[derive(Debug, Clone, PartialEq)]
pub struct BuildingPadInput {
    pub first: Point3,
    pub second: Point3,
    pub thickness: f64,
    pub name: Option<String>,
}

/// `MASSINSITU <height> [name]`: one in-place mass volume with an optional
/// name.
#[derive(Debug, Clone, PartialEq)]
pub struct MassInput {
    pub height: f64,
    pub name: Option<String>,
}

/// `COLORFILLLEGEND <x> <y> [title]`: one color-fill legend placed at
/// `origin` (with `z = 0`) and an optional title.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorFillLegendInput {
    pub origin: Point3,
    pub title: Option<String>,
}

/// `PLATE <x1> <y1> <x2> <y2> <thickness> [name]`: one rectangular steel plate
/// (both corners at `z = 0`) with an optional name.
#[derive(Debug, Clone, PartialEq)]
pub struct PlateInput {
    pub first: Point3,
    pub second: Point3,
    pub thickness: f64,
    pub name: Option<String>,
}

/// `BOLTS <x1> <y1> <x2> <y2> <z> <diameter> <length> <count> [name]`: a row of
/// vertical bolts distributed evenly along the horizontal segment.
#[derive(Debug, Clone, PartialEq)]
pub struct BoltsInput {
    pub start: Point3,
    pub end: Point3,
    pub diameter: f64,
    pub length: f64,
    pub count: usize,
    pub name: Option<String>,
}

/// `WELDS <x1> <y1> <z1> <x2> <y2> <z2> <leg> [name]`: one straight fillet
/// weld bead along the segment with a right-isosceles triangular section.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldsInput {
    pub start: Point3,
    pub end: Point3,
    pub leg: f64,
    pub name: Option<String>,
}

/// `PRECASTELEMENT <x1> <y1> <x2> <y2> <thickness> <height> [name]`: one
/// rectangular precast concrete element centred on its horizontal baseline
/// (both endpoints at `z = 0`), extruded up by `height`.
#[derive(Debug, Clone, PartialEq)]
pub struct PrecastElementInput {
    pub first: Point3,
    pub second: Point3,
    pub thickness: f64,
    pub height: f64,
    pub name: Option<String>,
}

/// `PRECASTCONNECTION <x> <y> <z> <size> [name]`: one axis-aligned cube
/// centred on `center`, extruded up by `size`.
#[derive(Debug, Clone, PartialEq)]
pub struct PrecastConnectionInput {
    pub center: Point3,
    pub size: f64,
    pub name: Option<String>,
}

/// `PRECASTSEGMENT <x1> <y1> <x2> <y2> <count> <thickness> <height> [name]`:
/// a horizontal XY baseline (both endpoints at `z = 0`) split into `count`
/// equal rectangular precast panels.
#[derive(Debug, Clone, PartialEq)]
pub struct PrecastSegmentInput {
    pub start: Point3,
    pub end: Point3,
    pub count: usize,
    pub thickness: f64,
    pub height: f64,
    pub name: Option<String>,
}

/// `SITESPLIT <x1> <y1> <x2> <y2> [name]`: a vertical cutting plane defined by
/// two XY points (both at `z = 0`), with an optional base name for the two
/// split surfaces.
#[derive(Debug, Clone, PartialEq)]
pub struct SiteSplitInput {
    pub first: Point3,
    pub second: Point3,
    pub name: Option<String>,
}

/// `COVER <distance> [name]`: the document's default concrete cover setting.
#[derive(Debug, Clone, PartialEq)]
pub struct RebarCoverInput {
    pub distance: f64,
    pub name: Option<String>,
}

/// `WALLBYFACE <thickness> [name]`: extrude one selected planar face into a
/// wall-tagged exact solid.
#[derive(Debug, Clone, PartialEq)]
pub struct WallByFaceInput {
    pub thickness: f64,
    pub name: Option<String>,
}

/// `ROOFBYFACE <thickness> [name]`: extrude one selected planar face into a
/// roof-tagged exact solid.
#[derive(Debug, Clone, PartialEq)]
pub struct RoofByFaceInput {
    pub thickness: f64,
    pub name: Option<String>,
}

/// `WORKPLANESET <X|Y|Z> <offset>`: a world-axis-aligned work plane.
#[derive(Debug, Clone, PartialEq)]
pub struct WorkPlaneSetInput {
    pub axis: String,
    pub offset: f64,
}

/// `WORKPLANESHOW [ON|OFF|TOGGLE]`: the session work-plane grid switch.
#[derive(Debug, Clone, PartialEq)]
pub enum WorkPlaneShowInput {
    On,
    Off,
    Toggle,
}

/// `PHASING <name>`: set or add the document's active project phase.
#[derive(Debug, Clone, PartialEq)]
pub struct PhasingInput {
    pub name: String,
}

/// `CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name]`: a
/// mullion grid of exact solids with optional bay panels on one selected face.
#[derive(Debug, Clone, PartialEq)]
pub struct CurtainByFaceInput {
    pub spacing: f64,
    pub mullion: f64,
    pub depth: f64,
    pub panel: Option<f64>,
    pub name: Option<String>,
}

/// `SHORTEN <START|END> <distance>`: trim one end of a selected steel member.
#[derive(Debug, Clone, PartialEq)]
pub struct ShortenInput {
    pub end: String,
    pub distance: f64,
}

/// `MITER <START|END> <angle_deg>`: bevel one end of a selected steel member.
#[derive(Debug, Clone, PartialEq)]
pub struct MiterInput {
    pub end: String,
    pub angle_deg: f64,
}

/// `CORNERCUT <START|END> <leg>`: cut one vertical corner off a steel member.
#[derive(Debug, Clone, PartialEq)]
pub struct CornerCutInput {
    pub end: String,
    pub leg: f64,
}

/// `COPE <START|END> <depth> <length>`: cope one end of a steel member.
#[derive(Debug, Clone, PartialEq)]
pub struct CopeInput {
    pub end: String,
    pub depth: f64,
    pub length: f64,
}

/// `CONNECTION <type> <width> <height> <thickness> [name]`: a rectangular
/// connection plate between two selected members.
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionInput {
    pub connection_type: String,
    pub width: f64,
    pub height: f64,
    pub thickness: f64,
    pub name: Option<String>,
}

/// `MODIFYCONNECTION <width> <height> <thickness>`: resize one selected
/// structural connection in place.
#[derive(Debug, Clone, PartialEq)]
pub struct ModifyConnectionInput {
    pub width: f64,
    pub height: f64,
    pub thickness: f64,
}

/// `STRUCTURALCONNECTION <type> [name]`: a structural connection plate with
/// member-derived default dimensions.
#[derive(Debug, Clone, PartialEq)]
pub struct StructuralConnectionInput {
    pub connection_type: String,
    pub name: Option<String>,
}

/// `STEELAUTOMATION <width> <height> <thickness> <tolerance>`: add steel
/// connection plates to the selected members.
#[derive(Debug, Clone, PartialEq)]
pub struct SteelAutomationInput {
    pub width: f64,
    pub height: f64,
    pub thickness: f64,
    pub tolerance: f64,
}

/// `COPYMONITOR <dx> <dy> <dz>`: copy selected BIM elements and record a
/// change-monitor marker on each copy.
#[derive(Debug, Clone, PartialEq)]
pub struct CopyMonitorInput {
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
}

/// `COLORSCHEME <label> <min> <max> <color>`: upsert one rule in the
/// document's `"Area"` color scheme.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorSchemeInput {
    pub label: String,
    pub min: f64,
    pub max: f64,
    pub color: String,
}

/// `WORKSETS <name> [ASSIGN]`: set or add the document's active workset and
/// optionally assign the current selection to it.
#[derive(Debug, Clone, PartialEq)]
pub struct WorksetsInput {
    pub name: String,
    pub assign: bool,
}

/// `OPENINGPROFILE <offset> <width> <height> <sill> <CIRCLE|ELLIPSE|ARCH>`:
/// one non-rectangular opening cut into the selected wall.
#[derive(Debug, Clone, PartialEq)]
pub struct OpeningProfileInput {
    pub offset: f64,
    pub width: f64,
    pub height: f64,
    pub sill: f64,
    pub shape: String,
}

/// `OPENINGFREE <x> <y> <z> <width> <depth> <height>`: one freestanding
/// opening box cut out of the selected exact bodies.
#[derive(Debug, Clone, PartialEq)]
pub struct OpeningFreeInput {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub width: f64,
    pub depth: f64,
    pub height: f64,
}

/// `FAMILYTYPEEDIT <family> <type> <parameter> <value>`: edit one parameter
/// value of a loaded BIM family type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyTypeEditInput {
    pub family: String,
    pub type_name: String,
    pub parameter: String,
    pub value: String,
}

/// `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth> <CIRCLE|ELLIPSE>`:
/// one non-rectangular opening cut into the selected floor/roof slab.
#[derive(Debug, Clone, PartialEq)]
pub struct OpeningProfileSlabInput {
    pub host_kind: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub depth: f64,
    pub shape: String,
}

/// `SCHEDULE <x> <y> [title]`: one static model-space category/count schedule.
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduleInput {
    pub x: f64,
    pub y: f64,
    pub title: Option<String>,
}

/// `SCHEDULEREFRESH <name...>`: rebuild one static model-space category/count
/// schedule in place.
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduleRefreshInput {
    pub name: String,
}

/// `LEGENDREFRESH <name...>`: rebuild one static model-space family/type
/// legend in place.
#[derive(Debug, Clone, PartialEq)]
pub struct LegendRefreshInput {
    pub name: String,
}

/// `LEGEND <x> <y> [title]`: one static model-space family/type legend.
#[derive(Debug, Clone, PartialEq)]
pub struct LegendInput {
    pub x: f64,
    pub y: f64,
    pub title: Option<String>,
}

/// `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` / `VIEWTEMPLATE [LIST]`: the action
/// word (matched case-insensitively by the host) and the optional template name
/// (the remaining text, trimmed; names may contain spaces).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewTemplateInput {
    pub action: String,
    pub name: Option<String>,
}

/// `DESIGNOPTIONS <name> [ASSIGN]`: the option name (trimmed, may contain
/// spaces; the parser removes a trailing `ASSIGN`) and whether the current
/// selection is assigned to it.
#[derive(Debug, Clone, PartialEq)]
pub struct DesignOptionsInput {
    pub name: String,
    pub assign: bool,
}

/// `PROJECTBASEPOINT <x> <y> <z>` / `SURVEYPOINT <x> <y> <z>`: one datum point
/// coordinate in drawing units.
#[derive(Debug, Clone, PartialEq)]
pub struct DatumPointInput {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

/// `SCOPEBOX <x1> <y1> <x2> <y2> [name]`: the two plan corners and the
/// optional box name (omitted uses the host's auto name).
#[derive(Debug, Clone, PartialEq)]
pub struct ScopeBoxInput {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
    pub name: Option<String>,
}

/// `VIEWFILTER ADD|DELETE|APPLY|CLEAR|LIST`: the action word (matched
/// case-insensitively by the host) plus the optional filter name, category and
/// optional `PARAM <parameter> <value>` condition pair (`ADD` carries name and
/// category, plus both parameter and value or neither; `DELETE`/`APPLY` carry a
/// name only; `CLEAR`/`LIST` carry nothing).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewFilterInput {
    pub action: String,
    pub name: Option<String>,
    pub category: Option<String>,
    pub parameter: Option<String>,
    pub value: Option<String>,
}

/// `ROOMSEPARATOR|AREABOUNDARY <x1> <y1> <x2> <y2>`: the two plan endpoints of
/// one static reference line at `z = 0`.
#[derive(Debug, Clone, PartialEq)]
pub struct LineInput {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

/// `PROPERTYLINE <x> <y> <width> <height>`: the lower-left origin and the
/// positive extents of one closed rectangular property-line boundary.
#[derive(Debug, Clone, PartialEq)]
pub struct RectInput {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// `KEYNOTE <x> <y> <key>`: the left/bottom anchor of one static keynote text
/// and its single-token key (case preserved).
#[derive(Debug, Clone, PartialEq)]
pub struct KeynoteInput {
    pub x: f64,
    pub y: f64,
    pub key: String,
}

/// `GLOBALPARAM ADD|SET <name> <formula...>` / `DELETE <name>` / `LIST`: the
/// action word (matched case-insensitively by the host) plus the optional
/// parameter name and formula.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlobalParamInput {
    pub action: String,
    pub name: Option<String>,
    pub formula: Option<String>,
}

/// `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>`: the two opposite corners of
/// one static axis-aligned section-box reference frame.
#[derive(Debug, Clone, PartialEq)]
pub struct SectionBoxInput {
    pub x1: f64,
    pub y1: f64,
    pub z1: f64,
    pub x2: f64,
    pub y2: f64,
    pub z2: f64,
}

/// `SCOPECROP <name...>`: the trimmed name of the scope box whose plan bounds
/// crop the active 2D viewport (may contain internal spaces).
#[derive(Debug, Clone, PartialEq)]
pub struct ScopeCropInput {
    pub name: String,
}

/// `ROOMTAG <x> <y> <name...>`: the left/bottom anchor of one static room-tag
/// annotation and its trimmed room name (may contain internal spaces).
#[derive(Debug, Clone, PartialEq)]
pub struct RoomTagInput {
    pub x: f64,
    pub y: f64,
    pub name: String,
}

/// `AREATAG <x> <y> <name...>`: the left/bottom anchor of one static area-tag
/// annotation and its trimmed area name (may contain internal spaces).
#[derive(Debug, Clone, PartialEq)]
pub struct AreaTagInput {
    pub x: f64,
    pub y: f64,
    pub name: String,
}

/// `SPACETAG <x> <y> <name...>`: the left/bottom anchor of one static
/// space-tag annotation and its trimmed space name (may contain internal
/// spaces).
#[derive(Debug, Clone, PartialEq)]
pub struct SpaceTagInput {
    pub x: f64,
    pub y: f64,
    pub name: String,
}

/// `KEYNOTELEADER <x> <y> <dx> <dy> <key>`: the anchor `(x, y)`, the label
/// offset `(dx, dy)` and the single-token key (case preserved).
#[derive(Debug, Clone, PartialEq)]
pub struct KeynoteLeaderInput {
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
    pub key: String,
}

/// `SPOTELEVATION <x> <y>`: the insertion point of one static spot-elevation
/// annotation (the elevation comes from the active viewport work plane).
#[derive(Debug, Clone, PartialEq)]
pub struct SpotElevationInput {
    pub x: f64,
    pub y: f64,
}

/// `KEYNOTEKEY ADD <key> <text...>|DELETE <key>|LIST`: the action word and the
/// optional key/text selector of the document keynote-library write.
#[derive(Debug, Clone, PartialEq)]
pub struct KeynoteKeyInput {
    pub action: String,
    pub key: Option<String>,
    pub text: Option<String>,
}

/// `SETTYPE <family> <type>`: the family/type selector pair for switching the
/// selected BIM elements to a loaded family type definition.
#[derive(Debug, Clone, PartialEq)]
pub struct SetTypeInput {
    pub family: String,
    pub type_name: String,
}

/// `SPOTCOORDINATE <x> <y>`: the model-space insertion point of one static
/// spot-coordinate annotation.
#[derive(Debug, Clone, PartialEq)]
pub struct SpotCoordinateInput {
    pub x: f64,
    pub y: f64,
}

/// `DOOR <offset> <width> <height>` / `WINDOW <offset> <width> <height> <sill>` /
/// `OPENING <offset> <width> <height> <sill>`: one hosted opening in the
/// **selected** wall body.
///
/// `offset` is measured along the wall's stored baseline from its start point to
/// the opening's centre; `sill` is the opening's bottom elevation (a door has
/// none and starts at the wall base).
#[derive(Debug, Clone, PartialEq)]
pub struct HostedOpeningInput {
    pub offset: f64,
    pub width: f64,
    pub height: f64,
    pub sill: f64,
}

/// `OPENING FLOOR <x> <y> <width> <depth>` /
/// `OPENING ROOF <x> <y> <width> <depth>`: one leaf-less rectangular opening
/// cut through the **selected** floor/roof slab body.
///
/// `x`/`y` is the opening centre in world coordinates; `width` runs along world
/// X and `depth` along world Y. The host's stored thickness and exact B-rep
/// extents locate the vertical cutter through the full slab thickness.
#[derive(Debug, Clone, PartialEq)]
pub struct SlabOpeningInput {
    pub center_x: f64,
    pub center_y: f64,
    pub width: f64,
    pub depth: f64,
}

/// `FLOOR <thickness>` / `ROOF <thickness>`: extrude the selected closed
/// profile along the world Z axis and tag the resulting body.
#[derive(Debug, Clone, PartialEq)]
pub struct SlabInput {
    pub thickness: f64,
}

/// `ELEVATION <name> <FRONT|BACK|LEFT|RIGHT|TOP>`: define one named elevation
/// of the model's bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct ElevationInput {
    pub name: String,
    pub direction: String,
}

/// `WELDSYMBOL <kind> <length> <angle> [LEADER <x> <y>]`: one weld symbol
/// row's inputs. `leader` is a paper-space target for the optional leader
/// line and V arrowhead; it drives only the paper geometry of this write and
/// is not stored in `tables/weldment-symbols.json`.
///
/// Lives here (with the other typed payload structs) so `CommandPayload` stays
/// one line shorter than an inline struct variant would need.
#[derive(Debug, Clone, PartialEq)]
pub struct WeldSymbolInput {
    pub kind: String,
    pub length: f64,
    pub angle: f64,
    /// Optional paper-space leader target `[x, y]`; `None` writes no leader.
    pub leader: Option<[f64; 2]>,
}

/// One typed `VIEWRANGE` edit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ViewRangeCommand {
    Top(f64),
    Cut(f64),
    Bottom(f64),
    Depth(f64),
    /// `SET <top> <cut> <bottom> <depth>` (the crop is preserved).
    Set {
        top: f64,
        cut: f64,
        bottom: f64,
        depth: f64,
    },
    /// `CROP x1 y1 x2 y2` or `CROP OFF`.
    Crop(Option<cad_domain::ViewCrop>),
    /// `VIEWRANGE OFF`: clear the whole plan range.
    Clear,
}
