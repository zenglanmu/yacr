//! Canonical command vocabulary and name normalization.
use super::annot_arguments::{
    GROUPEDIT_SELECTOR, GROUP_SELECTOR, HATCHSETORIGIN_SELECTOR, LEADER_SELECTOR, QLEADER_SELECTOR,
    TEXTFIT_SELECTOR, UNGROUP_SELECTOR,
};
pub use super::dim_arguments::{
    DIMEDIT_SELECTOR, DIMJOGLINE_SELECTOR, DIMOVERRIDE_SELECTOR, DIMSPACE_SELECTOR,
    DIMSTYLE_SELECTOR, DIMTEDIT_SELECTOR, QDIM_SELECTOR,
};
use super::text_batch::{
    JUSTIFYTEXT_SELECTOR, TCIRCLE_SELECTOR, TCOUNT_SELECTOR, TEXTALIGN_SELECTOR, TSCALE_SELECTOR,
};
use super::text_commands::{TCASE_SELECTOR, TORIENT_SELECTOR};
use cad_app::{CommandId, ExtendedCommandId, MeasurementToolKind};
/// The canonical command vocabulary: every [`CommandId`] variant with the stable
/// uppercase selector a frontend uses to name it.
///
/// This is the single mapping table; it is deliberately exhaustive over the
/// `cad-app` command set so a host never has to special-case a command. A
/// selector whose variant needs a payload still dispatches through the same
/// funnel and is refused explicitly by the application/host layer.
// The rows live in `command_table/` (split by area for the code-size gate) and
// are concatenated in their original order. Keep one selector per line there:
// the documentation gate parses command rows line by line, and rustfmt would
// otherwise split a long row (`POLYGON CIRCUMSCRIBED`) across three lines and
// hide it from the gate. Formatting is therefore frozen for the row arrays.
#[rustfmt::skip]
pub const COMMAND_TABLE: &[(&str, CommandId)] = &command_table::TABLE;

/// Interaction-only selectors (no [`CommandId`]) dispatching a typed request.
///
/// The measurement selectors name real [`MeasurementToolKind`] algorithms, so a
/// measurement button starts *its own* kind instead of collapsing onto one shared
/// Distance tool. `AREA` is the real name with exactly this meaning (`AREA` is the
/// interactive point area; its `Object` sub-prompt is the separate `AREA OBJECT`
/// selector); the `MEASUREPOLYLINE`/`MEASUREANGLE` project selectors exist because
/// `PLINE` now names the polyline draw command and `ANGLE` is not a command, so
/// neither shadows a real one.
///
/// `DIST` is deliberately **not** here: it is the drawing-table selector of
/// [`CommandId::Measure`], so the distance tool has one name and one definition
/// (the session still starts the Distance capture, through
/// [`interaction_request_for`] instead of this table). `MEASURE` is likewise the
/// drawing command ([`CommandId::MeasurePoints`]), not a measurement kind.
///
/// These names live in this table (never a hand-written UI list):
/// [`admissible_names`] folds them into the single vocabulary a frontend enables
/// from, so a new measurement selector is admitted without a second list.
pub const MEASUREMENT_SELECTORS: &[(&str, MeasurementToolKind)] = &[
    ("MEASUREPOLYLINE", MeasurementToolKind::PolylineLength),
    ("MEASUREANGLE", MeasurementToolKind::Angle),
    // SketchUp's Protractor: the same angle algorithm, captured vertex-first.
    ("PROTRACTOR", MeasurementToolKind::Protractor),
    ("AREA", MeasurementToolKind::Area),
    // ID is AutoCAD's own point-coordinate command (`Specify point`). It is an
    // interaction-only selector like the four above: the one pick is resolved by
    // the host (object snap included) and the answer is a point report, not a
    // measurement, so it carries no `CommandId` and never enters the measurement
    // engine.
    ("ID", MeasurementToolKind::Id),
];

/// The zoom-in step factor for the `ZOOMIN` selector.
///
/// A zoom button supplies no cursor, so the session applies this fixed factor
/// about the **viewport centre** (see `CadSession::command`): a real zoom about
/// the viewport centre, never a fabricated no-op.
pub const ZOOM_IN_FACTOR: f64 = 1.25;

/// The zoom-out step factor for the `ZOOMOUT` selector (the reciprocal of
/// [`ZOOM_IN_FACTOR`], so the two steps are exact opposites).
pub const ZOOM_OUT_FACTOR: f64 = 1.0 / ZOOM_IN_FACTOR;

/// Fixed zoom-step selectors: canonical uppercase name -> factor about the
/// viewport centre. Distinct from the payload-bearing `ZOOM` selector, which
/// still requires a caller-supplied factor.
pub const ZOOM_STEP_SELECTORS: &[(&str, f64)] =
    &[("ZOOMIN", ZOOM_IN_FACTOR), ("ZOOMOUT", ZOOM_OUT_FACTOR)];

/// Interaction-only selectors for the live grip session's options.
///
/// `GRIPCOPY` toggles `Copy` (the same action key `C` and the shortcut menu's
/// `Copy` row dispatch) and `GRIPBASE` applies `Base point` (key `B` / the
/// `Base point` row): arm a point pick, cancel a pending pick, or restore the
/// selected grip. Both are pure session-state steps through the host's own
/// session (`cad_host::HostCore`), carry no [`CommandId`] and open no
/// transaction. They are deliberately their own selectors rather than aliases so
/// the typed `C`/`B` command-line aliases (`CIRCLE`/`BLOCK`) keep their meaning.
pub const GRIP_COPY_SELECTOR: &str = "GRIPCOPY";
/// The `Base point` option selector; see [`GRIP_COPY_SELECTOR`].
pub const GRIP_BASE_SELECTOR: &str = "GRIPBASE";
/// Every grip-option interaction selector.
pub const GRIP_OPTION_SELECTORS: &[&str] = &[GRIP_COPY_SELECTOR, GRIP_BASE_SELECTOR];

mod argument_table;
pub use argument_table::{
    AREABOUNDARY_SELECTOR, AREATAG_SELECTOR, ARGUMENT_SELECTORS, ASSEMBLYDELETE_SELECTOR,
    ASSEMBLYLIST_SELECTOR, ASSEMBLYRENAME_SELECTOR, ASSEMBLYVIEW_SELECTOR, ASSEMBLY_SELECTOR,
    BEAM_SELECTOR, BIMAREA_SELECTOR, BIMSPACE_SELECTOR, BIMZONE_SELECTOR, BOLTS_SELECTOR,
    BRACE_SELECTOR, BUILDINGPAD_SELECTOR, CABLETRAY_SELECTOR, CALLOUT_SELECTOR, CEILING_SELECTOR,
    COLORFILLLEGEND_SELECTOR, COLORSCHEME_SELECTOR, COLUMN_SELECTOR, COMPONENTPATTERN_SELECTOR,
    CONDUIT_SELECTOR, CONNECTION_SELECTOR, COORDINATIONREVIEW_SELECTOR, COPE_SELECTOR,
    COPYMONITOR_SELECTOR, CORNERCUT_SELECTOR, COVER_SELECTOR, CURTAINBYFACE_SELECTOR,
    CURTAINGRID_SELECTOR, DATUMAXIS_SELECTOR, DATUMPLANE_SELECTOR, DESIGNOPTIONS_SELECTOR,
    DOOR_SELECTOR, DRAFTCHECK_SELECTOR, DUCTFITTING_SELECTOR, DUCT_SELECTOR,
    DUPLICATEVIEW_SELECTOR, ELECTRICALEQUIPMENT_SELECTOR, ELEVATION_SELECTOR,
    EXPLODEASSEMBLY_SELECTOR, FAMILYTYPEEDIT_SELECTOR, FAMILYTYPE_SELECTOR, FLATSHOT_SELECTOR,
    FLOOR_SELECTOR, FOOTING_SELECTOR, GLOBALPARAM_SELECTOR, GRIDLINE_SELECTOR, HVACZONE_SELECTOR,
    INSERTCOMPONENT_SELECTOR, INTERFERENCECHECK_SELECTOR, KEYNOTEKEY_SELECTOR,
    KEYNOTELEADER_SELECTOR, KEYNOTE_SELECTOR, LEGENDREFRESH_SELECTOR, LEGEND_SELECTOR,
    LEVELEDIT_SELECTOR, LEVEL_SELECTOR, LIGHTINGFIXTURE_SELECTOR, MASSINSITU_SELECTOR,
    MATERIALTAG_SELECTOR, MATE_SELECTOR, MECHANICALEQUIPMENT_SELECTOR, MIRRORCOMPONENT_SELECTOR,
    MITER_SELECTOR, MODIFYCONNECTION_SELECTOR, MULLIONH_SELECTOR, MULLION_SELECTOR,
    OPENINGFREE_SELECTOR, OPENINGPROFILESLAB_SELECTOR, OPENINGPROFILE_SELECTOR, OPENING_SELECTOR,
    PHASING_SELECTOR, PILEFOUNDATION_SELECTOR, PIPEFITTING_SELECTOR, PIPE_SELECTOR, PLATE_SELECTOR,
    PLUMBINGFIXTURE_SELECTOR, PRECASTCONNECTION_SELECTOR, PRECASTELEMENT_SELECTOR,
    PRECASTREBAR_SELECTOR, PRECASTSEGMENT_SELECTOR, PROJECTBASEPOINT_SELECTOR,
    PROJECTINFO_SELECTOR, PROPERTYLINE_SELECTOR, RAILING_SELECTOR, RAMP_SELECTOR,
    REBARSET_SELECTOR, REBAR_SELECTOR, RECTANG_SELECTOR, RELOADLATEST_SELECTOR,
    REPLACECOMPONENT_SELECTOR, ROOFBYFACE_SELECTOR, ROOF_SELECTOR, ROOMSEPARATOR_SELECTOR,
    ROOMTAG_SELECTOR, ROOM_SELECTOR, SCALE_SELECTOR, SCHEDULEREFRESH_SELECTOR, SCHEDULE_SELECTOR,
    SCOPEBOX_SELECTOR, SCOPECROP_SELECTOR, SECTIONBOX_SELECTOR, SETTYPE_SELECTOR, SHORTEN_SELECTOR,
    SITESPLIT_SELECTOR, SPACETAG_SELECTOR, SPOTCOORDINATE_SELECTOR, SPOTELEVATION_SELECTOR,
    STAIR_SELECTOR, STEELAUTOMATION_SELECTOR, STRUCTURALCONNECTION_SELECTOR, SURVEYPOINT_SELECTOR,
    SYMBOL_SELECTOR, SYNC_SELECTOR, TAG_SELECTOR, THICKEN_SELECTOR, TOPOSURFACE_SELECTOR,
    TRUSS_SELECTOR, VIEWFILTER_SELECTOR, VIEWTEMPLATE_SELECTOR, WALLBYFACE_SELECTOR,
    WALLFOUNDATION_SELECTOR, WALL_SELECTOR, WELDS_SELECTOR, WINDOW_SELECTOR, WORKPLANESET_SELECTOR,
    WORKPLANESHOW_SELECTOR, WORKSETS_SELECTOR,
};

/// The canonical `EXPORT` selector, shared by the bare command and its typed
/// `EXPORT <TOKEN>` argument form (ADR-0052).
///
/// `EXPORT` keeps the host-owned all-format picker; the typed form only fixes the
/// writer (and the picker's suggested extension) for one interaction, so it is an
/// argument of this selector, never a second command id.
pub const EXPORT_SELECTOR: &str = "EXPORT";

// The typed `EXPORT <TOKEN>` grammar and its host hand-off (ADR-0052), split out
// for the code-size gate. `pub(crate)` so the session tests can pin the grammar
// directly; nothing outside `cad-ui-core` reaches it (the dispatch arm in
// `point_style.rs` and the selector table use [`EXPORT_SELECTOR`] only).
pub(crate) mod export_argument;

// The alias table lives in `cad-app`: the `ALIASEDIT` read-only report runs
// there and cannot depend on this UI crate. Re-exported here so
// `commands::COMMAND_ALIASES`, `alias_pairs()` and every existing import path
// are unchanged, and there is still exactly one copy of the rows.
pub use cad_app::command_aliases::COMMAND_ALIASES;

// The Wave 17-24 named-refusal rows (sibling table for the code gate).
mod command_table;
mod refusal_table;
pub use refusal_table::REFUSAL_TABLE;

// Command-name resolution, selector constants and the admitted set.
mod helpers;
pub use helpers::*;

// The typed-argument grammars and their stable refusals (split out for the
// code-size gate). Re-exported so every `commands::parse_*` path is unchanged.
mod arguments;
pub use arguments::*;
mod field;
pub use field::*;
mod paint_grammar;
pub use paint_grammar::*;
mod scene_grammar;
pub use scene_grammar::*;
mod block_grammar;
mod camera_grammar;
mod display_grammar;
mod dist_grammar;
mod edge_color_grammar;
mod flip_grammar;
mod guide_grammar;
mod material_grammar;
mod measure_grammar;
mod protractor_grammar;
mod section_grammar;
mod soften_grammar;
mod text3d_grammar;
mod walk_grammar;
pub use block_grammar::*;
pub use camera_grammar::*;
pub use display_grammar::*;
pub use dist_grammar::*;
pub use edge_color_grammar::*;
pub use flip_grammar::*;
pub use guide_grammar::*;
pub use material_grammar::*;
pub use measure_grammar::*;
pub use protractor_grammar::*;
pub use section_grammar::*;
pub use soften_grammar::*;
pub use text3d_grammar::*;
pub use walk_grammar::*;
// The typed `PYRAMID` regular n-gon base line (the one typed 3D primitive).
mod solid_arguments;
pub use solid_arguments::*;

// `DWGPROPS`'s typed summary-metadata line (the bare selector is the report).
mod document_meta;
pub use document_meta::*;

// `ACADINFO <file.json>`: the versioned information-file write (the bare
// selector stays the report).
mod acadinfo_file;
pub use acadinfo_file::*;

// The typed `UNITS`/`-UNITS` drawing-unit form (the bare selectors are reports).
mod document_units;
pub use document_units::*;

// The typed `NEWVIEW` window/current grammar, split out for the code-size gate.
mod newview;
pub use newview::*;

// ADR-0055 M3: the typed block-attribute command lines.
mod attribute;
pub(crate) use arguments::{parse_positive_decimal, parse_signed_decimal};
pub use attribute::*;
// `LAYFRZ VP [...]`'s grammar, split out of `arguments.rs` for the code-size gate.
mod layfrz;
pub use layfrz::*;
mod header;
pub use header::*;

// The selection/filter batch grammars (2026-11-07): `QSELECT`/`FILTER`/`GETSEL`
// and `-FIND`/`FIND`. Re-exported so `commands::parse_*` paths resolve.
mod filters;
pub use filters::*;

// The 2026-11-07 draw/modify batch grammars (`DONUT` … `DRAWORDER`).
mod draw2;
pub use draw2::*;
// The `SLOT` / `MIRROR3D` / `ROTATE3D` typed forms.
mod draw3_grammar;
pub use draw3_grammar::*;
// The simple vertical `HOLE <x> <y> <diameter> <depth|THROUGH>` grammar.
mod hole_grammar;
pub use hole_grammar::*;
// The optional blind depth or symmetric total width of
// `EXTRUDECUT [<depth> | SYMMETRIC <total>]`.
mod extrude_cut_grammar;
pub use extrude_cut_grammar::*;
// The 2026-11-12 SHAPE/MINSERT/ADDSELECTED grammars.
mod shape_block;
pub use shape_block::*;
// The typed `UCS`/`UCSMAN`/`PLAN`/`UCSICON` option grammars.
mod ucs_arguments;
pub use ucs_arguments::*;
// The raster-image grammars (`IMAGEATTACH`, `IMAGECLIP`).
mod image;
pub use image::*;
// The typed point-cloud attach grammar (`POINTCLOUDATTACH`/`-POINTCLOUDATTACH`).
mod pointcloud_attach;
pub use pointcloud_attach::*;

mod xclip;
pub use xclip::*;

// The generic clip grammar (`CLIP`); `CLIPIT` takes no argument because its
// whole input is the current selection.
mod clip;
pub use clip::*;

mod table;
pub use table::*;

// The 2026-11-07 layout/viewport grammars (`LAYOUT` … `LAYVPI`).
mod layout;
pub use layout::*;
// The 2026-11-07 extras grammars (`-PAN`, `TRACE` … `LINETYPE`).
mod extras;
pub use extras::*;

// The 2026-11 P3 option grammars (`OVERKILL`, `REVCLOUD`, `WIPEOUT`,
// `TEXTMASK`, `TXT2MTXT`).
mod payload_options;
pub use payload_options::*;

// The paper-space/session/point-style grammars (`VPLAYER`, `MVSETUP`,
// `APERTURE`, `PTYPE`, `REVCLOUDPROPERTIES`).
mod paper_arguments;
pub use paper_arguments::*;
// The named style-table grammars (`STYLE`, `-STYLE`, `MLEADERSTYLE`).
mod style;
pub use style::*;
// Interactive modify grammars (JOIN/OFFSET/MIRROR/CHAMFER/FILLET/PEDIT).
mod modify;
pub use modify::*;
// The 2026-11-12 MULTILEADER/MLEDIT/TOLERANCE grammars.
mod mleader;
pub use mleader::*;
// The `-PARAMETERS` command-line Parameter Manager grammar (ADR-0043 D9/D14).
mod param_arguments;
pub use param_arguments::*;
// The selector -> tool routing table (split out for the code-size gate).
mod routing;
pub(super) use routing::interaction_request_for;
