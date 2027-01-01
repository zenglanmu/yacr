// file-size-exempt: single const table cannot be split across files
//! The typed-argument selector table, split out of `commands.rs` so that
//! file stays under the 1000-line code gate.

use super::super::geographiclocation::GEOGRAPHICLOCATION_SELECTOR;
use super::*;

/// `MATE COINCIDENT|PARALLEL|PERPENDICULAR|LOCK|LOCKROTATION|CONCENTRIC|TANGENT|SYMMETRIC|DISTANCE <v>|ANGLE <deg>`:
/// the typed assembly mate.
pub const MATE_SELECTOR: &str = "MATE";
/// `INSERTCOMPONENT [<name>] <x> <y> [Z <z>] [ROTATE <deg>] [SCALE <factor>]`: the
/// typed component placement.
pub const INSERTCOMPONENT_SELECTOR: &str = "INSERTCOMPONENT";
/// `REPLACECOMPONENT <name>`: retarget the selected components to one block.
pub const REPLACECOMPONENT_SELECTOR: &str = "REPLACECOMPONENT";
/// `COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>` or
/// `COMPONENTPATTERN CIRCULAR <count> <angle_deg> <cx> <cy> <cz>`: linear or
/// circular component copies.
pub const COMPONENTPATTERN_SELECTOR: &str = "COMPONENTPATTERN";
/// `MIRRORCOMPONENT <X|Y|Z> [<offset>]`: mirrored component copies across a world plane.
pub const MIRRORCOMPONENT_SELECTOR: &str = "MIRRORCOMPONENT";
/// `EXPLODEASSEMBLY <dx> <dy> <dz>`: translate the selected components along an
/// explicit world direction.
pub const EXPLODEASSEMBLY_SELECTOR: &str = "EXPLODEASSEMBLY";
/// `DATUMPLANE <X|Y|Z> <offset> [name]`: the typed reference plane.
pub const DATUMPLANE_SELECTOR: &str = "DATUMPLANE";
/// `DATUMAXIS <X|Y|Z> <offset> [name]`: the typed reference axis.
pub const DATUMAXIS_SELECTOR: &str = "DATUMAXIS";
/// `DRAFTCHECK <X|Y|Z> [<min-deg>]`: the typed draft analysis.
pub const DRAFTCHECK_SELECTOR: &str = "DRAFTCHECK";
/// `INTERFERENCECHECK [IGNOREHIDDEN]`: the optional hidden body/mesh filter.
pub const INTERFERENCECHECK_SELECTOR: &str = "INTERFERENCECHECK";
/// `WALL <x1> <y1> <x2> <y2> <thickness> <height> [name]`: one exact wall.
pub const WALL_SELECTOR: &str = "WALL";
/// `LEVEL <elevation> [name]`: one named horizontal datum.
pub const LEVEL_SELECTOR: &str = "LEVEL";
/// `LEVELEDIT <name> ELEVATION|NAME|DELETE ...`: edit/delete a level datum.
pub const LEVELEDIT_SELECTOR: &str = "LEVELEDIT";
/// `GRIDLINE <x1> <y1> <x2> <y2> [name]`: one named grid line.
pub const GRIDLINE_SELECTOR: &str = "GRIDLINE";
/// `ROOM <name>`: bind the selected closed boundary as one room.
pub const ROOM_SELECTOR: &str = "ROOM";
/// `ELEVATION <name> <DIR>`: define one named elevation view.
pub const ELEVATION_SELECTOR: &str = "ELEVATION";
/// `DOOR <offset> <width> <height>`: one hosted opening.
pub const DOOR_SELECTOR: &str = "DOOR";
/// `WINDOW <offset> <width> <height> <sill>`: one hosted opening.
pub const WINDOW_SELECTOR: &str = "WINDOW";
/// `OPENING <offset> <width> <height> <sill>` (wall) /
/// `OPENING FLOOR|ROOF <x> <y> <width> <depth>` (slab): one leaf-less
/// rectangular hosted opening.
pub const OPENING_SELECTOR: &str = "OPENING";
/// `FLOOR [thickness]`: one slab from the selected profile.
pub const FLOOR_SELECTOR: &str = "FLOOR";
/// `ROOF [thickness]`: one slab from the selected profile.
pub const ROOF_SELECTOR: &str = "ROOF";
/// `BEAM <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]`.
pub const BEAM_SELECTOR: &str = "BEAM";
/// `BRACE <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]`.
pub const BRACE_SELECTOR: &str = "BRACE";
/// `COLUMN <height> [name]`: the selected closed profile extruded up.
pub const COLUMN_SELECTOR: &str = "COLUMN";
/// `THICKEN <distance>`: the typed sheet-to-solid offset.
pub const THICKEN_SELECTOR: &str = "THICKEN";
/// `MAKE2D ...`: the typed 2D projection with hidden-line removal.
pub const MAKE2D_SELECTOR: &str = "MAKE2D";
/// `FLATSHOT` typed options (Round 63): `REPLACE` (delete the selected sources
/// and insert the reference in one transaction) or `EXPORT <path.dxf>` (write
/// the flattened result to a DXF file; read-only). The bare `FLATSHOT` keeps
/// the Round 62 payload-free path.
pub const FLATSHOT_SELECTOR: &str = "FLATSHOT";
/// `RECTANG <width>,<height>` (or space-separated): the typed rectangle extents.
pub const RECTANG_SELECTOR: &str = "RECTANG";
/// `SCALE AXES <x> <y> <z>`: the per-axis scale of the current selection.
pub const SCALE_SELECTOR: &str = "SCALE";
/// `CEILING <thickness>`: one slab from the selected profile.
pub const CEILING_SELECTOR: &str = "CEILING";
/// `STAIR <x1> <y1> <x2> <y2> <width> <risers> <riser_height> [name]`.
pub const STAIR_SELECTOR: &str = "STAIR";
/// `RAMP <x1> <y1> <x2> <y2> <width> <rise> [name]`.
pub const RAMP_SELECTOR: &str = "RAMP";
/// `FOOTING <x> <y> <width> <depth> <height> [name]`.
pub const FOOTING_SELECTOR: &str = "FOOTING";
/// `DUCT <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]`.
pub const DUCT_SELECTOR: &str = "DUCT";
/// `CABLETRAY <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]`.
pub const CABLETRAY_SELECTOR: &str = "CABLETRAY";
/// `PIPE <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`.
pub const PIPE_SELECTOR: &str = "PIPE";
/// `CONDUIT <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`.
pub const CONDUIT_SELECTOR: &str = "CONDUIT";
/// `BIMAREA <name>`: bind the selected closed boundary as one area region.
pub const BIMAREA_SELECTOR: &str = "BIMAREA";
/// `BIMSPACE <name>`: bind the selected closed boundary as one space region.
pub const BIMSPACE_SELECTOR: &str = "BIMSPACE";
/// `RAILING <x1> <y1> <x2> <y2> <height> <spacing> [name]`.
pub const RAILING_SELECTOR: &str = "RAILING";
/// `TRUSS <x1> <y1> <x2> <y2> <height> <panels> [name]`.
pub const TRUSS_SELECTOR: &str = "TRUSS";
/// `WALLFOUNDATION <x1> <y1> <x2> <y2> <width> <height> [name]`.
pub const WALLFOUNDATION_SELECTOR: &str = "WALLFOUNDATION";
/// `PILEFOUNDATION <x> <y> <diameter> <depth> [name]`.
pub const PILEFOUNDATION_SELECTOR: &str = "PILEFOUNDATION";
/// `REBAR <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`.
pub const REBAR_SELECTOR: &str = "REBAR";
/// `REBARSET <x1> <y1> <x2> <y2> <bar_length> <diameter> <spacing> [name]`.
pub const REBARSET_SELECTOR: &str = "REBARSET";
/// `MECHANICALEQUIPMENT <x> <y> <width> <depth> <height> [name]`.
pub const MECHANICALEQUIPMENT_SELECTOR: &str = "MECHANICALEQUIPMENT";
/// `PLUMBINGFIXTURE <x> <y> <width> <depth> <height> [name]`.
pub const PLUMBINGFIXTURE_SELECTOR: &str = "PLUMBINGFIXTURE";
/// `ELECTRICALEQUIPMENT <x> <y> <width> <depth> <height> [name]`.
pub const ELECTRICALEQUIPMENT_SELECTOR: &str = "ELECTRICALEQUIPMENT";
/// `LIGHTINGFIXTURE <x> <y> <width> <depth> <height> [name]`.
pub const LIGHTINGFIXTURE_SELECTOR: &str = "LIGHTINGFIXTURE";
/// `DUCTFITTING <x> <y> <z> <width> <arm> <height> [name]`.
pub const DUCTFITTING_SELECTOR: &str = "DUCTFITTING";
/// `PIPEFITTING <x> <y> <z> <diameter> <arm> [name]`.
pub const PIPEFITTING_SELECTOR: &str = "PIPEFITTING";
/// `TAG [<x> <y>]`: place a tag for the current selection.
pub const TAG_SELECTOR: &str = "TAG";
/// `SYMBOL <x> <y> [label]`: place an annotation symbol.
pub const SYMBOL_SELECTOR: &str = "SYMBOL";
/// `CALLOUT <x1> <y1> <x2> <y2> [name]`: one rectangular callout boundary.
pub const CALLOUT_SELECTOR: &str = "CALLOUT";
/// `DUPLICATEVIEW <source> <new>`: duplicate one named view.
pub const DUPLICATEVIEW_SELECTOR: &str = "DUPLICATEVIEW";
/// `TOPOSURFACE [name]`: one topographical surface.
pub const TOPOSURFACE_SELECTOR: &str = "TOPOSURFACE";
/// `BUILDINGPAD <x1> <y1> <x2> <y2> <thickness> [name]`: one building pad.
pub const BUILDINGPAD_SELECTOR: &str = "BUILDINGPAD";
/// `BIMZONE <name>`: bind the selected closed boundary as one zone region.
pub const BIMZONE_SELECTOR: &str = "BIMZONE";
/// `HVACZONE <name>`: bind the selected closed boundary as one HVAC zone.
pub const HVACZONE_SELECTOR: &str = "HVACZONE";
/// `MASSINSITU <height> [name]`: one in-place mass.
pub const MASSINSITU_SELECTOR: &str = "MASSINSITU";
/// `MATERIALTAG [<x> <y>]`: tag the current selection or place a material tag.
pub const MATERIALTAG_SELECTOR: &str = "MATERIALTAG";
/// `COLORFILLLEGEND <x> <y> [title]`: one color-fill legend.
pub const COLORFILLLEGEND_SELECTOR: &str = "COLORFILLLEGEND";
/// `PLATE <x1> <y1> <x2> <y2> <thickness> [name]`: one rectangular steel plate.
pub const PLATE_SELECTOR: &str = "PLATE";
/// `BOLTS <x1> <y1> <x2> <y2> <z> <diameter> <length> <count> [name]`: a row of
/// vertical steel bolts.
pub const BOLTS_SELECTOR: &str = "BOLTS";
/// `WELDS <x1> <y1> <z1> <x2> <y2> <z2> <leg> [name]`: one straight fillet-weld
/// bead.
pub const WELDS_SELECTOR: &str = "WELDS";
/// `PRECASTELEMENT <x1> <y1> <x2> <y2> <thickness> <height> [name]`: one
/// rectangular precast concrete element.
pub const PRECASTELEMENT_SELECTOR: &str = "PRECASTELEMENT";
/// `PRECASTREBAR <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`: one straight
/// precast reinforcing bar.
pub const PRECASTREBAR_SELECTOR: &str = "PRECASTREBAR";
/// `PRECASTCONNECTION <x> <y> <z> <size> [name]`: one cube precast connection.
pub const PRECASTCONNECTION_SELECTOR: &str = "PRECASTCONNECTION";
/// `PRECASTSEGMENT <x1> <y1> <x2> <y2> <count> <thickness> <height> [name]`:
/// a segmented row of precast panels.
pub const PRECASTSEGMENT_SELECTOR: &str = "PRECASTSEGMENT";
/// `SITESPLIT <x1> <y1> <x2> <y2> [name]`: split the selected topographical
/// surface mesh along a vertical cutting plane.
pub const SITESPLIT_SELECTOR: &str = "SITESPLIT";
/// `COVER <distance> [name]`: the document's default concrete cover setting.
pub const COVER_SELECTOR: &str = "COVER";
/// `WALLBYFACE <thickness> [name]`: one wall extruded from a selected planar face.
pub const WALLBYFACE_SELECTOR: &str = "WALLBYFACE";
/// `ROOFBYFACE <thickness> [name]`: one roof extruded from a selected planar face.
pub const ROOFBYFACE_SELECTOR: &str = "ROOFBYFACE";
/// `WORKPLANESET <X|Y|Z> <offset>`: set the active viewport work plane.
pub const WORKPLANESET_SELECTOR: &str = "WORKPLANESET";
/// `WORKPLANESHOW [ON|OFF|TOGGLE]`: the session work-plane grid switch.
pub const WORKPLANESHOW_SELECTOR: &str = "WORKPLANESHOW";
/// `PHASING <name>`: set or add the document's active project phase.
pub const PHASING_SELECTOR: &str = "PHASING";
/// `CURTAINBYFACE <spacing> <mullion> <depth> [PANEL <thickness>] [name...]`:
/// a curtain mullion grid on one selected planar face, with an optional panel
/// fill thickness.
pub const CURTAINBYFACE_SELECTOR: &str = "CURTAINBYFACE";
/// `SHORTEN <START|END> <distance>`: trim one end of a selected steel member.
pub const SHORTEN_SELECTOR: &str = "SHORTEN";
/// `MITER <START|END> <angle_deg>`: bevel one end of a selected steel member.
pub const MITER_SELECTOR: &str = "MITER";
/// `CORNERCUT <START|END> <leg>`: cut one vertical corner off a steel end.
pub const CORNERCUT_SELECTOR: &str = "CORNERCUT";
/// `COPE <START|END> <depth> <length>`: cope one end of a steel member.
pub const COPE_SELECTOR: &str = "COPE";
/// `CONNECTION <type> <width> <height> <thickness> [name]`: a connection plate
/// between two selected members.
pub const CONNECTION_SELECTOR: &str = "CONNECTION";
/// `MODIFYCONNECTION <width> <height> <thickness>`: resize one selected
/// structural connection in place.
pub const MODIFYCONNECTION_SELECTOR: &str = "MODIFYCONNECTION";
/// `STRUCTURALCONNECTION <type> [name]`: a structural connection plate with
/// member-derived default dimensions.
pub const STRUCTURALCONNECTION_SELECTOR: &str = "STRUCTURALCONNECTION";
/// `STEELAUTOMATION <width> <height> <thickness> <tolerance>`: add steel
/// connection plates to the selected members.
pub const STEELAUTOMATION_SELECTOR: &str = "STEELAUTOMATION";
/// `COPYMONITOR <dx> <dy> <dz>`: copy selected BIM elements and record a
/// change-monitor marker on each copy.
pub const COPYMONITOR_SELECTOR: &str = "COPYMONITOR";
/// `COORDINATIONREVIEW`: read-only report of copied elements whose source is
/// missing or changed (bare; no argument).
pub const COORDINATIONREVIEW_SELECTOR: &str = "COORDINATIONREVIEW";
/// `COLORSCHEME <label> <min> <max> <color>`: upsert one rule in the document's
/// `"Area"` color scheme.
pub const COLORSCHEME_SELECTOR: &str = "COLORSCHEME";
/// `WORKSETS <name> [ASSIGN]`: set or add the document's active workset and
/// optionally assign the current selection to it.
pub const WORKSETS_SELECTOR: &str = "WORKSETS";
/// `SYNC`: store the current drawing revision as the worksets record's synced
/// revision (bare; no argument).
pub const SYNC_SELECTOR: &str = "SYNC";
/// `RELOADLATEST`: undo recorded drawing steps back to the last synced revision
/// (bare; no argument).
pub const RELOADLATEST_SELECTOR: &str = "RELOADLATEST";
/// `OPENINGPROFILE <offset> <width> <height> <sill> <CIRCLE|ELLIPSE|ARCH>`:
/// one non-rectangular opening cut into the selected wall.
pub const OPENINGPROFILE_SELECTOR: &str = "OPENINGPROFILE";
/// `OPENINGFREE <x> <y> <z> <width> <depth> <height>`: one freestanding
/// opening box cut out of the selected exact bodies.
pub const OPENINGFREE_SELECTOR: &str = "OPENINGFREE";
/// `FAMILYTYPEEDIT <family> <type> <parameter> <value>`: edit one parameter of
/// a loaded BIM family type.
pub const FAMILYTYPEEDIT_SELECTOR: &str = "FAMILYTYPEEDIT";
/// `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth>
/// <CIRCLE|ELLIPSE>`: one non-rectangular opening cut into the selected
/// floor/roof slab.
pub const OPENINGPROFILESLAB_SELECTOR: &str = "OPENINGPROFILESLAB";
/// `SCHEDULE <x> <y> [title]`: one static model-space category/count schedule.
pub const SCHEDULE_SELECTOR: &str = "SCHEDULE";
/// `LEGEND <x> <y> [title]`: one static model-space family/type legend.
pub const LEGEND_SELECTOR: &str = "LEGEND";
/// `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` / `VIEWTEMPLATE [LIST]`: named view
/// templates stored in `tables/view-templates.json`.
pub const VIEWTEMPLATE_SELECTOR: &str = "VIEWTEMPLATE";
/// `DESIGNOPTIONS <name> [ASSIGN]`: set the active design option, add a new
/// option and optionally assign the current selection to it.
pub const DESIGNOPTIONS_SELECTOR: &str = "DESIGNOPTIONS";
/// `PROJECTBASEPOINT <x> <y> <z>`: create or move the project base point.
pub const PROJECTBASEPOINT_SELECTOR: &str = "PROJECTBASEPOINT";
/// `SURVEYPOINT <x> <y> <z>`: create or move the survey point.
pub const SURVEYPOINT_SELECTOR: &str = "SURVEYPOINT";
/// `SCOPEBOX <x1> <y1> <x2> <y2> [name]`: create one static named scope box.
pub const SCOPEBOX_SELECTOR: &str = "SCOPEBOX";
/// `VIEWFILTER ADD|DELETE|APPLY|CLEAR|LIST`: named BIM view filters stored in
/// `tables/view-filters.json`; APPLY/CLEAR change only the session hidden set.
pub const VIEWFILTER_SELECTOR: &str = "VIEWFILTER";
/// `ROOMSEPARATOR <x1> <y1> <x2> <y2>`: create one static room-separator line.
pub const ROOMSEPARATOR_SELECTOR: &str = "ROOMSEPARATOR";
/// `AREABOUNDARY <x1> <y1> <x2> <y2>`: create one static area-boundary line.
pub const AREABOUNDARY_SELECTOR: &str = "AREABOUNDARY";
/// `PROPERTYLINE <x> <y> <width> <height>`: create one closed rectangular
/// property-line boundary.
pub const PROPERTYLINE_SELECTOR: &str = "PROPERTYLINE";
/// `KEYNOTE <x> <y> <key>`: create one static model-space keynote annotation.
pub const KEYNOTE_SELECTOR: &str = "KEYNOTE";
/// `GLOBALPARAM ADD|SET|DELETE|LIST`: manage the document's global-parameter
/// formulas stored in `tables/global-parameters.json`.
pub const GLOBALPARAM_SELECTOR: &str = "GLOBALPARAM";
/// `SECTIONBOX <x1> <y1> <z1> <x2> <y2> <z2>`: create one static 3D
/// section-box wireframe reference frame.
pub const SECTIONBOX_SELECTOR: &str = "SECTIONBOX";
/// `SCOPECROP <name...>`: crop the active 2D plan viewport to a named scope
/// box's XY rectangle (view state only).
pub const SCOPECROP_SELECTOR: &str = "SCOPECROP";
/// `ROOMTAG <x> <y> <name...>`: create one static model-space room-tag
/// annotation.
pub const ROOMTAG_SELECTOR: &str = "ROOMTAG";
/// `KEYNOTELEADER <x> <y> <dx> <dy> <key>`: create one static model-space
/// keynote text plus its leader line.
pub const KEYNOTELEADER_SELECTOR: &str = "KEYNOTELEADER";
/// `SPOTELEVATION <x> <y>`: create one static model-space spot-elevation text
/// whose value comes from the active viewport work plane.
pub const SPOTELEVATION_SELECTOR: &str = "SPOTELEVATION";
/// `KEYNOTEKEY ADD <key> <text...>|DELETE <key>|LIST`: manage the document's
/// keynote library rows (`tables/keynote-library.json`) and report them.
pub const KEYNOTEKEY_SELECTOR: &str = "KEYNOTEKEY";
/// `SETTYPE <family> <type>`: switch the selected BIM elements to a loaded
/// family type definition.
pub const SETTYPE_SELECTOR: &str = "SETTYPE";
/// `SPOTCOORDINATE <x> <y>`: create one static model-space spot-coordinate
/// text annotation.
pub const SPOTCOORDINATE_SELECTOR: &str = "SPOTCOORDINATE";
/// `AREATAG <x> <y> <name...>`: create one static model-space area-tag
/// annotation.
pub const AREATAG_SELECTOR: &str = "AREATAG";
/// `SPACETAG <x> <y> <name...>`: create one static model-space space-tag
/// annotation.
pub const SPACETAG_SELECTOR: &str = "SPACETAG";
/// `SCHEDULEREFRESH <name...>`: rebuild one static model-space schedule table
/// in place.
pub const SCHEDULEREFRESH_SELECTOR: &str = "SCHEDULEREFRESH";
/// `LEGENDREFRESH <name...>`: rebuild one static model-space legend table in
/// place.
pub const LEGENDREFRESH_SELECTOR: &str = "LEGENDREFRESH";
/// `FAMILYTYPE DELETE <family> <type>` / `FAMILYTYPE RENAME <family> <type>
/// <new-type>`: rename or delete one loaded family type row.
pub const FAMILYTYPE_SELECTOR: &str = "FAMILYTYPE";
/// `PROJECTINFO LIST` / `PROJECTINFO SET <field> <value...>` /
/// `PROJECTINFO CLEAR <field>`: read or edit the document-level project
/// information.
pub const PROJECTINFO_SELECTOR: &str = "PROJECTINFO";
/// `ASSEMBLY <name...>`: create one static model-space assembly grouping
/// marker for the selected BIM elements.
pub const ASSEMBLY_SELECTOR: &str = "ASSEMBLY";
/// `ASSEMBLYDELETE <name...>`: delete one static model-space assembly grouping
/// marker and its BIM block.
pub const ASSEMBLYDELETE_SELECTOR: &str = "ASSEMBLYDELETE";
/// `ASSEMBLYLIST`: list the stored static model-space assembly grouping
/// markers (read-only).
pub const ASSEMBLYLIST_SELECTOR: &str = "ASSEMBLYLIST";
/// `ASSEMBLYRENAME <old> <new>`: rename one static model-space assembly
/// grouping marker in place.
pub const ASSEMBLYRENAME_SELECTOR: &str = "ASSEMBLYRENAME";
/// `MULLION <x> <y> <z> <height> <width> <depth> [name...]`: create one exact
/// vertical mullion solid with its BIM identity.
pub const MULLION_SELECTOR: &str = "MULLION";
/// `MULLIONH <x> <y> <z> <length> <height> <depth> [name...]`: create one
/// exact horizontal mullion solid with its BIM identity.
pub const MULLIONH_SELECTOR: &str = "MULLIONH";
/// `CURTAINGRID <x> <y> <z> <width> <height> <spacing> <mullion> <depth>
/// [PANEL <thickness>] [XPOS <x>...] [ZPOS <z>...] [MATERIAL <material...>]
/// [NAME <name...>]`: create one exact curtain-wall grid of mullion solids
/// with their BIM identities, optionally filled with panels, a panel
/// material, custom grid lines and/or a group name.
pub const CURTAINGRID_SELECTOR: &str = "CURTAINGRID";
/// `ASSEMBLYVIEW <name...>`: create one named view from a stored assembly
/// grouping marker.
pub const ASSEMBLYVIEW_SELECTOR: &str = "ASSEMBLYVIEW";

/// The selectors that accept a **typed argument** on the command line.
///
/// An argument is admitted by its base selector and then validated against its
/// own grammar; it is **not** a new [`CommandId`] and there is no second IPC.
/// Every other selector stays name-only, so `LINE 2` is the ordinary
/// unsupported-name refusal.
///
/// * [`ARGUMENT_SELECTOR`] (`ZOOM`): a positive factor, `nX`, `nXP` or
///   `ALL`/`EXTENTS`/`WINDOW`/`PREVIOUS`/`OBJECT` ([`parse_zoom_argument`]);
/// * [`SNAPUNIT_SELECTOR`] / [`PDMODE_SELECTOR`] / [`PDSIZE_SELECTOR`]: one
///   positive spacing / one integer / one signed decimal, in that order;
/// * [`SPACE_SELECTOR`] (`SPACE`): `MODEL`, `#<u128>` or a layout display name,
///   resolved against the authoritative drawing by the session;
/// * [`TORIENT_SELECTOR`] (`TORIENT`): one finite angle in degrees or
///   `REVERSE`/`R` ([`parse_torient_argument`]);
/// * [`TCASE_SELECTOR`] (`TCASE`): one case mode ([`parse_tcase_argument`]);
/// * [`DIMSPACE_SELECTOR`] (`DIMSPACE`): one non-negative finite spacing (`0`
///   aligns) or Auto ([`super::dim_arguments::parse_dimspace_argument`]).
///
/// PEDIT/HATCHEDIT/MEASUREGEOM take one declared option; the text batch takes
/// `<H> <V>`, a factor, an edge word, a numbering run or a shape; the layer
/// batch takes its layer-state/laywalk/ltscale/layerpmode grammars, `LAYFRZ`'s
/// `VP [<index>,...]` viewport scope ([`parse_layfrz_argument`]) and
/// `-LAYER`'s write options ([`parse_dash_layer_argument`]); a bare selector is
/// refused by name, never defaulted.
pub const ARGUMENT_SELECTORS: &[&str] = &[
    ARGUMENT_SELECTOR,
    SNAPUNIT_SELECTOR,
    PDMODE_SELECTOR,
    PDSIZE_SELECTOR,
    SPACE_SELECTOR,
    TORIENT_SELECTOR,
    TCASE_SELECTOR,
    PEDIT_SELECTOR,
    // The interactive modify option lines (2026-11-09): JOIN's two modes, the
    // OFFSET option set, MIRROR's `MIRRTEXT`/erase answers, and the CHAMFER /
    // FILLET stored modes (plus their polyline forms).
    JOIN_SELECTOR,
    OFFSET_SELECTOR,
    MIRROR_SELECTOR,
    // `EXPLODE MODE 0|1`: the `EXPLMODE` session switch consumed by the existing
    // explode path. A bare `EXPLODE` stays the direct selection command.
    EXPLODE_SELECTOR,
    CHAMFER_SELECTOR,
    FILLET_SELECTOR,
    HATCHEDIT_SELECTOR,
    // `FLATSHOT REPLACE` / `FLATSHOT EXPORT <path.dxf>` (Round 63): the typed
    // option lines of the real FLATSHOT command. Inserted in the middle of the
    // table (right after HATCHEDIT) so no tail row's relative offset from the
    // end moves. The bare name keeps the payload-free command path.
    FLATSHOT_SELECTOR,
    // `HATCH` / `-HATCH`'s typed **pattern-name** forms (`PATTERN <name>`,
    // `PATTERNFILE <path.pat> [<name>]`). The selection stays the boundary; the
    // name rides `CommandPayload::HatchPattern`, because the `hatchPattern`
    // channel is a closed 1-based index and cannot carry a name.
    crate::session::HATCH_SELECTOR,
    crate::session::DASH_HATCH_SELECTOR,
    // `ARRAY` / `-ARRAY` / `ARRAYCLASSIC`'s typed `RECT`/`POLAR` forms: the
    // counts/spacings are the session channel the same planners already read, so
    // the typed line writes that one channel and dispatches the ordinary
    // `ArrayRect`/`ArrayPolar` payload.
    ARRAY_SELECTOR,
    DASH_ARRAY_SELECTOR,
    ARRAYCLASSIC_SELECTOR,
    MEASUREGEOM_SELECTOR,
    // `MEASURE <distance>`: the drawing command's typed interval. The current
    // selection is the object, so the length is the whole argument and the
    // command layer owns every semantic refusal.
    MEASURE_SELECTOR,
    // `PYRAMID [INSCRIBED|CIRCUMSCRIBED] <sides> <cx> <cy> <radius> <height> [<top_radius>]`:
    // the one typed 3D-primitive line (its polygon base is the `POLYGON` ring).
    PYRAMID_SELECTOR,
    JUSTIFYTEXT_SELECTOR,
    TSCALE_SELECTOR,
    TEXTALIGN_SELECTOR,
    TCOUNT_SELECTOR,
    TCIRCLE_SELECTOR,
    LAYERSTATE_SELECTOR,
    // `LAYERSTATESAVE [<name>|?]`: the command-line form of the New Layer State
    // dialog, routed to the same session store (no second write path).
    LAYERSTATESAVE_SELECTOR,
    LAYWALK_SELECTOR,
    LTSCALE_SELECTOR,
    LAYERPMODE_SELECTOR,
    // `-LAYER`'s write forms; the bare selector and `?` stay the read-only
    // report of the extended `DashLayer` command.
    DASH_LAYER_SELECTOR,
    // `-PARAMETERS`: the command-line Parameter Manager. The bare name is the
    // read-only list; the typed forms are the one-option write grammar.
    DASH_PARAMETERS_SELECTOR,
    QSELECT_SELECTOR,
    FILTER_SELECTOR,
    GETSEL_SELECTOR,
    SSX_SELECTOR,
    FIND_SELECTOR,
    FIND_REPORT_SELECTOR,
    // `AUDIT YES|NO|LOG` answers the `Fix any errors detected?` prompt (bare
    // AUDIT keeps the default No) and names the `AUDITCTL` log request.
    AUDIT_SELECTOR,
    // The 2026-11-07 utility batch argument forms.
    PURGE_SELECTOR,
    RENAME_SELECTOR,
    SETVAR_SELECTOR,
    SYSVARMONITOR_SELECTOR,
    // `JULIAN <date>`: the calendar-to-Julian day form of the read-only report;
    // a bare `JULIAN` keeps payload `None` (the current UTC instant).
    JULIAN_SELECTOR,
    // `DWGPROPS <field> <text>` / `CUSTOM <name> <text>`: the summary-metadata
    // write forms; the bare selector stays the read-only report.
    DWGPROPS_SELECTOR,
    // `FIELD <category> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]`: the
    // typed creation form of the dynamic-field command (the bare word opens the
    // Field dialog in the desktop chrome).
    FIELD_SELECTOR,
    // `UNITS <unit> <precision>` / `-UNITS <unit> <precision>`: the one
    // representable document-unit write; the bare selectors stay reports.
    UNITS_SELECTOR,
    DASH_UNITS_SELECTOR,
    // `SYSVDLG <name>` / `<name> <value>` / `SAVE|RESTORE <file.json>`: the
    // system-variable dialog's read/edit/file forms; the bare selector is the
    // report.
    crate::session::sysvdlg_dialog::SYSVDLG_SELECTOR,
    // `ACADINFO <file.json>`: the versioned information-file form; the bare
    // selector stays the read-only report.
    crate::session::commands::acadinfo_file::ACADINFO_SELECTOR,
    // `SCALELISTEDIT` / `-SCALELISTEDIT`: the annotation-scale table's typed
    // writes (`ADD`/`RENAME`/`DELETE`) and the `?` report spelling.
    SCALELIST_SELECTOR,
    DASH_SCALELIST_SELECTOR,
    // `CANNOSCALE <name>`: set the active annotation scale to one stored
    // `ACAD_SCALELIST` row; the bare selector stays the read-only report.
    crate::session::scale_arguments::CANNOSCALE_SELECTOR,
    // `BASE <x> <y> [<z>]` and `LIMITS <min_x> <min_y> <max_x> <max_y>`: the two
    // vector-header writes. The bare selectors keep their read-only reports.
    super::header::BASE_SELECTOR,
    super::header::LIMITS_SELECTOR,
    MREDO_SELECTOR,
    MULTIPLE_SELECTOR,
    // The 2026-11-07 draw/modify batch argument forms.
    DONUT_SELECTOR,
    SOLID_SELECTOR,
    HELIX_SELECTOR,
    MLINE_SELECTOR,
    MLSTYLE_SELECTOR,
    TREX_SELECTOR,
    MPEDIT_SELECTOR,
    DRAWORDER_SELECTOR,
    // `ARRAYPATH <count> [ALIGN]`: the count/align ride the payload; the current
    // selection (path first) is the whole input.
    ARRAYPATH_SELECTOR,
    // The raster-image and table typed forms; grammars live in the sibling modules.
    IMAGEATTACH_SELECTOR,
    IMAGECLIP_SELECTOR,
    // `XCLIP RECT|POLY|ON|OFF|DELETE|INVERT|?`: block-local clip grammar in
    // `commands::xclip`; the command layer owns the semantic refusals.
    XCLIP_SELECTOR,
    // `CLIP RECT|POLY|ON|OFF|DELETE`: the generic boundary grammar over the two
    // clip models, in `commands::clip`. `CLIPIT` is deliberately absent: its
    // whole input is the selection, so a bare line reaches the command.
    CLIP_SELECTOR,
    IMAGEADJUST_SELECTOR,
    DASH_IMAGEADJUST_SELECTOR,
    TABLE_SELECTOR,
    DASH_TABLE_SELECTOR,
    TABLEDIT_SELECTOR,
    // `EXPORT <TOKEN>` (ADR-0052): the token only fixes the writer and the
    // picker's suggested extension for one interaction; the chosen target's
    // extension stays the authority (`export.format_mismatch` otherwise). A bare
    // `EXPORT` keeps the all-format picker.
    EXPORT_SELECTOR,
    // The post-creation table forms (2026-11-15): the cell-style copy, the style
    // field list and the CSV export destination. The bare `TABLESTYLE` keeps the
    // extended report, so only its argument form is listed here.
    MATCHCELL_SELECTOR,
    TABLESTYLE_SELECTOR,
    TABLEEXPORT_SELECTOR,
    "BOMEXPORT",
    "DESIGNTABLEEXPORT",
    "DESIGNTABLEIMPORT",
    "LOADFAMILY",
    "LOADFAMILYTYPE",
    // `LINKIFC <path.ifc>` / `LINKIFCMODEL <path.ifc>` /
    // `LINKREVIT <path.rvt|rte>` / `LINKREVITMODEL <path.rvt|rte>`: link one
    // external model from a host-read user-named file.
    "LINKIFC",
    "LINKIFCMODEL",
    "LINKREVIT",
    "LINKREVITMODEL",
    // `WORKSETS <name> [ASSIGN]`: the optional trailing `ASSIGN` and the name;
    // `SYNC` and `RELOADLATEST` take no argument (a non-empty tail is refused
    // by the typed parser).
    WORKSETS_SELECTOR,
    SYNC_SELECTOR,
    RELOADLATEST_SELECTOR,
    OPENINGPROFILE_SELECTOR,
    OPENINGFREE_SELECTOR,
    FAMILYTYPEEDIT_SELECTOR,
    OPENINGPROFILESLAB_SELECTOR,
    SCHEDULE_SELECTOR,
    LEGEND_SELECTOR,
    "WELDCUTLISTEXPORT",
    "MATLISTEXPORT",
    "SHEETLISTEXPORT",
    "REVISIONTABLEEXPORT",
    "BIMEXPORT",
    "DATAEXTRACTION",
    // `EXPORTPDF <path.pdf>`: every non-empty paper-space layout becomes one
    // page of a multi-page PDF written through the host file channel. The bare
    // selector keeps its read-only report (and opens the chrome dialog).
    "EXPORTPDF",
    // `PUBLISH PDF <path.pdf> [layout...]`: the PDF subset of PUBLISH — the
    // selected paper layouts, in the given order, become one multi-page PDF
    // through the same host file channel. The bare selector, `-PUBLISH` and the
    // other batch-publish forms keep their existing named refusals.
    "PUBLISH",
    // `WBLOCK <block-name> <path.dxf|path.dwg>` / `WBLOCK * <path>` /
    // `WBLOCK SELECT <path>` (and `-WBLOCK …`): the typed forms write one block
    // definition, the whole drawing or the current selection to a standalone
    // file through the connector export and the host named-file channel; the
    // bare selectors keep their published `wblock.unsupported` refusal (the
    // interactive prompts are not implemented).
    "WBLOCK",
    "-WBLOCK",
    // `BEDIT <block-name>` / `-BEDIT <block-name>` and `BCLOSE SAVE|DISCARD`
    // (Round 62): the bounded block-definition editor. Inserted after WBLOCK so
    // no tail row's relative offset from the end moves.
    BEDIT_SELECTOR,
    DASH_BEDIT_SELECTOR,
    BCLOSE_SELECTOR,
    // `BSAVEAS <new-name>` (Round 63): save the block-edit working set as a new
    // named block definition; the bare selector keeps its `bsaveas.needs_name`
    // refusal. Inserted right after `BCLOSE` (middle of the table) so no tail
    // row's relative offset from the end moves.
    BSAVEAS_SELECTOR,
    // `SPLINEDIT <option>` (Round 58; `ELEVATE` in Round 59): bounded typed
    // NURBS edits of the single selected model-space SPLINE
    // (`MOVE`/`ADD`/`DELETE`/`CLOSE`/`OPEN`/`REVERSE`/`WEIGHT`/
    // `ELEVATE [<new_degree>]`); the bare selector keeps its
    // `splinedit.argument` refusal (no in-command prompt) and `FIT` keeps
    // `splinedit.unsupported`.
    "SPLINEDIT",
    // `GEOGRAPHICLOCATION [REPORT|RESET|CLEAR|SET ...]` (Round 59): the stored
    // document georeference (`tables/georeference.json`). The bare selector is
    // the read-only report; `SET`/`RESET` are the bounded whole-slot writes.
    GEOGRAPHICLOCATION_SELECTOR,
    // `DIMARC <cx> <cy> <radius> <start_angle_deg> <end_angle_deg>` and the
    // typed `DIMJOGGED` forms: real arc-length / jogged large-radius
    // dimensions (the bare DIMARC is the selection form; a bare DIMJOGGED is
    // refused by name because the interactive prompts are not implemented).
    "DIMARC",
    "DIMJOGGED",
    VIEW_SELECTOR,
    VIEWGO_SELECTOR,
    VIEWSOURCE_SELECTOR,
    VIEWRANGE_SELECTOR,
    // `PAINT <name>`: the SketchUp paint bucket over the current selection.
    PAINT_SELECTOR,
    // `SCENE SAVE/RESTORE/DELETE/LIST`: persisted SketchUp pages.
    SCENE_SELECTOR,
    // `SOFTENEDGES [<angle>]`: SketchUp soften edges.
    SOFTENEDGES_SELECTOR,
    // `-INSERT <name> <x> <y> [SCALE <s>] [ROTATE <deg>]`: the bounded one-line
    // placement form (the interactive capture stays on `INSERT`).
    DASH_INSERT_SELECTOR,
    // `INSERT <name>` / `BLOCK <name>`: the typed block-name forms.
    INSERT_SELECTOR,
    BLOCK_SELECTOR,
    // `FLIP X|Y|Z`: the SketchUp in-place axis flip.
    FLIP_SELECTOR,
    // `GUIDE [LIST|CLEAR]`: report or clear construction guides.
    GUIDE_SELECTOR,
    // `MATERIAL <name> RENAME|COLOR|TRANSPARENCY|DELETE`.
    MATERIAL_SELECTOR,
    // `DIST GUIDE`: the Tape Measure's guide mode (the bare selector measures).
    DIST_SELECTOR,
    // `CAMERA TWO-POINT|WALK`: the reference camera modes, refused by name (the
    // bare selector starts the two-point placement capture).
    CAMERA_SELECTOR,
    // `WALK <distance>` and `LOOKAROUND <yaw> <pitch>`: the typed navigation forms.
    WALK_SELECTOR,
    LOOKAROUND_SELECTOR,
    // `TEXT3D <x> <y> <z> <height> <extrusion> <text>`: one extruded glyph mesh.
    TEXT3D_SELECTOR,
    // The drawing-BOM row/column/template edits. The application owns the
    // payload; without these rows the gate refuses the BOM panel's own
    // `BOMSET <item> QTY <n>` / `BOMDELETE <item>` command strings.
    "BOMSET",
    "BOMDELETE",
    "BOMINSERT",
    "BOMCOPY",
    "BOMMOVEUP",
    "BOMMOVEDOWN",
    "BOMSORT",
    "BOMCOLUMN",
    "BOMDERIVED",
    "BOMTEMPLATE",
    "BOMTEMPLATESAVE",
    "BOMTEMPLATEAPPLY",
    "BOMTEMPLATEDELETE",
    // `GEOMCONSTRAINT <kind>` / `DIMCONSTRAINT <value>`: the shared 2D sketch
    // solver. The dispatch exists; the gate must admit the typed line.
    "GEOMCONSTRAINT",
    "DIMCONSTRAINT",
    // The drawing-sheet / mechanical / weldment typed forms: the application
    // owns the payload, but without these rows the gate refuses the lines.
    "DRAWNOTE",
    "WELDCUTLIST",
    "SHEETLIST",
    "MATLIST",
    "BIMTABLE",
    "BALLOON",
    "BALLOONSTACK",
    "DATUMFEATURE",
    "GEOMTOL",
    "SURFACEFINISH",
    "HOLECALLOUT",
    "DRAWTITLE",
    "MAKEDRAWING",
    "NEWSHEET",
    "DRAWDIM",
    "DRAWVIEW",
    "SECTIONVIEW",
    "DETAILVIEW",
    // Round-61 model-document detail/section views: `VIEWDETAIL <x> <y>
    // <radius> [SCALE <factor>] [HIDDEN]` and `VIEWSECTION <x1> <y1> <x2> <y2>
    // [ANGLE <deg>] [SCALE <factor>] [HIDDEN]` (inserted right after DETAILVIEW
    // in the middle of the table so no tail row's relative offset from the end
    // moves).
    "VIEWDETAIL",
    "VIEWSECTION",
    "FEATUREEDIT",
    "FEATURESUPPRESS",
    "FEATUREUNSUPPRESS",
    "FEATUREDELETE",
    "FEATUREREORDER",
    "ROLLBACK",
    "ROLLFORWARD",
    "ENDTRIM",
    "WELDSYMBOL",
    "STRUCTURALMEMBER",
    "ENDCAP",
    "GUSSET",
    "WELDBEAD",
    "WELDPROFILE",
    // `PROTRACTOR GUIDE`: the reference tool's guide mode, refused by name (no
    // guide model); the bare selector stays a measurement selector.
    PROTRACTOR_SELECTOR,
    // `SHADOWS [ON|OFF|SUN <az> <elev>]` and
    // `FOG [ON|OFF|RANGE <start> <end>|COLOR <r> <g> <b>]`: the display record.
    SHADOWS_SELECTOR,
    FOG_SELECTOR,
    // `SECTIONPLANE ON|OFF|TOGGLE|CLEAR|LIST|SET <...>`: the section plane.
    SECTIONPLANE_SELECTOR,
    // `EDGECOLOR [DEFAULT|<r> <g> <b>]`: the session body edge-overlay colour.
    EDGECOLOR_SELECTOR,
    VPOINT_SELECTOR,
    // `NEWVIEW <name>` / `NEWVIEW WINDOW <name> <x1> <y1> <x2> <y2>`: the typed
    // form of the extended command; a bare NEWVIEW keeps its report.
    NEWVIEW_SELECTOR,
    // `CVPORT <n>`: the session current-viewport marker of the active paper
    // layout (one-based position; the bare selector reports it).
    CVPORT_SELECTOR,
    // `ELEV <height>` and `FSMODE ON|OFF`: the two session tokens a create / `FS`
    // reads. Both bare selectors keep their read-only report.
    ELEV_SELECTOR,
    FSMODE_SELECTOR,
    // `MSTRETCH <base_x> <base_y> <delta_x> <delta_y> <x1> <y1> <x2> <y2> …`: the
    // typed line builds the very payload the STRETCH planner already consumed.
    MSTRETCH_SELECTOR,
    // `ALIGNSPACE <model_a> <paper_a> <model_b> <paper_b>`: the two alignment
    // point pairs the handler documents, as four 2D points.
    ALIGNSPACE_SELECTOR,
    // The 2026-11-07 layout/viewport batch argument forms, plus the typed
    // `PAGESETUP`/`PSETUPIN`/`MVIEW` writes. The dash spellings are distinct
    // extended selectors, not aliases, so each has its own row.
    LAYOUT_SELECTOR,
    LAYOUTMERGE_SELECTOR,
    LAYOUTWIZARD_SELECTOR,
    PAGESETUP_SELECTOR,
    DASH_PAGESETUP_SELECTOR,
    PSETUPIN_SELECTOR,
    DASH_PSETUPIN_SELECTOR,
    MVIEW_SELECTOR,
    VPORTS_SELECTOR,
    VPCLIP_SELECTOR,
    VPSCALE_SELECTOR,
    // `VPSYNC [<master>]`: the optional zero-based master viewport index.
    VPSYNC_SELECTOR,
    LAYVPI_SELECTOR,
    // `LAYFRZ VP [<index>,...]` (2026-11-24): the per-viewport freeze scope of
    // the layer-selection command. An argument form of `LAYFRZ`, not a new
    // command; the bare selector keeps the drawing-level freeze.
    LAYFRZ_SELECTOR,
    // ADR-0055 M3: the typed block-attribute command lines. The bare selectors
    // keep their report/no-op forms; these rows admit the write grammars.
    ATTDEF_SELECTOR,
    DASH_ATTDEF_SELECTOR,
    ATTEDIT_SELECTOR,
    DASH_ATTEDIT_SELECTOR,
    EATTEDIT_SELECTOR,
    ATTIPEDIT_SELECTOR,
    GATTE_SELECTOR,
    ATTSYNC_SELECTOR,
    ATTREDEF_SELECTOR,
    BATTORDER_SELECTOR,
    // `BATTMAN EDIT ...` / `BATTMAN REMOVE ...`: the manager's typed writes.
    // The bare `BATTMAN` keeps the read-only report and the chrome dialog.
    BATTMAN_SELECTOR,
    ATTDISP_SELECTOR,
    // `ATTOUT <path.csv>` / `ATTIN <path.csv>`: the file half of the attribute
    // family. The path rides the typed line and the session's host strategy
    // owns the file; a bare selector keeps the Wave-5 named refusal.
    ATTOUT_SELECTOR,
    ATTIN_SELECTOR,
    // `ATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]` and its `-EATTEXT` /
    // `EATTEXT` spellings: classic attribute extraction to a user-named file
    // (read-only; the host reads the template and writes the output). A bare
    // selector keeps its stable `attext.needs_path` / `eatttext.needs_path`
    // fallback.
    ATTEXT_SELECTOR,
    DASH_EATTEXT_SELECTOR,
    EATTEXT_SELECTOR,
    // `DIMSPACE` is a dimension argument form of its own (not the editing batch).
    DIMSPACE_SELECTOR,
    // The named style tables: the bare selector is the read-only report, and a
    // typed line is one post-import create/rename/delete/modify operation.
    STYLE_SELECTOR,
    DASH_STYLE_SELECTOR,
    MLEADERSTYLE_SELECTOR,
    // The 2026-11-07 dimension-editing batch argument forms.
    DIMSTYLE_SELECTOR,
    DIMTEDIT_SELECTOR,
    DIMEDIT_SELECTOR,
    DIMOVERRIDE_SELECTOR,
    DIMJOGLINE_SELECTOR,
    // `QDIM <mode>` is the argument form of the QDIM selector (the bare selector
    // keeps the Continuous default).
    QDIM_SELECTOR,
    // The 2026-11-07 annotation/group batch argument forms.
    GROUP_SELECTOR,
    UNGROUP_SELECTOR,
    GROUPEDIT_SELECTOR,
    QLEADER_SELECTOR,
    LEADER_SELECTOR,
    TEXTFIT_SELECTOR,
    HATCHSETORIGIN_SELECTOR,
    // `CENTERMARK [ARM <distance>|<factor>x]` and `CENTERLINE [EXTENSION
    // <distance>] [GAP <distance>]`: the typed options of the two associative
    // centre commands; the bare selectors keep their default geometry.
    crate::session::annot_arguments::CENTERMARK_SELECTOR,
    crate::session::annot_arguments::CENTERLINE_SELECTOR,
    // The 2026-11-07 extras batch typed forms. `SKETCH`/`MSTRETCH` have payload
    // paths only; `REGEN3` takes no argument.
    PAN_SELECTOR,
    TRACE_SELECTOR,
    MOCORO_SELECTOR,
    VIEWRES_SELECTOR,
    VSCURRENT_SELECTOR,
    // `IBL ON|OFF` (also `1`/`0`): the session PBR environment-lighting switch.
    // The bare selector toggles, so only the value form is listed here.
    IBL_SELECTOR,
    // `WIPEOUTFRAME <0|1|2>`: the system-variable spelling of `WIPEOUT Frames`
    // (same session token, one setter). The bare selector reports the value.
    WIPEOUTFRAME_SELECTOR,
    // `COLOR <aci>|BYLAYER|BYBLOCK` and its `-COLOR` prompt spelling: the session
    // current-colour token the create funnel stamps on new entities. The bare
    // selectors stay the read-only `color.report`.
    COLOR_SELECTOR,
    DASH_COLOR_SELECTOR,
    LINETYPE_SELECTOR,
    // The 2026-11 P3 option batch: OVERKILL's dialog set, REVCLOUD's mode/arc
    // length, WIPEOUT's Frames/Polyline pair, TEXTMASK's offset/mask type and
    // TXT2MTXT's settings. Each is an argument of its existing selector.
    payload_options::OVERKILL_SELECTOR,
    payload_options::REVCLOUD_SELECTOR,
    payload_options::WIPEOUT_SELECTOR,
    payload_options::TEXTMASK_SELECTOR,
    payload_options::TXT2MTXT_SELECTOR,
    // The 2026-11 paper-space/session/point-style typed forms; the grammars live
    // in `commands::paper_arguments`. A bare `VPLAYER`/`PTYPE`/`APERTURE`/
    // `REVCLOUDPROPERTIES` keeps its read-only report.
    VPLAYER_SELECTOR,
    MVSETUP_SELECTOR,
    APERTURE_SELECTOR,
    PTYPE_SELECTOR,
    REVCLOUDPROPERTIES_SELECTOR,
    SPACETRANS_SELECTOR,
    // The 2026-11-12 SHAPE family and its two typed siblings.
    SHAPE_SELECTOR,
    MINSERT_SELECTOR,
    ADDSELECTED_SELECTOR,
    // The 2026-11-12 MULTILEADER/MLEDIT/TOLERANCE typed forms. `MLEADERCOLLECT`
    // takes no argument, so it is deliberately absent.
    MLEDIT_SELECTOR,
    DASH_MLEDIT_SELECTOR,
    // `MLEADER [DOGLEG <length>] [DOGLEGANGLE <degrees>] [ATTACH <h> <v>] <four
    // coordinates> <text>`: the option prefix rides the ordinary create payload.
    MLEADER_SELECTOR,
    MLEADERALIGN_SELECTOR,
    MLEADEREDIT_SELECTOR,
    TOLERANCE_SELECTOR,
    // `MAKE2D [TOP|BOTTOM|FRONT|BACK|RIGHT|LEFT] [CUT <coordinate>]
    // [VISIBLE|HIDDEN|BOTH]`: the domain-neutral 2D projection with hidden-line
    // removal. A bare `MAKE2D` keeps the `TOP`, no-cut, visible-only default.
    MAKE2D_SELECTOR,
    RECTANG_SELECTOR,
    SCALE_SELECTOR,
    // `SLOT <x1> <y1> <x2> <y2> <width>` and the two world-axis transforms.
    SLOT_SELECTOR,
    SKETCHFILLET_SELECTOR,
    SKETCHCHAMFER_SELECTOR,
    MIRROR3D_SELECTOR,
    ROTATE3D_SELECTOR,
    // The 2026-11-12 in-place block-edit option lines: `REFSET ADD|REMOVE` and
    // `REFCLOSE SAVE|DISCARD`. A bare `REFSET` keeps the application's `ADD`
    // default; a bare `REFCLOSE` is `refclose.needs_option`.
    REFSET_SELECTOR,
    REFCLOSE_SELECTOR,
    // `-XREF DETACH|UNLOAD <name...>`: the runtime external-reference write
    // forms (the bare `-XREF` keeps its read-only report and never reaches the
    // argument dispatch).
    crate::session::xref_arguments::DASH_XREF_SELECTOR,
    // `ADCINSERT <path> <kind> <name> [REDEFINE]`: build extension that copies
    // one block definition and its dependencies from a user-named drawing, or
    // redefines an existing block in place.
    crate::session::design_center_insert_arguments::ADCINSERT_SELECTOR,
    // The session-only vocabulary controls (2026-11-12): `UNDEFINE <name>`,
    // `REDEFINE <name>` and `ALIASEDIT ADD|REMOVE|LIST`. They carry no
    // `CommandId`; `CadSession` resolves and applies them before the command
    // table. This row exists so the shell gate admits the typed line and queues
    // it verbatim.
    UNDEFINE_SELECTOR,
    REDEFINE_SELECTOR,
    ALIASEDIT_SELECTOR,
    // ADR-0056: the action recorder's seven typed command lines. The session
    // intercepts them before the generic argument dispatch (their grammar and
    // state live in `session::action_recorder`), but listing them here keeps the
    // chrome's `ARGUMENT_COMMANDS` mirror exact.
    super::super::action_recorder::ACTRECORD_SELECTOR,
    super::super::action_recorder::ACTSTOP_SELECTOR,
    super::super::action_recorder::DASH_ACTSTOP_SELECTOR,
    super::super::action_recorder::ACTUSERINPUT_SELECTOR,
    super::super::action_recorder::ACTUSERMESSAGE_SELECTOR,
    super::super::action_recorder::DASH_ACTUSERMESSAGE_SELECTOR,
    super::super::action_recorder::ACTMANAGER_SELECTOR,
    // The mechanical assembly lines: `MATE ...` and `INSERTCOMPONENT ...`.
    MATE_SELECTOR,
    INSERTCOMPONENT_SELECTOR,
    REPLACECOMPONENT_SELECTOR,
    COMPONENTPATTERN_SELECTOR,
    MIRRORCOMPONENT_SELECTOR,
    EXPLODEASSEMBLY_SELECTOR,
    DATUMPLANE_SELECTOR,
    DATUMAXIS_SELECTOR,
    DRAFTCHECK_SELECTOR,
    INTERFERENCECHECK_SELECTOR,
    THICKEN_SELECTOR,
    HOLE_SELECTOR,
    EXTRUDECUT_SELECTOR,
    WALL_SELECTOR,
    LEVEL_SELECTOR,
    LEVELEDIT_SELECTOR,
    GRIDLINE_SELECTOR,
    ROOM_SELECTOR,
    ELEVATION_SELECTOR,
    DOOR_SELECTOR,
    WINDOW_SELECTOR,
    OPENING_SELECTOR,
    FLOOR_SELECTOR,
    ROOF_SELECTOR,
    BEAM_SELECTOR,
    BRACE_SELECTOR,
    COLUMN_SELECTOR,
    // The 2026-12-16 BIM expansion typed lines.
    CEILING_SELECTOR,
    STAIR_SELECTOR,
    RAMP_SELECTOR,
    FOOTING_SELECTOR,
    DUCT_SELECTOR,
    CABLETRAY_SELECTOR,
    PIPE_SELECTOR,
    CONDUIT_SELECTOR,
    BIMAREA_SELECTOR,
    BIMSPACE_SELECTOR,
    // The round-1 BIM element typed lines.
    RAILING_SELECTOR,
    TRUSS_SELECTOR,
    WALLFOUNDATION_SELECTOR,
    PILEFOUNDATION_SELECTOR,
    REBAR_SELECTOR,
    REBARSET_SELECTOR,
    MECHANICALEQUIPMENT_SELECTOR,
    PLUMBINGFIXTURE_SELECTOR,
    ELECTRICALEQUIPMENT_SELECTOR,
    LIGHTINGFIXTURE_SELECTOR,
    DUCTFITTING_SELECTOR,
    PIPEFITTING_SELECTOR,
    TAG_SELECTOR,
    SYMBOL_SELECTOR,
    // The round-2 BIM element typed lines.
    CALLOUT_SELECTOR,
    DUPLICATEVIEW_SELECTOR,
    TOPOSURFACE_SELECTOR,
    BUILDINGPAD_SELECTOR,
    BIMZONE_SELECTOR,
    HVACZONE_SELECTOR,
    MASSINSITU_SELECTOR,
    MATERIALTAG_SELECTOR,
    COLORFILLLEGEND_SELECTOR,
    // The round-3 BIM element typed lines.
    PLATE_SELECTOR,
    BOLTS_SELECTOR,
    WELDS_SELECTOR,
    // The round-5 BIM element typed lines.
    PRECASTELEMENT_SELECTOR,
    PRECASTREBAR_SELECTOR,
    PRECASTCONNECTION_SELECTOR,
    PRECASTSEGMENT_SELECTOR,
    SITESPLIT_SELECTOR,
    // The round-6 BIM typed lines and the work-plane session commands.
    COVER_SELECTOR,
    WALLBYFACE_SELECTOR,
    ROOFBYFACE_SELECTOR,
    WORKPLANESET_SELECTOR,
    WORKPLANESHOW_SELECTOR,
    // The round-7 BIM typed lines.
    PHASING_SELECTOR,
    CURTAINBYFACE_SELECTOR,
    SHORTEN_SELECTOR,
    MITER_SELECTOR,
    // The round-8 BIM typed lines.
    CORNERCUT_SELECTOR,
    COPE_SELECTOR,
    CONNECTION_SELECTOR,
    MODIFYCONNECTION_SELECTOR,
    STRUCTURALCONNECTION_SELECTOR,
    STEELAUTOMATION_SELECTOR,
    COPYMONITOR_SELECTOR,
    COORDINATIONREVIEW_SELECTOR,
    COLORSCHEME_SELECTOR,
    // The typed UCS option forms (`UCS`, `UCSMAN`, `PLAN`, `UCSICON`). The bare
    // selectors keep their name-only report/default dispatch.
    UCS_SELECTOR,
    UCSMAN_SELECTOR,
    PLAN_SELECTOR,
    UCSICON_SELECTOR,
    // `POINTCLOUDATTACH` / `-POINTCLOUDATTACH <path> [<x> <y> <z>] [<scale>]`:
    // the typed attach form of the Work-only point-cloud command.
    POINTCLOUDATTACH_SELECTOR,
    DASH_POINTCLOUDATTACH_SELECTOR,
    // The drawing revision rows and their static paper table.
    "REVISION",
    "REVISIONTABLE",
    // `SHEETFORMAT <A4|A3|A2|A1|A0|ANSI_A|ANSI_B|ANSI_C|ANSI_D|ANSI_E> [ALL]`:
    // the required-format sheet migration.
    "SHEETFORMAT",
    // `MATEFLIP [<index>]`: the optional 1-based session mate index.
    "MATEFLIP",
    // `LOFT [CLOSED]`: the optional closed-loft token (bare keeps the open tool).
    "LOFT",
    // `LOADFAMILYGEOM <path.rfa|rvt>`: load one family/model's real geometry
    // into the document as a local block (appended last so no shipped row moves).
    "LOADFAMILYGEOM",
    // `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` / `VIEWTEMPLATE [LIST]`: named
    // view templates (appended last so no shipped row moves).
    VIEWTEMPLATE_SELECTOR,
    // `DESIGNOPTIONS <name> [ASSIGN]`, `PROJECTBASEPOINT <x> <y> <z>`,
    // `SURVEYPOINT <x> <y> <z>` and `SCOPEBOX <x1> <y1> <x2> <y2> [name]`:
    // round-14 BIM lines (appended last so no shipped row moves).
    DESIGNOPTIONS_SELECTOR,
    PROJECTBASEPOINT_SELECTOR,
    SURVEYPOINT_SELECTOR,
    SCOPEBOX_SELECTOR,
    // `VIEWFILTER ...`, `ROOMSEPARATOR <x1> <y1> <x2> <y2>`,
    // `AREABOUNDARY <x1> <y1> <x2> <y2>`,
    // `PROPERTYLINE <x> <y> <width> <height>` and `KEYNOTE <x> <y> <key>`:
    // round-15 BIM lines (appended last so no shipped row moves).
    VIEWFILTER_SELECTOR,
    ROOMSEPARATOR_SELECTOR,
    AREABOUNDARY_SELECTOR,
    PROPERTYLINE_SELECTOR,
    KEYNOTE_SELECTOR,
    // Round-16 BIM: global parameters, the section box, the scope-box view
    // crop and the room tag (appended last so no shipped row moves).
    GLOBALPARAM_SELECTOR,
    SECTIONBOX_SELECTOR,
    SCOPECROP_SELECTOR,
    ROOMTAG_SELECTOR,
    // Round-17 BIM: the leadered keynote and the spot elevation (appended last
    // so no shipped row moves).
    KEYNOTELEADER_SELECTOR,
    SPOTELEVATION_SELECTOR,
    // Round-18 BIM: the keynote library, the type selector and the
    // spot-coordinate annotation (appended last so no shipped row moves).
    KEYNOTEKEY_SELECTOR,
    SETTYPE_SELECTOR,
    SPOTCOORDINATE_SELECTOR,
    // Round-19 DETAIL: the session view detail level (shared base command;
    // appended last so no shipped row moves).
    DETAIL_SELECTOR,
    // Round-20 BIM: the static area-tag and space-tag annotations (appended
    // last so no shipped row moves).
    AREATAG_SELECTOR,
    SPACETAG_SELECTOR,
    // Round-21 BIM: the in-place schedule refresh (appended last so no shipped
    // row moves).
    SCHEDULEREFRESH_SELECTOR,
    // Round-22 BIM: the in-place legend refresh (appended last so no shipped
    // row moves).
    LEGENDREFRESH_SELECTOR,
    // Round-23 BIM: the family type row lifecycle (appended last so no shipped
    // row moves).
    FAMILYTYPE_SELECTOR,
    // Round-25 BIM: the document project information (appended last so no
    // shipped row moves).
    PROJECTINFO_SELECTOR,
    // Round-26 BIM: the static assembly grouping marker (appended last so no
    // shipped row moves).
    ASSEMBLY_SELECTOR,
    // Round-27 BIM: delete and list the static assembly grouping markers
    // (appended last so no shipped row moves).
    ASSEMBLYDELETE_SELECTOR,
    ASSEMBLYLIST_SELECTOR,
    // Round-28 BIM: rename a stored assembly grouping marker in place
    // (appended last so no shipped row moves).
    ASSEMBLYRENAME_SELECTOR,
    // Round-31 BIM: create one exact vertical mullion solid (appended last so
    // no shipped row moves).
    MULLION_SELECTOR,
    // Round-36 BIM: create one exact horizontal mullion solid (appended last
    // so no shipped row moves).
    MULLIONH_SELECTOR,
    // Round-45 BIM: create one exact curtain-wall grid of mullion solids
    // (appended last so no shipped row moves).
    CURTAINGRID_SELECTOR,
    // Round-52 BIM: create one named view from a stored assembly grouping
    // marker (appended last so no shipped row moves).
    ASSEMBLYVIEW_SELECTOR,
    // Round-60 model-document source views: `VIEWBASE <direction> [SCALE
    // <factor>] [HIDDEN]` and `VIEWPROJ <direction> [SCALE <factor>]
    // [HIDDEN]` (appended last so no shipped row moves). `VIEWUPDATE` is
    // payload-free and is not an argument selector.
    "VIEWBASE",
    "VIEWPROJ",
];
